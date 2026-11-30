// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `pdo_pgsql`'s driver, on sqlx's PostgreSQL driver: the DSN `pgsql:host=…;port=…;dbname=…`,
//! one pool a process for each DSN and user, a connection a `PDO` holds for its life and gives
//! back reset, and the class `Pdo\Pgsql` with what `pdo_pgsql` adds to `PDO`.
//!
//! It goes sqlx's way where PHP's driver goes libpq's, and says where that answers otherwise:
//! the session starts with sqlx's `TimeZone=UTC` and `DateStyle=ISO, MDY`; a statement is
//! prepared with each parameter's type left to the server, and each value PDO would send as text
//! is given to the server in that type's binary form, written by whp where the text is plainly
//! the type's and converted by the server where it is not; a result comes back in binary, and
//! whp writes each value as PHP's driver gives it. What whp does not write is refused by name.

mod fail;
mod place;
mod text;

use std::future::poll_fn;
use std::net::IpAddr;
use std::sync::{Mutex, MutexGuard};

use sqlx::encode::IsNull;
use sqlx::error::BoxDynError;
use sqlx::pool::PoolConnection;
use sqlx::postgres::types::Oid;
use sqlx::postgres::{
    PgArgumentBuffer, PgConnectOptions, PgConnection, PgDatabaseError, PgPool, PgPoolOptions,
    PgRow, PgSslMode, PgTypeInfo,
};
use sqlx::{
    AssertSqlSafe, Column, ConnectOptions, Connection as _, Either, Encode, Executor, Postgres,
    Row, SqlSafeStr, Type, ValueRef,
};
use whp::Refusal;
use whp::plugin::{
    Addition, Answer, Args, Call, Class, Constant, Data, Deprecated, Later, Method, Object, Param,
    ReturnType, Scalar, Stop, Throw,
};

use crate::bind;
use crate::driver::{
    Begin, Bind, Boxed, Cell, Connection, Driver, Failure, Fault, Prepared, Ran, TxState,
};
use crate::pdo::{self, Handle};
use crate::sql::Read;

pub(crate) use fail::class_text;
use text::{Kind, Session, oid};

/// The PostgreSQL driver.
pub(crate) struct Pgsql;

/// `pdo_pgsql`'s class.
pub(crate) const CLASS: &str = "Pdo\\Pgsql";

/// The port a DSN that names none reaches, PostgreSQL's own.
const PORT: u16 = 5432;

/// The most connections one pool holds at once: PostgreSQL's own default ceiling, so the pool
/// turns away no `PDO` a server left at its defaults would let in.
const MAX_CONNECTIONS: u32 = 100;

/// The driver code `pdo_pgsql` gives every error the server or libpq reports.
const CODE: i64 = 7;

/// A server's error as PDO gives it, `query` the statement its position counts into.
fn failure(e: &sqlx::Error, query: &str) -> Fault {
    match e {
        sqlx::Error::Database(d) => match d.try_downcast_ref::<PgDatabaseError>() {
            Some(pg) => server_failure(pg, query, |t| t),
            None => Fault::Unread(format!(
                "a PostgreSQL server error sqlx did not read: {}",
                d.message()
            )),
        },
        other => Fault::Unread(format!(
            "a PostgreSQL connection's failure, which sqlx gave as {other}"
        )),
    }
}

/// A server's error, its text passed through `edit` once written.
fn server_failure(pg: &PgDatabaseError, query: &str, edit: impl FnOnce(String) -> String) -> Fault {
    let state = pg.code().to_string();
    if fail::class_text(&state).is_none() {
        return Fault::Unread(format!(
            "PDO's text for the SQLSTATE {state}, which has not been read off PHP"
        ));
    }
    match fail::text(pg, query) {
        Ok(t) => Fault::Engine(Failure {
            state,
            code: Some(CODE),
            message: edit(t),
            with_text: false,
        }),
        Err(fail::Unwritten(what)) => Fault::Unread(what),
    }
}

/// A failure of PDO's whose `errorInfo` gives a null driver code and `message` beside it.
fn texted(state: &str, message: &str) -> Fault {
    Fault::Engine(Failure {
        state: state.into(),
        code: None,
        message: message.into(),
        with_text: true,
    })
}

/// What an empty statement meets.
fn empty() -> Fault {
    texted("HY000", "")
}

/// A connection's failure as libpq writes it, with code 7 and SQLSTATE 08006.
fn open_failure(message: String) -> Fault {
    Fault::Engine(Failure {
        state: "08006".into(),
        code: Some(CODE),
        message,
        with_text: false,
    })
}

/// What opening a connection meets where it fails: libpq's text where sqlx's error carries what
/// it needs, else refused by name.
fn failed_open(e: &sqlx::Error, t: &Target) -> Fault {
    match e {
        sqlx::Error::Database(d) => match d.try_downcast_ref::<PgDatabaseError>() {
            Some(pg)
                if t.host.parse::<IpAddr>().is_ok()
                    && pg.detail().is_none()
                    && pg.hint().is_none() =>
            {
                let sev = match pg.severity() {
                    sqlx::postgres::PgSeverity::Fatal => "FATAL",
                    _ => "ERROR",
                };
                open_failure(format!(
                    "connection to server at \"{}\", port {} failed: {sev}:  {}",
                    t.host,
                    t.port,
                    pg.message()
                ))
            }
            _ => Fault::Unread(format!("a failed PostgreSQL connection: {}", d.message())),
        },
        sqlx::Error::PoolTimedOut => Fault::Unread(format!(
            "a PDO waiting past its pool's time for one of its {MAX_CONNECTIONS} connections, as a refused connection does"
        )),
        other => Fault::Unread(format!("a failed PostgreSQL connection: {other}")),
    }
}

/// Where a DSN and the arguments beside it say to connect.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Target {
    host: String,
    port: u16,
    dbname: String,
    user: String,
    password: String,
    application_name: Option<String>,
    options: Vec<(String, String)>,
}

/// The keys libpq reads in a connection string.
const LIBPQ_KEYS: &[&str] = &[
    "host",
    "hostaddr",
    "port",
    "dbname",
    "user",
    "password",
    "passfile",
    "require_auth",
    "channel_binding",
    "connect_timeout",
    "client_encoding",
    "options",
    "application_name",
    "fallback_application_name",
    "keepalives",
    "keepalives_idle",
    "keepalives_interval",
    "keepalives_count",
    "tcp_user_timeout",
    "replication",
    "gssencmode",
    "sslmode",
    "requiressl",
    "sslnegotiation",
    "sslcompression",
    "sslcert",
    "sslkey",
    "sslpassword",
    "sslcertmode",
    "sslrootcert",
    "sslcrl",
    "sslcrldir",
    "sslsni",
    "requirepeer",
    "ssl_min_protocol_version",
    "ssl_max_protocol_version",
    "krbsrvname",
    "gsslib",
    "gssdelegation",
    "service",
    "target_session_attrs",
    "load_balance_hosts",
];

/// The DSN after `pgsql:` as libpq reads a connection string, `;` read as a space: its
/// `key=value` parts, a value quoted with `'` where it holds a space; the last of a key wins.
fn conninfo(rest: &str) -> Result<Vec<(String, String)>, Fault> {
    let s: Vec<char> = rest.replace(';', " ").chars().collect();
    let mut out: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    let space = |c: char| c.is_ascii_whitespace();
    loop {
        while i < s.len() && space(s[i]) {
            i += 1;
        }
        if i >= s.len() {
            break;
        }
        let key_start = i;
        while i < s.len() && s[i] != '=' && !space(s[i]) {
            i += 1;
        }
        let key: String = s[key_start..i].iter().collect();
        while i < s.len() && space(s[i]) {
            i += 1;
        }
        if s.get(i) != Some(&'=') {
            return Err(open_failure(format!(
                "missing \"=\" after \"{key}\" in connection info string"
            )));
        }
        i += 1;
        while i < s.len() && space(s[i]) {
            i += 1;
        }
        let mut value = String::new();
        if s.get(i) == Some(&'\'') {
            i += 1;
            loop {
                match s.get(i) {
                    None => {
                        return Err(open_failure(
                            "unterminated quoted string in connection info string".into(),
                        ));
                    }
                    Some('\\') if i + 1 < s.len() => {
                        value.push(s[i + 1]);
                        i += 2;
                    }
                    Some('\'') => {
                        i += 1;
                        break;
                    }
                    Some(&c) => {
                        value.push(c);
                        i += 1;
                    }
                }
            }
        } else {
            while i < s.len() && !space(s[i]) {
                if s[i] == '\\' && i + 1 < s.len() {
                    value.push(s[i + 1]);
                    i += 2;
                } else {
                    value.push(s[i]);
                    i += 1;
                }
            }
        }
        if !LIBPQ_KEYS.contains(&key.as_str()) {
            return Err(open_failure(format!("invalid connection option \"{key}\"")));
        }
        out.retain(|(k, _)| *k != key);
        out.push((key, value));
    }
    Ok(out)
}

/// The `-c name=value` settings of a connection string's `options`.
fn settings(options: &str) -> Result<Vec<(String, String)>, Fault> {
    let unread = || {
        Fault::Unread(format!(
            "the pgsql DSN's options {options:?}, other than -c name=value settings"
        ))
    };
    let mut out = Vec::new();
    let mut words = options.split_ascii_whitespace();
    while let Some(w) = words.next() {
        let setting = match w {
            "-c" => words.next().ok_or_else(unread)?,
            w => match w.strip_prefix("-c").or_else(|| w.strip_prefix("--")) {
                Some(s) if !s.is_empty() => s,
                _ => return Err(unread()),
            },
        };
        let (k, v) = setting.split_once('=').ok_or_else(unread)?;
        if setting.contains('\\') {
            return Err(unread());
        }
        out.push((k.to_string(), v.to_string()));
    }
    Ok(out)
}

/// The DSN after `pgsql:`, read with the user and password `new PDO` was given beside it: a key
/// the DSN gives wins over the argument.
fn target(rest: &str, user: Option<String>, password: Option<String>) -> Result<Target, Fault> {
    let unread = |what: String| Err(Fault::Unread(what));
    let mut t = Target {
        host: String::new(),
        port: PORT,
        dbname: String::new(),
        user: String::new(),
        password: String::new(),
        application_name: None,
        options: Vec::new(),
    };
    let (mut host, mut dbname, mut dsn_user, mut dsn_password) = (None, None, None, None);
    for (key, value) in conninfo(rest)? {
        match key.as_str() {
            "host" => host = Some(value),
            "port" => match value.parse::<u16>() {
                Ok(p) if p > 0 => t.port = p,
                _ => {
                    return Err(open_failure(format!(
                        "invalid integer value \"{value}\" for connection option \"port\""
                    )));
                }
            },
            "dbname" => dbname = Some(value),
            "user" => dsn_user = Some(value),
            "password" => dsn_password = Some(value),
            "application_name" => t.application_name = Some(value),
            "options" => t.options = settings(&value)?,
            "sslmode" => match value.as_str() {
                "disable" => {}
                "allow" | "prefer" | "require" | "verify-ca" | "verify-full" => {
                    return unread(format!("the pgsql DSN's sslmode={value}, which needs TLS"));
                }
                _ => return Err(open_failure(format!("invalid sslmode value: \"{value}\""))),
            },
            other => return unread(format!("the pgsql DSN key {other}")),
        }
    }
    match host {
        Some(h) if !h.is_empty() && !h.starts_with('/') && !h.contains(',') => t.host = h,
        Some(h) => {
            return unread(format!(
                "a pgsql DSN's host {h:?}: a socket's directory or several hosts"
            ));
        }
        None => {
            return unread(
                "a pgsql DSN with no host, which PostgreSQL reads as its local socket".into(),
            );
        }
    }
    t.user = match dsn_user.or(user) {
        Some(u) if !u.is_empty() => u,
        _ => {
            return unread(
                "a pgsql connection with no user, which PostgreSQL takes as the system's".into(),
            );
        }
    };
    t.dbname = dbname
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| t.user.clone());
    t.password = dsn_password.or(password).unwrap_or_default();
    Ok(t)
}

/// One pool: the DSN and the user it is for, the password it was made with, and the pool.
struct Pooled {
    dsn: String,
    user: String,
    password: String,
    pool: PgPool,
}

/// The process's pools, one for each DSN and user, made at the first `PDO` that names it and
/// kept for the process's life.
static POOLS: Mutex<Vec<Pooled>> = Mutex::new(Vec::new());

fn pools() -> MutexGuard<'static, Vec<Pooled>> {
    POOLS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The options sqlx connects with: every one a DSN decides set from it, TLS off, and none taken
/// from the process's environment.
fn options(t: &Target) -> Result<PgConnectOptions, Fault> {
    let mut o = PgConnectOptions::new_without_pgpass()
        .host(&t.host)
        .port(t.port)
        .username(&t.user)
        .database(&t.dbname)
        .password(&t.password)
        .ssl_mode(PgSslMode::Disable)
        .extra_float_digits(None)
        .disable_statement_logging();
    if o.get_application_name().is_some() || o.get_options().is_some() {
        return Err(Fault::Unread(
            "a PostgreSQL connection option sqlx took from the process's environment (PGAPPNAME or PGOPTIONS)".into(),
        ));
    }
    if let Some(a) = &t.application_name {
        o = o.application_name(a);
    }
    if !t.options.is_empty() {
        o = o.options(t.options.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    }
    Ok(o)
}

/// The pool for `dsn` and `t`'s user, made where there is none.
fn pool(dsn: &str, t: &Target) -> Result<PgPool, Fault> {
    let mut pools = pools();
    if let Some(p) = pools.iter().find(|p| p.dsn == dsn && p.user == t.user) {
        if p.password != t.password {
            return Err(Fault::Unread(
                "a PDO naming a pooled DSN and user with another password".into(),
            ));
        }
        return Ok(p.pool.clone());
    }
    let pool = PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .min_connections(0)
        .after_release(|conn, _| Box::pin(reset(conn)))
        .connect_lazy_with(options(t)?);
    pools.push(Pooled {
        dsn: dsn.to_string(),
        user: t.user.clone(),
        password: t.password.clone(),
        pool: pool.clone(),
    });
    Ok(pool)
}

/// The state of a connection's transaction, as the server holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tx {
    Idle,
    Open,
    Failed,
}

/// The server's state: a statement that is the first of its transaction is outside a
/// transaction block, and in a failed transaction the server runs no statement.
async fn state(conn: &mut PgConnection) -> Result<Tx, sqlx::Error> {
    let row = sqlx::raw_sql("select transaction_timestamp() <> statement_timestamp()")
        .fetch_one(&mut *conn)
        .await;
    match row {
        Ok(row) => Ok(if row.try_get::<bool, _>(0)? {
            Tx::Open
        } else {
            Tx::Idle
        }),
        Err(sqlx::Error::Database(d)) if d.code().as_deref() == Some("25P02") => Ok(Tx::Failed),
        Err(e) => Err(e),
    }
}

/// A connection made ready for its pool's next `PDO`: its transaction rolled back, its
/// statements let go, and its session reset with `DISCARD ALL`. A connection whose reset fails
/// is closed.
async fn reset(conn: &mut PgConnection) -> Result<bool, sqlx::Error> {
    if state(conn).await? != Tx::Idle {
        sqlx::raw_sql("ROLLBACK").execute(&mut *conn).await?;
    }
    conn.clear_cached_statements().await?;
    sqlx::raw_sql("DISCARD ALL").execute(&mut *conn).await?;
    Ok(true)
}

impl Driver for Pgsql {
    fn open(
        &self,
        rest: String,
        flags: Option<i64>,
    ) -> Boxed<'static, Result<Box<dyn Connection>, Fault>> {
        self.open_as(rest, flags, None, None)
    }

    fn open_as(
        &self,
        rest: String,
        _: Option<i64>,
        user: Option<String>,
        password: Option<String>,
    ) -> Boxed<'static, Result<Box<dyn Connection>, Fault>> {
        Box::pin(async move {
            let t = target(&rest, user, password)?;
            let pool = pool(&rest, &t)?;
            let conn = pool.acquire().await.map_err(|e| failed_open(&e, &t))?;
            let version = conn
                .server_version_num()
                .map(|n| format!("{}.{}", n / 10000, n % 10000))
                .unwrap_or_default();
            Ok(Box::new(Open {
                conn,
                version,
                statements: 0,
                type_names: Vec::new(),
            }) as Box<dyn Connection>)
        })
    }
}

/// A connection taken from its pool, given back when it is dropped: the server's version, the
/// statements PDO has named on it, and the names of the types it has cast values to.
struct Open {
    conn: PoolConnection<Postgres>,
    version: String,
    statements: u32,
    type_names: Vec<(u32, String)>,
}

/// A parameter's value as the server reads it: its type's OID and the type's binary form of it,
/// none for NULL.
struct Arg {
    oid: u32,
    bytes: Option<Vec<u8>>,
}

impl Type<Postgres> for Arg {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_oid(Oid(0))
    }
}

impl Encode<'_, Postgres> for Arg {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> Result<IsNull, BoxDynError> {
        match &self.bytes {
            None => Ok(IsNull::Yes),
            Some(b) => {
                buf.extend_from_slice(b);
                Ok(IsNull::No)
            }
        }
    }

    fn produces(&self) -> Option<PgTypeInfo> {
        Some(PgTypeInfo::with_oid(Oid(self.oid)))
    }
}

/// A text of PDO's that is plainly an integer's: digits, a minus before them.
fn plain_int(t: &[u8]) -> Option<i64> {
    let digits = t.strip_prefix(b"-").unwrap_or(t);
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(t).ok()?.parse().ok()
}

/// A text of PDO's that is plainly a float's: digits, a point, an exponent, read to a finite
/// number that is not zero unless every digit is.
fn plain_float(t: &[u8]) -> Option<f64> {
    let s = std::str::from_utf8(t).ok()?;
    let body = s.strip_prefix('-').unwrap_or(s);
    let (mantissa, exp) = match body.find(['e', 'E']) {
        Some(at) => (&body[..at], Some(&body[at + 1..])),
        None => (body, None),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = |d: &str| d.bytes().all(|c| c.is_ascii_digit());
    if int.is_empty() || !digits(int) || !digits(frac) {
        return None;
    }
    if let Some(e) = exp {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        if e.is_empty() || !digits(e) {
            return None;
        }
    }
    let x: f64 = s.parse().ok()?;
    let zero_digits = mantissa.bytes().all(|c| c == b'0' || c == b'.');
    (x.is_finite() && (x != 0.0 || zero_digits)).then_some(x)
}

/// A text of PDO's, `t`, in the binary form of the type `oid` where whp writes it plainly: the
/// text types' bytes, an integer's, a float's, a boolean's; none where the server converts it.
fn plain(t: &[u8], oid: u32) -> Option<Vec<u8>> {
    use oid::*;
    match oid {
        TEXT | VARCHAR | BPCHAR | NAME | UNKNOWN => Some(t.to_vec()),
        INT2 => plain_int(t)
            .and_then(|i| i16::try_from(i).ok())
            .map(|i| i.to_be_bytes().to_vec()),
        INT4 => plain_int(t)
            .and_then(|i| i32::try_from(i).ok())
            .map(|i| i.to_be_bytes().to_vec()),
        INT8 => plain_int(t).map(|i| i.to_be_bytes().to_vec()),
        FLOAT8 => plain_float(t).map(|x| x.to_be_bytes().to_vec()),
        FLOAT4 => plain_float(t)
            .and_then(|x| {
                let y = std::str::from_utf8(t).ok()?.parse::<f32>().ok()?;
                (y.is_finite() && (y != 0.0 || x == 0.0)).then_some(y)
            })
            .map(|y| y.to_be_bytes().to_vec()),
        BOOL => match t {
            b"t" | b"true" | b"1" => Some(vec![1]),
            b"f" | b"false" | b"0" => Some(vec![0]),
            _ => None,
        },
        _ => None,
    }
}

/// The OIDs below which PostgreSQL's own types are, whose names never change.
const FIRST_NORMAL_OID: u32 = 16384;

/// A statement's column names and types, and its parameters' types.
struct Described {
    columns: Vec<String>,
    kinds: Vec<Result<Kind, String>>,
    params: Vec<PgTypeInfo>,
}

impl Open {
    fn conn(&mut self) -> &mut PgConnection {
        &mut self.conn
    }

    /// `sql` prepared with `declared` parameters of no type, or its cached preparation.
    async fn described(&mut self, sql: &str, declared: usize) -> Result<Described, Fault> {
        let types = vec![PgTypeInfo::with_oid(Oid(0)); declared];
        let s = self
            .conn()
            .prepare_with(AssertSqlSafe(sql.to_string()).into_sql_str(), &types)
            .await
            .map_err(|e| failure(&e, sql))?;
        let cols = sqlx::Statement::columns(&s);
        Ok(Described {
            columns: cols.iter().map(|c| c.name().to_string()).collect(),
            kinds: cols.iter().map(|c| text::kind(c.type_info())).collect(),
            params: match sqlx::Statement::parameters(&s) {
                Some(Either::Left(p)) => p.to_vec(),
                _ => Vec::new(),
            },
        })
    }

    /// The name SQL writes the type `oid` by.
    async fn type_name(&mut self, oid: u32) -> Result<String, Fault> {
        if let Some((_, n)) = self.type_names.iter().find(|(o, _)| *o == oid) {
            return Ok(n.clone());
        }
        let sql = "select format_type($1, null)";
        let row = sqlx::query(sql)
            .bind(Oid(oid))
            .fetch_one(self.conn())
            .await
            .map_err(|e| failure(&e, sql))?;
        let name: String = row.try_get(0).map_err(|e| failure(&e, sql))?;
        if oid < FIRST_NORMAL_OID {
            self.type_names.push((oid, name.clone()));
        }
        Ok(name)
    }

    /// PDO's text `t` for parameter `n`, of type `ty`, in that type's binary form: written by whp
    /// where it is plain, else converted by the server, whose refusal is the one PHP's driver
    /// meets binding the same text.
    async fn converted(&mut self, t: &[u8], ty: &PgTypeInfo, n: usize) -> Result<Vec<u8>, Fault> {
        let oid = ty.oid().map(|o| o.0).unwrap_or(0);
        if let Some(b) = plain(t, oid) {
            return Ok(b);
        }
        let name = self.type_name(oid).await?;
        let sql = format!("select $1::text::{name}");
        let r = sqlx::query(AssertSqlSafe(sql.clone()))
            .bind(Arg {
                oid: oid::TEXT,
                bytes: Some(t.to_vec()),
            })
            .fetch_one(self.conn())
            .await;
        let shown = if t.is_empty() { "''" } else { "'...'" };
        match r {
            Ok(row) => {
                let raw = row.try_get_raw(0).map_err(|e| failure(&e, &sql))?;
                let bytes = raw.as_bytes().map_err(|e| {
                    Fault::Unread(format!(
                        "a value the server converted that sqlx did not read: {e}"
                    ))
                })?;
                Ok(bytes.to_vec())
            }
            Err(sqlx::Error::Database(d)) => match d.try_downcast_ref::<PgDatabaseError>() {
                Some(pg) if pg.code() == "22021" => Err(server_failure(pg, &sql, |t| {
                    t.replace(
                        "unnamed portal parameter $1",
                        &format!("unnamed portal parameter ${n}"),
                    )
                })),
                Some(pg) if pg.position().is_none() => {
                    // The parameter's line is the last of the error's context.
                    let label = if pg.r#where().is_some() {
                        ""
                    } else {
                        "CONTEXT:  "
                    };
                    Err(server_failure(pg, &sql, |t| {
                        format!("{t}\n{label}unnamed portal parameter ${n} = {shown}")
                    }))
                }
                _ => Err(failure(&sqlx::Error::Database(d), &sql)),
            },
            Err(e) => Err(failure(&e, &sql)),
        }
    }

    /// The values bound, each in its parameter's type.
    async fn args(&mut self, binds: Vec<Bind>, params: &[PgTypeInfo]) -> Result<Vec<Arg>, Fault> {
        let mut out = Vec::with_capacity(binds.len());
        for (i, (b, ty)) in binds.into_iter().zip(params).enumerate() {
            let oid = ty.oid().map(|o| o.0).unwrap_or(0);
            let bytes = match b {
                Bind::Null => None,
                Bind::Blob(bytes) => Some(bytes),
                Bind::Bytes(t) => Some(self.converted(&t, ty, i + 1).await?),
                Bind::Text(t) => Some(self.converted(t.as_bytes(), ty, i + 1).await?),
                Bind::Int(v) => Some(self.converted(v.to_string().as_bytes(), ty, i + 1).await?),
            };
            out.push(Arg { oid, bytes });
        }
        Ok(out)
    }

    /// The session's settings, read where a result's text follows them.
    async fn session(&mut self) -> Result<Session, Fault> {
        let row = sqlx::raw_sql(Session::QUERY)
            .fetch_one(self.conn())
            .await
            .map_err(|e| failure(&e, Session::QUERY))?;
        let get = |i: usize| {
            row.try_get::<String, _>(i)
                .map_err(|e| failure(&e, Session::QUERY))
        };
        Ok(Session {
            time_zone: get(0)?,
            date_style: get(1)?,
            interval_style: get(2)?,
            extra_float_digits: get(3)?.parse().unwrap_or(1),
            lc_monetary: get(4)?,
        })
    }

    /// A result's rows as PDO gives them.
    async fn cells(
        &mut self,
        rows: &[PgRow],
        kinds: &[Result<Kind, String>],
    ) -> Result<Vec<Vec<Cell>>, Fault> {
        let follows = kinds
            .iter()
            .any(|k| k.as_ref().is_ok_and(Kind::follows_session));
        let session = match follows && !rows.is_empty() {
            true => Some(self.session().await?),
            false => None,
        };
        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let mut cells = Vec::with_capacity(kinds.len());
            for (i, kind) in kinds.iter().enumerate() {
                let raw = row.try_get_raw(i).map_err(|e| failure(&e, ""))?;
                if raw.is_null() {
                    cells.push(Cell::Null);
                    continue;
                }
                let kind = kind.as_ref().map_err(|what| Fault::Unread(what.clone()))?;
                let bytes = raw.as_bytes().map_err(|e| {
                    Fault::Unread(format!("a PostgreSQL value sqlx did not read: {e}"))
                })?;
                if *kind == Kind::Base(oid::REGTYPE) {
                    // A type's name is the catalog's, as the server writes it.
                    let o = bytes
                        .try_into()
                        .map(u32::from_be_bytes)
                        .map_err(|_| Fault::Unread("a PostgreSQL regtype cut short".into()))?;
                    cells.push(Cell::Text(self.type_name(o).await?.into_bytes()));
                    continue;
                }
                cells.push(text::cell(kind, bytes, session.as_ref()).map_err(Fault::Unread)?);
            }
            out.push(cells);
        }
        Ok(out)
    }

    /// `sql` run as PDO runs a statement it prepared, named `name`, with `declared` parameters
    /// and the values bound to them, `None` where the page bound none.
    async fn ran(
        &mut self,
        sql: String,
        binds: Vec<Option<Bind>>,
        declared: usize,
        name: String,
    ) -> Result<Ran, Fault> {
        if place::statements(&sql) == 0 {
            return Err(empty());
        }
        let d = self.described(&sql, declared).await?;
        let supplied = binds.iter().filter(|b| b.is_some()).count();
        if supplied != d.params.len() {
            return Err(Fault::Engine(Failure {
                state: "08P01".into(),
                code: Some(CODE),
                message: format!(
                    "ERROR:  bind message supplies {supplied} parameters, but prepared statement \"{name}\" requires {}",
                    d.params.len()
                ),
                with_text: false,
            }));
        }
        let args = self
            .args(binds.into_iter().flatten().collect(), &d.params)
            .await?;
        let mut q = sqlx::query(AssertSqlSafe(sql.clone()));
        for a in args {
            q = q.bind(a);
        }
        let mut stream = self.conn().fetch_many(q);
        let (mut rows, mut changes) = (Vec::new(), 0u64);
        while let Some(item) = poll_fn(|cx| stream.as_mut().poll_next(cx)).await {
            match item.map_err(|e| failure(&e, &sql))? {
                Either::Left(done) => changes = done.rows_affected(),
                Either::Right(row) => rows.push(row),
            }
        }
        drop(stream);
        let mut cells = self.cells(&rows, &d.kinds).await?;
        if d.columns.is_empty() {
            // PDO fetches a row of no columns for each row such a statement counts.
            cells = vec![Vec::new(); usize::try_from(changes).unwrap_or(usize::MAX)];
        } else {
            // A statement that gives rows counts them, whatever its command's tag says.
            changes = u64::try_from(cells.len()).unwrap_or(u64::MAX);
        }
        Ok(Ran {
            rows: cells,
            changes: i64::try_from(changes).unwrap_or(i64::MAX),
            failed: None,
            columns: Some(d.columns),
        })
    }

    /// The server's state of the transaction: open, a failed one among them.
    async fn tx(&mut self) -> Result<Tx, Fault> {
        state(self.conn()).await.map_err(|e| failure(&e, ""))
    }

    /// The value one row of one column `sql` gives, as text.
    async fn one(&mut self, sql: &str, binds: Vec<Option<Bind>>) -> Result<Option<Vec<u8>>, Fault> {
        let n = binds.len();
        let ran = self.ran(sql.to_string(), binds, n, String::new()).await?;
        Ok(match ran.rows.first().and_then(|r| r.first()) {
            Some(Cell::Int(i)) => Some(i.to_string().into_bytes()),
            Some(Cell::Text(t)) => Some(t.clone()),
            Some(Cell::Bool(b)) => Some(if *b { b"t".to_vec() } else { b"f".to_vec() }),
            _ => None,
        })
    }
}

impl Connection for Open {
    fn version(&self) -> String {
        self.version.clone()
    }

    // `Pdo\Sqlite::ATTR_EXTENDED_RESULT_CODES` and SQLite's lock wait: never set on PostgreSQL,
    // whose driver takes neither attribute.
    fn extended(&mut self, _: bool) {}

    fn busy(&mut self, _: i64) -> Boxed<'_, Result<(), Fault>> {
        Box::pin(async { Ok(()) })
    }

    fn prepare(&mut self, _: String) -> Boxed<'_, Result<Prepared, Fault>> {
        // PDO prepares the statement on the server when it first runs, and names it here.
        self.statements += 1;
        let name = format!("pdo_stmt_{:08x}", self.statements);
        Box::pin(async move {
            Ok(Prepared {
                columns: Vec::new(),
                origins: Vec::new(),
                params: 0,
                name: Some(name),
            })
        })
    }

    fn run(&mut self, sql: String, binds: Vec<Bind>) -> Boxed<'_, Result<Ran, Fault>> {
        let n = binds.len();
        self.run_bound(sql, binds.into_iter().map(Some).collect(), n, None)
    }

    fn run_bound(
        &mut self,
        sql: String,
        binds: Vec<Option<Bind>>,
        declared: usize,
        name: Option<String>,
    ) -> Boxed<'_, Result<Ran, Fault>> {
        Box::pin(async move {
            self.ran(sql, binds, declared, name.unwrap_or_default())
                .await
        })
    }

    fn exec(&mut self, sql: String) -> Boxed<'_, Result<i64, Fault>> {
        Box::pin(async move {
            if place::statements(&sql) == 0 {
                return Err(empty());
            }
            let mut stream = sqlx::raw_sql(AssertSqlSafe(sql.clone())).fetch_many(self.conn());
            let (mut last, mut rows) = (0u64, false);
            while let Some(item) = poll_fn(|cx| stream.as_mut().poll_next(cx)).await {
                match item.map_err(|e| failure(&e, &sql))? {
                    // A statement that gives rows counts none.
                    Either::Left(done) => {
                        last = if rows { 0 } else { done.rows_affected() };
                        rows = false;
                    }
                    Either::Right(_) => rows = true,
                }
            }
            Ok(i64::try_from(last).unwrap_or(i64::MAX))
        })
    }

    fn begin(&mut self, _: Begin) -> Boxed<'_, Result<TxState, Fault>> {
        Box::pin(async move {
            if self.tx().await? != Tx::Idle {
                return Ok(TxState::AlreadyActive);
            }
            sqlx::raw_sql("BEGIN")
                .execute(self.conn())
                .await
                .map_err(|e| failure(&e, "BEGIN"))?;
            Ok(TxState::Done)
        })
    }

    fn end(&mut self, commit: bool) -> Boxed<'_, Result<TxState, Fault>> {
        Box::pin(async move {
            if self.tx().await? == Tx::Idle {
                return Ok(TxState::NoneActive);
            }
            let sql = if commit { "COMMIT" } else { "ROLLBACK" };
            sqlx::raw_sql(sql)
                .execute(self.conn())
                .await
                .map_err(|e| failure(&e, sql))?;
            Ok(TxState::Done)
        })
    }

    fn in_transaction(&mut self) -> Boxed<'_, Result<bool, Fault>> {
        Box::pin(async move { Ok(self.tx().await? != Tx::Idle) })
    }

    fn last_id(&mut self) -> Boxed<'_, Result<String, Fault>> {
        self.last_id_named(None)
    }

    fn last_id_named(&mut self, name: Option<Vec<u8>>) -> Boxed<'_, Result<String, Fault>> {
        Box::pin(async move {
            let got = match name {
                None => self.one("select lastval()", Vec::new()).await?,
                Some(n) => {
                    self.one("select currval($1)", vec![Some(Bind::Bytes(n))])
                        .await?
                }
            };
            let got = got.ok_or_else(|| {
                Fault::Unread("PDO::lastInsertId() of a sequence that gave no value".into())
            })?;
            String::from_utf8(got).map_err(|_| Fault::Unread("a last id that is not UTF-8".into()))
        })
    }

    fn quote(&mut self, s: Vec<u8>, ty: i64) -> Boxed<'_, Result<Option<Vec<u8>>, Fault>> {
        Box::pin(async move {
            let lob = bind::base(ty) == bind::PARAM_LOB;
            let s = match s.iter().position(|&b| b == 0) {
                Some(at) if !lob => s[..at].to_vec(),
                _ => s,
            };
            if !lob && std::str::from_utf8(&s).is_err() {
                return Ok(None);
            }
            let sql = "select current_setting('standard_conforming_strings')";
            let on = self.one(sql, Vec::new()).await?.as_deref() == Some(b"on");
            let mut out = vec![b'\''];
            if lob {
                out.extend_from_slice(if on { b"\\x" } else { b"\\\\x" });
                for b in &s {
                    out.extend_from_slice(format!("{b:02x}").as_bytes());
                }
            } else {
                for &b in &s {
                    match b {
                        b'\'' => out.extend_from_slice(b"''"),
                        b'\\' if !on => out.extend_from_slice(b"\\\\"),
                        _ => out.push(b),
                    }
                }
            }
            out.push(b'\'');
            Ok(Some(out))
        })
    }

    fn server_info(&mut self) -> Boxed<'_, Result<String, Fault>> {
        Box::pin(async move {
            let sql = "select 'PID: ' || pg_backend_pid() || '; Client Encoding: ' || current_setting('client_encoding') \
                       || '; Is Superuser: ' || current_setting('is_superuser') || '; Session Authorization: ' \
                       || current_setting('session_authorization') || '; Date Style: ' || current_setting('DateStyle')";
            let got = self.one(sql, Vec::new()).await?.unwrap_or_default();
            String::from_utf8(got)
                .map_err(|_| Fault::Unread("a server's information that is not UTF-8".into()))
        })
    }

    fn column_meta(
        &mut self,
        sql: String,
        declared: usize,
        col: usize,
    ) -> Boxed<'_, Result<Vec<(String, Data)>, Fault>> {
        Box::pin(async move {
            let types = vec![PgTypeInfo::with_oid(Oid(0)); declared];
            let s = self
                .conn()
                .prepare_with(AssertSqlSafe(sql.clone()).into_sql_str(), &types)
                .await
                .map_err(|e| failure(&e, &sql))?;
            let Some(c) = sqlx::Statement::columns(&s).get(col) else {
                return Err(Fault::Unread(
                    "PDOStatement::getColumnMeta() of a column past the last".into(),
                ));
            };
            let name = c.name().to_string();
            let type_oid = c.type_info().oid().map(|o| o.0).unwrap_or(0);
            let relation = c.relation_id().map(|o| o.0);
            let attno = c.relation_attribute_no();
            let q = "select t.typname::text, t.typlen::int8, c.relname::text, a.atttypmod::int8 \
                     from pg_type t left join pg_class c on c.oid = $2 \
                     left join pg_attribute a on a.attrelid = $2 and a.attnum = $3 where t.oid = $1";
            let row = sqlx::query(q)
                .bind(Oid(type_oid))
                .bind(Oid(relation.unwrap_or(0)))
                .bind(attno.unwrap_or(0))
                .fetch_one(self.conn())
                .await
                .map_err(|e| failure(&e, q))?;
            let get_text = |i: usize| {
                row.try_get::<Option<String>, _>(i)
                    .map_err(|e| failure(&e, q))
            };
            let typname = get_text(0)?.unwrap_or_default();
            let typlen: i64 = row.try_get(1).map_err(|e| failure(&e, q))?;
            let table = get_text(2)?;
            let typmod: Option<i64> = row.try_get(3).map_err(|e| failure(&e, q))?;
            let precision = match (relation, typmod) {
                (Some(_), Some(m)) => m,
                _ if takes_modifier(type_oid) => {
                    return Err(Fault::Unread(format!(
                        "PDOStatement::getColumnMeta() of an expression of type {typname}, whose modifier sqlx does not give"
                    )));
                }
                _ => -1,
            };
            let pdo_type = match type_oid {
                oid::INT2 | oid::INT4 | oid::INT8 => 1,
                oid::BOOL => 5,
                oid::BYTEA | oid::OID => 3,
                _ => 2,
            };
            let mut meta = vec![
                ("pgsql:oid".to_string(), Data::Int(type_oid.into())),
                (
                    "pgsql:table_oid".to_string(),
                    Data::Int(relation.unwrap_or(0).into()),
                ),
            ];
            if let Some(t) = table.filter(|_| relation.is_some()) {
                meta.push(("table".into(), Data::bytes(t)));
            }
            meta.push(("native_type".into(), Data::bytes(typname)));
            meta.push(("pdo_type".into(), Data::Int(pdo_type)));
            meta.push(("name".into(), Data::bytes(name)));
            meta.push(("len".into(), Data::Int(typlen)));
            meta.push(("precision".into(), Data::Int(precision)));
            Ok(meta)
        })
    }
}

/// Whether a column of the type `oid` may carry a modifier.
fn takes_modifier(oid: u32) -> bool {
    use oid::*;
    matches!(
        oid,
        NUMERIC
            | VARCHAR
            | BPCHAR
            | BIT
            | VARBIT
            | TIME
            | TIMETZ
            | TIMESTAMP
            | TIMESTAMPTZ
            | INTERVAL
    )
}

/// What PDO reads of a statement's text before PostgreSQL has it: the text with PDO's own
/// placeholders rewritten, and its parameters; PDO's own error for `?` beside `:name`.
pub(crate) fn read(sql: &str) -> Result<Read, Fault> {
    match place::rewrite(sql) {
        Ok(r) => Ok(Read {
            numbered: r.text,
            empty: false,
            params: r.params,
        }),
        Err(place::Mixed) => Err(Fault::Engine(Failure {
            state: "HY093".into(),
            code: None,
            message: "mixed named and positional parameters".into(),
            with_text: false,
        })),
    }
}

/// A parameter PDO cannot place: its error, which PHP's driver gives as the page binds.
pub(crate) fn unplaced(key: &bind::Key) -> Fault {
    match key {
        bind::Key::Name(n) => texted("HY093", n),
        bind::Key::Position(_) => texted("HY093", "parameter was not defined"),
    }
}

/// What `pdo_pgsql` sends for a value bound under type `ty`, and what it makes of the page's
/// variable on the way: the value's text as PHP writes it, a bool as `t` or `f`, the bytes of a
/// `PDO::PARAM_LOB` string as they are; NULL under `PDO::PARAM_NULL`. Any other string is cut at
/// its first NUL byte.
pub(crate) fn at_run(ty: i64, d: &Data) -> Result<Option<(Bind, Option<Data>)>, Stop> {
    let base = bind::base(ty);
    if d.is_null() || base == bind::PARAM_NULL {
        return Ok(Some((Bind::Null, None)));
    }
    let made = |d: &Data| -> Option<Data> {
        match d {
            Data::Bytes(_) | Data::Bool(_) => None,
            other => Some(Data::Bytes(whp::plugin::text(other).unwrap_or_default())),
        }
    };
    let text = match d {
        Data::Bool(b) => (if *b { "t" } else { "f" }).as_bytes().to_vec(),
        Data::Int(_) | Data::Float(_) | Data::Bytes(_) => whp::plugin::text(d).unwrap_or_default(),
        Data::Map(_) | Data::List(_) => {
            return Err(Refusal::at(
                "an array bound to a statement's parameter, which PHP warns is converted to \"Array\"",
                0,
            )
            .into());
        }
        _ => return Err(Refusal::at("an object bound to a statement's parameter", 0).into()),
    };
    if base == bind::PARAM_LOB && matches!(d, Data::Bytes(_)) {
        return Ok(Some((Bind::Blob(text), None)));
    }
    let text = match text.iter().position(|&b| b == 0) {
        Some(at) => text[..at].to_vec(),
        None => text,
    };
    Ok(Some((Bind::Bytes(text), made(d))))
}

/// The state of a `Pdo\Pgsql`: a `PDO`'s.
pub struct PgsqlHandle(pub(crate) Handle);

/// What a driver's own method meets: refused by name.
macro_rules! own {
    ($name:literal) => {{
        fn r(_: &mut PgsqlHandle, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
            Err(Refusal::at(
                concat!("Pdo\\Pgsql::", $name, "(), a driver's own method"),
                0,
            )
            .into())
        }
        r
    }};
}

/// What a driver's own method meets, called by its old name on a `PDO`.
macro_rules! old {
    ($name:literal) => {{
        fn r(_: &mut Handle, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
            Err(Refusal::at(concat!("PDO::", $name, "(), a driver's own method"), 0).into())
        }
        r
    }};
}

/// What `pdo_pgsql` deprecates.
const fn since(message: &'static str) -> Deprecated {
    Deprecated::new("8.5", message)
}

/// `Pdo\Pgsql`'s own constants, in the order PHP lists them.
const CONSTANTS: &[Constant] = &[
    Constant::new("ATTR_DISABLE_PREPARES", Scalar::Int(1000)),
    Constant::new("ATTR_RESULT_MEMORY_SIZE", Scalar::Int(1001)),
    Constant::new("TRANSACTION_IDLE", Scalar::Int(0)).deprecated(since("as it has no effect")),
    Constant::new("TRANSACTION_ACTIVE", Scalar::Int(1)).deprecated(since("as it has no effect")),
    Constant::new("TRANSACTION_INTRANS", Scalar::Int(2)).deprecated(since("as it has no effect")),
    Constant::new("TRANSACTION_INERROR", Scalar::Int(3)).deprecated(since("as it has no effect")),
    Constant::new("TRANSACTION_UNKNOWN", Scalar::Int(4)).deprecated(since("as it has no effect")),
];

/// The parameters of the copying methods after the table's name and the rows or the file.
const COPY_REST: [Param; 3] = [
    Param::string("separator").or(Scalar::Str("\t")),
    Param::string("nullAs").or(Scalar::Str("\\\\N")),
    Param::string("fields").nullable().or(Scalar::Null),
];

const COPY_FROM_ARRAY: &[Param] = &[
    Param::string("tableName"),
    Param::array("rows"),
    COPY_REST[0],
    COPY_REST[1],
    COPY_REST[2],
];
const COPY_FILE: &[Param] = &[
    Param::string("tableName"),
    Param::string("filename"),
    COPY_REST[0],
    COPY_REST[1],
    COPY_REST[2],
];
const COPY_TO_ARRAY: &[Param] = &[
    Param::string("tableName"),
    COPY_REST[0],
    COPY_REST[1],
    COPY_REST[2],
];
const LOB_OPEN: &[Param] = &[
    Param::string("oid"),
    Param::string("mode").or(Scalar::Str("rb")),
];
const GET_NOTIFY: &[Param] = &[
    Param::int("fetchMode").or_named(
        "PDO::FETCH_DEFAULT",
        Scalar::Int(crate::fetch::FETCH_DEFAULT),
    ),
    Param::int("timeoutMilliseconds").or(Scalar::Int(0)),
];

/// `Pdo\Pgsql`'s own methods, each refused by name.
const METHODS: &[Method<PgsqlHandle>] = &[
    Method::new(
        "escapeIdentifier",
        &[Param::string("input")],
        own!("escapeIdentifier"),
    )
    .returns(ReturnType::real("string")),
    Method::new("copyFromArray", COPY_FROM_ARRAY, own!("copyFromArray"))
        .returns(ReturnType::real("bool")),
    Method::new("copyFromFile", COPY_FILE, own!("copyFromFile")).returns(ReturnType::real("bool")),
    Method::new("copyToArray", COPY_TO_ARRAY, own!("copyToArray"))
        .returns(ReturnType::real("array|false")),
    Method::new("copyToFile", COPY_FILE, own!("copyToFile")).returns(ReturnType::real("bool")),
    Method::new("lobCreate", &[], own!("lobCreate")).returns(ReturnType::real("string|false")),
    Method::new("lobOpen", LOB_OPEN, own!("lobOpen")),
    Method::new("lobUnlink", &[Param::string("oid")], own!("lobUnlink"))
        .returns(ReturnType::real("bool")),
    Method::new("getNotify", GET_NOTIFY, own!("getNotify"))
        .returns(ReturnType::real("array|false")),
    Method::new("getPid", &[], own!("getPid")).returns(ReturnType::real("int")),
    Method::new(
        "setNoticeCallback",
        &[Param::mixed("callback").nullable()],
        own!("setNoticeCallback"),
    )
    .returns(ReturnType::real("void")),
];

impl Class for PgsqlHandle {
    const NAME: &'static str = CLASS;
    const PARENT: Option<&'static str> = Some("PDO");
    const CONSTANTS: &'static [Constant] = CONSTANTS;
    const CONSTRUCTOR: &'static [Param] = pdo::OPEN;
    const CONSTRUCT_WAITS: bool = true;
    const METHODS: &'static [Method<Self>] = METHODS;

    fn construct_waiting(args: &Args, call: &mut Call<'_>) -> Result<Later, Stop> {
        pdo::opening_for(
            args,
            "Pdo\\Pgsql::__construct",
            "pgsql",
            |h| Object::new(PgsqlHandle(h)),
            call,
        )
    }

    fn holds(&mut self, k: whp::plugin::Kept) {
        self.0.hold(k);
    }

    fn uninitialized(class: &str) -> Stop {
        Throw::new("Error", format!("{class} object is uninitialized")).into()
    }

    fn parent_state(&mut self) -> Option<&mut (dyn std::any::Any + Send)> {
        Some(&mut self.0)
    }
}

/// The constants `pdo_pgsql` adds to `PDO`.
const ADDED_CONSTANTS: &[Constant] = &[
    Constant::new("PGSQL_ATTR_DISABLE_PREPARES", Scalar::Int(1000))
        .deprecated(since("use Pdo\\Pgsql::ATTR_DISABLE_PREPARES instead")),
    Constant::new("PGSQL_TRANSACTION_IDLE", Scalar::Int(0)).deprecated(since("")),
    Constant::new("PGSQL_TRANSACTION_ACTIVE", Scalar::Int(1)).deprecated(since("")),
    Constant::new("PGSQL_TRANSACTION_INTRANS", Scalar::Int(2)).deprecated(since("")),
    Constant::new("PGSQL_TRANSACTION_INERROR", Scalar::Int(3)).deprecated(since("")),
    Constant::new("PGSQL_TRANSACTION_UNKNOWN", Scalar::Int(4)).deprecated(since("")),
];

/// The driver's methods `pdo_pgsql` answers on a plain `PDO` by their old names.
const ADDED_METHODS: &[Method<Handle>] = &[
    Method::new(
        "pgsqlCopyFromArray",
        COPY_FROM_ARRAY,
        old!("pgsqlCopyFromArray"),
    )
    .deprecated(since("use Pdo\\Pgsql::copyFromArray() instead")),
    Method::new("pgsqlCopyFromFile", COPY_FILE, old!("pgsqlCopyFromFile"))
        .deprecated(since("use Pdo\\Pgsql::copyFromFile() instead")),
    Method::new("pgsqlCopyToArray", COPY_TO_ARRAY, old!("pgsqlCopyToArray"))
        .deprecated(since("use Pdo\\Pgsql::copyToArray() instead")),
    Method::new("pgsqlCopyToFile", COPY_FILE, old!("pgsqlCopyToFile"))
        .deprecated(since("use Pdo\\Pgsql::copyToFile() instead")),
    Method::new("pgsqlLOBCreate", &[], old!("pgsqlLOBCreate"))
        .deprecated(since("use Pdo\\Pgsql::lobCreate() instead")),
    Method::new("pgsqlLOBOpen", LOB_OPEN, old!("pgsqlLOBOpen"))
        .deprecated(since("use Pdo\\Pgsql::lobOpen() instead")),
    Method::new(
        "pgsqlLOBUnlink",
        &[Param::string("oid")],
        old!("pgsqlLOBUnlink"),
    )
    .deprecated(since("use Pdo\\Pgsql::lobUnlink() instead")),
    Method::new("pgsqlGetNotify", GET_NOTIFY, old!("pgsqlGetNotify"))
        .deprecated(since("use Pdo\\Pgsql::getNotify() instead")),
    Method::new("pgsqlGetPid", &[], old!("pgsqlGetPid"))
        .deprecated(since("use Pdo\\Pgsql::getPid() instead")),
];

whp::extension! {
    /// The extension `pdo_pgsql`: the class `Pdo\Pgsql`, and what it adds to `PDO`.
    pub struct PdoPgsql;
    name: "pdo_pgsql",
    version: pdo::VERSION,
    requires: ["PDO"],
    settings: [],
    constants: [],
    functions: [],
    classes: [PgsqlHandle],
    adds: [Addition::to::<Handle>(ADDED_CONSTANTS, ADDED_METHODS)],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(rest: &str, user: Option<&str>, password: Option<&str>) -> Result<Target, Fault> {
        target(rest, user.map(str::to_string), password.map(str::to_string))
    }

    fn opened(rest: &str) -> String {
        match t(rest, Some("u"), None) {
            Err(Fault::Engine(f)) => f.message,
            other => panic!("{rest}: {other:?}"),
        }
    }

    #[test]
    fn a_dsn_is_read_as_libpq_reads_it_with_its_key_over_the_argument() {
        let got = t(
            "host=127.0.0.1;port=28818;dbname=d;user=a",
            Some("b"),
            Some("p"),
        )
        .unwrap();
        assert_eq!(
            (got.host.as_str(), got.port, got.dbname.as_str()),
            ("127.0.0.1", 28818, "d")
        );
        assert_eq!((got.user.as_str(), got.password.as_str()), ("a", "p"));
        let got = t(" host=h port=1 ;;;", Some("u"), None).unwrap();
        assert_eq!(
            (got.port, got.dbname.as_str(), got.password.as_str()),
            (1, "u", "")
        );
        assert_eq!(
            t("host=h;dbname=x;dbname=y", Some("u"), None)
                .unwrap()
                .dbname,
            "y"
        );
        let got = t(
            "host=h;application_name='a b';options='-c TimeZone=UTC -c search_path=x'",
            Some("u"),
            None,
        )
        .unwrap();
        assert_eq!(got.application_name.as_deref(), Some("a b"));
        assert_eq!(
            got.options,
            [
                ("TimeZone".into(), "UTC".into()),
                ("search_path".into(), "x".into())
            ]
        );
        assert_eq!(
            opened("host=h;nosuchkey=1"),
            "invalid connection option \"nosuchkey\""
        );
        assert_eq!(
            opened("host=h;application_name=a b"),
            "missing \"=\" after \"b\" in connection info string"
        );
        assert_eq!(
            opened("host=h;port=abc"),
            "invalid integer value \"abc\" for connection option \"port\""
        );
        assert_eq!(
            opened("host=h;sslmode=bogus"),
            "invalid sslmode value: \"bogus\""
        );
        for refused in [
            "port=1",
            "host=h;sslmode=require",
            "host=h;connect_timeout=3",
            "host=/run/postgresql",
        ] {
            assert!(
                matches!(t(refused, Some("u"), None), Err(Fault::Unread(_))),
                "{refused}"
            );
        }
        assert!(matches!(t("host=h", None, None), Err(Fault::Unread(_))));
    }

    #[test]
    fn pdo_s_text_is_written_plainly_only_where_it_is_the_type_s() {
        assert_eq!(plain(b"41", oid::INT4), Some(41i32.to_be_bytes().to_vec()));
        assert_eq!(
            plain(b"-7", oid::INT8),
            Some((-7i64).to_be_bytes().to_vec())
        );
        assert_eq!(plain(b" 12 ", oid::INT4), None);
        assert_eq!(plain(b"0x1A", oid::INT4), None);
        assert_eq!(plain(b"99999999999", oid::INT4), None);
        assert_eq!(
            plain(b"0.3", oid::FLOAT8),
            Some(0.3f64.to_be_bytes().to_vec())
        );
        assert_eq!(
            plain(b"1.0E+100", oid::FLOAT8),
            Some(1e100f64.to_be_bytes().to_vec())
        );
        assert_eq!(
            plain(b"-0", oid::FLOAT8),
            Some((-0.0f64).to_be_bytes().to_vec())
        );
        assert_eq!(plain(b"1e-400", oid::FLOAT8), None);
        assert_eq!(plain(b"NaN", oid::FLOAT8), None);
        assert_eq!(plain(b"t", oid::BOOL), Some(vec![1]));
        assert_eq!(plain(b"", oid::BOOL), None);
        assert_eq!(plain(b"2026-11-28", oid::DATE), None);
    }

    #[test]
    #[ignore = "needs PostgreSQL 18.6 on 127.0.0.1:28818, user kenny, database whp_pdo"]
    fn sqlx_s_session_and_forms_on_the_server() {
        use sqlx::postgres::PgValueFormat;
        sqlx::test_block_on(async {
            let at = t(
                "host=127.0.0.1;port=28818;dbname=whp_pdo",
                Some("kenny"),
                None,
            )
            .unwrap();
            let mut c = options(&at).unwrap().connect().await.unwrap();
            let format = |row: &PgRow| row.try_get_raw(0).unwrap().format();
            // A prepared statement's columns come in binary, the simple query's in text.
            let row = sqlx::query("select 1").fetch_one(&mut c).await.unwrap();
            assert_eq!(format(&row), PgValueFormat::Binary);
            let row = sqlx::raw_sql("select 1").fetch_one(&mut c).await.unwrap();
            assert_eq!(format(&row), PgValueFormat::Text);
            // sqlx's own start sets the session's time zone.
            let row = sqlx::raw_sql("show timezone")
                .fetch_one(&mut c)
                .await
                .unwrap();
            assert_eq!(row.try_get::<String, _>(0).unwrap(), "UTC");
            c.close().await.unwrap();
        });
    }

    /// The values of the writers' census, each an expression.
    const CENSUS: &[&str] = &[
        "1.50::numeric",
        "0::numeric",
        "(-0.0)::numeric",
        "1e-20::numeric",
        "1e20::numeric",
        "123.456::numeric(10,1)",
        "'123456789012345678901234567890.123456789012345678901234567890'::numeric",
        "2::numeric ^ 200",
        "'NaN'::numeric",
        "'Infinity'::numeric",
        "'-Infinity'::numeric",
        "-0.000012345::numeric",
        "99999.9999::numeric",
        "10000::numeric",
        "0.0001::numeric",
        "-12345678.87654321::numeric",
        "1::numeric(10,3)",
        "0.1::float8 + 0.2::float8",
        "1e15::float8",
        "1e16::float8",
        "123456789012345680::float8",
        "1e-5::float8",
        "1.5e-7::float8",
        "0.000123::float8",
        "100::float8",
        "5e-324::float8",
        "1e308::float8",
        "-0::float8",
        "2.2250738585072014e-308::float8",
        "1e14::float8",
        "123456789012345.6::float8",
        "1e-4::float8",
        "0.001::float8",
        "1.5::real",
        "0.1::real",
        "3.4e38::real",
        "1e-45::real",
        "16777217::real",
        "(1::real / 3)",
        "1e6::real",
        "1e7::real",
        "123456.7::real",
        "1e-4::real",
        "1e-5::real",
        "'2026-11-28'::date",
        "'0001-01-01 BC'::date",
        "'0044-03-15 BC'::date",
        "'infinity'::date",
        "'-infinity'::date",
        "'1999-12-31'::date",
        "'2000-02-29'::date",
        "'12345-06-07'::date",
        "'4713-01-01 BC'::date",
        "'13:45:06.123456'::time",
        "'24:00'::time",
        "'00:00'::time",
        "'13:45:06.5'::time",
        "'23:59:59.999999'::time",
        "'13:45:06+05:30'::timetz",
        "'13:45:06-08'::timetz",
        "'00:00:00+00'::timetz",
        "'13:45:06.25+05:45:30'::timetz",
        "'2026-11-28 13:45:06.5'::timestamp",
        "'2026-07-01 00:00:00'::timestamp(0)",
        "'1999-12-31 23:59:59.999999'::timestamp",
        "'0001-01-01 00:00:00 BC'::timestamp",
        "'infinity'::timestamp",
        "'-infinity'::timestamptz",
        "'2026-11-28 13:45:06.123456+00'::timestamptz",
        "'2026-07-01 12:00:00+00'::timestamptz",
        "'1900-01-01 00:00:00+00'::timestamptz",
        "'0010-05-05 10:00 BC'::timestamptz",
        "'1 year 2 mons 3 days 04:05:06.7'::interval",
        "'-1 day'::interval",
        "'P1Y2M'::interval",
        "'0'::interval",
        "'-1 year -2 mons +3 days'::interval",
        "'1 day -04:05:06'::interval",
        "'-04:05:06'::interval",
        "'100 hours'::interval",
        "'1 mon -1 day'::interval",
        "'-1 mon 1 day'::interval",
        "'1.5 seconds'::interval",
        "'-0.000001 seconds'::interval",
        "'14 mons'::interval",
        "'-14 mons'::interval",
        "'1 year 00:00:01'::interval",
        "'a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a11'::uuid",
        "'192.168.0.1'::inet",
        "'192.168.0.1/24'::inet",
        "'::1'::inet",
        "'10.0.0.0/8'::cidr",
        "'2001:db8::1'::inet",
        "'2001:db8:0:0:1:0:0:1'::inet",
        "'::ffff:1.2.3.4'::inet",
        "'fe80::/64'::cidr",
        "'::'::inet",
        "'1:0:0:0:0:0:0:8'::inet",
        "'1:2:3:4:5:6:7:8'::inet",
        "'::2'::inet",
        "'::1.2.3.4'::inet",
        "'1::'::inet",
        "'1:0:0:2::'::inet",
        "'::1:0'::inet",
        "'::ffff:0:0'::inet",
        "'0:0:0:0:0:1:0:0'::inet",
        "'1:0:2:0:0:3:0:0'::inet",
        "'::ffff'::inet",
        "'1.50'::money",
        "'-1234567.891'::money",
        "'0'::money",
        "'1000'::money",
        "'-0.01'::money",
        "'{1,2,3}'::int[]",
        "'{a,\"b c\",\"d,e\",\"\\\"\",NULL}'::text[]",
        "'{{1,2},{3,4}}'::int[]",
        "array[1, null, 3]",
        "'{}'::int[]",
        "'{1.5,2.5}'::float8[]",
        "'{t,f}'::bool[]",
        "'[2:3]={7,8}'::int[]",
        "array['', 'NULL', 'null', 'a\\b']",
        "array[1.5::numeric, 2]",
        "array['2026-11-28'::date]",
        "array['{}'::jsonb]",
        "'[0:1][1:2]={{1,2},{3,4}}'::int[]",
        "'{\"a\": 1, \"b\": [1, 2.50]}'::json",
        "'{\"b\": 2, \"a\": 1, \"c\": 2.50}'::jsonb",
        "'null'::jsonb",
        "'\"x\"'::json",
        "B'101'",
        "B'10100000111'::varbit",
        "'(1,2)'::point",
        "'(1.5,-0.25)'::point",
        "'a'::\"char\"",
        "'nm'::name",
        "'ab'::char(5)",
        "'é'::text",
    ];

    #[test]
    #[ignore = "needs PostgreSQL 18.6 on 127.0.0.1:28818, user kenny, database whp_pdo"]
    fn whp_writes_each_value_as_postgresql_writes_it() {
        sqlx::test_block_on(async {
            let at = t(
                "host=127.0.0.1;port=28818;dbname=whp_pdo",
                Some("kenny"),
                None,
            )
            .unwrap();
            let mut c = options(&at).unwrap().connect().await.unwrap();
            let mut wrong = Vec::new();
            for digits in [1, 0, -3, 3] {
                sqlx::raw_sql(AssertSqlSafe(format!("set extra_float_digits = {digits}")))
                    .execute(&mut c)
                    .await
                    .unwrap();
                let s = Session {
                    time_zone: "UTC".into(),
                    date_style: "ISO, MDY".into(),
                    interval_style: "postgres".into(),
                    extra_float_digits: digits,
                    lc_monetary: "C.UTF-8".into(),
                };
                for e in CENSUS {
                    // The binary form, and the text the simple query gives of the same value.
                    let sql = format!("select {e}");
                    let row = sqlx::query(AssertSqlSafe(sql.clone()))
                        .fetch_one(&mut c)
                        .await
                        .unwrap();
                    let raw = row.try_get_raw(0).unwrap();
                    let kind = text::kind(&raw.type_info()).unwrap();
                    let got = text::text(&kind, raw.as_bytes().unwrap(), Some(&s)).unwrap();
                    let row = sqlx::raw_sql(AssertSqlSafe(sql))
                        .fetch_one(&mut c)
                        .await
                        .unwrap();
                    let want = row.try_get_raw(0).unwrap().as_str().unwrap().to_string();
                    if got != want {
                        wrong.push(format!("{e} at {digits}: whp {got:?}, PostgreSQL {want:?}"));
                    }
                }
            }
            c.close().await.unwrap();
            assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        });
    }

    #[test]
    #[ignore = "needs PostgreSQL 18.6 on 127.0.0.1:28818, user kenny, database whp_pdo"]
    fn a_type_s_name_is_the_one_regtype_writes() {
        sqlx::test_block_on(async {
            let at = t(
                "host=127.0.0.1;port=28818;dbname=whp_pdo",
                Some("kenny"),
                None,
            )
            .unwrap();
            let mut c = options(&at).unwrap().connect().await.unwrap();
            let rows = sqlx::raw_sql(
                "select oid::int8, format_type(oid, null), oid::regtype::text from pg_type \
                 where typnamespace = 'pg_catalog'::regnamespace and typtype <> 'p'",
            )
            .fetch_all(&mut c)
            .await
            .unwrap();
            let text =
                |r: &PgRow, i: usize| r.try_get_raw(i).unwrap().as_str().unwrap().to_string();
            let wrong: Vec<String> = rows
                .iter()
                .filter(|r| text(r, 1) != text(r, 2))
                .map(|r| {
                    format!(
                        "{}: format_type {} regtype {}",
                        text(r, 0),
                        text(r, 1),
                        text(r, 2)
                    )
                })
                .collect();
            assert!(rows.len() > 100, "{} types", rows.len());
            c.close().await.unwrap();
            assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        });
    }
}
