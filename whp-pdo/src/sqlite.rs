// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `pdo_sqlite`'s driver, on sqlx's SQLite driver: the DSN `sqlite:<file>` or `sqlite::memory:`,
//! every value as the engine holds it, and the engine's own texts, codes and change counter.

use std::str::FromStr;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection, SqliteRow};
use sqlx::{
    AssertSqlSafe, Column, ConnectOptions, Decode, Executor, Row, SqlSafeStr, TypeInfo, ValueRef,
};

use crate::driver::{
    Begin, Bind, Boxed, Cell, Connection, Driver, Failure, Fault, Origin, Prepared, Ran, TxState,
};

/// The SQLite driver.
pub(crate) struct Sqlite;

/// SQLite's primary result code for a constraint.
const CONSTRAINT: i64 = 19;

/// PDO's timeout on SQLite, the time a statement waits on a locked database, until
/// `PDO::ATTR_TIMEOUT` sets another.
const TIMEOUT: Duration = Duration::from_secs(60);

/// What PDO gives the engine's refusal: its code, whole where `extended` and its primary part
/// otherwise; `23000` for a constraint's primary code, `HY000` for anything else.
fn failure(e: &sqlx::Error, extended: bool) -> Fault {
    match e {
        sqlx::Error::Database(d) => {
            let code = d
                .code()
                .and_then(|c| c.parse::<i64>().ok())
                .map(|c| if extended { c } else { c & 0xff });
            let state = match code {
                Some(CONSTRAINT) => "23000",
                _ => "HY000",
            };
            Fault::Engine(Failure {
                state: state.into(),
                code,
                message: d.message().to_string(),
                with_text: false,
            })
        }
        other => Fault::Unread(format!(
            "a SQLite connection's failure sqlx gave as {other}"
        )),
    }
}

/// SQLite's open flags `Pdo\Sqlite::ATTR_OPEN_FLAGS` names.
const OPEN_READONLY: i64 = 1;
const OPEN_READWRITE: i64 = 2;
const OPEN_CREATE: i64 = 4;

/// What SQLite gives an open whose flags ask for neither reading alone nor writing.
fn misuse() -> Fault {
    Fault::Engine(Failure {
        state: "HY000".into(),
        code: Some(21),
        message: "bad parameter or other API misuse".into(),
        with_text: false,
    })
}

/// What whp-pdo refuses to open: a database in SQLite's shared-cache mode, where a lock another
/// connection holds makes sqlx's driver wait until it is let go, though PHP's fails at once.
const SHARED_CACHE: &str = "a SQLite database opened in shared-cache mode (cache=shared), whose locks whp-pdo's engine waits on where PHP's fails at once";

/// Whether a DSN's file names a URI whose query asks for SQLite's shared cache: `cache=shared`,
/// each part read with its `%HH` escapes decoded.
fn shared_cache(file: &str) -> bool {
    let Some(uri) = file.strip_prefix("file:") else {
        return false;
    };
    let uri = uri.split('#').next().unwrap_or_default();
    let Some((_, query)) = uri.split_once('?') else {
        return false;
    };
    query.split('&').any(|part| {
        let (k, v) = part.split_once('=').unwrap_or((part, ""));
        unescaped(k) == b"cache" && unescaped(v) == b"shared"
    })
}

/// A URI's part with its `%HH` escapes decoded.
fn unescaped(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match (
            b[i],
            b.get(i + 1).copied().and_then(hex),
            b.get(i + 2).copied().and_then(hex),
        ) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (c, _, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

impl Driver for Sqlite {
    fn open(
        &self,
        rest: String,
        flags: Option<i64>,
    ) -> Boxed<'static, Result<Box<dyn Connection>, Fault>> {
        Box::pin(async move {
            if shared_cache(&rest) {
                return Err(Fault::Unread(SHARED_CACHE.into()));
            }
            let options = match rest.as_str() {
                ":memory:" => SqliteConnectOptions::from_str("sqlite::memory:")
                    .map_err(|e| failure(&e, false))?,
                file => SqliteConnectOptions::new()
                    .filename(file)
                    .create_if_missing(true),
            };
            let options = match flags {
                None => options,
                Some(OPEN_READONLY) => options.read_only(true).create_if_missing(false),
                Some(f) if f == OPEN_READWRITE || f == OPEN_READWRITE | OPEN_CREATE => {
                    options.create_if_missing(f & OPEN_CREATE != 0)
                }
                Some(f) if f & (OPEN_READONLY | OPEN_READWRITE) == 0 => return Err(misuse()),
                Some(f) => {
                    return Err(Fault::Unread(format!(
                        "SQLite open flags {f}, which whp-pdo does not open with"
                    )));
                }
            };
            let options = options
                .foreign_keys(false)
                .busy_timeout(TIMEOUT)
                .disable_statement_logging();
            let mut conn = match options.connect().await {
                Ok(c) => c,
                Err(sqlx::Error::Database(d)) => {
                    let code = d
                        .code()
                        .and_then(|c| c.parse::<i64>().ok())
                        .map(|c| c & 0xff);
                    return Err(Fault::Engine(Failure {
                        state: "HY000".into(),
                        code,
                        message: d.message().to_string(),
                        with_text: false,
                    }));
                }
                Err(e) => return Err(failure(&e, false)),
            };
            let version: String = sqlx::query_scalar("select sqlite_version()")
                .fetch_one(&mut conn)
                .await
                .map_err(|e| failure(&e, false))?;
            Ok(Box::new(Open {
                conn,
                version,
                extended: false,
            }) as Box<dyn Connection>)
        })
    }
}

/// An open SQLite connection, and whether its codes reach the page whole.
struct Open {
    conn: SqliteConnection,
    version: String,
    extended: bool,
}

/// A row's values as the engine holds each.
fn cells(row: &SqliteRow) -> Result<Vec<Cell>, Fault> {
    let mut out = Vec::with_capacity(row.len());
    for i in 0..row.len() {
        let raw = row.try_get_raw(i).map_err(|e| failure(&e, false))?;
        if raw.is_null() {
            out.push(Cell::Null);
            continue;
        }
        let ty = raw.type_info().name().to_string();
        let unread = |e: sqlx::error::BoxDynError| {
            Fault::Unread(format!("a SQLite {ty} value sqlx did not decode: {e}"))
        };
        out.push(match ty.as_str() {
            "INTEGER" => Cell::Int(<i64 as Decode<sqlx::Sqlite>>::decode(raw).map_err(unread)?),
            "REAL" => Cell::Real(<f64 as Decode<sqlx::Sqlite>>::decode(raw).map_err(unread)?),
            "TEXT" => Cell::Text(<Vec<u8> as Decode<sqlx::Sqlite>>::decode(raw).map_err(unread)?),
            "BLOB" => Cell::Blob(<Vec<u8> as Decode<sqlx::Sqlite>>::decode(raw).map_err(unread)?),
            other => return Err(Fault::Unread(format!("a SQLite value of the type {other}"))),
        });
    }
    Ok(out)
}

/// The type table `table` declares its column `column` of, as the engine keeps it: none where it
/// declares none.
async fn declared(
    conn: &mut SqliteConnection,
    table: &str,
    column: &str,
    extended: bool,
) -> Result<Option<String>, Fault> {
    let ty: Option<String> =
        sqlx::query_scalar("select type from pragma_table_xinfo(?1) where name = ?2")
            .bind(table)
            .bind(column)
            .fetch_optional(conn)
            .await
            .map_err(|e| failure(&e, extended))?;
    Ok(ty.filter(|t| !t.is_empty()))
}

/// The engine's change counter.
async fn changes(conn: &mut SqliteConnection, extended: bool) -> Result<i64, Fault> {
    sqlx::query_scalar("select changes()")
        .fetch_one(conn)
        .await
        .map_err(|e| failure(&e, extended))
}

impl Connection for Open {
    fn version(&self) -> String {
        self.version.clone()
    }

    fn extended(&mut self, on: bool) {
        self.extended = on;
    }

    fn busy(&mut self, ms: i64) -> Boxed<'_, Result<(), Fault>> {
        Box::pin(async move {
            let extended = self.extended;
            sqlx::raw_sql(AssertSqlSafe(format!("pragma busy_timeout = {ms}")))
                .execute(&mut self.conn)
                .await
                .map_err(|e| failure(&e, extended))?;
            Ok(())
        })
    }

    fn prepare(&mut self, sql: String) -> Boxed<'_, Result<Prepared, Fault>> {
        Box::pin(async move {
            let extended = self.extended;
            let s = (&mut self.conn)
                .prepare(AssertSqlSafe(sql).into_sql_str())
                .await
                .map_err(|e| failure(&e, extended))?;
            let columns: Vec<String> = sqlx::Statement::columns(&s)
                .iter()
                .map(|c| c.name().to_string())
                .collect();
            let from: Vec<Option<(String, String)>> = sqlx::Statement::columns(&s)
                .iter()
                .map(|c| match c.origin() {
                    sqlx::ColumnOrigin::Table(t) => Some((t.table.to_string(), t.name.to_string())),
                    _ => None,
                })
                .collect();
            let params = match sqlx::Statement::parameters(&s) {
                Some(sqlx::Either::Left(p)) => p.len(),
                Some(sqlx::Either::Right(n)) => n,
                None => 0,
            };
            let mut origins = Vec::with_capacity(from.len());
            for f in from {
                origins.push(match f {
                    Some((table, column)) => Origin {
                        declared: declared(&mut self.conn, &table, &column, extended).await?,
                        table: Some(table),
                    },
                    None => Origin::default(),
                });
            }
            Ok(Prepared {
                columns,
                origins,
                params,
                name: None,
            })
        })
    }

    fn run(&mut self, sql: String, binds: Vec<Bind>) -> Boxed<'_, Result<Ran, Fault>> {
        Box::pin(async move {
            let extended = self.extended;
            let mut q = sqlx::query(AssertSqlSafe(sql));
            for b in binds {
                q = match b {
                    Bind::Null => q.bind(None::<i64>),
                    Bind::Int(i) => q.bind(i),
                    Bind::Text(s) => q.bind(s),
                    Bind::Blob(b) | Bind::Bytes(b) => q.bind(b),
                };
            }
            // Each row is read as the engine gives it, so the rows before a refusal are kept.
            let mut got: Vec<Result<Vec<Cell>, Fault>> = Vec::new();
            let all = q
                .map(|row: SqliteRow| got.push(cells(&row)))
                .fetch_all(&mut self.conn)
                .await;
            let rows = got.into_iter().collect::<Result<Vec<_>, _>>()?;
            let failed = match all {
                Ok(_) => None,
                Err(e) => match failure(&e, extended) {
                    Fault::Engine(f) if !rows.is_empty() => Some(f),
                    f => return Err(f),
                },
            };
            let changes = changes(&mut self.conn, extended).await?;
            Ok(Ran {
                rows,
                changes,
                failed,
                columns: None,
            })
        })
    }

    fn exec(&mut self, sql: String) -> Boxed<'_, Result<i64, Fault>> {
        Box::pin(async move {
            let extended = self.extended;
            sqlx::raw_sql(AssertSqlSafe(sql))
                .execute(&mut self.conn)
                .await
                .map_err(|e| failure(&e, extended))?;
            changes(&mut self.conn, extended).await
        })
    }

    fn begin(&mut self, how: Begin) -> Boxed<'_, Result<TxState, Fault>> {
        Box::pin(async move {
            let extended = self.extended;
            let sql = match how {
                Begin::Deferred => "BEGIN",
                Begin::Immediate => "BEGIN IMMEDIATE",
                Begin::Exclusive => "BEGIN EXCLUSIVE",
            };
            match sqlx::raw_sql(sql).execute(&mut self.conn).await {
                Ok(_) => Ok(TxState::Done),
                Err(e) => match failure(&e, extended) {
                    Fault::Engine(f) if f.message.contains("within a transaction") => {
                        Ok(TxState::AlreadyActive)
                    }
                    f => Err(f),
                },
            }
        })
    }

    fn end(&mut self, commit: bool) -> Boxed<'_, Result<TxState, Fault>> {
        Box::pin(async move {
            let extended = self.extended;
            let sql = if commit { "COMMIT" } else { "ROLLBACK" };
            match sqlx::raw_sql(sql).execute(&mut self.conn).await {
                Ok(_) => Ok(TxState::Done),
                Err(e) => match failure(&e, extended) {
                    Fault::Engine(f) if f.message.contains("no transaction is active") => {
                        Ok(TxState::NoneActive)
                    }
                    f => Err(f),
                },
            }
        })
    }

    fn in_transaction(&mut self) -> Boxed<'_, Result<bool, Fault>> {
        // The engine tells whether it is inside a transaction by refusing to begin another;
        // where it begins one, the one it began is rolled back at once.
        Box::pin(async move {
            match self.begin(Begin::Deferred).await? {
                TxState::AlreadyActive => Ok(true),
                _ => {
                    self.end(false).await?;
                    Ok(false)
                }
            }
        })
    }

    fn last_id(&mut self) -> Boxed<'_, Result<String, Fault>> {
        Box::pin(async move {
            let extended = self.extended;
            let id: i64 = sqlx::query_scalar("select last_insert_rowid()")
                .fetch_one(&mut self.conn)
                .await
                .map_err(|e| failure(&e, extended))?;
            Ok(id.to_string())
        })
    }
}
