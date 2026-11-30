// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `Whp\Sqlc\prepare()`: sql-composer's templates beside PDO, under the feature `sqlc`.
//!
//! A host gives the plugin a directory of templates ([`compiled_in`]). Every template under it is
//! composed once, as the host starts, for the dialect of each driver whp-pdo is built with
//! (`postgres` for `pgsql`, `sqlite` for `sqlite`) and for every count of values each list it binds
//! takes by its `EXPECTING`, and kept for the process; a template that does not compose stops the
//! start. A page then names a template by its path under the directory, with its values by name:
//!
//! ```php
//! $st = Whp\Sqlc\prepare($pdo, 'sets/select_sets_by_themes.sqlc', ['min_year' => 2010, 'theme_ids' => [1, 52]]);
//! $st->execute();
//! $sets = $st->fetchAll(PDO::FETCH_CLASS, Brick\Set::class);
//! ```
//!
//! and is given the statement composed for the `PDO`'s driver and for that many values, prepared
//! on the `PDO`'s connection, each value bound by value in every place the statement gives its
//! name: a list's values in order, one place each. No request reads a file. A template whose own
//! `:dialect(…)` leaves out a driver's dialect is not composed for that driver.

pub use sql_composer;

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use sql_composer::parser::parse_template;
use sql_composer::source::{self, Flags};
use sql_composer::{Binding, ComposedSql, Dialect, Element, Error, Template, TemplateSource};
use whp::Refusal;
use whp::plugin::{
    Answer, Args, Call, Data, Function, Host, Key, Param, ReturnType, Scalar, Stop, Throw,
};

/// The drivers whp-pdo is built with, each with the dialect its templates are composed for.
const DRIVERS: &[(&str, Dialect)] = &[
    #[cfg(feature = "sqlite")]
    ("sqlite", Dialect::Sqlite),
    #[cfg(feature = "pgsql")]
    ("pgsql", Dialect::Postgres),
];

/// The templates composed at the start, kept for the process.
static KEPT: OnceLock<Kept> = OnceLock::new();

/// Every template under the directory, for each driver, by its path under the directory.
struct Kept {
    templates: HashMap<(&'static str, String), Standing>,
}

/// What composing a template for a driver made of it.
enum Standing {
    /// Its statements.
    Composed(Statements),
    /// A shape, its own slots open: composed only inside a template that fills them.
    Shape(Vec<String>),
    /// Written for these dialects, by its own `:dialect(…)`, and not for the driver's.
    WrittenFor(Vec<Dialect>),
}

/// A template's statements: one for each count of values of its lists.
struct Statements {
    /// Every name it binds, in the order the statement numbers them.
    names: Vec<String>,
    /// The names it binds to a list, each with the counts of values it takes.
    lists: Vec<List>,
    /// The statement for each count of values, the counts in the order of `lists`.
    by_count: HashMap<Vec<usize>, ComposedSql>,
}

/// A name bound to a list, and the fewest and most values it takes.
struct List {
    name: String,
    fewest: usize,
    most: usize,
}

/// Why the host could not start: a template under the directory that does not compose, and what
/// composing it met.
#[derive(Debug)]
pub struct Uncomposed {
    template: PathBuf,
    reason: String,
}

impl Uncomposed {
    fn new(template: &Path, reason: impl fmt::Display) -> Self {
        Uncomposed {
            template: template.to_path_buf(),
            reason: reason.to_string(),
        }
    }

    /// The template, or the directory where none is to blame.
    pub fn template(&self) -> &Path {
        &self.template
    }
}

impl fmt::Display for Uncomposed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.template.display(), self.reason)
    }
}

impl std::error::Error for Uncomposed {}

whp::extension! {
    /// The extension `whp_sqlc`: the function `Whp\Sqlc\prepare()`.
    pub(crate) struct Sqlc;
    name: "whp_sqlc",
    version: env!("CARGO_PKG_VERSION"),
    requires: ["PDO"],
    settings: [],
    constants: [],
    functions: [Function::new(
        "Whp\\Sqlc\\prepare",
        &[
            Param::object("pdo", "PDO"),
            Param::string("template"),
            Param::array("values").or(Scalar::EmptyArray),
        ],
        prepare,
    )
    .returns(ReturnType::real("PDOStatement"))],
    classes: [],
}

/// The host with `Whp\Sqlc\prepare()` compiled in, after PDO ([`crate::compiled_in`]), every
/// template under `dir` composed and kept: once a process.
///
/// ```no_run
/// fn main() -> std::process::ExitCode {
///     let host = whp_pdo::compiled_in(whp::plugin::Host::new());
///     match whp_pdo::sqlc::compiled_in(host, "sqlc") {
///         Ok(host) => whp_tokio::main(host),
///         Err(e) => {
///             eprintln!("{e}");
///             std::process::ExitCode::FAILURE
///         }
///     }
/// }
/// ```
///
/// # Errors
///
/// A template that does not compose for a driver it is written for, a slot left open that is
/// not the template's own, a list whose `EXPECTING` names no most, a directory that cannot be
/// read, or templates given a second time.
pub fn compiled_in(host: Host, dir: impl AsRef<Path>) -> Result<Host, Uncomposed> {
    let dir = dir.as_ref();
    let kept = compose(dir)?;
    KEPT.set(kept)
        .map_err(|_| Uncomposed::new(dir, "the templates were given once already"))?;
    Ok(host.with(Sqlc))
}

/// Every `.sqlc` file under `dir`, at any depth, by its path under `dir`, in order.
fn templates(dir: &Path) -> Result<Vec<(String, PathBuf)>, Uncomposed> {
    fn walk(dir: &Path, under: &str, out: &mut Vec<(String, PathBuf)>) -> Result<(), Uncomposed> {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .and_then(|rd| rd.map(|e| e.map(|e| e.path())).collect())
            .map_err(|e| Uncomposed::new(dir, e))?;
        entries.sort();
        for path in entries {
            let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            let rel = if under.is_empty() {
                name
            } else {
                format!("{under}/{name}")
            };
            if path.is_dir() {
                walk(&path, &rel, out)?;
            } else if path.extension().is_some_and(|x| x == "sqlc") {
                out.push((rel, path));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, "", &mut out)?;
    Ok(out)
}

/// Every template under `dir` composed for each driver.
fn compose(dir: &Path) -> Result<Kept, Uncomposed> {
    let mut kept = HashMap::new();
    for (name, path) in templates(dir)? {
        let text = std::fs::read_to_string(&path).map_err(|e| Uncomposed::new(&path, e))?;
        let parsed = parse_template(&text, TemplateSource::File(path.clone()))
            .map_err(|e| Uncomposed::new(&path, e))?;
        for &(driver, dialect) in DRIVERS {
            let standing = standing(dir, &path, &parsed, dialect)?;
            kept.insert((driver, name.clone()), standing);
        }
    }
    Ok(Kept { templates: kept })
}

/// What composing `parsed`, the template at `path`, for `dialect` makes of it.
fn standing(
    dir: &Path,
    path: &Path,
    parsed: &Template,
    dialect: Dialect,
) -> Result<Standing, Uncomposed> {
    if !parsed.dialects.is_empty() && !parsed.dialects.contains(&dialect) {
        return Ok(Standing::WrittenFor(parsed.dialects.clone()));
    }
    let composer =
        source::composer(dir, &Flags::new(dialect)).map_err(|e| Uncomposed::new(path, e))?;
    let one = match composer.compose(parsed) {
        Ok(c) => c,
        Err(Error::MissingSlot { name, template }) => {
            let own = open_slots(parsed);
            if own.is_empty() {
                return Err(Uncomposed::new(
                    path,
                    format!("leaves @{name} of {template} open"),
                ));
            }
            return Ok(Standing::Shape(own));
        }
        Err(e) => return Err(Uncomposed::new(path, e)),
    };
    let mut names: Vec<String> = Vec::new();
    for n in &one.bind_params {
        if !names.contains(n) {
            names.push(n.clone());
        }
    }
    let mut found = Vec::new();
    bindings(dir, parsed, &HashMap::new(), 0, &mut found);
    let mut lists = Vec::new();
    for name in &names {
        let of: Vec<&Binding> = found
            .iter()
            .filter(|b| &b.name == name && b.min_values.is_some())
            .collect();
        if of.is_empty() {
            continue;
        }
        let fewest = of.iter().filter_map(|b| b.min_values).max().unwrap_or(0) as usize;
        let Some(most) = of.iter().filter_map(|b| b.max_values).min() else {
            return Err(Uncomposed::new(
                path,
                format!(
                    "binding '{name}' expects at least {fewest} value(s) and names no most, so not every count of it can be composed"
                ),
            ));
        };
        lists.push(List {
            name: name.clone(),
            fewest,
            most: most as usize,
        });
    }
    let mut by_count = HashMap::new();
    for counts in every_count(&lists) {
        let mut values: BTreeMap<String, Vec<()>> =
            names.iter().map(|n| (n.clone(), vec![()])).collect();
        for (list, &n) in lists.iter().zip(&counts) {
            values.insert(list.name.clone(), vec![(); n]);
        }
        let composed = composer
            .compose_with_values(parsed, &values)
            .map_err(|e| Uncomposed::new(path, e))?;
        by_count.insert(counts, composed);
    }
    Ok(Standing::Composed(Statements {
        names,
        lists,
        by_count,
    }))
}

/// Every count of values of `lists` together: one for each list, each from its fewest to its most.
fn every_count(lists: &[List]) -> Vec<Vec<usize>> {
    let mut all = vec![Vec::new()];
    for list in lists {
        all = all
            .into_iter()
            .flat_map(|done| {
                (list.fewest..=list.most).map(move |n| {
                    let mut next = done.clone();
                    next.push(n);
                    next
                })
            })
            .collect();
    }
    all
}

/// The slots `template` leaves open itself, each once, in order.
fn open_slots(template: &Template) -> Vec<String> {
    let mut slots = Vec::new();
    for element in &template.elements {
        if let Element::Compose(c) = element
            && let sql_composer::ComposeTarget::Slot(name) = &c.target
            && !slots.contains(name)
        {
            slots.push(name.clone());
        }
    }
    slots
}

/// Every `:bind` `template` composes, through what it composes, its slots filled by `slots`,
/// added to `out`: what each says of the values it takes.
fn bindings(
    dir: &Path,
    template: &Template,
    slots: &HashMap<String, PathBuf>,
    depth: usize,
    out: &mut Vec<Binding>,
) {
    // A template that composed holds no cycle; the depth only bounds the walk.
    if depth > 64 {
        return;
    }
    let child = |path: &Path, slots: HashMap<String, PathBuf>, out: &mut Vec<Binding>| {
        let found = if path.exists() {
            path.to_path_buf()
        } else {
            dir.join(path)
        };
        if let Ok(text) = std::fs::read_to_string(&found)
            && let Ok(t) = parse_template(&text, TemplateSource::File(found))
        {
            bindings(dir, &t, &slots, depth + 1, out);
        }
    };
    for element in &template.elements {
        match element {
            Element::Bind(b) => out.push(b.clone()),
            Element::Compose(c) => {
                let path = match &c.target {
                    sql_composer::ComposeTarget::Slot(name) => match slots.get(name) {
                        Some(p) => p.clone(),
                        None => continue,
                    },
                    sql_composer::ComposeTarget::Path(p)
                    | sql_composer::ComposeTarget::Definition(p) => p.clone(),
                    _ => continue,
                };
                let filled = c
                    .slots
                    .iter()
                    .map(|s| (s.name.clone(), s.path.clone()))
                    .collect();
                child(&path, filled, out);
            }
            Element::Command(c) => {
                for source in &c.sources {
                    child(source, HashMap::new(), out);
                }
            }
            _ => {}
        }
    }
}

/// `Whp\Sqlc\prepare()`'s own message for argument `n`, named `param`.
fn value_error(n: usize, param: &str, message: impl fmt::Display) -> Stop {
    Throw::new(
        "ValueError",
        format!("Whp\\Sqlc\\prepare(): Argument #{n} (${param}) {message}"),
    )
    .into()
}

/// What a value given for a name is: one value, or a list's values, in order.
enum Value<'a> {
    One(&'a Data),
    List(Vec<&'a Data>),
}

/// `Whp\Sqlc\prepare(PDO $pdo, string $template, array $values = []): PDOStatement`.
fn prepare(args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
    let kept = KEPT.get().ok_or_else(|| {
        Stop::from(Refusal::at(
            "Whp\\Sqlc\\prepare() on a host given no templates",
            0,
        ))
    })?;
    let pdo = args
        .object(0)
        .ok_or_else(|| Stop::from(Refusal::at("Whp\\Sqlc\\prepare() given no PDO", 0)))?;
    let core = crate::pdo::core_of(pdo).ok_or_else(|| {
        Stop::from(Refusal::at(
            "Whp\\Sqlc\\prepare() given a PDO whose connection whp-pdo does not hold",
            0,
        ))
    })??;
    let driver = crate::pdo::driver_name(&core);
    let template = String::from_utf8_lossy(args.bytes(1)).into_owned();
    let not_composed = |why: String| {
        value_error(
            2,
            "template",
            format!("must name a template composed at the start, and {template} {why}"),
        )
    };
    let statements = match kept.templates.get(&(driver, template.clone())) {
        Some(Standing::Composed(s)) => s,
        Some(Standing::Shape(slots)) => {
            let open: Vec<String> = slots.iter().map(|s| format!("@{s}")).collect();
            return Err(not_composed(format!(
                "is a shape, {} open",
                open.join(", ")
            )));
        }
        Some(Standing::WrittenFor(dialects)) => {
            let names: Vec<&str> = dialects.iter().map(Dialect::name).collect();
            return Err(not_composed(format!(
                "is written for {}, and this PDO's driver is {driver}",
                names.join(", ")
            )));
        }
        None => return Err(not_composed("is none".to_string())),
    };
    let mut given: BTreeMap<&str, Value<'_>> = BTreeMap::new();
    for (key, value) in args.array(2) {
        let Key::Bytes(name) = key else {
            return Err(value_error(3, "values", "must give each value by its name"));
        };
        let name = String::from_utf8_lossy(name);
        let Some(name) = statements.names.iter().find(|n| **n == *name) else {
            return Err(value_error(
                3,
                "values",
                format!("gives a value for {name}, which {template} does not bind"),
            ));
        };
        let list = statements.lists.iter().find(|l| &l.name == name);
        let value = match (value, list) {
            (Data::Map(entries), Some(list)) => {
                let in_order = entries
                    .iter()
                    .enumerate()
                    .all(|(i, (k, _))| *k == Key::Int(i as i64));
                if !in_order {
                    return Err(value_error(
                        3,
                        "values",
                        format!("gives {name} an array that is not a list"),
                    ));
                }
                let n = entries.len();
                if n < list.fewest || n > list.most {
                    return Err(value_error(
                        3,
                        "values",
                        format!(
                            "gives {n} value(s) for {name}, and {template} takes {} to {}",
                            list.fewest, list.most
                        ),
                    ));
                }
                Value::List(entries.iter().map(|(_, v)| v).collect())
            }
            (Data::Map(_), None) => {
                return Err(value_error(
                    3,
                    "values",
                    format!("gives an array for {name}, which {template} binds to one value"),
                ));
            }
            (one, _) => Value::One(one),
        };
        given.insert(name, value);
    }
    if let Some(missing) = statements
        .names
        .iter()
        .find(|n| !given.contains_key(n.as_str()))
    {
        return Err(value_error(
            3,
            "values",
            format!("gives no value for {missing}, which {template} binds"),
        ));
    }
    let counts: Vec<usize> = statements
        .lists
        .iter()
        .map(|l| match &given[l.name.as_str()] {
            Value::One(_) => 1,
            Value::List(v) => v.len(),
        })
        .collect();
    let composed = statements.by_count.get(&counts).ok_or_else(|| {
        Stop::from(Refusal::at(
            "Whp\\Sqlc\\prepare() given a count of values no statement was composed for",
            0,
        ))
    })?;
    let mut used: HashMap<&str, usize> = HashMap::new();
    let mut values = Vec::with_capacity(composed.bind_params.len());
    for name in &composed.bind_params {
        let n = used.entry(name.as_str()).or_insert(0);
        let value = match &given[name.as_str()] {
            Value::One(v) => *v,
            Value::List(vs) => vs[*n % vs.len()],
        };
        *n += 1;
        let copy = value.copied().ok_or_else(|| {
            Stop::from(Refusal::at("an object bound to a statement's parameter", 0))
        })?;
        values.push(copy);
    }
    crate::pdo::prepare_placed(core, composed.sql.clone(), values)
}
