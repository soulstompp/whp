// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `pdo_pgsql` on `whp-pdo-host`. What needs no server runs always: the drivers listed and the
//! DSNs refused before any connection. What needs one runs only when asked by name with
//! `--ignored`, against PostgreSQL on 127.0.0.1:28818, user `kenny`, database `whp_pdo`, made
//! before the run: every page of `pages-pgsql/` served gives the bytes PHP's own binary gives, as
//! `pages-pgsql/<page>.out` holds them, but where whp-pdo goes sqlx's way and PHP's driver goes
//! libpq's, or where the two are built otherwise: each such case is named in [`MASKS`], found on
//! both sides, and only then masked. What whp-pdo does not run on PostgreSQL is refused by name.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The one database `whp_pdo` every test with a server shares: the pages make and drop the same
/// schemas and tables in it, so these tests hold it one at a time, whatever the test threads.
static WHP_PDO: Mutex<()> = Mutex::new(());

/// `whp_pdo`, held until the guard goes, a test that failed holding it letting it go as well.
fn whp_pdo() -> MutexGuard<'static, ()> {
    WHP_PDO
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn host() -> &'static str {
    env!("CARGO_BIN_EXE_whp-pdo-host")
}

/// A page whp-pdo-host runs as `whp run`, from a page of its own: stdout, stderr and its status.
fn run(name: &str, source: &str) -> (String, String, Option<i32>) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pgsql-run");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}.php"));
    std::fs::write(&file, source).unwrap();
    let out = Command::new(host()).arg("run").arg(&file).output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (text(&out.stdout), text(&out.stderr), out.status.code())
}

/// A case where whp-pdo on PostgreSQL answers otherwise than PHP's `pdo_pgsql`, by going sqlx's
/// way or by what it is built with: its name, its page, the image's text and whp's.
struct Mask {
    name: &'static str,
    page: &'static str,
    oracle: &'static str,
    whp: &'static str,
}

const MASKS: &[Mask] = &[
    Mask {
        name: "the client's version: libpq's on the image, sqlx-postgres's in whp",
        page: "attrs",
        oracle: "ATTR_CLIENT_VERSION           '17.12'",
        whp: "ATTR_CLIENT_VERSION           '0.9.1'",
    },
    Mask {
        name: "the drivers listed: the image is built with pdo_mysql, which whp-pdo gets in 12d",
        page: "opening",
        oracle: "array(3) {\n  [0]=>\n  string(6) \"sqlite\"\n  [1]=>\n  string(5) \"mysql\"\n  [2]=>\n  string(5) \"pgsql\"\n}",
        whp: "array(2) {\n  [0]=>\n  string(6) \"sqlite\"\n  [1]=>\n  string(5) \"pgsql\"\n}",
    },
    Mask {
        name: "the session's TimeZone: the server's own on the image, sqlx's UTC in whp",
        page: "dsn",
        oracle: "tz='Europe/Lisbon' | sp='\"$user\", public'",
        whp: "tz='UTC' | sp='\"$user\", public'",
    },
    Mask {
        name: "the session's TimeZone: the server's own on the image, sqlx's UTC in whp",
        page: "types_time",
        oracle: "string(13) \"Europe/Lisbon\"",
        whp: "string(3) \"UTC\"",
    },
    Mask {
        name: "a timestamptz in the session's TimeZone: Lisbon's summer on the image, sqlx's UTC in whp",
        page: "types_time",
        oracle: "\"2026-07-02 13:00:00+01\"",
        whp: "\"2026-07-02 12:00:00+00\"",
    },
    Mask {
        name: "a timestamptz from another zone in the session's TimeZone: Lisbon's summer on the image, sqlx's UTC in whp",
        page: "types_time",
        oracle: "\"2026-07-02 11:00:00+01\"",
        whp: "\"2026-07-02 10:00:00+00\"",
    },
    Mask {
        name: "a timestamptz in the session's TimeZone reset: Lisbon's summer on the image, sqlx's UTC in whp",
        page: "types_time",
        oracle: "\"2026-07-03 13:00:00+01\"",
        whp: "\"2026-07-03 12:00:00+00\"",
    },
    Mask {
        name: "the statements the server holds: PHP's driver lets one go as its PDOStatement dies, sqlx keeps it prepared",
        page: "placeholders",
        oracle: "after unset: 1",
        whp: "after unset: 2",
    },
    Mask {
        name: "a PDO's session past its death: PHP's ends, whp's pool keeps the connection, reset",
        page: "txsql",
        oracle: "the session is gone                         0 | in=false",
        whp: "the session is gone                         1 | in=false",
    },
];

#[test]
fn pdo_drivers_lists_pgsql_beside_sqlite() {
    let (out, err, status) = run(
        "drivers",
        "<?php echo implode(',', pdo_drivers()), ' ', implode(',', PDO::getAvailableDrivers()), ' ', \
         phpversion('pdo_pgsql'), ' ', var_export(extension_loaded('pdo_pgsql'), true), ' ', get_parent_class('Pdo\\Pgsql');",
    );
    assert_eq!(status, Some(0), "{err}");
    assert_eq!(out, "sqlite,pgsql sqlite,pgsql 8.5.13 true PDO");
}

#[test]
fn a_dsn_whp_pdo_does_not_read_is_refused_before_any_connection() {
    let at = "host=127.0.0.1;port=28818;dbname=whp_pdo";
    for (dsn, user, what) in [
        (
            format!("{at};sslmode=require"),
            "'kenny'",
            "sslmode=require, which needs TLS",
        ),
        (
            format!("{at};sslmode=prefer"),
            "'kenny'",
            "sslmode=prefer, which needs TLS",
        ),
        (
            format!("{at};connect_timeout=5"),
            "'kenny'",
            "the pgsql DSN key connect_timeout",
        ),
        (
            format!("{at};options='-x'"),
            "'kenny'",
            "other than -c name=value settings",
        ),
        (
            "port=28818;dbname=whp_pdo".to_string(),
            "'kenny'",
            "a pgsql DSN with no host",
        ),
        (
            "host=/run/postgresql;dbname=whp_pdo".to_string(),
            "'kenny'",
            "a socket's directory",
        ),
        (at.to_string(), "null", "a pgsql connection with no user"),
    ] {
        let source = format!("<?php new PDO(\"pgsql:{dsn}\", {user});");
        let (_, err, status) = run("dsn", &source);
        assert_eq!(status, Some(3), "{source}: {err}");
        assert!(err.contains(what), "{source}: {err}");
    }
}

/// `whp-pdo-host serve` over `dir` on `port`, its stderr written to `log`, killed when dropped.
struct Served {
    child: Child,
    port: u16,
    log: PathBuf,
}

impl Served {
    fn start(dir: &Path, port: u16, name: &str) -> Served {
        let log = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.log"));
        let child = Command::new(host())
            .arg("serve")
            .arg(dir)
            .arg("--addr")
            .arg(format!("127.0.0.1:{port}"))
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(&log).unwrap())
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(10);
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(
                Instant::now() < until,
                "whp-pdo-host serve did not start on {port}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        Served { child, port, log }
    }

    /// The body `page` gives, or `None` where its response broke.
    fn get(&self, page: &str) -> Option<Vec<u8>> {
        let mut s = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        write!(
            s,
            "GET /{page} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut raw = Vec::new();
        s.read_to_end(&mut raw).ok()?;
        let at = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
        let head = String::from_utf8_lossy(&raw[..at]).to_ascii_lowercase();
        let mut body = &raw[at + 4..];
        if !head.contains("transfer-encoding: chunked") {
            return Some(body.to_vec());
        }
        let mut out = Vec::new();
        loop {
            let end = body.windows(2).position(|w| w == b"\r\n")?;
            let n =
                usize::from_str_radix(std::str::from_utf8(&body[..end]).ok()?.trim(), 16).ok()?;
            if n == 0 {
                return Some(out);
            }
            out.extend_from_slice(body.get(end + 2..end + 2 + n)?);
            body = body.get(end + 2 + n + 2..)?;
        }
    }

    /// What the server wrote to stderr so far.
    fn log(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap_or_default()
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `bytes` with every `from` written as `to`.
fn replaced(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(from) {
            out.extend_from_slice(to);
            i += from.len();
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

/// Whether `part` is somewhere in `bytes`.
fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|w| w == part)
}

/// The directory the image ran the pages from.
const ORACLE_DIR: &str = "/w";

/// The pages a throwable no one caught ends, with PHP's status 255: compared under `run` only,
/// since under `serve` PHP and whp give the error's HTML form, which the image's command line
/// does not.
const UNCAUGHT: &[&str] = &["uncaught"];

/// The pgsql pages, by name.
fn pgsql_pages() -> (PathBuf, Vec<String>) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("pages-pgsql");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter_map(|n| n.strip_suffix(".php").map(str::to_string))
        .collect();
    names.sort();
    assert!(names.len() >= 30, "the pages: {names:?}");
    (dir, names)
}

/// What whp gave for `name`, its masks put back to the image's text, each found on both sides
/// first.
fn masked(name: &str, want: &[u8], mut got: Vec<u8>) -> Vec<u8> {
    for m in MASKS.iter().filter(|m| m.page == name) {
        assert!(
            holds(want, m.oracle.as_bytes()),
            "{name}: the mask {} is not on the image's side",
            m.name
        );
        assert!(
            holds(&got, m.whp.as_bytes()),
            "{name}: the mask {} is not on whp's side",
            m.name
        );
        got = replaced(&got, m.whp.as_bytes(), m.oracle.as_bytes());
    }
    got
}

/// The pages share one database, so they are run one at a time: served, then run.
#[test]
#[ignore = "needs PostgreSQL 18.6 on 127.0.0.1:28818, user kenny, database whp_pdo"]
fn every_pgsql_page_served_and_run_gives_php_s_bytes_but_its_named_masks() {
    let _whp_pdo = whp_pdo();
    served_pages();
    run_pages();
}

/// Every page but those [`UNCAUGHT`] ends, served.
fn served_pages() {
    let (dir, names) = pgsql_pages();
    let served = Served::start(&dir, 18384, "pgsql-pages");
    for name in names.iter().filter(|n| !UNCAUGHT.contains(&n.as_str())) {
        let want = std::fs::read(dir.join(format!("{name}.out"))).unwrap();
        let got = masked(
            name,
            &want,
            served.get(&format!("{name}.php")).unwrap_or_default(),
        );
        assert_eq!(
            String::from_utf8_lossy(&got),
            String::from_utf8_lossy(&want),
            "{name}: {}",
            served.log()
        );
    }
}

/// Every page run as `whp run`, from the pages' directory, the directory named as the image
/// named it: its bytes and its status.
fn run_pages() {
    let (dir, names) = pgsql_pages();
    let canonical = dir.canonicalize().unwrap();
    for name in names {
        let want = std::fs::read(dir.join(format!("{name}.out"))).unwrap();
        let out = Command::new(host())
            .arg("run")
            .arg(format!("{name}.php"))
            .current_dir(&dir)
            .output()
            .unwrap();
        let got = replaced(
            &out.stdout,
            canonical.to_string_lossy().as_bytes(),
            ORACLE_DIR.as_bytes(),
        );
        let got = masked(&name, &want, got);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            String::from_utf8_lossy(&got),
            String::from_utf8_lossy(&want),
            "{name}: {err}"
        );
        let expected = if UNCAUGHT.contains(&name.as_str()) {
            255
        } else {
            0
        };
        assert_eq!(out.status.code(), Some(expected), "{name}: {err}");
    }
}

#[test]
#[ignore = "needs PostgreSQL 18.6 on 127.0.0.1:28818, user kenny, database whp_pdo"]
fn what_whp_pdo_does_not_run_on_postgresql_is_refused_by_name() {
    let _whp_pdo = whp_pdo();
    let dsn = "pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo";
    let open = format!("<?php $p = new PDO('{dsn}', 'kenny');");
    let cases = [
        (
            format!("{open} $p->query('select 1::bytea')->fetch();"),
            "a PostgreSQL bytea value, which PHP gives as a stream",
        ),
        (
            format!("{open} $p->query('select 1::regclass')->fetch();"),
            "a PostgreSQL column of type regclass",
        ),
        (
            format!("{open} $p->query('select row(1, 2)')->fetch();"),
            "a PostgreSQL column of type record",
        ),
        (
            format!(
                "{open} $p->exec(\"set TimeZone = 'America/New_York'\"); $p->query('select now()')->fetch();"
            ),
            "under the session's TimeZone America/New_York, whose rules whp does not hold",
        ),
        (
            format!(
                "{open} $p->exec(\"set DateStyle = 'German'\"); $p->query('select current_date')->fetch();"
            ),
            "under the session's DateStyle German",
        ),
        (
            format!(
                "{open} $p->exec(\"set IntervalStyle = 'iso_8601'\"); $p->query(\"select '1 day'::interval\")->fetch();"
            ),
            "under the session's IntervalStyle iso_8601",
        ),
        (
            format!(
                "{open} $p->exec(\"set lc_monetary = 'en_US.UTF-8'\"); $p->query('select 1::money')->fetch();"
            ),
            "a PostgreSQL money value under lc_monetary",
        ),
        (
            format!(
                "{open} $s = $p->query('select 1.5::numeric(4,1) as n'); $s->getColumnMeta(0);"
            ),
            "whose modifier sqlx does not give",
        ),
        (
            format!(
                "{open} $p->setAttribute(PDO::ATTR_EMULATE_PREPARES, true); $p->prepare('select 1');"
            ),
            "under PDO::ATTR_EMULATE_PREPARES",
        ),
        (
            format!(
                "{open} $p->setAttribute(Pdo\\Pgsql::ATTR_DISABLE_PREPARES, true); $p->query('select 1');"
            ),
            "under Pdo\\Pgsql::ATTR_DISABLE_PREPARES",
        ),
        (
            format!("<?php new PDO('{dsn}', 'kenny', null, [PDO::ATTR_PERSISTENT => true]);"),
            "PDO::ATTR_PERSISTENT, a connection kept past its request",
        ),
        (
            format!(
                "{open} $p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true); $p->query(\"select 'NaN'::float8\")->fetch();"
            ),
            "a NAN fetched under PDO::ATTR_STRINGIFY_FETCHES",
        ),
        (
            format!(
                "{open} $p->exec(\"do \\$\\$ begin raise exception 'x' using errcode = 'QQ001'; end \\$\\$\");"
            ),
            "PDO's text for the SQLSTATE QQ001",
        ),
        (
            format!(
                "{open} $p->exec(\"do \\$\\$ begin perform nosuch from pg_class; end \\$\\$\");"
            ),
            "whose QUERY line libpq writes",
        ),
        (
            format!("{open} $p->exec(\"select '日本' x y\");"),
            "whose width on a screen whp does not count",
        ),
        (
            format!(
                "{open} $p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT); $s = $p->prepare('select ?'); $s->execute([1, 2]);"
            ),
            "a warning, which whp does not print until its warnings",
        ),
        (
            format!("<?php (new Pdo\\Pgsql('{dsn}', 'kenny'))->getPid();"),
            "Pdo\\Pgsql::getPid(), a driver's own method",
        ),
        (format!("{open} $p->pgsqlGetPid();"), "deprecated"),
        (
            format!("<?php new PDO('{dsn}', 'kenny', 'a'); new PDO('{dsn}', 'kenny', 'b');"),
            "a PDO naming a pooled DSN and user with another password",
        ),
        (
            format!("{open} $p->prepare('select 1', [PDO::ATTR_CURSOR => PDO::CURSOR_SCROLL]);"),
            "a scrollable PDO::ATTR_CURSOR on PostgreSQL",
        ),
        (
            format!("{open} $p->prepare('select 1', [Pdo\\Pgsql::ATTR_DISABLE_PREPARES => true]);"),
            "PDO::prepare()'s options on PostgreSQL but PDO::ATTR_STATEMENT_CLASS",
        ),
    ];
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pgsql-refused");
    std::fs::create_dir_all(&dir).unwrap();
    for (i, (source, _)) in cases.iter().enumerate() {
        std::fs::write(dir.join(format!("r{i}.php")), source).unwrap();
    }
    let served = Served::start(&dir, 18385, "pgsql-refused");
    for (i, (source, what)) in cases.iter().enumerate() {
        let before = served.log().len();
        assert_eq!(
            served.get(&format!("r{i}.php")),
            None,
            "{source}: its response did not break"
        );
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let log = served.log();
            let new = &log[before..];
            if new.contains("whp refuses") {
                assert!(new.contains(what), "{source}: {new}");
                break;
            }
            assert!(Instant::now() < until, "{source}: no refusal in {new}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[cfg(feature = "count")]
mod audit;

/// Built with whp's `count`: every holder of every pgsql page is counted exactly after each of
/// its instructions, and each page still gives its bytes and its status run.
#[cfg(feature = "count")]
#[test]
#[ignore = "needs PostgreSQL 18.6 on 127.0.0.1:28818, user kenny, database whp_pdo"]
fn every_holder_count_is_exact_on_every_pgsql_page() {
    let _whp_pdo = whp_pdo();
    let (dir, names) = pgsql_pages();
    let canonical = dir.canonicalize().unwrap();
    let audited = audit::Audited::new(&dir);
    let mut wrong = Vec::new();
    for name in &names {
        let source = std::fs::read(dir.join(format!("{name}.php"))).unwrap();
        let ran = match audited.run(&format!("{name}.php"), &source) {
            Ok(ran) => ran,
            Err(why) => {
                wrong.push(format!("{name}: {why}"));
                continue;
            }
        };
        let want = std::fs::read(dir.join(format!("{name}.out"))).unwrap();
        let got = replaced(
            &ran.stdout,
            canonical.to_string_lossy().as_bytes(),
            ORACLE_DIR.as_bytes(),
        );
        let got = masked(name, &want, got);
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
