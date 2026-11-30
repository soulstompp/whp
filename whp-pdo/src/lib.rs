// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's PDO for whp, on sqlx: a plugin a host compiles in, so a page written for PHP's PDO runs
//! on whp unchanged.
//!
//! It declares the extensions PHP names: `PDO`, with the classes `PDO`, `PDOStatement`,
//! `PDOException` and `PDORow` and the function `pdo_drivers()`, and one for each driver this
//! crate is built with, a Cargo feature each: `pdo_sqlite` (feature `sqlite`), with its class
//! `Pdo\Sqlite` and the constants it adds to `PDO`; `pdo_pgsql` (feature `pgsql`), with its class
//! `Pdo\Pgsql`. A host compiles them in with [`compiled_in`]:
//!
//! ```no_run
//! fn main() -> std::process::ExitCode {
//!     whp_tokio::main(whp_pdo::compiled_in(whp::plugin::Host::new()))
//! }
//! ```
//!
//! A page names its database by PDO's DSN, user and password, as in PHP; whp-pdo reads no
//! environment variable for a connection. Every call that reaches the database is one wait on the
//! host's runtime: opening a connection, preparing, running a statement. A statement's whole
//! result is read in the wait that runs it, and every fetch after it reads the request's copy.
//! A `PDO` holds one connection for its life; a SQLite database in memory is the `PDO`'s own.
//!
//! Under the feature `sqlc`, `sqlc::compiled_in` adds `Whp\Sqlc\prepare()`: a statement from
//! sql-composer's templates, composed as the host starts, prepared on a `PDO`'s connection.

#![forbid(unsafe_code)]

mod bind;
mod driver;
mod fetch;
mod pdo;
#[cfg(feature = "pgsql")]
mod pgsql;
mod sql;
#[cfg(feature = "sqlc")]
pub mod sqlc;
#[cfg(feature = "sqlite")]
mod sqlite;

use whp::Refusal;
#[cfg(feature = "sqlite")]
use whp::plugin::{Addition, Deprecated};
use whp::plugin::{
    Answer, Args, Call, Class, Constant, Function, Host, Later, Method, Object, Param, ReturnType,
    Scalar, Stop, Throw,
};

pub use pdo::{Handle, PdoException, PdoRow, Statement};
#[cfg(feature = "pgsql")]
pub use pgsql::{PdoPgsql, PgsqlHandle};

/// The class of the driver a DSN names.
pub(crate) fn driver_class(driver: &str) -> &'static str {
    match driver {
        #[cfg(feature = "pgsql")]
        "pgsql" => pgsql::CLASS,
        _ => SQLITE_CLASS,
    }
}

/// What makes an object of the driver's class of a `PDO` opened.
pub(crate) fn driver_object(driver: &str) -> fn(Handle) -> Object {
    match driver {
        #[cfg(feature = "pgsql")]
        "pgsql" => |h| Object::new(pgsql::PgsqlHandle(h)),
        _ => |h| Object::new(SqliteHandle(h)),
    }
}

/// `pdo_sqlite`'s class.
pub(crate) const SQLITE_CLASS: &str = "Pdo\\Sqlite";

whp::extension! {
    /// The extension `PDO`: PDO's own classes, constants and `pdo_drivers()`.
    pub struct Pdo;
    name: "PDO",
    version: pdo::VERSION,
    requires: ["SPL"],
    settings: [],
    constants: [],
    functions: [Function::new("pdo_drivers", &[], pdo::drivers).returns(ReturnType::real("array"))],
    classes: [Handle, Statement, PdoException, PdoRow],
}

/// The host with PDO and every driver this crate is built with compiled in, after the
/// extensions it has.
pub fn compiled_in(host: Host) -> Host {
    let host = host.with(Pdo);
    #[cfg(feature = "sqlite")]
    let host = host.with(PdoSqlite);
    #[cfg(feature = "pgsql")]
    let host = host.with(pgsql::PdoPgsql);
    host
}

/// The state of a `Pdo\Sqlite`: a `PDO`'s.
pub struct SqliteHandle(pub(crate) Handle);

/// What a driver's own method meets: refused by name.
macro_rules! own {
    ($name:literal) => {{
        fn r(_: &mut SqliteHandle, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
            Err(Refusal::at(
                concat!("Pdo\\Sqlite::", $name, "(), a driver's own method"),
                0,
            )
            .into())
        }
        r
    }};
}

/// What a driver's own method meets, called by its old name on a `PDO`.
#[cfg(feature = "sqlite")]
macro_rules! old {
    ($name:literal) => {{
        fn r(_: &mut Handle, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
            Err(Refusal::at(concat!("PDO::", $name, "(), a driver's own method"), 0).into())
        }
        r
    }};
}

/// `Pdo\Sqlite`'s own constants, in the order PHP lists them.
const SQLITE_CONSTANTS: &[Constant] = &[
    Constant::new("DETERMINISTIC", Scalar::Int(2048)),
    Constant::new("OPEN_READONLY", Scalar::Int(1)),
    Constant::new("OPEN_READWRITE", Scalar::Int(2)),
    Constant::new("OPEN_CREATE", Scalar::Int(4)),
    Constant::new("ATTR_OPEN_FLAGS", Scalar::Int(1000)),
    Constant::new("ATTR_READONLY_STATEMENT", Scalar::Int(1001)),
    Constant::new("ATTR_EXTENDED_RESULT_CODES", Scalar::Int(1002)),
    Constant::new("ATTR_BUSY_STATEMENT", Scalar::Int(1003)),
    Constant::new("ATTR_EXPLAIN_STATEMENT", Scalar::Int(1004)),
    Constant::new(
        "ATTR_TRANSACTION_MODE",
        Scalar::Int(pdo::ATTR_TRANSACTION_MODE),
    ),
    Constant::new("TRANSACTION_MODE_DEFERRED", Scalar::Int(0)),
    Constant::new("TRANSACTION_MODE_IMMEDIATE", Scalar::Int(1)),
    Constant::new("TRANSACTION_MODE_EXCLUSIVE", Scalar::Int(2)),
    Constant::new("EXPLAIN_MODE_PREPARED", Scalar::Int(0)),
    Constant::new("EXPLAIN_MODE_EXPLAIN", Scalar::Int(1)),
    Constant::new("EXPLAIN_MODE_EXPLAIN_QUERY_PLAN", Scalar::Int(2)),
    Constant::new("OK", Scalar::Int(0)),
    Constant::new("DENY", Scalar::Int(1)),
    Constant::new("IGNORE", Scalar::Int(2)),
];

/// `Pdo\Sqlite`'s own methods, each refused by name.
const SQLITE_METHODS: &[Method<SqliteHandle>] = &[
    Method::new(
        "createAggregate",
        &[
            Param::string("name"),
            Param::mixed("step"),
            Param::mixed("finalize"),
            Param::int("numArgs").or(Scalar::Int(-1)),
        ],
        own!("createAggregate"),
    )
    .returns(ReturnType::real("bool")),
    Method::new(
        "createCollation",
        &[Param::string("name"), Param::mixed("callback")],
        own!("createCollation"),
    )
    .returns(ReturnType::real("bool")),
    Method::new(
        "createFunction",
        &[
            Param::string("function_name"),
            Param::mixed("callback"),
            Param::int("num_args").or(Scalar::Int(-1)),
            Param::int("flags").or(Scalar::Int(0)),
        ],
        own!("createFunction"),
    )
    .returns(ReturnType::real("bool")),
    Method::new(
        "loadExtension",
        &[Param::string("name")],
        own!("loadExtension"),
    )
    .returns(ReturnType::real("void")),
    Method::new(
        "openBlob",
        &[
            Param::string("table"),
            Param::string("column"),
            Param::int("rowid"),
            Param::string("dbname").nullable().or(Scalar::Str("main")),
            Param::int("flags").or_named("Pdo\\Sqlite::OPEN_READONLY", Scalar::Int(1)),
        ],
        own!("openBlob"),
    ),
    Method::new(
        "setAuthorizer",
        &[Param::mixed("callback")],
        own!("setAuthorizer"),
    )
    .returns(ReturnType::real("void")),
];

impl Class for SqliteHandle {
    const NAME: &'static str = SQLITE_CLASS;
    const PARENT: Option<&'static str> = Some("PDO");
    const CONSTANTS: &'static [Constant] = SQLITE_CONSTANTS;
    const CONSTRUCTOR: &'static [Param] = pdo::OPEN;
    const CONSTRUCT_WAITS: bool = true;
    const METHODS: &'static [Method<Self>] = SQLITE_METHODS;

    fn construct_waiting(args: &Args, call: &mut Call<'_>) -> Result<Later, Stop> {
        pdo::opening_for(
            args,
            "Pdo\\Sqlite::__construct",
            "sqlite",
            |h| Object::new(SqliteHandle(h)),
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

/// What `pdo_sqlite` deprecates on `PDO`, pointing at its own class.
#[cfg(feature = "sqlite")]
const fn moved(to: &'static str) -> Deprecated {
    Deprecated::new("8.5", to)
}

/// The constants `pdo_sqlite` adds to `PDO`.
#[cfg(feature = "sqlite")]
const ADDED_CONSTANTS: &[Constant] = &[
    Constant::new("SQLITE_DETERMINISTIC", Scalar::Int(2048))
        .deprecated(moved("use Pdo\\Sqlite::DETERMINISTIC instead")),
    Constant::new("SQLITE_ATTR_OPEN_FLAGS", Scalar::Int(1000))
        .deprecated(moved("use Pdo\\Sqlite::ATTR_OPEN_FLAGS instead")),
    Constant::new("SQLITE_OPEN_READONLY", Scalar::Int(1))
        .deprecated(moved("use Pdo\\Sqlite::OPEN_READONLY instead")),
    Constant::new("SQLITE_OPEN_READWRITE", Scalar::Int(2))
        .deprecated(moved("use Pdo\\Sqlite::OPEN_READWRITE instead")),
    Constant::new("SQLITE_OPEN_CREATE", Scalar::Int(4))
        .deprecated(moved("use Pdo\\Sqlite::OPEN_CREATE instead")),
    Constant::new("SQLITE_ATTR_READONLY_STATEMENT", Scalar::Int(1001))
        .deprecated(moved("use Pdo\\Sqlite::ATTR_READONLY_STATEMENT instead")),
    Constant::new("SQLITE_ATTR_EXTENDED_RESULT_CODES", Scalar::Int(1002))
        .deprecated(moved("use Pdo\\Sqlite::ATTR_EXTENDED_RESULT_CODES instead")),
];

/// The driver's methods `pdo_sqlite` answers on a plain `PDO` by their old names.
#[cfg(feature = "sqlite")]
const ADDED_METHODS: &[Method<Handle>] = &[
    Method::new(
        "sqliteCreateFunction",
        &[
            Param::string("function_name"),
            Param::mixed("callback"),
            Param::int("num_args").or(Scalar::Int(-1)),
            Param::int("flags").or(Scalar::Int(0)),
        ],
        old!("sqliteCreateFunction"),
    )
    .deprecated(moved("use Pdo\\Sqlite::createFunction() instead")),
    Method::new(
        "sqliteCreateAggregate",
        &[
            Param::string("name"),
            Param::mixed("step"),
            Param::mixed("finalize"),
            Param::int("numArgs").or(Scalar::Int(-1)),
        ],
        old!("sqliteCreateAggregate"),
    )
    .deprecated(moved("use Pdo\\Sqlite::createAggregate() instead")),
    Method::new(
        "sqliteCreateCollation",
        &[Param::string("name"), Param::mixed("callback")],
        old!("sqliteCreateCollation"),
    )
    .deprecated(moved("use Pdo\\Sqlite::createCollation() instead")),
];

#[cfg(feature = "sqlite")]
whp::extension! {
    /// The extension `pdo_sqlite`: the class `Pdo\Sqlite`, and what it adds to `PDO`.
    pub struct PdoSqlite;
    name: "pdo_sqlite",
    version: pdo::VERSION,
    requires: ["PDO"],
    settings: [],
    constants: [],
    functions: [],
    classes: [SqliteHandle],
    adds: [Addition::to::<Handle>(ADDED_CONSTANTS, ADDED_METHODS)],
}
