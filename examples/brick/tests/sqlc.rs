// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `Whp\Sqlc\prepare()` on `whp-brick`. What needs no server runs always, on templates of its own
//! and SQLite in memory: what stops the host's start, what the function prepares and binds, and
//! what it throws. What needs one runs only when asked by name with `--ignored`, against the
//! database `sqlc_brick` on 127.0.0.1:28818, user `kenny`, which it only reads: for each brick
//! template, the statement prepared for one value of each list is the committed composed file,
//! and for one to twenty values of a list it is what sql-composer composes for that many.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use whp_pdo::sqlc::sql_composer::Dialect;
use whp_pdo::sqlc::sql_composer::parser::parse_template_file;
use whp_pdo::sqlc::sql_composer::source::{self, Flags};

/// A directory of its own under the tests' scratch directory, each of its files written again by
/// each run.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("brick")
        .join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `whp-brick run` of `source`, written as a page in `dir`, with `templates` as its templates:
/// stdout, stderr and its status.
fn run(dir: &Path, templates: &Path, source: &str) -> (String, String, Option<i32>) {
    let page = dir.join("page.php");
    std::fs::write(&page, source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_whp-brick"))
        .arg("run")
        .arg(&page)
        .env("BRICK_SQLC_DIR", templates)
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (text(&out.stdout), text(&out.stderr), out.status.code())
}

/// A directory of templates, each by its path and text.
fn templates(dir: &Path, files: &[(&str, &str)]) -> PathBuf {
    let at = dir.join("sqlc");
    for (path, text) in files {
        let file = at.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    at
}

#[test]
fn a_template_that_does_not_compose_stops_the_start() {
    for (name, text, said) in [
        (
            "missing",
            "SELECT * FROM (:compose(gone.sqlc)) g",
            "template not found: gone.sqlc",
        ),
        (
            "unfilled",
            "SELECT * FROM (:compose(shape.sqlc)) s",
            "leaves @rows of ",
        ),
        (
            "endless",
            "SELECT x FROM t WHERE x IN (:bind(xs EXPECTING 2))",
            "binding 'xs' expects at least 2 value(s) and names no most",
        ),
    ] {
        let dir = scratch(name);
        let sqlc = templates(
            &dir,
            &[
                ("shape.sqlc", "SELECT * FROM (:compose(@rows)) r"),
                ("bad.sqlc", text),
            ],
        );
        let (out, err, status) = run(&dir, &sqlc, "<?php echo 'ran';");
        assert_eq!(status, Some(1), "{name}: {err}");
        assert_eq!(out, "", "{name}");
        let bad = sqlc.join("bad.sqlc");
        assert!(
            err.starts_with(&format!("whp-brick: {}: ", bad.display())),
            "{name}: {err}"
        );
        assert!(err.contains(said), "{name}: {err}");
    }
}

#[test]
fn prepare_binds_each_value_by_name_and_throws_for_what_it_does_not_take() {
    let dir = scratch("sqlite");
    let sqlc = templates(
        &dir,
        &[
            ("one.sqlc", "SELECT :bind(a) AS a, :bind(b) AS b"),
            ("twice.sqlc", "SELECT :bind(a) AS first, :bind(a) AS again"),
            (
                "lists/in.sqlc",
                "WITH v(x) AS (VALUES (1), (2), (3), (4)) SELECT x FROM v WHERE x IN (:bind(xs EXPECTING 1..3)) AND x > :bind(above) ORDER BY x",
            ),
            ("shape.sqlc", "SELECT * FROM (:compose(@rows)) r"),
            ("pg.sqlc", ":dialect(postgres)\nSELECT 1"),
        ],
    );
    let page = r#"<?php
$pdo = new PDO('sqlite::memory:');
function rows(PDOStatement $st): void
{
    $st->execute();
    foreach ($st->fetchAll(PDO::FETCH_NUM) as $row) {
        echo implode(',', $row), "\n";
    }
}
function tried(PDO $pdo, string $template, array $values): void
{
    try {
        Whp\Sqlc\prepare($pdo, $template, $values);
        echo "no throw\n";
    } catch (Throwable $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
rows(Whp\Sqlc\prepare($pdo, 'one.sqlc', ['b' => 'two', 'a' => 1]));
rows(Whp\Sqlc\prepare($pdo, 'twice.sqlc', ['a' => 'x']));
rows(Whp\Sqlc\prepare($pdo, 'lists/in.sqlc', ['xs' => [4, 1, 3], 'above' => 1]));
rows(Whp\Sqlc\prepare($pdo, 'lists/in.sqlc', ['above' => 0, 'xs' => 2]));
$st = Whp\Sqlc\prepare($pdo, 'lists/in.sqlc', ['xs' => [1, 2], 'above' => 0]);
echo $st->queryString, "\n";
echo get_class($st), "\n";
tried($pdo, 'nope.sqlc', []);
tried($pdo, 'shape.sqlc', []);
tried($pdo, 'pg.sqlc', []);
tried($pdo, 'one.sqlc', [1, 2]);
tried($pdo, 'one.sqlc', ['a' => 1, 'b' => 2, 'c' => 3]);
tried($pdo, 'one.sqlc', ['a' => 1]);
tried($pdo, 'one.sqlc', ['a' => [1], 'b' => 2]);
tried($pdo, 'lists/in.sqlc', ['xs' => [1, 2, 3, 4], 'above' => 0]);
tried($pdo, 'lists/in.sqlc', ['xs' => [], 'above' => 0]);
tried($pdo, 'lists/in.sqlc', ['xs' => ['k' => 1], 'above' => 0]);
try {
    Whp\Sqlc\prepare('sqlite::memory:', 'one.sqlc');
} catch (TypeError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
"#;
    let (out, err, status) = run(&dir, &sqlc, page);
    assert_eq!(status, Some(0), "{err}");
    let at = "Whp\\Sqlc\\prepare(): Argument";
    let expected = [
        "1,two".to_string(),
        "x,x".to_string(),
        "3".to_string(),
        "4".to_string(),
        "2".to_string(),
        "WITH v(x) AS (VALUES (1), (2), (3), (4)) SELECT x FROM v WHERE x IN (?2, ?3) AND x > ?1 ORDER BY x".to_string(),
        "PDOStatement".to_string(),
        format!("ValueError: {at} #2 ($template) must name a template composed at the start, and nope.sqlc is none"),
        format!("ValueError: {at} #2 ($template) must name a template composed at the start, and shape.sqlc is a shape, @rows open"),
        format!("ValueError: {at} #2 ($template) must name a template composed at the start, and pg.sqlc is written for postgres, and this PDO's driver is sqlite"),
        format!("ValueError: {at} #3 ($values) must give each value by its name"),
        format!("ValueError: {at} #3 ($values) gives a value for c, which one.sqlc does not bind"),
        format!("ValueError: {at} #3 ($values) gives no value for b, which one.sqlc binds"),
        format!("ValueError: {at} #3 ($values) gives an array for a, which one.sqlc binds to one value"),
        format!("ValueError: {at} #3 ($values) gives 4 value(s) for xs, and lists/in.sqlc takes 1 to 3"),
        format!("ValueError: {at} #3 ($values) gives 0 value(s) for xs, and lists/in.sqlc takes 1 to 3"),
        format!("ValueError: {at} #3 ($values) gives xs an array that is not a list"),
        format!("TypeError: {at} #1 ($pdo) must be of type PDO, string given"),
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), expected);
}

/// The brick templates, as the host reads them.
fn brick() -> PathBuf {
    whp_brick::templates()
}

/// What sql-composer composes `template` to for PostgreSQL, with `n` values of `list` where it
/// names one and one value of every other name.
fn composed(template: &str, list: Option<(&str, usize)>) -> String {
    let dir = brick();
    let parsed = parse_template_file(&dir.join(template)).unwrap();
    let composer = source::composer(&dir, &Flags::new(Dialect::Postgres)).unwrap();
    let one = composer.compose(&parsed).unwrap();
    let Some((name, n)) = list else {
        return one.sql;
    };
    let mut values: BTreeMap<String, Vec<()>> = one
        .bind_params
        .iter()
        .map(|p| (p.clone(), vec![()]))
        .collect();
    values.insert(name.to_string(), vec![(); n]);
    composer.compose_with_values(&parsed, &values).unwrap().sql
}

#[test]
#[ignore = "needs sqlc_brick on 127.0.0.1:28818"]
fn prepare_gives_the_statement_sql_composer_composes() {
    let mut calls = vec![
        (
            "sets/select_set_parts.sqlc",
            "['set_num' => '10182-1']".to_string(),
            None,
        ),
        (
            "parts/search_parts.sqlc",
            "['words' => 'technic beam', 'top' => 10]".to_string(),
            None,
        ),
    ];
    for n in 1..=20 {
        let ids: Vec<String> = (1..=n).map(|i| i.to_string()).collect();
        calls.push((
            "sets/select_sets_by_themes.sqlc",
            format!("['min_year' => 2010, 'theme_ids' => [{}]]", ids.join(", ")),
            Some(("theme_ids", n)),
        ));
    }
    let mut page = String::from(
        "<?php\n$pdo = new PDO('pgsql:host=127.0.0.1;port=28818;dbname=sqlc_brick', 'kenny');\n",
    );
    for (template, values, _) in &calls {
        page.push_str(&format!(
            "echo Whp\\Sqlc\\prepare($pdo, '{template}', {values})->queryString, \"\\0\";\n"
        ));
    }
    let dir = scratch("statements");
    let (out, err, status) = run(&dir, &brick(), &page);
    assert_eq!(status, Some(0), "{err}");
    let prepared: Vec<&str> = out.split('\0').collect();
    assert_eq!(prepared.len(), calls.len() + 1, "{out}");
    let committed = Path::new(env!("CARGO_MANIFEST_DIR")).join("composed");
    for (i, (template, values, list)) in calls.iter().enumerate() {
        let file = committed.join(source::composed_file(Path::new(template)));
        if list.is_none_or(|(_, n)| n == 1) {
            let sql = std::fs::read_to_string(&file).unwrap();
            assert_eq!(
                prepared[i],
                sql,
                "{template} {values}: the committed {}",
                file.display()
            );
        }
        assert_eq!(
            prepared[i],
            composed(template, *list),
            "{template} {values}: sql-composer's"
        );
    }
}
