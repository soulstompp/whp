// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The driver interface PDO's own layer is written over: a driver opens a connection from the
//! rest of a DSN, and a connection prepares, runs, reports and quotes. What a driver gives back is
//! the engine's own: its values, its error texts and codes, its counter, its state.

use std::future::Future;
use std::pin::Pin;

/// A future a driver gives back, which owns what it uses.
pub(crate) type Boxed<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// One value of a row, as the engine holds it.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(not(any(feature = "sqlite", feature = "pgsql")), allow(dead_code))]
pub(crate) enum Cell {
    Null,
    Int(i64),
    #[cfg_attr(not(feature = "pgsql"), allow(dead_code))]
    Bool(bool),
    Real(f64),
    Text(Vec<u8>),
    #[cfg_attr(not(feature = "sqlite"), allow(dead_code))]
    Blob(Vec<u8>),
}

/// A value bound to a parameter.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Bind {
    Null,
    Int(i64),
    Text(String),
    Blob(Vec<u8>),
    /// A text whose bytes the engine checks, which may not be UTF-8.
    #[cfg_attr(not(feature = "pgsql"), allow(dead_code))]
    Bytes(Vec<u8>),
}

/// What the engine said when it refused: the SQLSTATE PDO gives it, the engine's own code, and its
/// own text; and, where there is no code, whether `errorInfo` gives a null code and the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Failure {
    pub state: String,
    pub code: Option<i64>,
    pub message: String,
    pub with_text: bool,
}

/// What failed in a driver: what the engine refused, or what the driver does not read, which
/// whp-pdo refuses by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Fault {
    Engine(Failure),
    Unread(String),
}

impl From<Failure> for Fault {
    fn from(f: Failure) -> Self {
        Fault::Engine(f)
    }
}

/// Where a result's column comes from, as the engine tells it: the table it is read from and
/// the type that table declares it of, each where there is one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Origin {
    pub table: Option<String>,
    pub declared: Option<String>,
}

/// A statement prepared: its result's column names and where each comes from, its parameters'
/// number as the engine counts them, and the name the driver gives it where it names one.
#[derive(Debug, Clone)]
pub(crate) struct Prepared {
    pub columns: Vec<String>,
    pub origins: Vec<Origin>,
    pub params: usize,
    pub name: Option<String>,
}

/// What a statement run gave: its rows, the engine's change counter after it, what the engine
/// refused as it stepped past the last row it gave, where it refused after giving one, and its
/// result's column names where the engine gives them only as it runs.
#[derive(Debug, Clone, Default)]
pub(crate) struct Ran {
    pub rows: Vec<Vec<Cell>>,
    pub changes: i64,
    pub failed: Option<Failure>,
    pub columns: Option<Vec<String>>,
}

/// How a transaction PDO begins starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Begin {
    Deferred,
    Immediate,
    Exclusive,
}

/// What a transaction method meets where the engine's state does not allow it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(any(feature = "sqlite", feature = "pgsql")), allow(dead_code))]
pub(crate) enum TxState {
    Done,
    AlreadyActive,
    NoneActive,
}

/// One driver: its name as a DSN writes it, and how it opens a connection.
pub(crate) trait Driver: Send + Sync {
    /// The connection for `rest`, the DSN after its driver's name and `:`, opened as the driver's
    /// open flags `flags` say where they are given.
    fn open(
        &self,
        rest: String,
        flags: Option<i64>,
    ) -> Boxed<'static, Result<Box<dyn Connection>, Fault>>;

    /// The connection for `rest`, opened as `flags` say, with the user and password `new PDO` was
    /// given beside it.
    fn open_as(
        &self,
        rest: String,
        flags: Option<i64>,
        user: Option<String>,
        password: Option<String>,
    ) -> Boxed<'static, Result<Box<dyn Connection>, Fault>> {
        let _ = (user, password);
        self.open(rest, flags)
    }
}

/// One connection, which PDO holds for its life.
pub(crate) trait Connection: Send {
    /// The engine's version, as `ATTR_SERVER_VERSION` gives it.
    fn version(&self) -> String;
    /// Whether the engine's codes reach the page whole, or in their primary part.
    fn extended(&mut self, on: bool);
    /// The time the engine waits on a locked database set to `ms` milliseconds.
    fn busy(&mut self, ms: i64) -> Boxed<'_, Result<(), Fault>>;
    /// `sql` prepared.
    fn prepare(&mut self, sql: String) -> Boxed<'_, Result<Prepared, Fault>>;
    /// `sql`, one statement, run with `binds` at its places.
    fn run(&mut self, sql: String, binds: Vec<Bind>) -> Boxed<'_, Result<Ran, Fault>>;
    /// `sql`, any number of statements, run: the change counter after them.
    fn exec(&mut self, sql: String) -> Boxed<'_, Result<i64, Fault>>;
    /// A transaction begun.
    fn begin(&mut self, how: Begin) -> Boxed<'_, Result<TxState, Fault>>;
    /// The transaction committed, or rolled back.
    fn end(&mut self, commit: bool) -> Boxed<'_, Result<TxState, Fault>>;
    /// Whether the engine is inside a transaction.
    fn in_transaction(&mut self) -> Boxed<'_, Result<bool, Fault>>;
    /// The id of the last row inserted, as text.
    fn last_id(&mut self) -> Boxed<'_, Result<String, Fault>>;

    /// `sql` run as the statement `name`, with `binds` at its places, `None` where the page bound
    /// none, `declared` the places PDO counts: what a driver that checks the places bound reads.
    fn run_bound(
        &mut self,
        sql: String,
        binds: Vec<Option<Bind>>,
        declared: usize,
        name: Option<String>,
    ) -> Boxed<'_, Result<Ran, Fault>> {
        let _ = (declared, name);
        self.run(
            sql,
            binds.into_iter().map(|b| b.unwrap_or(Bind::Null)).collect(),
        )
    }

    /// The last id of the sequence `name`, or of the connection where there is none.
    fn last_id_named(&mut self, name: Option<Vec<u8>>) -> Boxed<'_, Result<String, Fault>> {
        let _ = name;
        self.last_id()
    }

    /// `s` quoted as a literal of PDO's type `ty`, `None` where the driver gives `false`.
    fn quote(&mut self, s: Vec<u8>, ty: i64) -> Boxed<'_, Result<Option<Vec<u8>>, Fault>> {
        let _ = (s, ty);
        Box::pin(async { Err(Fault::Unread("PDO::quote() through the driver".into())) })
    }

    /// `ATTR_SERVER_INFO`.
    fn server_info(&mut self) -> Boxed<'_, Result<String, Fault>> {
        Box::pin(async { Err(Fault::Unread("PDO::ATTR_SERVER_INFO".into())) })
    }

    /// `getColumnMeta()`'s keys and values for column `col` of `sql`, prepared with `declared`
    /// places, where the driver reads them from the engine.
    fn column_meta(
        &mut self,
        sql: String,
        declared: usize,
        col: usize,
    ) -> Boxed<'_, Result<Vec<(String, whp::plugin::Data)>, Fault>> {
        let _ = (sql, declared, col);
        Box::pin(async {
            Err(Fault::Unread(
                "PDOStatement::getColumnMeta() through the driver".into(),
            ))
        })
    }
}
