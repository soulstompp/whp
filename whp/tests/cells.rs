// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! A request that ends leaves no cell and no block bytes behind it, whatever references its page
//! made. Counted under the `count` feature, one page at a time.

#![cfg(feature = "count")]

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use whp::{Page, Refusal, Store, compile_page};

/// A store that reads each page from disk when it is asked for.
struct Disk;

impl Store for Disk {
    fn kept(&self, _path: &[u8], _from_dir: &[u8]) -> Option<&'static Page> {
        None
    }

    fn load(&self, path: &[u8], from_dir: &[u8]) -> Result<&'static Page, Refusal> {
        let p = Path::new(OsStr::from_bytes(path));
        let p = if p.is_absolute() {
            p.to_path_buf()
        } else {
            Path::new(OsStr::from_bytes(from_dir)).join(p)
        };
        let real = p
            .canonicalize()
            .map_err(|_| Refusal::at("a page that cannot be found", 0))?;
        let source = std::fs::read(&real)
            .map_err(|e| Refusal::at(format!("a page that cannot be read: {e}"), 0))?;
        Ok(Box::leak(Box::new(compile_page(
            real.as_os_str().as_bytes(),
            &source,
        )?)))
    }
}

/// The counts are the process's, so one test reads them at a time.
static COUNTED: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Runs a page from disk to its end, or to its refusal, and gives back the cells and block bytes
/// left after it; none where the page does not compile.
fn left_after(page: &Path) -> Option<(usize, usize)> {
    let dir = page.parent().unwrap().canonicalize().unwrap();
    let entry = Disk
        .load(page.as_os_str().as_bytes(), dir.as_os_str().as_bytes())
        .ok()?;
    let _ = whp::run(&Disk, entry, &mut Vec::new());
    Some((whp::live_cells(), whp::live_block_bytes()))
}

/// Whether a page walks something by reference.
fn walks_by_reference(page: &Path) -> bool {
    let src = std::fs::read_to_string(page).unwrap_or_default();
    src.contains(" as &$") || src.contains("=> &$")
}

#[test]
fn every_request_leaves_no_cell_and_no_block_bytes() {
    let _counted = COUNTED.lock().unwrap_or_else(|e| e.into_inner());
    let mut pages: Vec<PathBuf> = ["../tests/pages", "../tests/refuse"]
        .iter()
        .flat_map(|d| {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(d);
            std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path())
        })
        .filter(|p| p.extension() == Some(OsStr::new("php")))
        .collect();
    pages.sort();
    let mut left = Vec::new();
    let mut by_reference = 0;
    for page in &pages {
        let Some((cells, bytes)) = left_after(page) else {
            continue;
        };
        by_reference += walks_by_reference(page) as usize;
        if cells != 0 || bytes != 0 {
            left.push(format!("{}: {cells} cells, {bytes} bytes", page.display()));
        }
    }
    assert!(left.is_empty(), "{}", left.join("\n"));
    assert!(
        by_reference >= 2,
        "the corpus runs {by_reference} pages that walk by reference"
    );
}

/// The cells a page's request still holds when it ends, read before the request goes: a page
/// that unsets every variable it made holds none.
fn cells_at_end(page: &Path) -> usize {
    let dir = page.parent().unwrap().canonicalize().unwrap();
    let entry = Disk
        .load(page.as_os_str().as_bytes(), dir.as_os_str().as_bytes())
        .expect("the page compiles");
    let mut request = whp::Request::new(&Disk, entry);
    loop {
        match request.resume(&mut Vec::new()).expect("the page runs") {
            whp::Step::Done(_) => return whp::live_cells(),
            whp::Step::Wait(whp::Wait::Page { path, from_dir }) => {
                request.loaded(Disk.load(&path, &from_dir).expect("the page compiles"))
            }
            whp::Step::Wait(whp::Wait::Sleep(_)) => {}
        }
    }
}

/// A walk by reference left early, by `break`, `continue 2`, a `return` from inside it or the
/// end of an included page, or restarted, or followed into a copy, lets go of its cell: once the
/// page unsets its variables, its request holds no cell. One refused in the middle leaves none
/// when its request goes.
#[test]
fn a_walk_by_reference_left_early_leaves_no_cell() {
    let _counted = COUNTED.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cells_walks");
    std::fs::create_dir_all(&dir).unwrap();
    let pages: &[(&str, &str)] = &[
        (
            "break.php",
            "<?php $a = [1, 2, 3]; foreach ($a as &$v) { if ($v == 2) { break; } } unset($v, $a);",
        ),
        (
            "continue.php",
            "<?php $m = [[1, 2], [3]]; foreach ($m as &$r) { foreach ($r as &$c) { $c++; continue 2; } } unset($c, $r, $m);",
        ),
        (
            "return.php",
            "<?php function f() { $a = [1, 2]; foreach ($a as $k => &$v) { foreach ([3, 4] as &$w) { return $v + $w; } } } $x = f(); unset($x);",
        ),
        (
            "include.php",
            "<?php $a = [1, 2]; include 'included.php'; unset($v, $a);",
        ),
        (
            "included.php",
            "<?php foreach ($a as &$v) { $v = 0; return; }",
        ),
        (
            "temporary.php",
            "<?php foreach ([1, 2] as &$v) { $v++; } unset($v);",
        ),
        (
            "restarted.php",
            "<?php $a = [1, 2]; $n = 0; foreach ($a as &$v) { if (++$n == 1) { $a = [3, 4]; } } unset($v, $a, $n);",
        ),
        (
            "copied.php",
            "<?php $a = [1, 2, 3]; foreach ($a as &$v) { $b = $a; $a[] = $v; if (count($a) > 5) { break; } } unset($v, $a, $b);",
        ),
        (
            "refused.php",
            "<?php $a = [1, 2]; foreach ($a as &$v) { $a = 5; }",
        ),
    ];
    for (name, src) in pages {
        std::fs::write(dir.join(name), src).unwrap();
    }
    let mut left = Vec::new();
    for (name, _) in pages {
        let page = dir.join(name);
        let cells = match *name {
            "included.php" => continue,
            "refused.php" => left_after(&page).expect("the page compiles").0,
            _ => cells_at_end(&page),
        };
        if cells != 0 {
            left.push(format!("{name}: {cells} cells"));
        }
    }
    assert!(left.is_empty(), "{}", left.join("\n"));
}
