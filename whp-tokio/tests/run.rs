// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `whp run` gives a page the command line PHP's gives it.

use std::path::Path;
use std::process::Command;

/// The corpus directory, by its real path.
fn corpus() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/pages")
        .canonicalize()
        .unwrap()
}

/// What `whp run <page> <args>` writes, run from `dir`, and its status.
fn run(dir: &Path, page: &str, args: &[&str]) -> (String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_whp"))
        .arg("run")
        .arg(page)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.code(),
    )
}

/// `$_SERVER`'s `PHP_SELF`, `SCRIPT_NAME`, `SCRIPT_FILENAME` and `PATH_TRANSLATED`, and `$argv[0]`,
/// are the page's path as the command line wrote it, never resolved, as PHP 8.5.13 gives them:
/// written with `./`, into a directory, through `..`, from a directory below, and absolute.
#[test]
fn the_page_s_path_is_given_as_written() {
    let pages = corpus();
    let inc = pages.join("inc");
    let absolute = inc.join("where.php").to_string_lossy().into_owned();
    for (dir, written) in [
        (&pages, "./inc/where.php"),
        (&pages, "inc/where.php"),
        (&pages, "inc/../inc/where.php"),
        (&inc, "../inc/where.php"),
        (&inc, "where.php"),
        (&pages, absolute.as_str()),
    ] {
        let want = format!(
            "PHP_SELF {written}\nSCRIPT_NAME {written}\nSCRIPT_FILENAME {written}\n\
             PATH_TRANSLATED {written}\nargv {written}\n"
        );
        assert_eq!(run(dir, written, &[]), (want, Some(0)), "{written}");
    }
}

/// Everything after the page is the page's, `--` and options among them, as written.
#[test]
fn everything_after_the_page_is_the_page_s() {
    let (out, status) = run(
        &corpus(),
        "argv_dashes.php",
        &["--", "a", "--x=1", "", "-d"],
    );
    assert_eq!(status, Some(0));
    let want = std::fs::read_to_string(corpus().join("argv_dashes.out")).unwrap();
    assert_eq!(out, want);
}

/// What `whp <args>` writes, run from the corpus: stdout, stderr and its status.
fn whp(args: &[&str]) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_whp"))
        .args(args)
        .current_dir(corpus())
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// `whp run -m` prints what `php -m` prints on PHP 8.5.13 for the names whp has: the base's
/// twelve, sorted without regard to case, then the Zend extensions.
#[test]
fn run_m_prints_the_modules_as_php_m_does() {
    let want = "[PHP Modules]\nCore\ndate\nhash\njson\nlexbor\npcre\nrandom\nReflection\nSPL\n\
                standard\nuri\nZend OPcache\n\n[Zend Modules]\nZend OPcache\n\n";
    assert_eq!(
        whp(&["run", "-m"]),
        (want.to_string(), String::new(), Some(0))
    );
}

/// Nothing is loaded at run time: `-d extension=` and `-d zend_extension=`, in either of PHP's
/// spellings, are refused by name with whp's refusal status, on `whp run` and `whp serve` alike;
/// and so is a setting whp does not honour yet, given away from PHP's default.
#[test]
fn a_setting_on_the_command_line_is_refused_by_name() {
    let loads = "loads nothing at run time; its plugins are compiled in, at -d:0\n";
    for (args, what) in [
        (
            &["run", "-d", "extension=pdo_sqlite", "html_only.php"][..],
            "extension=",
        ),
        (
            &["run", "-dextension=sodium.so", "html_only.php"][..],
            "extension=",
        ),
        (
            &["run", "-d", "zend_extension=opcache", "html_only.php"][..],
            "zend_extension=",
        ),
        (&["serve", "-d", "extension=pdo", "."][..], "extension="),
    ] {
        let (out, err, status) = whp(args);
        assert_eq!(out, "", "{args:?}");
        assert_eq!(err, format!("whp refuses {what}: whp {loads}"), "{args:?}");
        assert_eq!(status, Some(3), "{args:?}");
    }
    let (_, err, status) = whp(&["run", "-d", "zend.enable_gc=0", "html_only.php"]);
    assert_eq!(
        (err.as_str(), status),
        (
            "whp refuses the setting zend.enable_gc = \"0\", which whp does not honour yet, at \
             -d:0\n",
            Some(3)
        )
    );
    // At PHP's default, however it is spelled, it is taken.
    let (out, err, status) = whp(&["run", "-d", "zend.enable_gc=On", "html_only.php"]);
    assert_eq!((err.as_str(), status), ("", Some(0)));
    assert_eq!(
        out,
        std::fs::read_to_string(corpus().join("html_only.out")).unwrap()
    );
}
