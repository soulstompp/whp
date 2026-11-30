// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The settings corpus, `tests/settings/`: each page run by `whp run` as the oracle runs it, with
//! the flags in `<page>.flags` before it, the arguments in `<page>.args` after it, and the
//! environment in `<page>.env` over the corpus's own. A page gives PHP's stdout as `<page>.out`
//! holds it, and its stderr as `<page>.err` holds it where there is one; a page of
//! `tests/settings/refuse/` that marks a line is refused at it. A page whose output the oracle
//! has not written yet must run unrefused, and is named as awaiting it.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The environment every page of a corpus runs under, on PHP and on whp alike.
const PAGE_ENV: [(&str, &str); 5] = [
    ("PATH", "/usr/local/bin:/usr/bin:/bin"),
    ("HOME", "/home/whp"),
    ("X", "1"),
    ("a.b", "2"),
    ("EMPTY", ""),
];

fn corpus(sub: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/settings")
        .join(sub)
        .canonicalize()
        .unwrap()
}

/// The list of strings in the sidecar `<page>.<ext>`, written as a nuon list (`["a" "b c"]`), or
/// none.
fn sidecar(page: &Path, ext: &str) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(page.with_extension(ext)) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    let mut chars = text
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut item = String::new();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => item.extend(chars.next()),
                c => item.push(c),
            }
        }
        items.push(item);
    }
    items
}

/// Every `from` in `bytes` replaced by `to`.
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

/// A stored output as PHP gives it for a page run from `dir`: `@@WHP_CORPUS@@` is the directory's
/// path, and `'@@WHP_CORPUS:15@@...'` its first 15 bytes cut in a trace.
fn expanded(stored: &[u8], dir: &Path) -> Vec<u8> {
    let d = dir.as_os_str().as_bytes();
    let cut = [b"'", &d[..15], b"...'"].concat();
    let once = replaced(stored, b"'@@WHP_CORPUS:15@@...'", &cut);
    replaced(&once, b"@@WHP_CORPUS@@", d)
}

/// What `whp run` gives a page of the corpus at `dir`: stdout, stderr and its status.
fn run(dir: &Path, page: &Path) -> (Vec<u8>, String, Option<i32>) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_whp"));
    cmd.arg("run")
        .args(sidecar(page, "flags"))
        .arg(page.file_name().unwrap())
        .args(sidecar(page, "args"))
        .current_dir(dir)
        .env_clear()
        .envs(PAGE_ENV)
        // As the oracle is run: an empty scan directory, so no compiled-in scan adds a file.
        .env("PHP_INI_SCAN_DIR", "");
    for e in sidecar(page, "env") {
        let (k, v) = e.split_once('=').expect("an .env entry NAME=value");
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    (
        out.stdout,
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// The line a refusal page says whp refuses it at, if it says one.
fn refused_at(src: &str) -> Option<u32> {
    src.lines()
        .position(|l| l.contains("// refused here"))
        .map(|n| n as u32 + 1)
        .or_else(|| {
            src.lines()
                .find_map(|l| l.split("// refused at line ").nth(1))
                .and_then(|n| n.trim().parse().ok())
        })
}

/// The line whp's refusal names, the number after its last `:`.
fn refusal_line(stderr: &str) -> Option<u32> {
    let line = stderr.lines().find(|l| l.starts_with("whp refuses"))?;
    line.rsplit(':').next()?.trim().parse().ok()
}

fn pages(dir: &Path) -> Vec<PathBuf> {
    let mut pages: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension() == Some(OsStr::new("php")))
        .collect();
    pages.sort();
    pages
}

/// Checks every page of the corpus at `dir`, giving what went wrong and the pages awaiting their
/// output.
fn check(dir: &Path) -> (Vec<String>, Vec<String>) {
    let (mut wrong, mut awaiting) = (Vec::new(), Vec::new());
    for page in pages(dir) {
        let name = page.file_stem().unwrap().to_string_lossy().into_owned();
        let src = std::fs::read_to_string(&page).unwrap();
        let (out, err, status) = run(dir, &page);
        let refused = status == Some(3) && err.lines().any(|l| l.starts_with("whp refuses"));
        if let Some(line) = refused_at(&src) {
            match (refused, refusal_line(&err)) {
                (true, Some(at)) if at == line => {}
                _ => wrong.push(format!("{name}: not refused at {line}: {status:?} {err}")),
            }
            continue;
        }
        if refused {
            wrong.push(format!("{name}: refused: {err}"));
            continue;
        }
        let Ok(want) = std::fs::read(page.with_extension("out")) else {
            awaiting.push(name);
            continue;
        };
        let exit = std::fs::read_to_string(page.with_extension("exit"))
            .map_or(0, |e| e.trim().parse().unwrap());
        if out != expanded(&want, dir) || status != Some(exit) {
            wrong.push(format!(
                "{name}: gave {:?} and {status:?}, where PHP gave {:?} and {exit}",
                String::from_utf8_lossy(&out),
                String::from_utf8_lossy(&expanded(&want, dir))
            ));
        }
        if let Ok(want_err) = std::fs::read(page.with_extension("err"))
            && err.as_bytes() != expanded(&want_err, dir)
        {
            wrong.push(format!("{name}: wrote {err:?} to stderr"));
        }
    }
    (wrong, awaiting)
}

#[test]
fn every_settings_page_gives_phps_bytes_or_is_refused_at_its_line() {
    let (mut wrong, mut awaiting) = check(&corpus(""));
    let (w, a) = check(&corpus("refuse"));
    wrong.extend(w);
    awaiting.extend(a.into_iter().map(|p| format!("refuse/{p}")));
    if !awaiting.is_empty() {
        eprintln!(
            "{} settings pages await their output from the oracle: {}",
            awaiting.len(),
            awaiting.join(", ")
        );
    }
    assert!(
        wrong.is_empty(),
        "{} pages:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
