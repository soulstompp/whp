// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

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
