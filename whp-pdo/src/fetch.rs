// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PDO's fetch modes: a mode as a fetch is given it or a statement keeps it, read with its
//! arguments as PHP reads them, and the rows each mode makes, one at a time, or all at once,
//! gathered by their first column under `PDO::FETCH_GROUP` and `PDO::FETCH_UNIQUE`.

use whp::Refusal;
use whp::plugin::{Call, Data, Instance, Kept, Key, Stop, Throw};

use crate::driver::Cell;

pub(crate) const FETCH_DEFAULT: i64 = 0;
pub(crate) const FETCH_LAZY: i64 = 1;
pub(crate) const FETCH_ASSOC: i64 = 2;
pub(crate) const FETCH_NUM: i64 = 3;
pub(crate) const FETCH_BOTH: i64 = 4;
pub(crate) const FETCH_OBJ: i64 = 5;
pub(crate) const FETCH_BOUND: i64 = 6;
pub(crate) const FETCH_COLUMN: i64 = 7;
pub(crate) const FETCH_CLASS: i64 = 8;
pub(crate) const FETCH_INTO: i64 = 9;
pub(crate) const FETCH_FUNC: i64 = 10;
pub(crate) const FETCH_NAMED: i64 = 11;
pub(crate) const FETCH_KEY_PAIR: i64 = 12;
pub(crate) const FETCH_GROUP: i64 = 32;
pub(crate) const FETCH_UNIQUE: i64 = 64;
pub(crate) const FETCH_CLASSTYPE: i64 = 128;
pub(crate) const FETCH_PROPS_LATE: i64 = 256;
pub(crate) const FETCH_SERIALIZE: i64 = 512;

/// A fetch mode's kind.
#[derive(Debug)]
pub(crate) enum Base {
    /// `PDO::FETCH_LAZY`: the statement's `PDORow`, which reads the row the statement stands on
    /// as each member is asked for.
    Lazy,
    Assoc,
    Num,
    Both,
    Obj,
    Bound,
    Named,
    KeyPair,
    /// A column, and whether the page named it rather than leaving it to its default.
    Column {
        col: i64,
        named: bool,
    },
    Class {
        class: Option<String>,
        args: Option<Vec<Data>>,
        late: bool,
        /// Whether the class is abstract, which PHP throws for once a row makes an object.
        is_abstract: bool,
    },
    /// `PDO::FETCH_CLASS | PDO::FETCH_CLASSTYPE`: an object of the class each row names in its
    /// first column.
    ClassType {
        args: Option<Vec<Data>>,
        late: bool,
    },
    /// Into the object the statement keeps, where one was given.
    Into(Option<Kept>),
    /// `PDO::FETCH_FUNC`: the value the callable the page gave makes of each row, its columns
    /// the call's arguments.
    Func(Data),
}

/// A fetch mode as a statement keeps it: its kind, and whether rows fetched all at once are
/// gathered by their first column into lists (`PDO::FETCH_GROUP`) or one row a key
/// (`PDO::FETCH_UNIQUE`).
#[derive(Debug)]
pub(crate) struct Mode {
    pub base: Base,
    pub group: bool,
    pub unique: bool,
}

impl Mode {
    fn of(base: Base) -> Self {
        Mode {
            base,
            group: false,
            unique: false,
        }
    }

    /// Whether rows fetched all at once are gathered by a key.
    fn keyed(&self) -> bool {
        self.group || self.unique
    }
}

fn copies(args: &Option<Vec<Data>>) -> Option<Vec<Data>> {
    args.as_ref()
        .map(|a| a.iter().filter_map(Data::copied).collect())
}

impl Clone for Base {
    fn clone(&self) -> Self {
        match self {
            Base::Lazy => Base::Lazy,
            Base::Assoc => Base::Assoc,
            Base::Num => Base::Num,
            Base::Both => Base::Both,
            Base::Obj => Base::Obj,
            Base::Bound => Base::Bound,
            Base::Named => Base::Named,
            Base::KeyPair => Base::KeyPair,
            Base::Column { col, named } => Base::Column {
                col: *col,
                named: *named,
            },
            Base::Class {
                class,
                args,
                late,
                is_abstract,
            } => Base::Class {
                class: class.clone(),
                args: copies(args),
                late: *late,
                is_abstract: *is_abstract,
            },
            Base::ClassType { args, late } => Base::ClassType {
                args: copies(args),
                late: *late,
            },
            Base::Into(k) => Base::Into(*k),
            Base::Func(f) => Base::Func(f.copied().unwrap_or(Data::Null)),
        }
    }
}

impl Clone for Mode {
    fn clone(&self) -> Self {
        Mode {
            base: self.base.clone(),
            group: self.group,
            unique: self.unique,
        }
    }
}

/// Where a fetch mode is given, for PHP's messages: the method, the mode's argument as PHP names
/// it, how many arguments come before it, whether its argument counts are worded as
/// `setFetchMode` words them (a mode kept for later fetches), and whether it fetches all rows at
/// once.
#[derive(Clone, Copy)]
pub(crate) struct Given {
    pub method: &'static str,
    pub arg: &'static str,
    pub before: usize,
    pub set: bool,
    pub all: bool,
}

pub(crate) const FETCH: Given = Given {
    method: "PDOStatement::fetch",
    arg: "Argument #1 ($mode)",
    before: 0,
    set: false,
    all: false,
};
pub(crate) const FETCH_ALL: Given = Given {
    method: "PDOStatement::fetchAll",
    arg: "Argument #1 ($mode)",
    before: 0,
    set: false,
    all: true,
};
pub(crate) const SET_FETCH_MODE: Given = Given {
    method: "PDOStatement::setFetchMode",
    arg: "Argument #1 ($mode)",
    before: 0,
    set: true,
    all: false,
};
pub(crate) const QUERY: Given = Given {
    method: "PDO::query",
    arg: "Argument #2 ($fetchMode)",
    before: 1,
    set: true,
    all: false,
};

/// `PDO::FETCH_FUNC` with its arguments, as `at` reads them: rows fetched all at once only, by
/// the callable the one argument after the mode gives, which must be one the page may call; the
/// flags `PDO::FETCH_GROUP` and `PDO::FETCH_UNIQUE` gather their values by the first column.
fn func_mode(flags: i64, rest: &[Data], at: Given, call: &mut Call<'_>) -> Result<Mode, Stop> {
    if !at.all {
        let m = format!(
            "{}(): {} PDO::FETCH_FUNC can only be used with PDOStatement::fetchAll()",
            at.method, at.arg
        );
        return Err(Throw::new("ValueError", m).into());
    }
    let callable = match rest {
        [] => {
            let m = format!(
                "{}() expects exactly 2 argument for PDO::FETCH_FUNC, {} given",
                at.method,
                1 + at.before
            );
            return Err(Throw::new("ArgumentCountError", m).into());
        }
        [c] => c,
        [_, extra] if !matches!(extra, Data::Null | Data::List(_) | Data::Map(_)) => {
            let m = format!(
                "{}(): Argument #{} must be of type ?array, {} given",
                at.method,
                at.before + 3,
                type_name(extra)
            );
            return Err(Throw::new("TypeError", m).into());
        }
        _ => return Err(Refusal::at("PDO::FETCH_FUNC given more than its callable", 0).into()),
    };
    if let Some(why) = call.callable(callable)? {
        return Err(Throw::new("TypeError", why).into());
    }
    let Some(f) = callable.copied() else {
        return Err(Refusal::at("PDO::FETCH_FUNC given a callable made in the call", 0).into());
    };
    Ok(Mode {
        base: Base::Func(f),
        group: flags & FETCH_GROUP != 0,
        unique: flags & FETCH_UNIQUE != 0,
    })
}

/// The type PHP names a value of in a `TypeError`.
pub(crate) fn type_name(d: &Data) -> &'static str {
    match d {
        Data::Null => "null",
        Data::Bool(_) => "bool",
        Data::Int(_) => "int",
        Data::Float(_) => "float",
        Data::Bytes(_) => "string",
        Data::Map(_) | Data::List(_) => "array",
        _ => "object",
    }
}

/// The fetch mode `mode` with its arguments `rest`, as `at` reads them: `None` for
/// `PDO::FETCH_DEFAULT`, the mode the statement keeps. `kept` is whether it is the mode a
/// statement keeps from its connection, which names its column where it is one. A class is
/// looked up, and an object to fetch into kept by the statement, through `call`.
pub(crate) fn mode_of(
    mode: i64,
    rest: &[Data],
    at: Given,
    kept: bool,
    call: &mut Call<'_>,
) -> Result<Option<Mode>, Stop> {
    let value_error = |what: &str| -> Stop {
        Throw::new("ValueError", format!("{}(): {} {what}", at.method, at.arg)).into()
    };
    if mode < 0 {
        return Err(value_error("must be a bitmask of PDO::FETCH_* constants"));
    }
    let flags =
        mode & (FETCH_GROUP | FETCH_UNIQUE | FETCH_CLASSTYPE | FETCH_PROPS_LATE | FETCH_SERIALIZE);
    let base = mode & !flags;
    if flags & (FETCH_CLASSTYPE | FETCH_PROPS_LATE | FETCH_SERIALIZE) != 0 && base != FETCH_CLASS {
        return Err(value_error(
            "cannot use PDO::FETCH_CLASSTYPE, PDO::FETCH_PROPS_LATE, or PDO::FETCH_SERIALIZE fetch flags with a fetch mode other than PDO::FETCH_CLASS",
        ));
    }
    if !(0..=FETCH_KEY_PAIR).contains(&base) {
        return Err(value_error("must be a bitmask of PDO::FETCH_* constants"));
    }
    if base == FETCH_LAZY && at.all {
        return Err(value_error(
            "PDO::FETCH_LAZY cannot be used with PDOStatement::fetchAll()",
        ));
    }
    if base == FETCH_INTO && at.all {
        return Err(value_error(
            "PDO::FETCH_INTO cannot be used with PDOStatement::fetchAll()",
        ));
    }
    if base == FETCH_FUNC {
        return func_mode(flags, rest, at, call).map(Some);
    }
    if flags & FETCH_SERIALIZE != 0 {
        return Err(Refusal::at(
            "the fetch flag PDO::FETCH_SERIALIZE, which unserializes an object, which whp does not do",
            0,
        )
        .into());
    }
    let group = flags & FETCH_GROUP != 0;
    let unique = flags & FETCH_UNIQUE != 0;
    let given = 1 + at.before + rest.len();
    let count = |how: &str, n: usize| -> Stop {
        let n = n + at.before;
        let plural = if at.set || n != 1 { "s" } else { "" };
        Throw::new(
            "ArgumentCountError",
            format!(
                "{}() expects {how} {n} argument{plural} for the fetch mode provided, {given} given",
                at.method
            ),
        )
        .into()
    };
    let flagged = |base: Base| Mode {
        base,
        group,
        unique,
    };
    let plain = |base: Base| -> Result<Option<Mode>, Stop> {
        match rest.is_empty() {
            true => Ok(Some(flagged(base))),
            false => Err(count("exactly", 1)),
        }
    };
    match base {
        FETCH_DEFAULT if flags == 0 => match rest.is_empty() {
            true => Ok(None),
            false => Err(count("exactly", 1)),
        },
        // The flags alone, given: gathered rows of both kinds. Kept from the connection, the
        // mode is checked as no mode.
        FETCH_DEFAULT if kept => Err(value_error("must be a bitmask of PDO::FETCH_* constants")),
        FETCH_DEFAULT => plain(Base::Both),
        FETCH_LAZY => plain(Base::Lazy),
        FETCH_ASSOC => plain(Base::Assoc),
        FETCH_NUM => plain(Base::Num),
        FETCH_BOTH => plain(Base::Both),
        FETCH_OBJ => plain(Base::Obj),
        FETCH_BOUND => plain(Base::Bound),
        FETCH_NAMED => plain(Base::Named),
        FETCH_KEY_PAIR => plain(Base::KeyPair),
        FETCH_COLUMN => match rest {
            [] if at.set => Err(count("exactly", 2)),
            [] => Ok(Some(flagged(Base::Column {
                col: 0,
                named: kept,
            }))),
            [Data::Int(c)] if *c < 0 => {
                let m = format!(
                    "{}(): Argument #{} must be greater than or equal to 0",
                    at.method,
                    at.before + 2
                );
                Err(Throw::new("ValueError", m).into())
            }
            [Data::Int(c)] => Ok(Some(flagged(Base::Column {
                col: *c,
                named: true,
            }))),
            [_] => {
                Err(Refusal::at("a fetch mode's column given as something not an int", 0).into())
            }
            _ if at.set => Err(count("exactly", 2)),
            _ => Err(Refusal::at("PDO::FETCH_COLUMN given more than its column", 0).into()),
        },
        FETCH_INTO => {
            if at.before > 0 {
                return Err(Refusal::at(
                    "PDO::query() given PDO::FETCH_INTO, whose object whp keeps only as setFetchMode() is given it",
                    0,
                )
                .into());
            }
            if !at.set {
                return match rest.is_empty() {
                    true => Ok(Some(flagged(Base::Into(None)))),
                    false => Err(count("exactly", 1)),
                };
            }
            let [object] = rest else {
                return Err(count("exactly", 2));
            };
            if !matches!(object, Data::Given(_)) {
                let m = format!(
                    "{}(): Argument #{} must be of type object, {} given",
                    at.method,
                    at.before + 2,
                    type_name(object)
                );
                return Err(Throw::new("TypeError", m).into());
            }
            let k = call.keep(object)?;
            Ok(Some(flagged(Base::Into(Some(k)))))
        }
        FETCH_CLASS => class_mode(flags, rest, at, call, &count).map(|base| Some(flagged(base))),
        _ => Err(Refusal::at(format!("the fetch mode {base}"), 0).into()),
    }
}

/// `PDO::FETCH_CLASS` with its flags and its arguments, as `at` reads them.
fn class_mode(
    flags: i64,
    rest: &[Data],
    at: Given,
    call: &mut Call<'_>,
    count: &dyn Fn(&str, usize) -> Stop,
) -> Result<Base, Stop> {
    let late = flags & FETCH_PROPS_LATE != 0;
    let typed = flags & FETCH_CLASSTYPE != 0;
    if typed && at.set && !rest.is_empty() {
        return Err(count("exactly", 1));
    }
    let class = match rest.first() {
        None if at.set && !typed => return Err(count("at least", 2)),
        None => None,
        Some(Data::Bytes(b)) => Some(String::from_utf8_lossy(b).into_owned()),
        Some(_) => {
            return Err(Refusal::at("a fetch class given as something not a string", 0).into());
        }
    };
    let args = match rest.get(1) {
        None | Some(Data::Null) => None,
        Some(Data::Map(m)) => Some(
            m.iter()
                .map(|(k, d)| match k {
                    Key::Int(_) => d.copied(),
                    Key::Bytes(_) => None,
                })
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| {
                    Stop::from(Refusal::at(
                        "a constructor argument made in the call, or given by name",
                        0,
                    ))
                })?,
        ),
        Some(_) => {
            return Err(
                Refusal::at("constructor arguments given as something not an array", 0).into(),
            );
        }
    };
    if rest.len() > 2 {
        return Err(Refusal::at(
            "PDO::FETCH_CLASS given more than its class and arguments",
            0,
        )
        .into());
    }
    let mut is_abstract = false;
    let class = match class {
        None => None,
        Some(name) => {
            let Some(found) = call.class(&name) else {
                let m = format!(
                    "{}(): Argument #{} must be a valid class",
                    at.method,
                    at.before + 2
                );
                return Err(Throw::new("TypeError", m).into());
            };
            if !found.constructor && args.as_ref().is_some_and(|a| !a.is_empty()) {
                let m = format!(
                    "{}(): Argument #{} must be empty when class provided in argument #{} ($class) does not have a constructor",
                    at.method,
                    at.before + 3,
                    at.before + 2
                );
                return Err(Throw::new("ValueError", m).into());
            }
            if !found.instantiable && !found.is_abstract {
                return Err(Refusal::at(
                    format!("a fetch class {} that is not a class", found.name),
                    0,
                )
                .into());
            }
            is_abstract = found.is_abstract;
            Some(found.name)
        }
    };
    Ok(match typed {
        true => Base::ClassType { args, late },
        false => Base::Class {
            class,
            args,
            late,
            is_abstract,
        },
    })
}

/// How a row's values reach the page: under `PDO::ATTR_ORACLE_NULLS` and
/// `PDO::ATTR_STRINGIFY_FETCHES`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Values {
    pub nulls: i64,
    pub stringify: bool,
}

const NULL_EMPTY_STRING: i64 = 1;
const NULL_TO_STRING: i64 = 2;

/// A value as a PDO fetch gives it.
pub(crate) fn value(c: &Cell, v: Values) -> Data {
    match c {
        Cell::Null if v.nulls == NULL_TO_STRING => Data::bytes(""),
        Cell::Null => Data::Null,
        Cell::Text(b) | Cell::Blob(b) if b.is_empty() && v.nulls == NULL_EMPTY_STRING => Data::Null,
        Cell::Int(i) if v.stringify => Data::bytes(i.to_string()),
        Cell::Int(i) => Data::Int(*i),
        Cell::Bool(b) if v.stringify => Data::bytes(if *b { "1" } else { "0" }),
        Cell::Bool(b) => Data::Bool(*b),
        Cell::Real(x) if v.stringify => {
            Data::Bytes(whp::plugin::text(&Data::Float(*x)).unwrap_or_default())
        }
        Cell::Real(x) => Data::Float(*x),
        Cell::Text(b) | Cell::Blob(b) => Data::Bytes(b.clone()),
    }
}

/// The key PHP makes of a value fetched, as `PDO::FETCH_GROUP`, `PDO::FETCH_UNIQUE` and
/// `PDO::FETCH_KEY_PAIR` key a row by it: an int as itself, anything else by its text, a string
/// that is an int's own digits taken as that int.
fn key_of(d: &Data) -> Key {
    match d {
        Data::Int(i) => Key::Int(*i),
        other => {
            let text = whp::plugin::text(other).unwrap_or_default();
            match int_key(&text) {
                Some(i) => Key::Int(i),
                None => Key::Bytes(text),
            }
        }
    }
}

/// The int a string key is, where it is an int written as PHP writes one: no sign but `-`, no
/// leading zero, not `-0`.
fn int_key(b: &[u8]) -> Option<i64> {
    let digits = b.strip_prefix(b"-").unwrap_or(b);
    let canonical = match digits {
        [b'0'] => b.len() == 1,
        [b'1'..=b'9', rest @ ..] => rest.iter().all(u8::is_ascii_digit),
        _ => false,
    };
    canonical
        .then(|| std::str::from_utf8(b).ok()?.parse().ok())
        .flatten()
}

/// The result's columns as a fetch names them, its case folded.
pub(crate) type Names<'a> = &'a [Vec<u8>];

/// The values of `row` at `cols`, named.
fn named<'a>(
    names: Names<'a>,
    row: &'a [Cell],
    cols: &'a [usize],
    v: Values,
) -> impl Iterator<Item = (Key, Data)> + 'a {
    cols.iter()
        .map(move |&i| (Key::Bytes(names[i].clone()), value(&row[i], v)))
}

/// What a row's place at `cols` makes in mode `base`, its object of class `class` where it is one
/// whose class each row names.
fn shape(
    base: &Base,
    names: Names<'_>,
    row: &[Cell],
    cols: &[usize],
    v: Values,
    class: Option<&str>,
) -> Data {
    match base {
        Base::Lazy => unreachable!("a PDORow, which the statement makes"),
        Base::Assoc => Data::Map(named(names, row, cols, v).collect()),
        Base::Num => Data::List(cols.iter().map(|&i| value(&row[i], v)).collect()),
        Base::Both => {
            let mut out = Vec::with_capacity(cols.len() * 2);
            for &i in cols {
                out.push((Key::Bytes(names[i].clone()), value(&row[i], v)));
                out.push((Key::Int(i as i64), value(&row[i], v)));
            }
            Data::Map(out)
        }
        Base::Named => {
            let mut out: Vec<(Vec<u8>, Vec<Data>)> = Vec::with_capacity(cols.len());
            for &i in cols {
                match out.iter_mut().find(|(n, _)| *n == names[i]) {
                    Some((_, vs)) => vs.push(value(&row[i], v)),
                    None => out.push((names[i].clone(), vec![value(&row[i], v)])),
                }
            }
            Data::Map(
                out.into_iter()
                    .map(|(n, mut vs)| {
                        let d = match vs.len() {
                            1 => vs.pop().expect("a value"),
                            _ => Data::List(vs),
                        };
                        (Key::Bytes(n), d)
                    })
                    .collect(),
            )
        }
        Base::Bound => Data::Bool(true),
        Base::Obj => Data::Instance(
            named(names, row, cols, v).fold(Instance::new("stdClass"), |o, (k, d)| o.with(k, d)),
        ),
        Base::Column { col, .. } => row.get(*col as usize).map_or(Data::Null, |c| value(c, v)),
        Base::Class {
            class: given,
            args,
            late,
            ..
        } => {
            let mut o = Instance::new(given.as_deref().unwrap_or("stdClass"));
            if let Some(args) = args {
                o = o.constructed(args.iter().filter_map(Data::copied).collect());
            } else if given.is_some() {
                o = o.constructed(Vec::new());
            }
            if *late {
                o = o.late();
            }
            Data::Instance(named(names, row, cols, v).fold(o, |o, (k, d)| o.with(k, d)))
        }
        Base::ClassType { args, late } => {
            let args = args
                .as_ref()
                .map_or_else(Vec::new, |a| a.iter().filter_map(Data::copied).collect());
            let mut o = Instance::new(class.unwrap_or("stdClass")).constructed(args);
            if *late {
                o = o.late();
            }
            Data::Instance(named(names, row, cols, v).fold(o, |o, (k, d)| o.with(k, d)))
        }
        Base::KeyPair | Base::Into(_) => Data::Null,
        Base::Func(f) => Data::call(
            f.copied().unwrap_or(Data::Null),
            cols.iter().map(|&i| value(&row[i], v)).collect(),
        ),
    }
}

/// The class a row names in its first column under `PDO::FETCH_CLASSTYPE`: a class the request
/// has, else `stdClass`; PHP's `Error` for one it cannot make an object of.
fn class_named(c: &Cell, call: &mut Call<'_>) -> Result<String, Stop> {
    let (Cell::Text(b) | Cell::Blob(b)) = c else {
        return Ok("stdClass".into());
    };
    let name = String::from_utf8_lossy(b).into_owned();
    let Some(found) = call.class(&name) else {
        return Ok("stdClass".into());
    };
    if found.instantiable {
        return Ok(found.name);
    }
    if found.is_abstract {
        return Err(Throw::new(
            "Error",
            format!("Cannot instantiate abstract class {}", found.name),
        )
        .into());
    }
    if found.is_interface {
        return Err(Throw::new(
            "Error",
            format!("Cannot instantiate interface {}", found.name),
        )
        .into());
    }
    Err(Refusal::at(
        format!(
            "a row naming {}, a class PHP cannot make an object of",
            found.name
        ),
        0,
    )
    .into())
}

/// What a fetch meets where PDO itself fails: its message, the SQLSTATE `HY000`.
#[derive(Debug)]
pub(crate) enum Fail {
    Stop(Stop),
    Pdo(&'static str),
}

impl From<Stop> for Fail {
    fn from(s: Stop) -> Self {
        Fail::Stop(s)
    }
}

impl From<Refusal> for Fail {
    fn from(r: Refusal) -> Self {
        Fail::Stop(r.into())
    }
}

/// PDO's message where `PDO::FETCH_KEY_PAIR` meets a result of other than two columns.
const KEY_PAIR: &str =
    "PDO::FETCH_KEY_PAIR fetch mode requires the result set to contain exactly 2 columns.";

/// PDO's message where `PDO::FETCH_INTO` has no object.
pub(crate) const NO_INTO: &str = "No fetch-into object specified.";

/// Whether column `c` is one of `n`: PHP's `ValueError` otherwise.
pub(crate) fn column_ok(c: i64, n: usize) -> Result<(), Stop> {
    match c >= 0 && (c as usize) < n {
        true => Ok(()),
        false => Err(Throw::new("ValueError", "Invalid column index").into()),
    }
}

/// One row in mode `mode`, as a fetch of one row makes it: its flags of no account.
pub(crate) fn one(
    mode: &Mode,
    names: Names<'_>,
    row: &[Cell],
    v: Values,
    call: &mut Call<'_>,
) -> Result<Data, Fail> {
    let all: Vec<usize> = (0..row.len()).collect();
    match &mode.base {
        Base::Lazy => Err(Refusal::at("a PDORow made of a row apart from its statement", 0).into()),
        Base::KeyPair => Err(Refusal::at(
            "PDO::FETCH_KEY_PAIR fetching one row, which PHP's own binary stops on with a crash",
            0,
        )
        .into()),
        Base::Into(None) => Err(Fail::Pdo(NO_INTO)),
        Base::Into(Some(k)) => {
            let Data::Given(g) = call.kept(*k)? else {
                return Err(
                    Refusal::at("a fetch into an object the statement no longer keeps", 0).into(),
                );
            };
            let o = named(names, row, &all, v).fold(Instance::onto(&g), |o, (k, d)| o.with(k, d));
            Ok(Data::Instance(o))
        }
        Base::ClassType { .. } => {
            let class = match row.first() {
                Some(c) => class_named(c, call)?,
                None => "stdClass".into(),
            };
            Ok(shape(
                &mode.base,
                names,
                row,
                &all[1.min(all.len())..],
                v,
                Some(&class),
            ))
        }
        base => Ok(shape(base, names, row, &all, v, None)),
    }
}

/// Every row of `rows` in mode `mode`, as `fetchAll` makes them. `bound` is whether the
/// statement has columns bound to variables.
pub(crate) fn all(
    mode: &Mode,
    names: Names<'_>,
    rows: &[Vec<Cell>],
    v: Values,
    bound: bool,
    call: &mut Call<'_>,
) -> Result<Data, Fail> {
    let n = names.len();
    match &mode.base {
        Base::Lazy => {
            return Err(Refusal::at(
                "PDO::FETCH_LAZY fetching all rows, which PHP throws for first",
                0,
            )
            .into());
        }
        Base::KeyPair => {
            if !rows.is_empty() && n != 2 {
                return Err(Fail::Pdo(KEY_PAIR));
            }
            return Ok(Data::Map(
                rows.iter()
                    .map(|r| (key_of(&value(&r[0], v)), value(&r[1], v)))
                    .collect(),
            ));
        }
        Base::Column { col, named } if mode.keyed() => {
            let (k, c) = match (*named, mode.unique) {
                (false, _) => (0, 1),
                (true, true) => (0, *col),
                (true, false) => (*col, 0),
            };
            column_ok(k, n)?;
            column_ok(c, n)?;
            let pairs = rows
                .iter()
                .map(|r| (key_of(&value(&r[k as usize], v)), value(&r[c as usize], v)));
            return Ok(gather(mode, pairs.collect()));
        }
        Base::Column { col, .. } => {
            column_ok(*col, n)?;
        }
        Base::Bound if mode.keyed() => {
            let _ = bound;
            return Err(Refusal::at(
                "PDO::FETCH_BOUND gathered by a key under PDO::FETCH_GROUP or PDO::FETCH_UNIQUE, which PHP's own binary stops on with a crash",
                0,
            )
            .into());
        }
        _ => {}
    }
    let mut made = Vec::with_capacity(rows.len());
    for r in rows {
        let mut at = 0;
        let class = match &mode.base {
            Base::ClassType { .. } => {
                at = 1;
                Some(match r.first() {
                    Some(c) => class_named(c, call)?,
                    None => "stdClass".into(),
                })
            }
            _ => None,
        };
        let key = match mode.keyed() {
            true => {
                let k = r
                    .get(at)
                    .map_or(Key::Bytes(Vec::new()), |c| key_of(&value(c, v)));
                at += 1;
                Some(k)
            }
            false => None,
        };
        let cols: Vec<usize> = (at.min(r.len())..r.len()).collect();
        made.push((key, shape(&mode.base, names, r, &cols, v, class.as_deref())));
    }
    if !mode.keyed() {
        return Ok(Data::List(made.into_iter().map(|(_, d)| d).collect()));
    }
    let pairs: Vec<(Key, Data)> = made
        .into_iter()
        .map(|(k, d)| (k.expect("a key"), d))
        .collect();
    let objects = matches!(
        mode.base,
        Base::Obj | Base::Class { .. } | Base::ClassType { .. }
    );
    if objects && mode.group && !mode.unique && !in_order(&pairs) {
        return Err(Refusal::at(
            "objects of rows gathered by PDO::FETCH_GROUP in another order than PHP makes them",
            0,
        )
        .into());
    }
    if matches!(mode.base, Base::Func(_)) && mode.group && !mode.unique && !in_order(&pairs) {
        return Err(Refusal::at(
            "PDO::FETCH_FUNC's calls of rows gathered by PDO::FETCH_GROUP in another order than PHP makes them",
            0,
        )
        .into());
    }
    Ok(gather(mode, pairs))
}

/// Whether gathering `pairs` by their keys keeps them in their order.
fn in_order(pairs: &[(Key, Data)]) -> bool {
    let mut seen: Vec<&Key> = Vec::new();
    for (k, _) in pairs {
        match seen.iter().position(|s| *s == k) {
            Some(i) if i + 1 != seen.len() => return false,
            Some(_) => {}
            None => seen.push(k),
        }
    }
    true
}

/// Rows keyed: under `PDO::FETCH_UNIQUE`, the last row of each key at the place of its first;
/// under `PDO::FETCH_GROUP` alone, the rows of each key in a list.
fn gather(mode: &Mode, pairs: Vec<(Key, Data)>) -> Data {
    if mode.unique || !mode.group {
        return Data::Map(pairs);
    }
    let mut out: Vec<(Key, Vec<Data>)> = Vec::new();
    for (k, d) in pairs {
        match out.iter_mut().find(|(o, _)| *o == k) {
            Some((_, list)) => list.push(d),
            None => out.push((k, vec![d])),
        }
    }
    Data::Map(out.into_iter().map(|(k, l)| (k, Data::List(l))).collect())
}

/// What `PDO::ATTR_DEFAULT_FETCH_MODE` keeps of a mode, as PHP keeps it in 16 bits.
pub(crate) fn kept_default(mode: i64) -> i64 {
    mode & 0xffff
}

impl Mode {
    /// The mode made by its kind alone.
    pub(crate) fn plain(base: Base) -> Self {
        Mode::of(base)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_string_key_is_an_int_only_where_php_writes_one() {
        assert_eq!(int_key(b"7"), Some(7));
        assert_eq!(int_key(b"-7"), Some(-7));
        assert_eq!(int_key(b"0"), Some(0));
        assert_eq!(int_key(b"07"), None);
        assert_eq!(int_key(b"-0"), None);
        assert_eq!(int_key(b"9223372036854775808"), None);
        assert_eq!(int_key(b"1.5"), None);
        assert_eq!(int_key(b""), None);
    }
}
