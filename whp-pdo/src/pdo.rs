// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PDO's own layer, written once over the driver interface: the classes `PDO`, `PDOStatement`,
//! `PDOException` and `PDORow`, opening a connection, statements and their waits, the fetch
//! modes, the error modes and PDO's message, the transaction methods and the attributes.

use std::sync::{Arc, Mutex, MutexGuard};

use whp::Refusal;
use whp::plugin::{
    Answer, Args, Call, Change, Class, Constant, Data, Function, Has, Kept, Key, Later, Member,
    Method, Object, Param, Property, ReturnType, Scalar, Stop, Throw, Type, Watch, string_held,
};

use crate::bind::{self, Bound, Held};
use crate::driver::{Begin, Bind, Cell, Connection, Driver, Failure, Fault, TxState};
use crate::fetch::{
    self, Base, FETCH, FETCH_ALL, FETCH_BOTH, FETCH_CLASS, FETCH_DEFAULT, Fail, Mode, QUERY,
    SET_FETCH_MODE, Values, column_ok, type_name,
};
use crate::sql::{self, Params};

/// PHP's version, which PDO and each driver's extension give as their own.
pub(crate) const VERSION: &str = "8.5.13";

const ATTR_AUTOCOMMIT: i64 = 0;
const ATTR_PREFETCH: i64 = 1;
const ATTR_TIMEOUT: i64 = 2;
const ATTR_ERRMODE: i64 = 3;
const ATTR_SERVER_VERSION: i64 = 4;
const ATTR_CLIENT_VERSION: i64 = 5;
const ATTR_CASE: i64 = 8;
const ATTR_ORACLE_NULLS: i64 = 11;
const ATTR_PERSISTENT: i64 = 12;
const ATTR_STATEMENT_CLASS: i64 = 13;
const ATTR_DRIVER_NAME: i64 = 16;
const ATTR_STRINGIFY_FETCHES: i64 = 17;
const ATTR_DEFAULT_FETCH_MODE: i64 = 19;
const ATTR_EMULATE_PREPARES: i64 = 20;
/// `Pdo\Sqlite::ATTR_TRANSACTION_MODE`.
pub(crate) const ATTR_TRANSACTION_MODE: i64 = 1005;
/// `Pdo\Sqlite::ATTR_OPEN_FLAGS` and `ATTR_EXTENDED_RESULT_CODES`.
const ATTR_OPEN_FLAGS: i64 = 1000;
const ATTR_EXTENDED_RESULT_CODES: i64 = 1002;
const ATTR_CURSOR: i64 = 10;
const CURSOR_FWDONLY: i64 = 0;
/// `Pdo\Sqlite::ATTR_READONLY_STATEMENT`, `ATTR_BUSY_STATEMENT` and `ATTR_EXPLAIN_STATEMENT`.
const ATTR_READONLY_STATEMENT: i64 = 1001;
const ATTR_BUSY_STATEMENT: i64 = 1003;
const ATTR_EXPLAIN_STATEMENT: i64 = 1004;

const ERRMODE_SILENT: i64 = 0;
const ERRMODE_WARNING: i64 = 1;
const ERRMODE_EXCEPTION: i64 = 2;
const CASE_UPPER: i64 = 1;
const CASE_LOWER: i64 = 2;
const PARAM_STR: i64 = 2;
const FETCH_ORI_NEXT: i64 = 0;

/// PDO's own constants, in the order PHP lists them.
pub(crate) const CONSTANTS: &[Constant] = &[
    Constant::new("PARAM_NULL", Scalar::Int(0)),
    Constant::new("PARAM_BOOL", Scalar::Int(5)),
    Constant::new("PARAM_INT", Scalar::Int(1)),
    Constant::new("PARAM_STR", Scalar::Int(2)),
    Constant::new("PARAM_LOB", Scalar::Int(3)),
    Constant::new("PARAM_STMT", Scalar::Int(4)),
    Constant::new("PARAM_INPUT_OUTPUT", Scalar::Int(2147483648)),
    Constant::new("PARAM_STR_NATL", Scalar::Int(1073741824)),
    Constant::new("PARAM_STR_CHAR", Scalar::Int(536870912)),
    Constant::new("PARAM_EVT_ALLOC", Scalar::Int(0)),
    Constant::new("PARAM_EVT_FREE", Scalar::Int(1)),
    Constant::new("PARAM_EVT_EXEC_PRE", Scalar::Int(2)),
    Constant::new("PARAM_EVT_EXEC_POST", Scalar::Int(3)),
    Constant::new("PARAM_EVT_FETCH_PRE", Scalar::Int(4)),
    Constant::new("PARAM_EVT_FETCH_POST", Scalar::Int(5)),
    Constant::new("PARAM_EVT_NORMALIZE", Scalar::Int(6)),
    Constant::new("FETCH_DEFAULT", Scalar::Int(0)),
    Constant::new("FETCH_LAZY", Scalar::Int(1)),
    Constant::new("FETCH_ASSOC", Scalar::Int(2)),
    Constant::new("FETCH_NUM", Scalar::Int(3)),
    Constant::new("FETCH_BOTH", Scalar::Int(4)),
    Constant::new("FETCH_OBJ", Scalar::Int(5)),
    Constant::new("FETCH_BOUND", Scalar::Int(6)),
    Constant::new("FETCH_COLUMN", Scalar::Int(7)),
    Constant::new("FETCH_CLASS", Scalar::Int(8)),
    Constant::new("FETCH_INTO", Scalar::Int(9)),
    Constant::new("FETCH_FUNC", Scalar::Int(10)),
    Constant::new("FETCH_GROUP", Scalar::Int(32)),
    Constant::new("FETCH_UNIQUE", Scalar::Int(64)),
    Constant::new("FETCH_KEY_PAIR", Scalar::Int(12)),
    Constant::new("FETCH_CLASSTYPE", Scalar::Int(128)),
    Constant::new("FETCH_SERIALIZE", Scalar::Int(512)),
    Constant::new("FETCH_PROPS_LATE", Scalar::Int(256)),
    Constant::new("FETCH_NAMED", Scalar::Int(11)),
    Constant::new("ATTR_AUTOCOMMIT", Scalar::Int(0)),
    Constant::new("ATTR_PREFETCH", Scalar::Int(1)),
    Constant::new("ATTR_TIMEOUT", Scalar::Int(2)),
    Constant::new("ATTR_ERRMODE", Scalar::Int(3)),
    Constant::new("ATTR_SERVER_VERSION", Scalar::Int(4)),
    Constant::new("ATTR_CLIENT_VERSION", Scalar::Int(5)),
    Constant::new("ATTR_SERVER_INFO", Scalar::Int(6)),
    Constant::new("ATTR_CONNECTION_STATUS", Scalar::Int(7)),
    Constant::new("ATTR_CASE", Scalar::Int(8)),
    Constant::new("ATTR_CURSOR_NAME", Scalar::Int(9)),
    Constant::new("ATTR_CURSOR", Scalar::Int(10)),
    Constant::new("ATTR_ORACLE_NULLS", Scalar::Int(11)),
    Constant::new("ATTR_PERSISTENT", Scalar::Int(12)),
    Constant::new("ATTR_STATEMENT_CLASS", Scalar::Int(13)),
    Constant::new("ATTR_FETCH_TABLE_NAMES", Scalar::Int(14)),
    Constant::new("ATTR_FETCH_CATALOG_NAMES", Scalar::Int(15)),
    Constant::new("ATTR_DRIVER_NAME", Scalar::Int(16)),
    Constant::new("ATTR_STRINGIFY_FETCHES", Scalar::Int(17)),
    Constant::new("ATTR_MAX_COLUMN_LEN", Scalar::Int(18)),
    Constant::new("ATTR_EMULATE_PREPARES", Scalar::Int(20)),
    Constant::new("ATTR_DEFAULT_FETCH_MODE", Scalar::Int(19)),
    Constant::new("ATTR_DEFAULT_STR_PARAM", Scalar::Int(21)),
    Constant::new("ERRMODE_SILENT", Scalar::Int(0)),
    Constant::new("ERRMODE_WARNING", Scalar::Int(1)),
    Constant::new("ERRMODE_EXCEPTION", Scalar::Int(2)),
    Constant::new("CASE_NATURAL", Scalar::Int(0)),
    Constant::new("CASE_LOWER", Scalar::Int(2)),
    Constant::new("CASE_UPPER", Scalar::Int(1)),
    Constant::new("NULL_NATURAL", Scalar::Int(0)),
    Constant::new("NULL_EMPTY_STRING", Scalar::Int(1)),
    Constant::new("NULL_TO_STRING", Scalar::Int(2)),
    Constant::new("ERR_NONE", Scalar::Str("00000")),
    Constant::new("FETCH_ORI_NEXT", Scalar::Int(0)),
    Constant::new("FETCH_ORI_PRIOR", Scalar::Int(1)),
    Constant::new("FETCH_ORI_FIRST", Scalar::Int(2)),
    Constant::new("FETCH_ORI_LAST", Scalar::Int(3)),
    Constant::new("FETCH_ORI_ABS", Scalar::Int(4)),
    Constant::new("FETCH_ORI_REL", Scalar::Int(5)),
    Constant::new("CURSOR_FWDONLY", Scalar::Int(0)),
    Constant::new("CURSOR_SCROLL", Scalar::Int(1)),
];

/// State a `PDO` or a statement shares with its waits.
type Shared<T> = Arc<Mutex<T>>;

/// A lock on shared state, taken whatever a panic elsewhere left in it.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// What `errorCode()` and `errorInfo()` give: never set (a statement not yet run), clear, or the
/// last error: its SQLSTATE, and the driver's code and text where the driver gave them.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ErrorInfo {
    Never,
    Clear,
    Is {
        state: String,
        code: Option<i64>,
        message: Option<String>,
    },
}

impl ErrorInfo {
    fn of(f: &Failure) -> Self {
        ErrorInfo::Is {
            state: f.state.clone(),
            code: f.code,
            message: (f.code.is_some() || f.with_text).then(|| f.message.clone()),
        }
    }

    fn code(&self) -> Data {
        match self {
            ErrorInfo::Never => Data::Null,
            ErrorInfo::Clear => Data::bytes("00000"),
            ErrorInfo::Is { state, .. } => Data::bytes(state.clone()),
        }
    }

    /// The three `errorInfo()` gives: for a statement never run, the connection's last driver
    /// error, `last`, after an empty SQLSTATE.
    fn info(&self, last: &Option<(i64, String)>) -> Data {
        let (state, code, message) = match self {
            ErrorInfo::Is {
                state,
                code: None,
                message: Some(m),
            } => (
                Data::bytes(state.clone()),
                Data::Null,
                Data::bytes(m.clone()),
            ),
            ErrorInfo::Is {
                state, code: None, ..
            } => match last {
                Some((c, m)) => (
                    Data::bytes(state.clone()),
                    Data::Int(*c),
                    Data::bytes(m.clone()),
                ),
                None => (Data::bytes(state.clone()), Data::Null, Data::Null),
            },
            ErrorInfo::Never => match last {
                Some((c, m)) => (Data::bytes(""), Data::Int(*c), Data::bytes(m.clone())),
                None => (Data::bytes(""), Data::Null, Data::Null),
            },
            ErrorInfo::Clear => (Data::bytes("00000"), Data::Null, Data::Null),
            ErrorInfo::Is {
                state,
                code,
                message,
            } => (
                Data::bytes(state.clone()),
                code.map_or(Data::Null, Data::Int),
                message
                    .clone()
                    .map_or(Data::Null, |m| Data::Bytes(m.into_bytes())),
            ),
        };
        Data::List(vec![state, code, message])
    }
}

/// The attributes a connection's statements read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Attrs {
    errmode: i64,
    case: i64,
    nulls: i64,
    stringify: bool,
    /// `PDO::ATTR_DEFAULT_FETCH_MODE`, as PHP keeps it, checked only as a fetch uses it.
    fetch: i64,
    tx: i64,
    /// `Pdo\Sqlite::ATTR_EXTENDED_RESULT_CODES`.
    extended: bool,
    /// `ATTR_EMULATE_PREPARES` and `Pdo\Pgsql::ATTR_DISABLE_PREPARES`, as PostgreSQL's driver
    /// keeps them.
    emulate: bool,
    unprepared: bool,
}

impl Default for Attrs {
    fn default() -> Self {
        Attrs {
            errmode: ERRMODE_EXCEPTION,
            case: 0,
            nulls: 0,
            stringify: false,
            fetch: FETCH_BOTH,
            tx: 0,
            extended: false,
            emulate: false,
            unprepared: false,
        }
    }
}

impl Attrs {
    fn values(self) -> Values {
        Values {
            nulls: self.nulls,
            stringify: self.stringify,
        }
    }
}

/// `PDO::ATTR_STATEMENT_CLASS` where it names a page's class: the class, by its name as declared,
/// whether it is abstract, and the arguments its constructor is given, where the page gave them.
#[derive(Debug)]
pub(crate) struct StmtClass {
    name: String,
    is_abstract: bool,
    args: Option<Vec<Data>>,
}

impl Clone for StmtClass {
    fn clone(&self) -> Self {
        StmtClass {
            name: self.name.clone(),
            is_abstract: self.is_abstract,
            args: self
                .args
                .as_ref()
                .map(|a| a.iter().filter_map(Data::copied).collect()),
        }
    }
}

/// A connection's state, shared by the `PDO` and its statements: the connection itself (taken
/// out while a wait uses it), its driver's name, the engine's version, the attributes and the
/// last error.
pub(crate) struct Core {
    conn: Option<Box<dyn Connection>>,
    driver: &'static str,
    version: String,
    attrs: Attrs,
    /// The class its statements are made of, where it is a page's.
    class: Option<StmtClass>,
    error: ErrorInfo,
    /// The last error the driver gave on the connection, its code and its text, which a
    /// statement never run reports.
    last: Option<(i64, String)>,
}

/// The state of a `PDO`: its connection, once opened, and the statement `PDO::query()` made
/// that failed as it ran, which the `PDO` keeps until its next statement.
pub struct Handle {
    core: Option<Arc<Mutex<Core>>>,
    failed: Option<Kept>,
}

/// What a `PDO` method meets on a `PDO` whose connection was never opened.
const NOT_OPENED: &str = "a PDO method called on a PDO whose constructor did not open it";

/// What a wait meets where the connection is in another wait's hands.
const BUSY: &str = "a PDO connection used by two waits at once";

impl Handle {
    fn core(&self) -> Result<Arc<Mutex<Core>>, Stop> {
        self.core
            .clone()
            .ok_or_else(|| Refusal::at(NOT_OPENED, 0).into())
    }

    /// The statement a failed `PDO::query()` left, let go as the next statement starts.
    fn let_failed_go(&mut self, call: &mut Call<'_>) -> Result<(), Stop> {
        match self.failed.take() {
            Some(k) => call.let_go(k),
            None => Ok(()),
        }
    }

    /// Keeps `k`, the place of the statement a failed `PDO::query()` made.
    pub(crate) fn hold(&mut self, k: Kept) {
        self.failed = Some(k);
    }
}

/// The connection taken out of its state for a wait.
fn take(core: &Mutex<Core>) -> Result<Box<dyn Connection>, Stop> {
    lock(core)
        .conn
        .take()
        .ok_or_else(|| Refusal::at(BUSY, 0).into())
}

/// The connection given back after a wait.
fn put(core: &Mutex<Core>, conn: Box<dyn Connection>) {
    lock(core).conn = Some(conn);
}

/// PDO's text for each SQLSTATE class it names.
fn class_text(state: &str) -> &'static str {
    match state {
        "23000" => "Integrity constraint violation",
        "IM001" => "Driver does not support this function",
        "HY093" => "Invalid parameter number",
        "HY000" => "General error",
        #[cfg(feature = "pgsql")]
        _ if crate::pgsql::class_text(state).is_some() => {
            crate::pgsql::class_text(state).unwrap_or_default()
        }
        _ => "General error",
    }
}

/// The `PDOException` PDO throws for a failure: `SQLSTATE[<state>]: <class text>: <driver code>
/// <driver text>`, its code the SQLSTATE, its `errorInfo` the three, or, where the driver gave no
/// code, the SQLSTATE and 0.
fn sql_exception(f: &Failure) -> Throw {
    let text = class_text(&f.state);
    let (message, info) = match f.code {
        Some(c) => (
            format!("SQLSTATE[{}]: {text}: {c} {}", f.state, f.message),
            vec![
                Data::bytes(f.state.clone()),
                Data::Int(c),
                Data::bytes(f.message.clone()),
            ],
        ),
        None if f.with_text => (
            format!("SQLSTATE[{}]: {text}: {}", f.state, f.message),
            vec![
                Data::bytes(f.state.clone()),
                Data::Null,
                Data::bytes(f.message.clone()),
            ],
        ),
        None => (
            format!("SQLSTATE[{}]: {text}: {}", f.state, f.message),
            vec![Data::bytes(f.state.clone()), Data::Int(0)],
        ),
    };
    Throw::new("PDOException", message)
        .with("code", Data::bytes(f.state.clone()))
        .with("errorInfo", Data::List(info))
}

/// A `PDOException` of PDO's own, with no SQLSTATE: code 0 and no `errorInfo`.
fn plain_exception(message: impl Into<Vec<u8>>) -> Stop {
    Throw::new("PDOException", message).into()
}

/// A PDO-level failure, which names no driver code.
fn pdo_failure(state: &str, message: &str) -> Failure {
    Failure {
        state: state.into(),
        code: None,
        message: message.into(),
        with_text: false,
    }
}

/// Where a failure is recorded: on the connection, or on a statement.
enum On<'a> {
    Db,
    Stmt(&'a Mutex<StmtCore>),
}

/// What a call gives where it failed: the failure recorded where it belongs, then thrown in
/// exception mode, or `false` in silent mode. What the driver does not read is refused by name.
fn failed(core: &Mutex<Core>, on: On<'_>, f: Fault) -> Result<Data, Stop> {
    let f = match f {
        Fault::Unread(what) => return Err(Refusal::at(what, 0).into()),
        Fault::Engine(f) => f,
    };
    let errmode = {
        let mut c = lock(core);
        if let On::Db = on {
            c.error = ErrorInfo::of(&f);
        }
        if let Some(code) = f.code {
            c.last = Some((code, f.message.clone()));
        }
        c.attrs.errmode
    };
    if let On::Stmt(s) = on {
        lock(s).error = ErrorInfo::of(&f);
    }
    match errmode {
        ERRMODE_EXCEPTION => Err(sql_exception(&f).into()),
        // PDO's own errors PHP warns about in every other mode.
        _ if f.code.is_none() => Err(Refusal::at(
            format!(
                "a warning, which whp does not print until its warnings: SQLSTATE[{}]: {}: {}",
                f.state,
                class_text(&f.state),
                f.message
            ),
            0,
        )
        .into()),
        _ => Ok(Data::Bool(false)),
    }
}

/// What [`failed`] gives for `prepare()` and `query()`, whose statement PHP makes before the
/// driver refuses: a throwable made beside it.
fn beside(r: Result<Data, Stop>) -> Result<Data, Stop> {
    r.map_err(|e| match e {
        Stop::Throw(t) => Stop::Throw(t.beside_an_object()),
        other => other,
    })
}

/// A PDO-level failure of `state` and `message`, as [`failed`] gives it.
fn failed_pdo(core: &Mutex<Core>, on: On<'_>, state: &str, message: &str) -> Result<Data, Stop> {
    failed(core, on, Fault::Engine(pdo_failure(state, message)))
}

/// Whether the error mode is the warning mode, which whp refuses by name until it prints PHP's
/// warnings.
const WARNING_MODE: &str = "PDO::ERRMODE_WARNING, whose errors PHP prints as warnings, which whp does not print until its warnings";

/// The driver a DSN names, and the rest of it: a PDOException where the DSN names none, or one
/// the host does not have.
pub(crate) fn driver_of(
    dsn: &[u8],
    method: &str,
) -> Result<(&'static dyn Driver, &'static str, String), Stop> {
    let Some(at) = dsn.iter().position(|&c| c == b':') else {
        return Err(plain_exception(format!(
            "{method}(): Argument #1 ($dsn) must be a valid data source name"
        )));
    };
    let (name, rest) = (&dsn[..at], &dsn[at + 1..]);
    #[cfg_attr(
        not(any(feature = "sqlite", feature = "pgsql")),
        allow(unused_variables)
    )]
    let rest = String::from_utf8(rest.to_vec())
        .map_err(|_| Stop::from(Refusal::at("a DSN that is not UTF-8", 0)))?;
    match name {
        #[cfg(feature = "sqlite")]
        b"sqlite" => Ok((&crate::sqlite::Sqlite, "sqlite", rest)),
        #[cfg(feature = "pgsql")]
        b"pgsql" => Ok((&crate::pgsql::Pgsql, "pgsql", rest)),
        _ => Err(plain_exception("could not find driver")),
    }
}

/// What setting attributes changes beside the attributes a connection's statements read: the
/// class its statements are made of, where it is set (`Some(None)` for `PDOStatement` itself),
/// and the time SQLite waits on a locked database, in seconds, where it is set.
#[derive(Default)]
struct Set {
    class: Option<Option<StmtClass>>,
    timeout: Option<i64>,
}

/// What `new PDO`'s options set for the driver `driver`, each checked as PHP checks it, with
/// `Pdo\Sqlite::ATTR_OPEN_FLAGS`, which only they set.
fn options(
    given: &Data,
    method: &str,
    driver: &str,
    call: &mut Call<'_>,
) -> Result<(Attrs, Set, Option<i64>), Stop> {
    let mut attrs = Attrs::default();
    let mut set = Set::default();
    let mut flags = None;
    let Data::Map(entries) = given else {
        return Ok((attrs, set, flags));
    };
    for (k, v) in entries {
        let Key::Int(k) = k else {
            continue;
        };
        // `Pdo\Pgsql::ATTR_DISABLE_PREPARES` has the same number on PostgreSQL.
        if *k == ATTR_OPEN_FLAGS && driver == "sqlite" {
            flags = Some(match v {
                Data::Int(i) => *i,
                Data::Bool(b) => i64::from(*b),
                Data::Bytes(_) => 0,
                _ => {
                    return Err(Refusal::at(
                        "Pdo\\Sqlite::ATTR_OPEN_FLAGS given something neither an int nor a string",
                        0,
                    )
                    .into());
                }
            });
            continue;
        }
        let at = format!("{method}(): Argument #4 ($options)");
        if driver == "pgsql" {
            if *k == ATTR_PERSISTENT && !matches!(v, Data::Bool(false)) {
                return Err(Refusal::at(
                    "PDO::ATTR_PERSISTENT, a connection kept past its request",
                    0,
                )
                .into());
            }
            set_pgsql_attr(&mut attrs, &mut set, *k, v, &at, call)?;
        } else {
            set_attr(&mut attrs, &mut set, *k, v, &at, call)?;
        }
    }
    Ok((attrs, set, flags))
}

/// PHP's message `m`, after the place `at` it names, where it names one.
fn prefixed(at: &str, m: &str) -> String {
    match at.is_empty() {
        true => m.to_string(),
        false => format!("{at} {m}"),
    }
}

/// An attribute's value as PHP reads it as an int: an int, a bool, or a string of an int's
/// digits; PHP's `TypeError` for any other.
fn attr_int(v: &Data) -> Result<i64, Stop> {
    match v {
        Data::Int(i) => Ok(*i),
        Data::Bool(b) => Ok(i64::from(*b)),
        Data::Bytes(b) if integral(b).is_some() => Ok(integral(b).expect("an int")),
        other => Err(Throw::new(
            "TypeError",
            format!(
                "Attribute value must be of type int for selected attribute, {} given",
                type_name(other)
            ),
        )
        .into()),
    }
}

/// The int a string is where it is an int's digits, with a sign and whitespace about them, as
/// PHP reads a numeric string that is an int.
fn integral(b: &[u8]) -> Option<i64> {
    let ws = |c: &u8| b" \t\n\r\x0b\x0c".contains(c);
    let start = b.iter().take_while(|c| ws(c)).count();
    let end = b.len() - b[start..].iter().rev().take_while(|c| ws(c)).count();
    let s = std::str::from_utf8(&b[start..end]).ok()?;
    let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.strip_prefix('+').unwrap_or(s).parse().ok()
}

/// Whether `d` is plain data, holding no object, which a connection may keep past its call.
fn plain(d: &Data) -> bool {
    match d {
        Data::Null | Data::Bool(_) | Data::Int(_) | Data::Float(_) | Data::Bytes(_) => true,
        Data::List(l) => l.iter().all(plain),
        Data::Map(m) => m.iter().all(|(_, d)| plain(d)),
        _ => false,
    }
}

/// `PDO::ATTR_STATEMENT_CLASS` as `v` sets it, checked as PHP checks it, `at` the start of PHP's
/// messages: `None` for `PDOStatement` itself.
fn stmt_class(v: &Data, at: &str, call: &mut Call<'_>) -> Result<Option<StmtClass>, Stop> {
    let type_error = |m: &str| -> Stop { Throw::new("TypeError", prefixed(at, m)).into() };
    let entries: Vec<(Key, &Data)> = match v {
        Data::Map(m) => m.iter().map(|(k, d)| (k.clone(), d)).collect(),
        Data::List(l) => l
            .iter()
            .enumerate()
            .map(|(i, d)| (Key::Int(i as i64), d))
            .collect(),
        other => {
            let m = format!(
                "PDO::ATTR_STATEMENT_CLASS value must be of type array, {} given",
                type_name(other)
            );
            return Err(type_error(&m));
        }
    };
    let find = |n: i64| {
        entries
            .iter()
            .find(|(k, _)| *k == Key::Int(n))
            .map(|(_, d)| *d)
    };
    let Some(first) = find(0) else {
        let m = "PDO::ATTR_STATEMENT_CLASS value must be an array with the format array(classname, constructor_args)";
        return Err(Throw::new("ValueError", prefixed(at, m)).into());
    };
    let invalid = "PDO::ATTR_STATEMENT_CLASS class must be a valid class";
    let Data::Bytes(name) = first else {
        return Err(type_error(invalid));
    };
    let Some(found) = call.class(&String::from_utf8_lossy(name)) else {
        return Err(type_error(invalid));
    };
    if !found.is("PDOStatement") {
        return Err(type_error(
            "PDO::ATTR_STATEMENT_CLASS class must be derived from PDOStatement",
        ));
    }
    if found.public_constructor {
        return Err(type_error(
            "User-supplied statement class cannot have a public constructor",
        ));
    }
    let args = match find(1) {
        None => None,
        Some(Data::Map(m)) => {
            if m.iter().any(|(k, _)| matches!(k, Key::Bytes(_))) {
                return Err(Refusal::at(
                    "a statement class's constructor arguments given by name, which PHP passes as named parameters",
                    0,
                )
                .into());
            }
            Some(m.iter().map(|(_, d)| d).collect::<Vec<_>>())
        }
        Some(Data::List(l)) => Some(l.iter().collect()),
        Some(other) => {
            let m = format!(
                "PDO::ATTR_STATEMENT_CLASS constructor_args must be of type ?array, {} given",
                type_name(other)
            );
            return Err(type_error(&m));
        }
    };
    let args = match args {
        Some(a) if !a.iter().all(|d| plain(d)) => {
            return Err(Refusal::at(
                "an object among a statement class's constructor arguments, which a connection keeps past its call",
                0,
            )
            .into());
        }
        Some(a) => Some(a.into_iter().filter_map(Data::copied).collect::<Vec<_>>()),
        None => None,
    };
    if found.name.eq_ignore_ascii_case("PDOStatement") && args.as_ref().is_none_or(Vec::is_empty) {
        return Ok(None);
    }
    Ok(Some(StmtClass {
        name: found.name,
        is_abstract: found.is_abstract,
        args,
    }))
}

/// What `PDO::prepare()`'s options give its statement: the class it is made of, where they name
/// one (`Some(None)` for `PDOStatement` itself), and its explain mode.
struct Prep {
    class: Option<Option<StmtClass>>,
    explain: i64,
}

/// `PDO::prepare()`'s options `given`, as SQLite's driver reads them: none where they ask for a
/// cursor it does not open, on which PDO gives no statement and no error. Every option PDO's
/// prepare does not read is passed over. On PostgreSQL (`pgsql`), only the statement class and a
/// forward-only cursor are read, and any other option is refused by name.
fn prep_options(given: &Data, pgsql: bool, call: &mut Call<'_>) -> Result<Option<Prep>, Stop> {
    let mut prep = Prep {
        class: None,
        explain: 0,
    };
    let Data::Map(entries) = given else {
        return Ok(Some(prep));
    };
    for (k, v) in entries {
        let Key::Int(k) = k else {
            continue;
        };
        if pgsql && !matches!(*k, ATTR_CURSOR | ATTR_STATEMENT_CLASS) {
            return Err(Refusal::at(
                "PDO::prepare()'s options on PostgreSQL but PDO::ATTR_STATEMENT_CLASS and a forward-only PDO::ATTR_CURSOR",
                0,
            )
            .into());
        }
        match *k {
            ATTR_CURSOR => {
                let cursor = match v {
                    Data::Int(i) => *i,
                    Data::Bool(b) => i64::from(*b),
                    Data::Null => 0,
                    Data::Bytes(b) => integral(b).unwrap_or(0),
                    _ => {
                        return Err(Refusal::at(
                            "PDO::ATTR_CURSOR given something neither an int nor a string",
                            0,
                        )
                        .into());
                    }
                };
                if cursor != CURSOR_FWDONLY && pgsql {
                    return Err(
                        Refusal::at("a scrollable PDO::ATTR_CURSOR on PostgreSQL", 0).into(),
                    );
                }
                if cursor != CURSOR_FWDONLY {
                    return Ok(None);
                }
            }
            ATTR_STATEMENT_CLASS => prep.class = Some(stmt_class(v, "", call)?),
            ATTR_EXPLAIN_STATEMENT => match v {
                Data::Int(m @ 0..=2) => prep.explain = *m,
                _ => {
                    return Err(Refusal::at(
                        "Pdo\\Sqlite::ATTR_EXPLAIN_STATEMENT given to PDO::prepare() as something not an explain mode",
                        0,
                    )
                    .into());
                }
            },
            _ => {}
        }
    }
    Ok(Some(prep))
}

/// The milliseconds SQLite waits on a locked database for `PDO::ATTR_TIMEOUT` of `secs`, as a C
/// `int` holds them: none where they are not above 0.
fn busy_ms(secs: i64) -> i64 {
    i64::from((secs.wrapping_mul(1000) as i32).max(0))
}

/// Attribute `attr` set to `v` on `attrs` and `set`: whether PDO takes it. `at` is the start of
/// PHP's messages for a value it does not take.
fn set_attr(
    attrs: &mut Attrs,
    set: &mut Set,
    attr: i64,
    v: &Data,
    at: &str,
    call: &mut Call<'_>,
) -> Result<bool, Stop> {
    let value_error = |m: &str| -> Stop { Throw::new("ValueError", prefixed(at, m)).into() };
    match attr {
        ATTR_ERRMODE => match attr_int(v)? {
            m @ (ERRMODE_SILENT | ERRMODE_EXCEPTION) => attrs.errmode = m,
            ERRMODE_WARNING => return Err(Refusal::at(WARNING_MODE, 0).into()),
            _ => {
                return Err(value_error(
                    "Error mode must be one of the PDO::ERRMODE_* constants",
                ));
            }
        },
        ATTR_CASE => match attr_int(v)? {
            c @ 0..=2 => attrs.case = c,
            _ => {
                return Err(value_error(
                    "Case folding mode must be one of the PDO::CASE_* constants",
                ));
            }
        },
        ATTR_ORACLE_NULLS => match attr_int(v)? {
            n @ 0..=2 => attrs.nulls = n,
            _ => {
                return Err(value_error(
                    "PDO::ATTR_ORACLE_NULLS must be one of the PDO::NULL_* constants",
                ));
            }
        },
        ATTR_STRINGIFY_FETCHES => match v {
            Data::Bool(b) => attrs.stringify = *b,
            Data::Int(i) => attrs.stringify = *i != 0,
            other => {
                let m = format!(
                    "Attribute value must be of type bool for selected attribute, {} given",
                    type_name(other)
                );
                return Err(Throw::new("TypeError", m).into());
            }
        },
        ATTR_DEFAULT_FETCH_MODE => {
            let mode = match v {
                Data::Map(m) => i64::from(!m.is_empty()),
                Data::List(l) => i64::from(!l.is_empty()),
                other => attr_int(other)?,
            };
            if mode == FETCH_DEFAULT {
                return Err(value_error(
                    "Fetch mode must be a bitmask of PDO::FETCH_* constants",
                ));
            }
            attrs.fetch = fetch::kept_default(mode);
        }
        ATTR_TRANSACTION_MODE => match attr_int(v)? {
            m @ 0..=2 => attrs.tx = m,
            _ => return Ok(false),
        },
        ATTR_EXTENDED_RESULT_CODES => attrs.extended = attr_int(v)? != 0,
        ATTR_TIMEOUT => set.timeout = Some(attr_int(v)?),
        ATTR_STATEMENT_CLASS => set.class = Some(stmt_class(v, at, call)?),
        ATTR_PERSISTENT => {
            return Err(Refusal::at(
                "PDO::ATTR_PERSISTENT, a connection kept past its request",
                0,
            )
            .into());
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// `Pdo\Pgsql::ATTR_DISABLE_PREPARES`.
const ATTR_DISABLE_PREPARES: i64 = 1000;

/// Attribute `attr` set to `v` on the attributes of a PostgreSQL connection and `set`: whether
/// its driver takes it.
fn set_pgsql_attr(
    attrs: &mut Attrs,
    set: &mut Set,
    attr: i64,
    v: &Data,
    at: &str,
    call: &mut Call<'_>,
) -> Result<bool, Stop> {
    match attr {
        ATTR_ERRMODE
        | ATTR_CASE
        | ATTR_ORACLE_NULLS
        | ATTR_STRINGIFY_FETCHES
        | ATTR_DEFAULT_FETCH_MODE
        | ATTR_STATEMENT_CLASS => set_attr(attrs, set, attr, v, at, call),
        ATTR_PREFETCH => Ok(true),
        ATTR_EMULATE_PREPARES => match v {
            Data::Bool(b) => {
                attrs.emulate = *b;
                Ok(true)
            }
            Data::Bytes(_) => Err(Throw::new(
                "TypeError",
                "Attribute value must be of type bool for selected attribute, string given",
            )
            .into()),
            _ => Err(Refusal::at(
                "PDO::ATTR_EMULATE_PREPARES set to something neither a bool nor a string",
                0,
            )
            .into()),
        },
        ATTR_DISABLE_PREPARES => match v {
            Data::Bool(b) => {
                attrs.unprepared = *b;
                Ok(true)
            }
            Data::Int(i) => {
                attrs.unprepared = *i != 0;
                Ok(true)
            }
            _ => Err(Refusal::at(
                "Pdo\\Pgsql::ATTR_DISABLE_PREPARES set to something neither a bool nor an int",
                0,
            )
            .into()),
        },
        _ => Ok(false),
    }
}

/// Opens the connection `dsn` names, with `options`, as a wait: its answer the object `made`
/// makes of the opened state.
pub(crate) fn opening(
    args: &Args,
    method: &'static str,
    made: fn(Handle) -> Object,
    call: &mut Call<'_>,
) -> Result<Later, Stop> {
    let (driver, name, rest) = driver_of(args.bytes(0), method)?;
    let (attrs, set, flags) = options(args.get(3), method, name, call)?;
    let text = |d: &Data| match d {
        Data::Bytes(b) => Some(String::from_utf8_lossy(b).into_owned()),
        _ => None,
    };
    let (user, password) = (text(args.get(1)), text(args.get(2)));
    Ok(Later::new(async move {
        match driver.open_as(rest, flags, user, password).await {
            Ok(mut conn) => {
                conn.extended(attrs.extended);
                if let Some(secs) = set.timeout
                    && let Err(f) = conn.busy(busy_ms(secs)).await
                {
                    return Err(match f {
                        Fault::Unread(what) => Stop::from(Refusal::at(what, 0)),
                        Fault::Engine(f) => sql_exception(&f).into(),
                    });
                }
                let version = conn.version();
                let core = Core {
                    conn: Some(conn),
                    driver: name,
                    version,
                    attrs,
                    class: set.class.flatten(),
                    error: ErrorInfo::Clear,
                    last: None,
                };
                let handle = Handle {
                    core: Some(Arc::new(Mutex::new(core))),
                    failed: None,
                };
                Ok(Data::Object(made(handle)))
            }
            Err(Fault::Unread(what)) => Err(Stop::from(Refusal::at(what, 0))),
            Err(Fault::Engine(f)) => {
                let code = f.code.unwrap_or(0);
                let m = format!("SQLSTATE[{}] [{code}] {}", f.state, f.message);
                let info = vec![
                    Data::bytes(f.state.clone()),
                    Data::Int(code),
                    Data::bytes(f.message.clone()),
                ];
                Err(Throw::new("PDOException", m)
                    .code(code)
                    .with("errorInfo", Data::List(info))
                    .into())
            }
        }
    }))
}

/// [`opening`] for a driver's own class, `driver`'s: PHP's `PDOException` for a DSN naming another.
pub(crate) fn opening_for(
    args: &Args,
    method: &'static str,
    driver: &str,
    made: fn(Handle) -> Object,
    call: &mut Call<'_>,
) -> Result<Later, Stop> {
    let (_, name, _) = driver_of(args.bytes(0), method)?;
    if name != driver {
        let class = crate::driver_class(name);
        return Err(plain_exception(format!(
            "{method}() cannot be used for connecting to the \"{name}\" driver, either call {class}::__construct() or PDO::__construct() instead"
        )));
    }
    opening(args, method, made, call)
}

/// `PDO::connect()`'s answer: an object of the driver's class, or of the class it was called on
/// where that extends the driver's class.
fn connect(args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
    let called = call.called().unwrap_or("PDO").to_string();
    let (_, name, _) = driver_of(args.bytes(0), "PDO::connect")?;
    let class = crate::driver_class(name);
    let own = call.called_is(class);
    if !own && !called.eq_ignore_ascii_case("PDO") {
        let m = format!(
            "{called}::connect() cannot be used for connecting to the \"{name}\" driver, either call {class}::connect() or PDO::connect() instead"
        );
        return Err(plain_exception(m));
    }
    let later = opening(args, "PDO::connect", crate::driver_object(name), call)?;
    if !own || called.eq_ignore_ascii_case(class) {
        return Ok(Answer::Later(later));
    }
    // An object of the class it was called on, a page's class extending the driver's.
    let called_class = called.clone();
    Ok(Answer::Later(Later::new(async move {
        match later.await? {
            Data::Object(o) => Ok::<Data, Stop>(Data::Object(o.as_class(&called_class))),
            other => Ok(other),
        }
    })))
}

/// `PDO::getAvailableDrivers()` and `pdo_drivers()`: the drivers compiled in.
pub(crate) fn drivers(_: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
    let list = vec![
        #[cfg(feature = "sqlite")]
        Data::bytes("sqlite"),
        #[cfg(feature = "pgsql")]
        Data::bytes("pgsql"),
    ];
    Ok(Data::List(list).into())
}

/// What an empty statement meets.
fn not_empty(method: &str, param: &str) -> Stop {
    Throw::new(
        "ValueError",
        format!("{method}(): Argument #1 (${param}) must not be empty"),
    )
    .into()
}

/// The fetch mode a statement keeps: one set on it, or the connection's default as it was when
/// the statement was made, checked only as a fetch uses it.
#[derive(Debug, Clone)]
enum StmtMode {
    Default(i64),
    Set(Mode),
}

/// A statement's state, shared by the `PDOStatement` and its waits.
pub(crate) struct StmtCore {
    db: Option<Arc<Mutex<Core>>>,
    /// The statement as the page wrote it.
    query: Vec<u8>,
    sql: String,
    params: Params,
    columns: Vec<String>,
    /// Where each column comes from.
    origins: Vec<crate::driver::Origin>,
    /// The number of parameters the engine counts.
    places: usize,
    /// The columns' names as a fetch gives them, under `PDO::ATTR_CASE` as it was when the
    /// statement last ran.
    names: Vec<Vec<u8>>,
    rows: Vec<Vec<Cell>>,
    /// What the engine refused as it stepped past the last row it gave, which the fetch that
    /// reaches that place meets.
    pending: Option<Failure>,
    /// Whether a fetch has met what the engine refused since the statement last ran.
    refused: bool,
    at: usize,
    executed: bool,
    row_count: i64,
    mode: StmtMode,
    error: ErrorInfo,
    /// Whether the engine has stepped past the last row since the statement last ran.
    done: bool,
    /// Whether `closeCursor()` has reset it since it last ran.
    closed: bool,
    /// `Pdo\Sqlite::ATTR_EXPLAIN_STATEMENT`.
    explain: i64,
    /// The name the driver gave the statement, where it names one.
    name: Option<String>,
    /// The `PDORow` `PDO::FETCH_LAZY` made of it last, which it does not hold: given again while
    /// it lives.
    row: Option<Watch>,
    /// Whether an `execute()` has begun since it last ran, on which the engine stands on no row
    /// whp knows of.
    running: bool,
}

/// The state of a `PDOStatement`: its statement, and what the page bound to it, its parameters
/// in the order PDO keeps them and its columns.
pub struct Statement {
    st: Option<Arc<Mutex<StmtCore>>>,
    params: Vec<crate::bind::Bound>,
    columns: Vec<crate::bind::Column>,
}

/// What a statement's method meets on a statement no connection prepared.
const UNPREPARED: &str = "a PDOStatement method called on a statement no PDO prepared";

impl Statement {
    fn st(&self) -> Result<Arc<Mutex<StmtCore>>, Stop> {
        self.st
            .clone()
            .ok_or_else(|| Refusal::at(UNPREPARED, 0).into())
    }
}

/// A new statement of `sql`, prepared on `db`, not yet run, its fetch mode the connection's
/// default `fetch`.
fn prepared(
    db: Arc<Mutex<Core>>,
    query: &[u8],
    sql: String,
    params: Params,
    prep: crate::driver::Prepared,
    fetch: i64,
) -> StmtCore {
    StmtCore {
        places: if pgsql(&db) {
            params.count
        } else {
            prep.params
        },
        db: Some(db),
        query: query.to_vec(),
        sql,
        params,
        columns: prep.columns,
        origins: prep.origins,
        names: Vec::new(),
        name: prep.name,
        rows: Vec::new(),
        pending: None,
        refused: false,
        at: 0,
        executed: false,
        row_count: 0,
        mode: StmtMode::Default(fetch),
        error: ErrorInfo::Never,
        done: false,
        closed: false,
        explain: 0,
        row: None,
        running: false,
    }
}

impl StmtCore {
    /// The row the engine stands on, by its place: the first once the statement has run, then
    /// the one fetched last; none past the last, or once `closeCursor()` has reset it.
    fn standing(&self) -> Option<usize> {
        (self.executed && !self.closed && !self.done && !self.rows.is_empty())
            .then(|| self.at.max(1) - 1)
    }

    /// The statement run: its rows, and what the engine refused past the last, its columns'
    /// names folded under `case`; its columns the run's where the engine gives them only as it
    /// runs, and its row count the engine's change counter where the driver counts every
    /// statement's rows (`counted`).
    fn ran(&mut self, ran: crate::driver::Ran, case: i64, counted: bool) {
        if let Some(c) = ran.columns {
            self.columns = c;
        }
        self.row_count = if self.columns.is_empty() || counted {
            ran.changes
        } else {
            0
        };
        self.done = ran.rows.is_empty() && ran.failed.is_none();
        self.rows = ran.rows;
        self.pending = ran.failed;
        self.refused = false;
        self.names = self.columns.iter().map(|n| folded(n, case)).collect();
        self.at = 0;
        self.executed = true;
        self.closed = false;
        self.running = false;
        self.error = ErrorInfo::Clear;
    }
}

/// The object of a new statement of `st`, written as `query`, of the connection's statement
/// class `class`, its constructor not run.
fn stmt_object(query: &[u8], st: StmtCore, class: Option<&StmtClass>) -> Object {
    bound_object(query, st, class, Vec::new())
}

/// The object of a new statement of `st`, as [`stmt_object`] makes it, with `params` bound.
fn bound_object(
    query: &[u8],
    st: StmtCore,
    class: Option<&StmtClass>,
    params: Vec<Bound>,
) -> Object {
    let object = Object::new(Statement {
        st: Some(Arc::new(Mutex::new(st))),
        params,
        columns: Vec::new(),
    })
    .with("queryString", Data::bytes(query.to_vec()));
    match class {
        Some(c) => object.as_class(&c.name),
        None => object,
    }
}

/// The `PDOStatement` of `st`, written as `query`, of the connection's statement class `class`,
/// with its constructor run.
fn statement(query: &[u8], st: StmtCore, class: Option<&StmtClass>) -> Data {
    bound_statement(query, st, class, Vec::new())
}

/// The `PDOStatement` of `st`, as [`statement`] makes it, with `params` bound.
fn bound_statement(
    query: &[u8],
    st: StmtCore,
    class: Option<&StmtClass>,
    params: Vec<Bound>,
) -> Data {
    let object = bound_object(query, st, class, params);
    Data::Object(match class {
        Some(c) => object.constructed(
            c.args
                .as_ref()
                .map_or_else(Vec::new, |a| a.iter().filter_map(Data::copied).collect()),
        ),
        None => object,
    })
}

/// What making a statement of the connection's class `class` meets before it is made: PHP's
/// `Error` for an abstract class, and for `PDOStatement` given constructor arguments.
fn makes_class(class: Option<&StmtClass>) -> Result<(), Stop> {
    match class {
        Some(c) if c.name.eq_ignore_ascii_case("PDOStatement") => Err(Throw::new(
            "Error",
            "User-supplied statement does not accept constructor arguments",
        )
        .into()),
        Some(c) if c.is_abstract => Err(Throw::new(
            "Error",
            format!("Cannot instantiate abstract class {}", c.name),
        )
        .into()),
        _ => Ok(()),
    }
}

/// A column's name as a fetch gives it, under `PDO::ATTR_CASE` of `case`.
fn folded(name: &str, case: i64) -> Vec<u8> {
    match case {
        CASE_UPPER => name.to_ascii_uppercase().into_bytes(),
        CASE_LOWER => name.to_ascii_lowercase().into_bytes(),
        _ => name.as_bytes().to_vec(),
    }
}

/// The engine's error for a parameter it has no place for.
fn range() -> Failure {
    Failure {
        state: "HY000".into(),
        code: Some(25),
        message: "column index out of range".into(),
        with_text: false,
    }
}

/// A parameter's name as PDO keeps it: with `:` put before it where it has none.
fn colon(b: &[u8]) -> Result<String, Stop> {
    let name = String::from_utf8(b.to_vec())
        .map_err(|_| Stop::from(Refusal::at("a parameter's name that is not UTF-8", 0)))?;
    Ok(match name.starts_with(':') {
        true => name,
        false => format!(":{name}"),
    })
}

/// The key a parameter is bound by, as `method` reads its argument `$param`: a place counted
/// from 1, or a name.
fn param_key(d: &Data, method: &str, param: &str) -> Result<bind::Key, Stop> {
    match d {
        Data::Int(i) if *i < 1 => {
            let m =
                format!("{method}(): Argument #1 (${param}) must be greater than or equal to 1");
            Err(Throw::new("ValueError", m).into())
        }
        Data::Int(i) => Ok(bind::Key::Position(i - 1)),
        Data::Bytes(b) => Ok(bind::Key::Name(colon(b)?)),
        _ => Err(Refusal::at(
            "a parameter bound by something neither an int nor a string",
            0,
        )
        .into()),
    }
}

/// The place a parameter bound by `key` has before its statement runs: its own, or -1 by name.
fn paramno(key: &bind::Key) -> i64 {
    match key {
        bind::Key::Position(n) => *n,
        bind::Key::Name(_) => -1,
    }
}

/// The place a parameter bound by `key` to `st` has as it is bound: by name, its place where the
/// driver read the statement's names as PDO prepared it, PostgreSQL's.
fn paramno_on(st: &Mutex<StmtCore>, db: &Mutex<Core>, key: &bind::Key) -> i64 {
    match key {
        bind::Key::Name(name) if pgsql(db) => {
            lock(st).params.place(name).map_or(-1, |p| p as i64 - 1)
        }
        _ => paramno(key),
    }
}

/// A parameter no longer bound, the variable it held let go.
fn let_go(b: Bound, call: &mut Call<'_>) -> Result<(), Stop> {
    match b.held {
        Held::Var(k) => call.let_go(k),
        Held::Value(_) => Ok(()),
    }
}

impl Handle {
    fn exec(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        let sql = args.bytes(0);
        if sql.is_empty() {
            return Err(not_empty("PDO::exec", "statement"));
        }
        let sql = utf8(sql)?;
        self.let_failed_go(call)?;
        lock(&core).error = ErrorInfo::Clear;
        Ok(Answer::Later(Later::new(async move {
            let mut conn = take(&core)?;
            let r = conn.exec(sql).await;
            put(&core, conn);
            match r {
                Ok(n) => Ok(Data::Int(n)),
                Err(f) => failed(&core, On::Db, f),
            }
        })))
    }

    fn prepare(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        let query = args.bytes(0).to_vec();
        if query.is_empty() {
            return Err(not_empty("PDO::prepare", "query"));
        }
        let Some(prep_opts) = prep_options(args.get(1), pgsql(&core), call)? else {
            // A cursor SQLite's driver does not open: no statement, and no error.
            lock(&core).error = ErrorInfo::Clear;
            return Ok(Data::Bool(false).into());
        };
        prepares(&core)?;
        let text = utf8(&query)?;
        self.let_failed_go(call)?;
        let read = match read(&core, &text) {
            Ok(r) => r,
            // PDO has made the statement when it reads the text.
            Err(f) => return beside(failed(&core, On::Db, f)).map(Answer::Data),
        };
        let (fetch, class) = {
            let mut c = lock(&core);
            c.error = ErrorInfo::Clear;
            let class = match prep_opts.class {
                Some(class) => class,
                None => c.class.clone(),
            };
            (c.attrs.fetch, class)
        };
        makes_class(class.as_ref())?;
        let explain = prep_opts.explain;
        if read.empty {
            // A statement of nothing: SQLite prepares none, and running it runs nothing.
            let none = crate::driver::Prepared {
                columns: Vec::new(),
                origins: Vec::new(),
                params: 0,
                name: None,
            };
            let mut st = prepared(core, &query, String::new(), Params::default(), none, fetch);
            st.explain = explain;
            return Ok(statement(&query, st, class.as_ref()).into());
        }
        Ok(Answer::Later(Later::new(async move {
            let mut conn = take(&core)?;
            let r = conn.prepare(read.numbered.clone()).await;
            put(&core, conn);
            match r {
                Ok(prep) => {
                    let mut st = prepared(core, &query, read.numbered, read.params, prep, fetch);
                    st.explain = explain;
                    Ok(statement(&query, st, class.as_ref()))
                }
                Err(f) => beside(failed(&core, On::Db, f)),
            }
        })))
    }

    fn query(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        let query = args.bytes(0).to_vec();
        if query.is_empty() {
            return Err(not_empty("PDO::query", "query"));
        }
        let mode = match args.get(1) {
            Data::Int(m) => fetch::mode_of(*m, args.rest(2), QUERY, false, call)?,
            _ => None,
        };
        prepares(&core)?;
        let text = utf8(&query)?;
        self.let_failed_go(call)?;
        let read = match read(&core, &text) {
            Ok(r) => r,
            Err(f) => return beside(failed(&core, On::Db, f)).map(Answer::Data),
        };
        let (fetch, case, class) = {
            let mut c = lock(&core);
            c.error = ErrorInfo::Clear;
            (c.attrs.fetch, c.attrs.case, c.class.clone())
        };
        makes_class(class.as_ref())?;
        if read.empty {
            return Ok(Data::Bool(false).into());
        }
        Ok(Answer::Later(Later::new(async move {
            let mut conn = take(&core)?;
            let prep = conn.prepare(read.numbered.clone()).await;
            let prep = match prep {
                Ok(p) => p,
                Err(f) => {
                    put(&core, conn);
                    return beside(failed(&core, On::Db, f));
                }
            };
            let counted = pgsql(&core);
            let ran = match counted {
                true => {
                    let n = read.params.count;
                    conn.run_bound(read.numbered.clone(), vec![None; n], n, prep.name.clone())
                        .await
                }
                false => {
                    conn.run(read.numbered.clone(), vec![Bind::Null; prep.params])
                        .await
                }
            };
            put(&core, conn);
            let mut st = prepared(
                core.clone(),
                &query,
                read.numbered,
                read.params,
                prep,
                fetch,
            );
            if let Some(m) = mode {
                st.mode = StmtMode::Set(m);
            }
            match ran {
                Ok(ran) => {
                    st.ran(ran, case, counted);
                    Ok(statement(&query, st, class.as_ref()))
                }
                // PDO keeps the statement that failed as it ran, made with no constructor run,
                // until the connection's next statement.
                Err(Fault::Engine(f)) => {
                    let kept = stmt_object(&query, st, class.as_ref());
                    match failed(&core, On::Db, Fault::Engine(f)) {
                        Ok(d) => Ok(Data::holding(kept, d)),
                        Err(Stop::Throw(t)) => Err(Stop::Throw(t.holding(kept))),
                        Err(other) => Err(other),
                    }
                }
                Err(f) => failed(&core, On::Db, f),
            }
        })))
    }

    fn begin(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        let how = match lock(&core).attrs.tx {
            1 => Begin::Immediate,
            2 => Begin::Exclusive,
            _ => Begin::Deferred,
        };
        Ok(Answer::Later(Later::new(async move {
            let mut conn = take(&core)?;
            let r = conn.begin(how).await;
            put(&core, conn);
            match r {
                Ok(TxState::Done) => Ok(Data::Bool(true)),
                Ok(_) => Err(plain_exception("There is already an active transaction")),
                Err(f) => failed(&core, On::Db, f),
            }
        })))
    }

    fn end(&mut self, commit: bool) -> Result<Answer, Stop> {
        let core = self.core()?;
        Ok(Answer::Later(Later::new(async move {
            let mut conn = take(&core)?;
            let r = conn.end(commit).await;
            put(&core, conn);
            match r {
                Ok(TxState::Done) => Ok(Data::Bool(true)),
                Ok(_) => Err(plain_exception("There is no active transaction")),
                Err(f) => failed(&core, On::Db, f),
            }
        })))
    }

    fn commit(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        self.end(true)
    }

    fn roll_back(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        self.end(false)
    }

    fn in_transaction(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        Ok(Answer::Later(Later::new(async move {
            let mut conn = take(&core)?;
            let r = conn.in_transaction().await;
            put(&core, conn);
            match r {
                Ok(b) => Ok(Data::Bool(b)),
                Err(f) => failed(&core, On::Db, f),
            }
        })))
    }

    fn last_insert_id(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        self.let_failed_go(call)?;
        let name = match args.get(0) {
            Data::Bytes(b) => Some(b.clone()),
            _ => None,
        };
        Ok(Answer::Later(Later::new(async move {
            let mut conn = take(&core)?;
            let r = conn.last_id_named(name).await;
            put(&core, conn);
            match r {
                Ok(id) => Ok(Data::bytes(id)),
                Err(f) => failed(&core, On::Db, f),
            }
        })))
    }

    fn error_code(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        Ok(lock(&core).error.code().into())
    }

    fn error_info(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        let c = lock(&core);
        Ok(c.error.info(&c.last).into())
    }

    fn get_attribute(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        self.let_failed_go(call)?;
        if pgsql(&core) {
            return pgsql_attribute(&core, args.int(0));
        }
        let c = lock(&core);
        let a = c.attrs;
        let v = match args.int(0) {
            ATTR_ERRMODE => Data::Int(a.errmode),
            ATTR_CASE => Data::Int(a.case),
            ATTR_ORACLE_NULLS => Data::Int(a.nulls),
            ATTR_PERSISTENT => Data::Bool(false),
            ATTR_STATEMENT_CLASS => class_attr(c.class.as_ref()),
            ATTR_DRIVER_NAME => Data::bytes(c.driver),
            ATTR_STRINGIFY_FETCHES => Data::Bool(a.stringify),
            ATTR_DEFAULT_FETCH_MODE => Data::Int(a.fetch),
            ATTR_SERVER_VERSION | ATTR_CLIENT_VERSION => Data::bytes(c.version.clone()),
            ATTR_TRANSACTION_MODE if c.driver == "sqlite" => Data::Int(a.tx),
            _ => {
                drop(c);
                let m = "driver does not support that attribute";
                return failed_pdo(&core, On::Db, "IM001", m).map(Answer::Data);
            }
        };
        Ok(v.into())
    }

    fn set_attribute(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let core = self.core()?;
        self.let_failed_go(call)?;
        let mut attrs = lock(&core).attrs;
        let attr = args.int(0);
        let mut set = Set::default();
        let at = "PDO::setAttribute(): Argument #2 ($value)";
        let took = match pgsql(&core) {
            true => set_pgsql_attr(&mut attrs, &mut set, attr, args.get(1), at, call)?,
            false
                if matches!(
                    attr,
                    ATTR_AUTOCOMMIT | ATTR_PREFETCH | ATTR_EMULATE_PREPARES
                ) =>
            {
                return Ok(Data::Bool(false).into());
            }
            false => set_attr(&mut attrs, &mut set, attr, args.get(1), at, call)?,
        };
        {
            let mut c = lock(&core);
            c.attrs = attrs;
            if let Some(class) = set.class {
                c.class = class;
            }
            if let Some(conn) = c.conn.as_mut() {
                conn.extended(attrs.extended);
            }
        }
        let Some(secs) = set.timeout else {
            return Ok(Data::Bool(took).into());
        };
        Ok(Answer::Later(Later::new(async move {
            let mut conn = take(&core)?;
            let r = conn.busy(busy_ms(secs)).await;
            put(&core, conn);
            match r {
                Ok(()) => Ok(Data::Bool(true)),
                Err(f) => failed(&core, On::Db, f),
            }
        })))
    }

    fn quote(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        self.let_failed_go(call)?;
        if let Some(core) = self.core.clone().filter(|c| pgsql(c)) {
            let (s, ty) = (args.bytes(0).to_vec(), args.int(1));
            return Ok(Answer::Later(Later::new(async move {
                let mut conn = take(&core)?;
                let r = conn.quote(s, ty).await;
                put(&core, conn);
                match r {
                    Ok(Some(q)) => Ok(Data::Bytes(q)),
                    Ok(None) => Ok(Data::Bool(false)),
                    Err(f) => failed(&core, On::Db, f),
                }
            })));
        }
        let s = args.bytes(0);
        if s.contains(&0) {
            return Err(plain_exception(
                "SQLite PDO::quote does not support null bytes",
            ));
        }
        let mut out = Vec::with_capacity(s.len() + 2);
        out.push(b'\'');
        for &b in s {
            if b == b'\'' {
                out.push(b'\'');
            }
            out.push(b);
        }
        out.push(b'\'');
        Ok(Data::Bytes(out).into())
    }
}

/// `PDO::ATTR_STATEMENT_CLASS` as `getAttribute()` gives it, for the class `class` a connection's
/// statements are made of.
fn class_attr(class: Option<&StmtClass>) -> Data {
    match class {
        None => Data::List(vec![Data::bytes("PDOStatement")]),
        Some(class) => {
            let mut out = vec![Data::bytes(class.name.clone())];
            if let Some(args) = &class.args {
                out.push(Data::List(args.iter().filter_map(Data::copied).collect()));
            }
            Data::List(out)
        }
    }
}

/// Whether the connection is PostgreSQL's, whose statements PDO reads, binds and counts as its own.
fn pgsql(core: &Mutex<Core>) -> bool {
    lock(core).driver == "pgsql"
}

/// The version of the client a PostgreSQL connection is made with, as `ATTR_CLIENT_VERSION`
/// gives it: sqlx's PostgreSQL driver's, where PHP's gives libpq's.
const PGSQL_CLIENT_VERSION: &str = "0.9.1";

/// `ATTR_CONNECTION_STATUS` of a PostgreSQL connection that is open.
const PGSQL_CONNECTION_STATUS: &str = "Connection OK; waiting to send.";

/// Attribute `attr` of a PostgreSQL connection, as its driver gives it.
fn pgsql_attribute(core: &Shared<Core>, attr: i64) -> Result<Answer, Stop> {
    const ATTR_SERVER_INFO: i64 = 6;
    const ATTR_CONNECTION_STATUS: i64 = 7;
    let c = lock(core);
    let a = c.attrs;
    let v = match attr {
        ATTR_ERRMODE => Data::Int(a.errmode),
        ATTR_CASE => Data::Int(a.case),
        ATTR_ORACLE_NULLS => Data::Int(a.nulls),
        ATTR_PERSISTENT => Data::Bool(false),
        ATTR_STATEMENT_CLASS => class_attr(c.class.as_ref()),
        ATTR_DRIVER_NAME => Data::bytes(c.driver),
        ATTR_STRINGIFY_FETCHES => Data::Bool(a.stringify),
        ATTR_DEFAULT_FETCH_MODE => Data::Int(a.fetch),
        ATTR_EMULATE_PREPARES => Data::Bool(a.emulate),
        ATTR_DISABLE_PREPARES => Data::Bool(a.unprepared),
        ATTR_SERVER_VERSION => Data::bytes(c.version.clone()),
        ATTR_CLIENT_VERSION => Data::bytes(PGSQL_CLIENT_VERSION),
        ATTR_CONNECTION_STATUS => Data::bytes(PGSQL_CONNECTION_STATUS),
        ATTR_SERVER_INFO => {
            drop(c);
            let core = core.clone();
            return Ok(Answer::Later(Later::new(async move {
                let mut conn = take(&core)?;
                let r = conn.server_info().await;
                put(&core, conn);
                match r {
                    Ok(s) => Ok(Data::bytes(s)),
                    Err(f) => failed(&core, On::Db, f),
                }
            })));
        }
        _ => {
            drop(c);
            let m = "driver does not support that attribute";
            return failed_pdo(core, On::Db, "IM001", m).map(Answer::Data);
        }
    };
    Ok(v.into())
}

/// What a statement meets where its connection prepares as PostgreSQL's driver does not here:
/// emulated, or with no statement on the server.
fn prepares(core: &Mutex<Core>) -> Result<(), Stop> {
    let a = lock(core).attrs;
    if a.emulate {
        return Err(Refusal::at(
            "a statement under PDO::ATTR_EMULATE_PREPARES, which PDO quotes into its text",
            0,
        )
        .into());
    }
    if a.unprepared {
        return Err(Refusal::at("a statement under Pdo\\Pgsql::ATTR_DISABLE_PREPARES", 0).into());
    }
    Ok(())
}

/// The state of the connection of `pdo`, an object of `PDO` or of a driver's class, where it
/// holds one: none where it is another class's object, a refusal where it was never opened.
#[cfg(feature = "sqlc")]
pub(crate) fn core_of(pdo: &whp::plugin::Given) -> Option<Result<Shared<Core>, Stop>> {
    let handle = pdo
        .state::<Handle>()
        .or_else(|| pdo.state::<crate::SqliteHandle>().map(|s| &s.0));
    #[cfg(feature = "pgsql")]
    let handle = handle.or_else(|| pdo.state::<crate::PgsqlHandle>().map(|s| &s.0));
    handle.map(Handle::core)
}

/// The driver a connection was opened with, by the name its DSN gives it.
#[cfg(feature = "sqlc")]
pub(crate) fn driver_name(core: &Mutex<Core>) -> &'static str {
    lock(core).driver
}

/// A statement of `sql`, already written in the driver's own placeholders, prepared on the
/// connection as `PDO::prepare()` prepares one, with no placeholder of PDO's read in it: its places
/// bound in order to `values`, each by value, under `PDO::PARAM_NULL`, `PARAM_BOOL` or `PARAM_INT`
/// for a null, a bool or an int and `PARAM_STR` for the rest.
#[cfg(feature = "sqlc")]
pub(crate) fn prepare_placed(
    core: Shared<Core>,
    sql: String,
    values: Vec<Data>,
) -> Result<Answer, Stop> {
    prepares(&core)?;
    let (fetch, class) = {
        let mut c = lock(&core);
        c.error = ErrorInfo::Clear;
        (c.attrs.fetch, c.class.clone())
    };
    makes_class(class.as_ref())?;
    let mut params = Vec::with_capacity(values.len());
    for (place, value) in (0i64..).zip(values) {
        let ty = match value {
            Data::Null => bind::PARAM_NULL,
            Data::Bool(_) => bind::PARAM_BOOL,
            Data::Int(_) => bind::PARAM_INT,
            _ => bind::PARAM_STR,
        };
        let value = bind::at_bind(ty, 0, &value)?.unwrap_or(value);
        params.push(Bound {
            key: bind::Key::Position(place),
            held: Held::Value(value),
            ty,
            paramno: place,
        });
    }
    let count = params.len();
    Ok(Answer::Later(Later::new(async move {
        let mut conn = take(&core)?;
        let r = conn.prepare(sql.clone()).await;
        put(&core, conn);
        match r {
            Ok(prep) => {
                let query = sql.clone().into_bytes();
                let names = Params {
                    names: Vec::new(),
                    count,
                };
                let st = prepared(core, &query, sql, names, prep, fetch);
                Ok(bound_statement(&query, st, class.as_ref(), params))
            }
            Err(f) => beside(failed(&core, On::Db, f)),
        }
    })))
}

/// What PDO reads of a statement's text, as the connection's driver has it read.
fn read(core: &Mutex<Core>, text: &str) -> Result<sql::Read, Fault> {
    #[cfg(feature = "pgsql")]
    if pgsql(core) {
        return crate::pgsql::read(text);
    }
    let _ = core;
    Ok(sql::read(text))
}

/// The error a driver that checks the places bound gives a parameter bound by `key` the
/// statement does not have, as the page binds it.
fn unplaced(st: &Mutex<StmtCore>, db: &Mutex<Core>, key: &bind::Key) -> Option<Fault> {
    if !pgsql(db) {
        return None;
    }
    let s = lock(st);
    if s.places == 0 {
        return None;
    }
    let placed = match key {
        bind::Key::Position(n) => usize::try_from(*n).is_ok_and(|n| n < s.places),
        bind::Key::Name(name) => s.params.place(name).is_some(),
    };
    #[cfg(feature = "pgsql")]
    if !placed {
        return Some(crate::pgsql::unplaced(key));
    }
    let _ = placed;
    None
}

/// `bytes` as UTF-8, which every driver's text is.
fn utf8(bytes: &[u8]) -> Result<String, Stop> {
    String::from_utf8(bytes.to_vec())
        .map_err(|_| Refusal::at("a statement whose text is not UTF-8", 0).into())
}

/// `PDO`'s methods, with PHP's signatures.
const PDO_METHODS: &[Method<Handle>] = &[
    Method::new("beginTransaction", &[], Handle::begin).returns(ReturnType::tentative("bool")),
    Method::new("commit", &[], Handle::commit).returns(ReturnType::tentative("bool")),
    Method::new("errorCode", &[], Handle::error_code).returns(ReturnType::tentative("?string")),
    Method::new("errorInfo", &[], Handle::error_info).returns(ReturnType::tentative("array")),
    Method::new("exec", &[Param::string("statement")], Handle::exec)
        .returns(ReturnType::tentative("int|false")),
    Method::new(
        "getAttribute",
        &[Param::int("attribute")],
        Handle::get_attribute,
    )
    .returns(ReturnType::tentative("mixed")),
    Method::new("inTransaction", &[], Handle::in_transaction)
        .returns(ReturnType::tentative("bool")),
    Method::new(
        "lastInsertId",
        &[Param::string("name").nullable().or(Scalar::Null)],
        Handle::last_insert_id,
    )
    .returns(ReturnType::tentative("string|false")),
    Method::new(
        "prepare",
        &[
            Param::string("query"),
            Param::array("options").or(Scalar::EmptyArray),
        ],
        Handle::prepare,
    )
    .returns(ReturnType::tentative("PDOStatement|false")),
    Method::new(
        "query",
        &[
            Param::string("query"),
            Param::int("fetchMode").nullable().or(Scalar::Null),
            Param::mixed("fetchModeArgs").variadic(),
        ],
        Handle::query,
    )
    .returns(ReturnType::tentative("PDOStatement|false")),
    Method::new(
        "quote",
        &[
            Param::string("string"),
            Param::int("type").or_named("PDO::PARAM_STR", Scalar::Int(PARAM_STR)),
        ],
        Handle::quote,
    )
    .returns(ReturnType::tentative("string|false")),
    Method::new("rollBack", &[], Handle::roll_back).returns(ReturnType::tentative("bool")),
    Method::new(
        "setAttribute",
        &[Param::int("attribute"), Param::mixed("value")],
        Handle::set_attribute,
    )
    .returns(ReturnType::tentative("bool")),
];

/// The parameters of `new PDO` and `PDO::connect`.
pub(crate) const OPEN: &[Param] = &[
    Param::string("dsn"),
    Param::string("username").nullable().or(Scalar::Null),
    Param::string("password").nullable().or(Scalar::Null),
    Param::array("options").nullable().or(Scalar::Null),
];

impl Class for Handle {
    const NAME: &'static str = "PDO";
    const CONSTANTS: &'static [Constant] = CONSTANTS;
    const CONSTRUCTOR: &'static [Param] = OPEN;
    const CONSTRUCT_WAITS: bool = true;
    const METHODS: &'static [Method<Self>] = PDO_METHODS;
    const STATIC_METHODS: &'static [Function] = &[
        Function::new("connect", OPEN, connect).returns(ReturnType::real("static")),
        Function::new("getAvailableDrivers", &[], drivers).returns(ReturnType::tentative("array")),
    ];

    fn construct_waiting(args: &Args, call: &mut Call<'_>) -> Result<Later, Stop> {
        opening(args, "PDO::__construct", Object::new, call)
    }

    fn holds(&mut self, k: Kept) {
        self.hold(k);
    }

    fn uninitialized(class: &str) -> Stop {
        Throw::new("Error", format!("{class} object is uninitialized")).into()
    }
}

impl Statement {
    fn st_db(&self) -> Result<(Shared<StmtCore>, Shared<Core>), Stop> {
        let st = self.st()?;
        let db = lock(&st)
            .db
            .clone()
            .ok_or_else(|| Stop::from(Refusal::at(UNPREPARED, 0)))?;
        Ok((st, db))
    }

    fn execute(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let counted = pgsql(&db);
        lock(&st).running = true;
        if let Some(given) = args.get(0).as_map() {
            // The array's values take the place of every parameter bound, each bound as text.
            let mut made = Vec::with_capacity(given.len());
            for (k, v) in given {
                let key = match k {
                    Key::Int(i) => bind::Key::Position(*i),
                    Key::Bytes(b) => bind::Key::Name(colon(b)?),
                };
                let value = match bind::at_bind(bind::PARAM_STR, 0, v)? {
                    Some(d) => d,
                    None => v.copied().unwrap_or(Data::Null),
                };
                let paramno = match key {
                    bind::Key::Position(n) => n,
                    bind::Key::Name(_) => -1,
                };
                made.push(Bound {
                    key,
                    held: Held::Value(value),
                    ty: bind::PARAM_STR,
                    paramno,
                });
            }
            for old in std::mem::take(&mut self.params) {
                let_go(old, call)?;
            }
            for b in made {
                self.register(b, call)?;
            }
        }
        let (sql, places, names, explain, name) = {
            let s = lock(&st);
            (
                s.sql.clone(),
                s.places,
                s.params.clone(),
                s.explain,
                s.name.clone(),
            )
        };
        if explain != 0 {
            return Err(Refusal::at(
                "a statement run under Pdo\\Sqlite::ATTR_EXPLAIN_STATEMENT, whose plan the bundled SQLite gives otherwise than the oracle's",
                0,
            )
            .into());
        }
        let mut binds: Vec<Option<Bind>> = vec![None; places];
        #[cfg(feature = "pgsql")]
        let at_run = if counted {
            crate::pgsql::at_run
        } else {
            bind::at_run
        };
        #[cfg(not(feature = "pgsql"))]
        let at_run = bind::at_run;
        for i in 0..self.params.len() {
            let value = match &self.params[i].held {
                Held::Value(d) => d.copied().unwrap_or(Data::Null),
                Held::Var(k) => call.kept(*k)?,
            };
            let Some((b, made)) = at_run(self.params[i].ty, &value)? else {
                // PDO::PARAM_STMT, which SQLite's driver does not bind: the run fails, with no
                // error.
                lock(&st).error = ErrorInfo::Clear;
                return Ok(Data::Bool(false).into());
            };
            if let Some(m) = made {
                match &mut self.params[i].held {
                    Held::Value(d) => *d = m,
                    Held::Var(k) => call.set_kept(*k, m)?,
                }
            }
            let place = match &self.params[i].key {
                bind::Key::Position(n) => usize::try_from(*n).ok().map(|n| n + 1),
                bind::Key::Name(name) => {
                    let p = names.place(name);
                    self.params[i].paramno = p.map_or(-1, |p| p as i64 - 1);
                    p
                }
            };
            if counted && places == 0 {
                // A statement with none of PDO's placeholders: the values are sent, each NULL,
                // for its own `$n`.
                match &self.params[i].key {
                    bind::Key::Position(_) => binds.push(Some(Bind::Null)),
                    #[cfg(feature = "pgsql")]
                    key => {
                        let f = crate::pgsql::unplaced(key);
                        return failed(&db, On::Stmt(&st), f).map(Answer::Data);
                    }
                    #[cfg(not(feature = "pgsql"))]
                    _ => {}
                }
                continue;
            }
            match place.filter(|&p| p >= 1 && p <= places) {
                Some(p) => binds[p - 1] = Some(b),
                #[cfg(feature = "pgsql")]
                None if counted => {
                    let f = crate::pgsql::unplaced(&self.params[i].key);
                    return failed(&db, On::Stmt(&st), f).map(Answer::Data);
                }
                None => {
                    return failed(&db, On::Stmt(&st), Fault::Engine(range())).map(Answer::Data);
                }
            }
        }
        let case = lock(&db).attrs.case;
        if sql.is_empty() {
            lock(&st).ran(crate::driver::Ran::default(), case, counted);
            return Ok(Data::Bool(true).into());
        }
        Ok(Answer::Later(Later::new(async move {
            let mut conn = take(&db)?;
            let r = conn.run_bound(sql, binds, places, name).await;
            put(&db, conn);
            match r {
                Ok(ran) => {
                    lock(&st).ran(ran, case, counted);
                    Ok(Data::Bool(true))
                }
                Err(f) => failed(&db, On::Stmt(&st), f),
            }
        })))
    }

    /// Parameter `b` bound: by place, in place of one bound at the same place, put last; by name,
    /// in place of one bound by the same name, where it stood.
    fn register(&mut self, b: Bound, call: &mut Call<'_>) -> Result<(), Stop> {
        let at = self.params.iter().position(|p| p.key == b.key);
        match (at, &b.key) {
            (Some(i), bind::Key::Name(_)) => {
                let old = std::mem::replace(&mut self.params[i], b);
                let_go(old, call)
            }
            (Some(i), bind::Key::Position(_)) => {
                let old = self.params.remove(i);
                self.params.push(b);
                let_go(old, call)
            }
            (None, _) => {
                self.params.push(b);
                Ok(())
            }
        }
    }

    fn bind_value(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let key = param_key(args.get(0), "PDOStatement::bindValue", "param")?;
        if let Some(f) = unplaced(&st, &db, &key) {
            return failed(&db, On::Stmt(&st), f).map(Answer::Data);
        }
        let ty = bind::kept_type(args.int(2));
        let value = args.get(1);
        let value = match bind::at_bind(ty, 0, value)? {
            Some(d) => d,
            None => value.copied().unwrap_or(Data::Null),
        };
        let paramno = paramno_on(&st, &db, &key);
        let b = Bound {
            key,
            held: Held::Value(value),
            ty,
            paramno,
        };
        self.register(b, call)?;
        Ok(Data::Bool(true).into())
    }

    fn bind_param(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let key = param_key(args.get(0), "PDOStatement::bindParam", "param")?;
        if let Some(f) = unplaced(&st, &db, &key) {
            return failed(&db, On::Stmt(&st), f).map(Answer::Data);
        }
        if !args.get(4).is_null() {
            return Err(Refusal::at("PDOStatement::bindParam()'s driver options", 0).into());
        }
        let ty = bind::kept_type(args.int(2));
        let max_len = args.int(3);
        let var = call.keep_ref(1)?;
        let value = call.kept(var)?;
        match bind::at_bind(ty, max_len, &value) {
            Ok(Some(m)) => call.set_kept(var, m)?,
            Ok(None) => {}
            Err(e) => {
                call.let_go(var)?;
                return Err(e);
            }
        }
        let paramno = paramno_on(&st, &db, &key);
        let b = Bound {
            key,
            held: Held::Var(var),
            ty,
            paramno,
        };
        self.register(b, call)?;
        Ok(Data::Bool(true).into())
    }

    fn bind_column(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        self.st()?;
        let at = match args.get(0) {
            Data::Int(i) if *i < 1 => {
                let m = "PDOStatement::bindColumn(): Argument #1 ($column) must be greater than or equal to 1";
                return Err(Throw::new("ValueError", m).into());
            }
            Data::Int(i) => bind::At::Index(i - 1),
            Data::Bytes(b) => bind::At::Name(b.clone()),
            _ => {
                return Err(Refusal::at(
                    "a column bound by something neither an int nor a string",
                    0,
                )
                .into());
            }
        };
        if !args.get(4).is_null() {
            return Err(Refusal::at("PDOStatement::bindColumn()'s driver options", 0).into());
        }
        let ty = bind::kept_type(args.int(2));
        if bind::column(ty, Data::Int(0)).is_err() {
            return Err(Refusal::at(
                "a column bound as PDO::PARAM_LOB, which PHP fetches as a stream",
                0,
            )
            .into());
        }
        // A name the result run has not is PDO's error; before it runs, any name is taken.
        if let bind::At::Name(n) = &at {
            let (st, db) = self.st_db()?;
            let missing = {
                let s = lock(&st);
                s.executed && !s.names.iter().any(|k| k == n)
            };
            if missing {
                let m = format!(
                    "Did not find column name '{}' in the defined columns; it will not be bound",
                    String::from_utf8_lossy(n)
                );
                return failed_pdo(&db, On::Stmt(&st), "HY000", &m).map(Answer::Data);
            }
        }
        let var = call.keep_ref(1)?;
        let c = bind::Column { at, var, ty };
        match self.columns.iter().position(|b| b.at == c.at) {
            Some(i) => {
                let old = std::mem::replace(&mut self.columns[i], c);
                call.let_go(old.var)?;
            }
            None => self.columns.push(c),
        }
        Ok(Data::Bool(true).into())
    }

    /// The mode a fetch made as `at` uses, given the mode `given` with its arguments `rest`: the
    /// one given, else the one set on the statement, else the connection's default as the
    /// statement keeps it, which is checked as one given there.
    fn mode(
        st: &Shared<StmtCore>,
        given: i64,
        rest: &[Data],
        at: fetch::Given,
        call: &mut Call<'_>,
    ) -> Result<Mode, Stop> {
        if let Some(m) = fetch::mode_of(given, rest, at, false, call)? {
            return Ok(m);
        }
        let kept = lock(st).mode.clone();
        match kept {
            StmtMode::Set(m) => {
                let cannot = match m.base {
                    Base::Into(_) if at.all => Some("PDO::FETCH_INTO"),
                    Base::Lazy if at.all => Some("PDO::FETCH_LAZY"),
                    _ => None,
                };
                if let Some(name) = cannot {
                    let m = format!(
                        "{}(): {} {name} cannot be used with PDOStatement::fetchAll()",
                        at.method, at.arg
                    );
                    return Err(Throw::new("ValueError", m).into());
                }
                Ok(m)
            }
            StmtMode::Default(d) => match fetch::mode_of(d, &[], at, true, call)? {
                Some(m) => Ok(m),
                None => Err(Refusal::at(
                    "a default fetch mode PHP keeps as PDO::FETCH_DEFAULT, past the 16 bits it keeps",
                    0,
                )
                .into()),
            },
        }
    }

    /// What a fetch in mode `mode` meets before it reads a row: PHP's errors for a mode it cannot
    /// fetch in, and for a column the result has not. `classless` is whether a class mode with
    /// no class is one, as it is but where `fetchAll` is given it, which makes `stdClass` objects.
    fn ready(
        st: &Shared<StmtCore>,
        db: &Shared<Core>,
        mode: &Mode,
        classless: bool,
    ) -> Result<Option<Data>, Stop> {
        let pdo = match &mode.base {
            Base::Class { class: None, .. } if classless => Some("No fetch class specified"),
            Base::Into(None) => Some(fetch::NO_INTO),
            Base::Column { col, .. } if !mode.group && !mode.unique => {
                column_ok(*col, lock(st).columns.len())?;
                None
            }
            _ => None,
        };
        match pdo {
            Some(m) => failed_pdo(db, On::Stmt(st), "HY000", m).map(Some),
            None => Ok(None),
        }
    }

    /// The next row's values; none past the last, where the engine has stepped past it, or
    /// what it refused there.
    fn next_cells(st: &Shared<StmtCore>, db: &Shared<Core>) -> Result<Option<Vec<Cell>>, Stop> {
        let stringify = lock(db).attrs.stringify;
        let mut s = lock(st);
        if !s.executed {
            return Ok(None);
        }
        if s.refused {
            return Err(Refusal::at(
                "a fetch after the engine refused a row, on which SQLite runs the statement again from its start",
                0,
            )
            .into());
        }
        if s.at >= s.rows.len() {
            s.done = true;
            if let Some(f) = s.pending.take() {
                s.refused = true;
                drop(s);
                return failed(db, On::Stmt(st), Fault::Engine(f)).map(|_| None);
            }
            return Ok(None);
        }
        if stringify
            && s.rows[s.at]
                .iter()
                .any(|c| matches!(c, Cell::Real(x) if x.is_nan()))
        {
            return Err(Refusal::at(
                "a NAN fetched under PDO::ATTR_STRINGIFY_FETCHES, which PHP warns was coerced to string",
                0,
            )
            .into());
        }
        let r = s.at;
        s.at += 1;
        Ok(Some(s.rows[r].clone()))
    }

    /// Each bound column's variable given its value in `row`, by its type: a column bound by a
    /// name the result does not have is passed over.
    fn write_columns(
        &mut self,
        names: &[Vec<u8>],
        row: &[Cell],
        values: Values,
        call: &mut Call<'_>,
    ) -> Result<(), Stop> {
        for c in &self.columns {
            let at = match &c.at {
                bind::At::Index(i) => match usize::try_from(*i).ok().filter(|&i| i < row.len()) {
                    Some(i) => i,
                    None => return Err(Throw::new("ValueError", "Invalid column index").into()),
                },
                bind::At::Name(n) => match names.iter().position(|k| k == n) {
                    Some(i) => i,
                    None => continue,
                },
            };
            let v = bind::column(c.ty, fetch::value(&row[at], values))?;
            call.set_kept(c.var, v)?;
        }
        Ok(())
    }

    /// The next row in mode `mode`, each bound column's variable written first; none past the
    /// last.
    fn next_row(
        &mut self,
        st: &Shared<StmtCore>,
        db: &Shared<Core>,
        mode: &Mode,
        call: &mut Call<'_>,
    ) -> Result<Option<Data>, Stop> {
        let lazy = matches!(mode.base, Base::Lazy);
        if lazy && pgsql(db) {
            return Err(Refusal::at(
                "PDO::FETCH_LAZY on pdo_pgsql, whose PDORow whp reads on SQLite alone",
                0,
            )
            .into());
        }
        let Some(row) = Self::next_cells(st, db)? else {
            return Ok(None);
        };
        makes(mode)?;
        let names = lock(st).names.clone();
        let values = lock(db).attrs.values();
        self.write_columns(&names, &row, values, call)?;
        if lazy {
            return lazy_row(st, call).map(Some);
        }
        match fetch::one(mode, &names, &row, values, call) {
            Ok(d) => Ok(Some(d)),
            Err(Fail::Stop(s)) => Err(s),
            Err(Fail::Pdo(m)) => failed_pdo(db, On::Stmt(st), "HY000", m).map(|_| None),
        }
    }

    fn fetch(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        if args.int(1) != FETCH_ORI_NEXT {
            return Err(Refusal::at(
                "a fetch with a cursor orientation other than PDO::FETCH_ORI_NEXT",
                0,
            )
            .into());
        }
        let mode = Self::mode(&st, args.int(0), &[], FETCH, call)?;
        if let Some(d) = Self::ready(&st, &db, &mode, true)? {
            return Ok(d.into());
        }
        Ok(self
            .next_row(&st, &db, &mode, call)?
            .unwrap_or(Data::Bool(false))
            .into())
    }

    fn fetch_all(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let mode = Self::mode(&st, args.int(0), args.rest(1), FETCH_ALL, call)?;
        if let Some(d) = Self::ready(&st, &db, &mode, args.int(0) == FETCH_DEFAULT)? {
            return Ok(d.into());
        }
        let names = lock(&st).names.clone();
        let values = lock(&db).attrs.values();
        let mut rows = Vec::new();
        while let Some(row) = Self::next_cells(&st, &db)? {
            self.write_columns(&names, &row, values, call)?;
            rows.push(row);
        }
        if !rows.is_empty() {
            makes(&mode)?;
        }
        let bound = !self.columns.is_empty();
        match fetch::all(&mode, &names, &rows, values, bound, call) {
            Ok(d) => Ok(d.into()),
            Err(Fail::Stop(s)) => Err(s),
            Err(Fail::Pdo(m)) => failed_pdo(&db, On::Stmt(&st), "HY000", m).map(Answer::Data),
        }
    }

    fn fetch_column(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let c = args.int(0);
        if c < 0 {
            return Err(Throw::new(
                "ValueError",
                "Column index must be greater than or equal to 0",
            )
            .into());
        }
        {
            let mut s = lock(&st);
            if !s.executed || (s.at >= s.rows.len() && s.pending.is_none()) {
                if s.executed {
                    s.done = true;
                }
                return Ok(Data::Bool(false).into());
            }
            column_ok(c, s.columns.len())?;
        }
        let mode = Mode::plain(Base::Column {
            col: c,
            named: true,
        });
        Ok(self
            .next_row(&st, &db, &mode, call)?
            .unwrap_or(Data::Bool(false))
            .into())
    }

    fn fetch_object(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let class = match args.get(0) {
            Data::Bytes(b) => String::from_utf8_lossy(b).into_owned(),
            _ => "stdClass".to_string(),
        };
        let ctor = args.get(1).as_map().unwrap_or_default();
        let mut rest = vec![Data::bytes(class)];
        if !ctor.is_empty() {
            let copied: Option<Vec<(Key, Data)>> = ctor
                .iter()
                .map(|(k, d)| Some((k.clone(), d.copied()?)))
                .collect();
            let copied = copied.ok_or_else(|| {
                Stop::from(Refusal::at("a constructor argument made in the call", 0))
            })?;
            rest.push(Data::Map(copied));
        }
        let mode =
            fetch::mode_of(FETCH_CLASS, &rest, FETCH_ALL, false, call).map_err(|e| match e {
                Stop::Throw(_) => Stop::from(Refusal::at(
                    "PDOStatement::fetchObject() given a class it does not take",
                    0,
                )),
                other => other,
            })?;
        let mode = mode.expect("a class mode");
        Ok(self
            .next_row(&st, &db, &mode, call)?
            .unwrap_or(Data::Bool(false))
            .into())
    }

    fn set_fetch_mode(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let mode = fetch::mode_of(args.int(0), args.rest(1), SET_FETCH_MODE, false, call)?;
        let new = match mode {
            Some(m) => StmtMode::Set(m),
            None => StmtMode::Default(lock(&db).attrs.fetch),
        };
        let old = std::mem::replace(&mut lock(&st).mode, new);
        // The object a statement fetched into is let go as another mode is set.
        if let StmtMode::Set(Mode {
            base: Base::Into(Some(k)),
            ..
        }) = old
        {
            call.let_go(k)?;
        }
        Ok(Data::Bool(true).into())
    }

    fn row_count(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let st = self.st()?;
        Ok(Data::Int(lock(&st).row_count).into())
    }

    fn column_count(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let st = self.st()?;
        let s = lock(&st);
        Ok(Data::Int(if s.executed {
            s.columns.len() as i64
        } else {
            0
        })
        .into())
    }

    fn error_code(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let st = self.st()?;
        Ok(lock(&st).error.code().into())
    }

    fn error_info(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let last = lock(&db).last.clone();
        Ok(lock(&st).error.info(&last).into())
    }

    fn close_cursor(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let st = self.st()?;
        let mut s = lock(&st);
        s.at = s.rows.len();
        s.done = true;
        s.closed = true;
        Ok(Data::Bool(true).into())
    }

    fn next_rowset(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let m = "driver does not support multiple rowsets";
        failed_pdo(&db, On::Stmt(&st), "IM001", m).map(Answer::Data)
    }

    fn debug_dump_params(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let st = self.st()?;
        let query = lock(&st).query.clone();
        call.echo(&bind::dump(&query, &self.params));
        Ok(Data::Null.into())
    }

    fn get_column_meta(&mut self, args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let col = args.int(0);
        if col < 0 {
            let m = "PDOStatement::getColumnMeta(): Argument #1 ($column) must be greater than or equal to 0";
            return Err(Throw::new("ValueError", m).into());
        }
        if pgsql(&db) {
            let (sql, places, name) = {
                let s = lock(&st);
                if !s.executed || s.closed {
                    return Ok(Data::Bool(false).into());
                }
                // The name as a fetch gives it, under `PDO::ATTR_CASE` as it was when it ran.
                let Some(name) = s.names.get(col as usize).cloned() else {
                    return Ok(Data::Bool(false).into());
                };
                (s.sql.clone(), s.places, name)
            };
            return Ok(Answer::Later(Later::new(async move {
                let mut conn = take(&db)?;
                let r = conn.column_meta(sql, places, col as usize).await;
                put(&db, conn);
                match r {
                    Ok(meta) => Ok(Data::Map(
                        meta.into_iter()
                            .map(|(k, v)| {
                                let v = match k.as_str() {
                                    "name" => Data::Bytes(name.clone()),
                                    _ => v,
                                };
                                (Key::Bytes(k.into_bytes()), v)
                            })
                            .collect(),
                    )),
                    Err(f) => failed(&db, On::Stmt(&st), f),
                }
            })));
        }
        drop(db);
        let s = lock(&st);
        if !s.executed || s.closed || s.columns.is_empty() {
            return Ok(Data::Bool(false).into());
        }
        let Some(name) = s.names.get(col as usize) else {
            return Err(Refusal::at(
                "PDOStatement::getColumnMeta() of a column past the last, whose error is the engine's last result code",
                0,
            )
            .into());
        };
        let col = col as usize;
        let row = s.standing();
        let cell = row.and_then(|r| s.rows.get(r)).map(|r| &r[col]);
        let (native, pdo_type) = match cell {
            None | Some(Cell::Null) => ("null", 0),
            Some(Cell::Int(_) | Cell::Bool(_)) => ("integer", 1),
            Some(Cell::Real(_)) => ("double", 2),
            Some(Cell::Text(_) | Cell::Blob(_)) => ("string", 2),
        };
        let mut meta = vec![
            (Key::Bytes(b"native_type".to_vec()), Data::bytes(native)),
            (Key::Bytes(b"pdo_type".to_vec()), Data::Int(pdo_type)),
        ];
        let origin = s.origins.get(col).cloned().unwrap_or_default();
        if let Some(d) = origin.declared {
            meta.push((
                Key::Bytes(b"sqlite:decl_type".to_vec()),
                Data::Bytes(d.into_bytes()),
            ));
        }
        if let Some(t) = origin.table {
            meta.push((Key::Bytes(b"table".to_vec()), Data::Bytes(t.into_bytes())));
        }
        let flags = match cell {
            Some(Cell::Blob(_)) => vec![Data::bytes("blob")],
            _ => Vec::new(),
        };
        meta.push((Key::Bytes(b"flags".to_vec()), Data::List(flags)));
        meta.push((Key::Bytes(b"name".to_vec()), Data::Bytes(name.clone())));
        meta.push((Key::Bytes(b"len".to_vec()), Data::Int(-1)));
        meta.push((Key::Bytes(b"precision".to_vec()), Data::Int(0)));
        Ok(Data::Map(meta).into())
    }

    fn get_attribute(&mut self, args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        let on_pgsql = pgsql(&db);
        let mut s = lock(&st);
        s.error = ErrorInfo::Clear;
        let v = match args.int(0) {
            ATTR_EMULATE_PREPARES => Data::Bool(false),
            _ if on_pgsql => {
                drop(s);
                let m = "driver doesn't support getting that attribute";
                return failed_pdo(&db, On::Stmt(&st), "IM001", m).map(Answer::Data);
            }
            ATTR_BUSY_STATEMENT => {
                Data::Bool(s.executed && !s.done && !s.closed && !s.rows.is_empty())
            }
            ATTR_EXPLAIN_STATEMENT => Data::Int(s.explain),
            ATTR_READONLY_STATEMENT => {
                return Err(Refusal::at(
                    "Pdo\\Sqlite::ATTR_READONLY_STATEMENT, which sqlx does not read of a statement",
                    0,
                )
                .into());
            }
            _ => {
                drop(s);
                let m = "driver doesn't support getting that attribute";
                return failed_pdo(&db, On::Stmt(&st), "IM001", m).map(Answer::Data);
            }
        };
        Ok(v.into())
    }

    fn set_attribute(&mut self, args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        if pgsql(&db) {
            lock(&st).error = ErrorInfo::Clear;
            let m = "This driver doesn't support setting attributes";
            return failed_pdo(&db, On::Stmt(&st), "IM001", m).map(Answer::Data);
        }
        let mut s = lock(&st);
        s.error = ErrorInfo::Clear;
        if args.int(0) != ATTR_EXPLAIN_STATEMENT {
            return Ok(Data::Bool(false).into());
        }
        match args.get(1) {
            Data::Int(m @ 0..=2) => s.explain = *m,
            Data::Int(_) => {
                let m = "explain mode must be one of the Pdo\\Sqlite::EXPLAIN_MODE_* constants";
                return Err(Throw::new("ValueError", m).into());
            }
            Data::Bytes(_) => {
                return Err(Throw::new(
                    "TypeError",
                    "explain mode must be of type int, string given",
                )
                .into());
            }
            _ => {
                return Err(Refusal::at("Pdo\\Sqlite::ATTR_EXPLAIN_STATEMENT set to something neither an int nor a string", 0).into());
            }
        }
        Ok(Data::Bool(true).into())
    }

    fn get_iterator(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (st, db) = self.st_db()?;
        if !lock(&st).executed {
            return Err(Refusal::at(
                "a PDOStatement iterated before it ran, whose PDOException PHP throws with no frame of its own",
                0,
            )
            .into());
        }
        let first = self.iter_row(&st, &db, call)?;
        Ok(call.iterator(first)?.into())
    }

    /// The next row as iterating the statement gives it, in the statement's mode.
    fn iter_row(
        &mut self,
        st: &Shared<StmtCore>,
        db: &Shared<Core>,
        call: &mut Call<'_>,
    ) -> Result<Option<Data>, Stop> {
        // A default mode PHP does not check as a walk reads it, which it walks in another mode
        // or stops on.
        let unchecked = |what: &str| -> Stop {
            Refusal::at(
                format!("a PDOStatement iterated in {what}, which PHP walks without checking"),
                0,
            )
            .into()
        };
        let mode = match Self::mode(st, FETCH_DEFAULT, &[], FETCH, call) {
            Ok(m) => m,
            Err(Stop::Throw(_)) => return Err(unchecked("a default fetch mode PDO does not have")),
            Err(e) => return Err(e),
        };
        match &mode.base {
            Base::Class { class: None, .. } => {
                return Err(unchecked("PDO::FETCH_CLASS with no class"));
            }
            Base::Into(None) => return Err(unchecked("PDO::FETCH_INTO with no object")),
            Base::Column { col, .. } => column_ok(*col, lock(st).columns.len())?,
            _ => {}
        }
        self.next_row(st, db, &mode, call)
    }
}

/// Whether a row can be made in mode `mode`: PHP's `Error` for an abstract fetch class.
fn makes(mode: &Mode) -> Result<(), Stop> {
    match &mode.base {
        Base::Class {
            class: Some(c),
            is_abstract: true,
            ..
        } => Err(Throw::new("Error", format!("Cannot instantiate abstract class {c}")).into()),
        _ => Ok(()),
    }
}

/// `PDOStatement`'s methods, with PHP's signatures.
const STATEMENT_METHODS: &[Method<Statement>] = &[
    Method::new(
        "bindColumn",
        &[
            Param::union("column", &[Type::String, Type::Int]),
            Param::mixed("var").by_ref(),
            Param::int("type").or_named("PDO::PARAM_STR", Scalar::Int(PARAM_STR)),
            Param::int("maxLength").or(Scalar::Int(0)),
            Param::mixed("driverOptions").or(Scalar::Null),
        ],
        Statement::bind_column,
    )
    .returns(ReturnType::tentative("bool")),
    Method::new(
        "bindParam",
        &[
            Param::union("param", &[Type::String, Type::Int]),
            Param::mixed("var").by_ref(),
            Param::int("type").or_named("PDO::PARAM_STR", Scalar::Int(PARAM_STR)),
            Param::int("maxLength").or(Scalar::Int(0)),
            Param::mixed("driverOptions").or(Scalar::Null),
        ],
        Statement::bind_param,
    )
    .returns(ReturnType::tentative("bool")),
    Method::new(
        "bindValue",
        &[
            Param::union("param", &[Type::String, Type::Int]),
            Param::mixed("value"),
            Param::int("type").or_named("PDO::PARAM_STR", Scalar::Int(PARAM_STR)),
        ],
        Statement::bind_value,
    )
    .returns(ReturnType::tentative("bool")),
    Method::new("closeCursor", &[], Statement::close_cursor).returns(ReturnType::tentative("bool")),
    Method::new("columnCount", &[], Statement::column_count).returns(ReturnType::tentative("int")),
    Method::new("debugDumpParams", &[], Statement::debug_dump_params)
        .returns(ReturnType::tentative("?bool")),
    Method::new("errorCode", &[], Statement::error_code).returns(ReturnType::tentative("?string")),
    Method::new("errorInfo", &[], Statement::error_info).returns(ReturnType::tentative("array")),
    Method::new(
        "execute",
        &[Param::array("params").nullable().or(Scalar::Null)],
        Statement::execute,
    )
    .returns(ReturnType::tentative("bool")),
    Method::new(
        "fetch",
        &[
            Param::int("mode").or_named("PDO::FETCH_DEFAULT", Scalar::Int(FETCH_DEFAULT)),
            Param::int("cursorOrientation")
                .or_named("PDO::FETCH_ORI_NEXT", Scalar::Int(FETCH_ORI_NEXT)),
            Param::int("cursorOffset").or(Scalar::Int(0)),
        ],
        Statement::fetch,
    )
    .returns(ReturnType::tentative("mixed")),
    Method::new(
        "fetchAll",
        &[
            Param::int("mode").or_named("PDO::FETCH_DEFAULT", Scalar::Int(FETCH_DEFAULT)),
            Param::mixed("args").variadic(),
        ],
        Statement::fetch_all,
    )
    .returns(ReturnType::tentative("array")),
    Method::new(
        "fetchColumn",
        &[Param::int("column").or(Scalar::Int(0))],
        Statement::fetch_column,
    )
    .returns(ReturnType::tentative("mixed")),
    Method::new(
        "fetchObject",
        &[
            Param::string("class")
                .nullable()
                .or(Scalar::Str("stdClass")),
            Param::array("constructorArgs").or(Scalar::EmptyArray),
        ],
        Statement::fetch_object,
    )
    .returns(ReturnType::tentative("object|false")),
    Method::new(
        "getAttribute",
        &[Param::int("name")],
        Statement::get_attribute,
    )
    .returns(ReturnType::tentative("mixed")),
    Method::new(
        "getColumnMeta",
        &[Param::int("column")],
        Statement::get_column_meta,
    )
    .returns(ReturnType::tentative("array|false")),
    Method::new("nextRowset", &[], Statement::next_rowset).returns(ReturnType::tentative("bool")),
    Method::new("rowCount", &[], Statement::row_count).returns(ReturnType::tentative("int")),
    Method::new(
        "setAttribute",
        &[Param::int("attribute"), Param::mixed("value")],
        Statement::set_attribute,
    )
    .returns(ReturnType::tentative("bool")),
    Method::new(
        "setFetchMode",
        &[Param::int("mode"), Param::mixed("args").variadic()],
        Statement::set_fetch_mode,
    )
    .returns(ReturnType::tentative("true")),
    Method::new("getIterator", &[], Statement::get_iterator).returns(ReturnType::real("Iterator")),
];

impl Class for Statement {
    const NAME: &'static str = "PDOStatement";
    const INTERFACES: &'static [&'static str] = &["IteratorAggregate"];
    const PROPERTIES: &'static [Property] = &[Property::new("queryString", Type::String)];
    // PHP's PDOStatement has no constructor: `new PDOStatement()` makes an object no connection
    // prepared, and a page's class extending it declares its own of any visibility.
    const CONSTRUCTS: bool = false;
    const METHODS: &'static [Method<Self>] = STATEMENT_METHODS;
    const ITERATES: bool = true;

    fn step(&mut self, call: &mut Call<'_>) -> Result<Option<Data>, Stop> {
        let (st, db) = self.st_db()?;
        self.iter_row(&st, &db, call)
    }

    /// What PHP holds for a statement: its own, its text, its columns, each with its name, the
    /// parameters bound, each with its name and a value of its own, the columns bound to the
    /// page's variables, and its last error. A row read holds nothing of PHP's: PHP reads each
    /// as a fetch asks for it.
    fn memory(&self) -> Option<u64> {
        let mut n = STATEMENT_HELD;
        if let Some(st) = &self.st {
            let s = lock(st);
            n += string_held(s.query.len());
            n += s
                .columns
                .iter()
                .map(|c| COLUMN_HELD + string_held(c.len()))
                .sum::<u64>();
            if let ErrorInfo::Is { state, message, .. } = &s.error {
                n +=
                    string_held(state.len()) + message.as_ref().map_or(0, |m| string_held(m.len()));
            }
        }
        if !self.params.is_empty() {
            n += PARAMS_HELD;
            for p in &self.params {
                n += PARAM_HELD;
                if let bind::Key::Name(name) = &p.key {
                    n += 2 * string_held(name.len());
                }
                if let Held::Value(Data::Bytes(b)) = &p.held {
                    n += string_held(b.len());
                }
            }
        }
        if !self.columns.is_empty() {
            n += BOUND_COLUMNS_HELD;
            for c in &self.columns {
                n += BOUND_COLUMN_HELD;
                if let bind::At::Name(name) = &c.at {
                    n += string_held(name.len());
                }
            }
        }
        Some(n)
    }
}

/// What PHP holds for a statement beside the rest: its own, with its fetch mode.
const STATEMENT_HELD: u64 = 320;
/// What PHP holds for each column a statement gives, beside its name.
const COLUMN_HELD: u64 = 64;
/// What PHP holds for a statement's parameters once one is bound, and for each, beside its name
/// and its value.
const PARAMS_HELD: u64 = 640;
const PARAM_HELD: u64 = 288;
/// What PHP holds for a statement's columns bound to the page's variables once one is, and for
/// each, beside its name.
const BOUND_COLUMNS_HELD: u64 = 512;
const BOUND_COLUMN_HELD: u64 = 160;
/// What PHP holds for a `PDORow` beside the object and its property.
const ROW_HELD: u64 = 8;

/// The state of a `PDOException`: none of its own.
pub struct PdoException;

impl Class for PdoException {
    const NAME: &'static str = "PDOException";
    const PARENT: Option<&'static str> = Some("RuntimeException");
    const CONSTRUCTS: bool = false;
    const PROPERTIES: &'static [Property] = &[Property::new("errorInfo", Type::Array)
        .nullable()
        .or(Scalar::Null)];
}

/// The `PDORow` of statement `st` a fetch in `PDO::FETCH_LAZY` gives: the one it made last,
/// where that still lives, or a new one, which keeps the statement's object.
fn lazy_row(st: &Shared<StmtCore>, call: &mut Call<'_>) -> Result<Data, Stop> {
    let kept = lock(st).row;
    if let Some(w) = kept
        && let Some(d) = call.watched(w)?
    {
        return Ok(d);
    }
    let row = call.keeping(Object::new(PdoRow { st: st.clone() }))?;
    Ok(Data::Object(row))
}

/// The state of a `PDORow`: the statement whose row it reads, the one the engine stands on, as
/// each member is asked for.
pub struct PdoRow {
    st: Shared<StmtCore>,
}

/// What a `PDORow` reaches a column by: its place, or its name.
enum Column<'a> {
    At(i64),
    Named(&'a [u8]),
}

/// The int a string is, as PHP reads a whole number in a string: white space around it, a sign,
/// digits, and no more; none past an int's range.
fn int_text(b: &[u8]) -> Option<i64> {
    let ws = |c: &u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c);
    let start = b.iter().position(|c| !ws(c))?;
    let end = b.iter().rposition(|c| !ws(c))? + 1;
    let t = &b[start..end];
    let (neg, digits) = match t {
        [b'-', rest @ ..] => (true, rest),
        [b'+', rest @ ..] => (false, rest),
        _ => (false, t),
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    digits.iter().try_fold(0i64, |n, d| {
        let d = i64::from(d - b'0');
        let n = n.checked_mul(10)?;
        if neg {
            n.checked_sub(d)
        } else {
            n.checked_add(d)
        }
    })
}

/// Whether a value is true as PHP reads it.
fn truthy(d: &Data) -> bool {
    match d {
        Data::Null => false,
        Data::Bool(b) => *b,
        Data::Int(i) => *i != 0,
        Data::Float(x) => *x != 0.0,
        Data::Bytes(b) => !(b.is_empty() || b == b"0"),
        _ => true,
    }
}

impl PdoRow {
    /// The column a string reaches: by its place where it is a whole number, else by its name.
    fn by_text(text: &[u8]) -> Column<'_> {
        match int_text(text) {
            Some(i) => Column::At(i),
            None => Column::Named(text),
        }
    }

    /// The text an offset other than an int is read as, as PHP makes a string of it.
    fn offset_text(key: &Data) -> Result<Vec<u8>, Stop> {
        match key {
            Data::Float(x) if x.is_nan() => Err(Refusal::at(
                "a NAN offset of a PDORow, which PHP warns was coerced to string",
                0,
            )
            .into()),
            other => whp::plugin::text(other)
                .ok_or_else(|| Refusal::at("an offset of a PDORow that is no scalar", 0).into()),
        }
    }

    /// The value of column `c` in the row the statement stands on, as a fetch gives it now:
    /// none for a column the result has not, null where it stands on no row.
    fn cell(&self, c: Column<'_>) -> Result<Option<Data>, Stop> {
        let s = lock(&self.st);
        if s.running {
            return Err(Refusal::at(
                "a PDORow read once its statement's execute() has failed, which PHP reads as the engine stands",
                0,
            )
            .into());
        }
        let at = match c {
            Column::At(i) => usize::try_from(i).ok().filter(|&i| i < s.names.len()),
            Column::Named(n) => s.names.iter().position(|k| k == n),
        };
        let Some(at) = at else {
            return Ok(None);
        };
        let Some(r) = s.standing() else {
            return Ok(Some(Data::Null));
        };
        let cell = s.rows[r][at].clone();
        let db =
            s.db.clone()
                .ok_or_else(|| Stop::from(Refusal::at(UNPREPARED, 0)))?;
        drop(s);
        let values = lock(&db).attrs.values();
        if values.stringify && matches!(cell, Cell::Real(x) if x.is_nan()) {
            return Err(Refusal::at(
                "a NAN read under PDO::ATTR_STRINGIFY_FETCHES, which PHP warns was coerced to string",
                0,
            )
            .into());
        }
        Ok(Some(fetch::value(&cell, values)))
    }

    /// The statement's text, as `queryString` reads.
    fn query(&self) -> Data {
        Data::bytes(lock(&self.st).query.clone())
    }
}

impl Class for PdoRow {
    const NAME: &'static str = "PDORow";
    const FINAL: bool = true;
    const CONSTRUCTS: bool = false;
    const PROPERTIES: &'static [Property] = &[Property::new("queryString", Type::String)];
    const NEW_THROWS: Option<(&'static str, &'static str)> =
        Some(("PDOException", "You may not create a PDORow manually"));
    const ANSWERS: bool = true;

    fn made(&mut self, w: Watch) {
        lock(&self.st).row = Some(w);
    }

    /// What PHP holds for a row beside the object: the statement it reads.
    fn memory(&self) -> Option<u64> {
        Some(ROW_HELD)
    }

    /// `queryString` reads the statement's text, before any column of that name; any other
    /// name, or an offset, reads a column by its place where it is a whole number, by its name
    /// otherwise, its first of that name, and null where the result has none.
    fn answer(&self, at: Member<'_>) -> Result<Data, Stop> {
        let text = match at {
            Member::Property(name) if name == b"queryString" => return Ok(self.query()),
            Member::Offset(Data::Bytes(b)) if b == b"queryString" => return Ok(self.query()),
            Member::Offset(Data::Int(i)) => {
                return Ok(self.cell(Column::At(*i))?.unwrap_or(Data::Null));
            }
            Member::Property(name) => name.to_vec(),
            Member::Offset(key) => Self::offset_text(key)?,
        };
        Ok(self.cell(Self::by_text(&text))?.unwrap_or(Data::Null))
    }

    /// A column the member reaches is set where its value is not null, and full where its value
    /// is true, as `property_exists` finds it too; an int offset is set wherever the result has
    /// a column there.
    fn has(&self, at: Member<'_>, how: Has) -> Result<bool, Stop> {
        let text = match at {
            Member::Offset(Data::Int(i)) => {
                let found = self.cell(Column::At(*i))?;
                return Ok(match how {
                    Has::Set => found.is_some(),
                    _ => found.as_ref().is_some_and(truthy),
                });
            }
            Member::Property(name) => name.to_vec(),
            Member::Offset(key) => Self::offset_text(key)?,
        };
        let found = self.cell(Self::by_text(&text))?;
        Ok(match how {
            Has::Set => found.is_some_and(|d| !d.is_null()),
            Has::Filled | Has::Exists => found.as_ref().is_some_and(truthy),
        })
    }

    /// `queryString` first, then each column by its name, a name met again taking the later
    /// column's value where the first stood, and a column named `queryString` passed over.
    fn shown(&self) -> Result<Vec<(Key, Data)>, Stop> {
        let names = lock(&self.st).names.clone();
        let mut out: Vec<(Key, Data)> = vec![(Key::Bytes(b"queryString".to_vec()), self.query())];
        for (i, n) in names.iter().enumerate() {
            if n == b"queryString" {
                continue;
            }
            let v = self.cell(Column::At(i as i64))?.unwrap_or(Data::Null);
            match out
                .iter_mut()
                .find(|(k, _)| matches!(k, Key::Bytes(b) if b == n))
            {
                Some((_, old)) => *old = v,
                None => out.push((Key::Bytes(n.clone()), v)),
            }
        }
        Ok(out)
    }

    fn changed(what: Change) -> Stop {
        let m = match what {
            Change::WriteProperty => "Cannot write to PDORow property",
            Change::WriteOffset => "Cannot write to PDORow offset",
            Change::Append => "Cannot append to PDORow offset",
            Change::UnsetProperty => "Cannot unset PDORow property",
            Change::UnsetOffset => "Cannot unset PDORow offset",
        };
        Throw::new("Error", m).into()
    }
}
