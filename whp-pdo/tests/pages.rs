// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Every PDO page gives on `whp-pdo-host` the bytes PHP's own binary gives, as `pages/<page>.out`
//! holds them, but where the SQLite whp-pdo is built with answers otherwise than the oracle's:
//! each such case is named in [`MASKS`], found on both sides, and only then masked.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The PDO pages.
fn pages() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("pages")
}

/// The directory the oracle ran the pages from.
const ORACLE_DIR: &str = "/w";

/// The pages a throwable no one caught ends, with PHP's status.
const UNCAUGHT: &[&str] = &["uncaught"];

/// A case where the SQLite whp-pdo is built with (sqlx's bundled one) answers otherwise than the
/// oracle's (Debian's 3.46.1): its name, its page, the oracle's text and whp's.
struct Mask {
    name: &'static str,
    page: &'static str,
    oracle: &'static str,
    whp: &'static str,
}

const MASKS: &[Mask] = &[
    Mask {
        name: "the engine's version, ATTR_SERVER_VERSION",
        page: "attrs",
        oracle: "ATTR_SERVER_VERSION           '3.46.1'",
        whp: "ATTR_SERVER_VERSION           '3.54.1'",
    },
    Mask {
        name: "the engine's version, ATTR_CLIENT_VERSION",
        page: "attrs",
        oracle: "ATTR_CLIENT_VERSION           '3.46.1'",
        whp: "ATTR_CLIENT_VERSION           '3.54.1'",
    },
    Mask {
        name: "the engine's version, sqlite_version()",
        page: "attrs",
        oracle: "sqlite_version(): 3.46.1",
        whp: "sqlite_version(): 3.54.1",
    },
    Mask {
        name: "a real's text: fifteen digits in 3.46.1, the shortest that reads back in the bundled",
        page: "stringify",
        oracle: "string(3) \"0.3\"",
        whp: "string(19) \"0.30000000000000004\"",
    },
    Mask {
        name: "a real's text, through ||",
        page: "values",
        oracle: "(0.1 + 0.2) || ''                  string(3) \"0.3\"",
        whp: "(0.1 + 0.2) || ''                  string(19) \"0.30000000000000004\"",
    },
    Mask {
        name: "a real's text, through cast",
        page: "values",
        oracle: "cast(0.1 + 0.2 as text)            string(3) \"0.3\"",
        whp: "cast(0.1 + 0.2 as text)            string(19) \"0.30000000000000004\"",
    },
    Mask {
        name: "printf's %!.20g",
        page: "values",
        oracle: "string(20) \"0.100000000000000005\"",
        whp: "string(21) \"0.1000000000000000056\"",
    },
    Mask {
        name: "the math functions, which the bundled SQLite is built without: sqrt",
        page: "values",
        oracle: "sqrt(2)                            float(1.4142135623730951)",
        whp: "sqrt(2)                            PDOException: SQLSTATE[HY000]: General error: 1 no such function: sqrt",
    },
    Mask {
        name: "the math functions: pow",
        page: "values",
        oracle: "pow(2, 0.5)                        float(1.4142135623730951)",
        whp: "pow(2, 0.5)                        PDOException: SQLSTATE[HY000]: General error: 1 no such function: pow",
    },
    Mask {
        name: "the math functions: pi",
        page: "values",
        oracle: "pi()                               float(3.141592653589793)",
        whp: "pi()                               PDOException: SQLSTATE[HY000]: General error: 1 no such function: pi",
    },
];

/// What `whp-pdo-host run <page>` writes, run from the pages' directory, the directory named as
/// the oracle named it: stdout, stderr and its status.
fn run(page: &str) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_whp-pdo-host"))
        .arg("run")
        .arg(page)
        .current_dir(pages())
        .output()
        .unwrap();
    let dir = pages().canonicalize().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).replace(&*dir.to_string_lossy(), ORACLE_DIR);
    (
        stdout,
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// The pages' outputs are the stock oracle's, which has no `pdo_pgsql`: built with the feature
/// `pgsql`, the host lists a driver the oracle lacks and opens what the oracle cannot, so the
/// pages are checked on a build without it.
#[test]
fn every_pdo_page_gives_php_s_bytes_but_its_named_masks() {
    if cfg!(feature = "pgsql") {
        return;
    }
    let mut names: Vec<String> = std::fs::read_dir(pages())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter_map(|n| n.strip_suffix(".php").map(str::to_string))
        .collect();
    names.sort();
    assert!(names.len() >= 12, "the pages: {names:?}");
    // A page staged before the oracle wrote its output is named once the others have run.
    let mut awaiting = Vec::new();
    for name in names {
        let Ok(stored) = std::fs::read(pages().join(format!("{name}.out"))) else {
            awaiting.push(name);
            continue;
        };
        let want = String::from_utf8_lossy(&stored).into_owned();
        let (mut got, err, status) = run(&format!("{name}.php"));
        for m in MASKS.iter().filter(|m| m.page == name) {
            assert!(
                want.contains(m.oracle),
                "{name}: the mask {} is not on the oracle's side",
                m.name
            );
            assert!(
                got.contains(m.whp),
                "{name}: the mask {} is not on whp's side",
                m.name
            );
            got = got.replace(m.whp, m.oracle);
        }
        assert_eq!(got, want, "{name}: {err}");
        let expected = if UNCAUGHT.contains(&name.as_str()) {
            255
        } else {
            0
        };
        assert_eq!(status, Some(expected), "{name}: {err}");
    }
    assert!(awaiting.is_empty(), "pages awaiting .out: {awaiting:?}");
}

#[cfg(feature = "count")]
mod audit;

/// Built with whp's `count`: every holder of every PDO page is counted exactly after each of its
/// instructions, and each page still gives the bytes and the status it gives run, but on a build
/// with `pgsql`, whose drivers the oracle's are not.
#[cfg(feature = "count")]
#[test]
fn every_holder_count_is_exact_on_every_pdo_page() {
    let audited = audit::Audited::new(&pages());
    let dir = pages().canonicalize().unwrap();
    let mut names: Vec<String> = std::fs::read_dir(pages())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter_map(|n| n.strip_suffix(".php").map(str::to_string))
        .collect();
    names.sort();
    let mut wrong = Vec::new();
    for name in &names {
        let source = std::fs::read(pages().join(format!("{name}.php"))).unwrap();
        let ran = match audited.run(&format!("{name}.php"), &source) {
            Ok(ran) => ran,
            Err(why) => {
                wrong.push(format!("{name}: {why}"));
                continue;
            }
        };
        if cfg!(feature = "pgsql") {
            continue;
        }
        let want =
            String::from_utf8_lossy(&std::fs::read(pages().join(format!("{name}.out"))).unwrap())
                .into_owned();
        let mut got =
            String::from_utf8_lossy(&ran.stdout).replace(&*dir.to_string_lossy(), ORACLE_DIR);
        for m in MASKS.iter().filter(|m| m.page == name) {
            got = got.replace(m.whp, m.oracle);
        }
        let expected = if UNCAUGHT.contains(&name.as_str()) {
            255
        } else {
            0
        };
        if got != want || ran.status != expected {
            wrong.push(format!(
                "{name}: not its bytes or its status ({}): {}",
                ran.status, ran.stderr
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} pages:\n{}",
        wrong.len(),
        names.len(),
        wrong.join("\n")
    );
}

/// A page whp-pdo refuses, run from a page of its own: refused by name, naming `what`.
fn refused(source: &str, what: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("refused");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("page.php");
    std::fs::write(&file, source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_whp-pdo-host"))
        .arg("run")
        .arg(&file)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{source}: {err}");
    assert!(err.contains(what), "{source}: {err}");
}

#[test]
fn what_pdo_s_core_does_not_run_is_refused_by_name() {
    let open = "<?php $p = new PDO('sqlite::memory:');";
    refused(
        "<?php $p = new PDO('sqlite:file:foo?mode=memory&cache=shared');",
        "shared-cache mode",
    );
    refused(
        "<?php $p = PDO::connect('sqlite:file:foo?cache=%73hared&mode=memory');",
        "shared-cache mode",
    );
    refused(
        &format!("{open} $p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_WARNING);"),
        "ERRMODE_WARNING",
    );
    refused(
        &format!("{open} $p->setAttribute(PDO::ATTR_PERSISTENT, true);"),
        "ATTR_PERSISTENT",
    );
    refused(
        "<?php new PDO('sqlite::memory:', null, null, [PDO::ATTR_PERSISTENT => true]);",
        "ATTR_PERSISTENT",
    );
    refused(
        "<?php $p = new Pdo\\Sqlite('sqlite::memory:'); $p->createFunction('f', 'strlen');",
        "Pdo\\Sqlite::createFunction()",
    );
    refused(
        &format!("{open} $p->sqliteCreateFunction('f', 'strlen');"),
        "deprecated",
    );
    refused(
        &format!("{open} var_dump(PDO::SQLITE_DETERMINISTIC);"),
        "deprecated",
    );
    refused(
        &format!("{open} $p->query('select 1, 2')->fetch(PDO::FETCH_KEY_PAIR);"),
        "PDO::FETCH_KEY_PAIR fetching one row",
    );
    refused(
        &format!(
            "{open} $s = $p->query('select 1, 2'); $s->setFetchMode(PDO::FETCH_KEY_PAIR); foreach ($s as $r) {{}}"
        ),
        "PDO::FETCH_KEY_PAIR fetching one row",
    );
    let lazy = format!("{open} $r = $p->query('select 1 as a')->fetch(PDO::FETCH_LAZY);");
    refused(
        &format!("{lazy} $x = &$r->a;"),
        "a member of a PDORow reached as a place",
    );
    refused(
        &format!("{lazy} $x = &$r['a'];"),
        "a member of a PDORow reached as a place",
    );
    refused(
        &format!("{lazy} function f(&$v) {{}} f($r->a);"),
        "a member of a PDORow reached as a place",
    );
    refused(
        &format!("{lazy} $r->a->b = 1;"),
        "a member of a PDORow reached as a place",
    );
    refused(
        &format!("{lazy} $r['a'][] = 1;"),
        "a member of a PDORow reached as a place",
    );
    refused(
        &format!("{lazy} $r['a']++;"),
        "++ or -- on an offset of an object whose class answers for its members",
    );
    refused(
        &format!("{lazy} var_dump($r[[]]);"),
        "an array as an offset of a PDORow",
    );
    refused(
        &format!("{lazy} var_dump($r[NAN]);"),
        "a NAN offset of a PDORow",
    );
    refused(
        &format!("{lazy} var_dump($r->{{\"\\0a\"}});"),
        "a property name starting with NUL",
    );
    refused(
        &format!(
            "{open} $q = $p->prepare('select ? as a'); $q->execute([1]); $r = $q->fetch(PDO::FETCH_LAZY); try {{ $q->execute([1, 2]); }} catch (PDOException $e) {{}} var_dump($r->a);"
        ),
        "a PDORow read once its statement's execute() has failed",
    );
    refused(
        &format!(
            "{open} $p->query(\"select 2, 'a' union all select 1, 'b' union all select 2, 'c'\")->fetchAll(PDO::FETCH_FUNC | PDO::FETCH_GROUP, 'strlen');"
        ),
        "PDO::FETCH_FUNC's calls of rows gathered by PDO::FETCH_GROUP",
    );
    refused(
        &format!(
            "{open} $p->query('select 1')->fetchAll(PDO::FETCH_CLASS | PDO::FETCH_SERIALIZE, 'stdClass');"
        ),
        "PDO::FETCH_SERIALIZE",
    );
    refused(
        &format!("{open} $p->query('select 1, 2')->fetchAll(PDO::FETCH_GROUP | PDO::FETCH_BOUND);"),
        "PDO::FETCH_BOUND gathered by a key",
    );
    refused(
        &format!(
            "{open} $p->query(\"select 1, 'a' union all select 2, 'b' union all select 1, 'c'\")->fetchAll(PDO::FETCH_GROUP | PDO::FETCH_OBJ);"
        ),
        "in another order than PHP makes them",
    );
    refused(
        &format!("{open} $p->query('select 1 as a', PDO::FETCH_INTO, new stdClass);"),
        "PDO::query() given PDO::FETCH_INTO",
    );
    refused(
        &format!(
            "{open} class R {{ private $a; }} $s = $p->query('select 1 as a'); $s->setFetchMode(PDO::FETCH_INTO, new R); $s->fetch();"
        ),
        "out of reach of the code that writes it",
    );
    refused(
        &format!(
            "{open} class S extends PDOStatement {{ protected function __construct() {{}} }} $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['S', ['a' => 1]]);"
        ),
        "given by name",
    );
    refused(
        &format!(
            "{open} class D extends PDOStatement {{ protected function __construct() {{}} function __destruct() {{}} }} $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['D']); try {{ $p->query('select abs(-9223372036854775808)'); }} catch (PDOException $e) {{}} $p->query('select 1');"
        ),
        "whose destructor PHP runs at once",
    );
    refused(
        &format!(
            "{open} $s = $p->query('select 1 union all select abs(-9223372036854775808)'); $s->fetch(); try {{ $s->fetch(); }} catch (PDOException $e) {{}} $s->fetch();"
        ),
        "a fetch after the engine refused a row",
    );
    refused(
        &format!("{open} $s = $p->prepare('select 1'); $s->bindColumn(1, $v, PDO::PARAM_LOB);"),
        "PDO::PARAM_LOB",
    );
    refused(
        &format!("{open} $s = $p->prepare('select ?'); $s->bindValue(1, [1]);"),
        "an array bound",
    );
    refused(
        &format!("{open} $s = $p->prepare('select ?'); $s->bindValue(1, new stdClass);"),
        "an object bound",
    );
    refused(
        &format!(
            "{open} $s = $p->prepare('select ?'); $s->bindValue(1, 1e30, PDO::PARAM_INT); $s->execute();"
        ),
        "a float an int does not hold",
    );
    refused(
        &format!(
            "{open} $s = $p->query('select 1'); $s->getAttribute(Pdo\\Sqlite::ATTR_READONLY_STATEMENT);"
        ),
        "ATTR_READONLY_STATEMENT",
    );
    refused(
        &format!(
            "{open} $s = $p->prepare('select 1'); $s->setAttribute(Pdo\\Sqlite::ATTR_EXPLAIN_STATEMENT, 1); $s->execute();"
        ),
        "ATTR_EXPLAIN_STATEMENT",
    );
    refused(
        &format!("{open} $s = $p->query('select 1'); $s->getColumnMeta(1);"),
        "a column past the last",
    );
    refused(
        &format!("{open} foreach ($p->prepare('select 1') as $r) {{}}"),
        "iterated before it ran",
    );
    refused(
        &format!(
            "{open} $s = $p->query('select 1'); $s->bindColumn(3, $x); iterator_to_array($s);"
        ),
        "inside a built-in's walk over a plugin's class that iterates, whose trace whp does not give",
    );
    refused(
        &format!("{open} var_dump($p == new PDO('sqlite::memory:'));"),
        "a comparison of objects of a plugin's class",
    );
    refused(
        &format!(
            "{open} $p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT); $p->getAttribute(PDO::ATTR_AUTOCOMMIT);"
        ),
        "a warning",
    );
}
