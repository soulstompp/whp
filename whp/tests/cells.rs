// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A request that ends leaves no cell, no object and no block bytes behind it, whatever references
//! and objects its page made. Counted under the `count` feature, one page at a time.

#![cfg(feature = "count")]

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use whp::{Page, Refusal, Store, compile_page};

/// Where PHP looks for a page: an absolute path as it is; `./` and `../` from the working
/// directory; any other relative path in the working directory, then beside the page naming it.
fn resolve(path: &[u8], from_dir: &[u8], cwd: &[u8]) -> PathBuf {
    let p = Path::new(OsStr::from_bytes(path));
    let cwd = Path::new(OsStr::from_bytes(cwd));
    if p.is_absolute() {
        return p.to_path_buf();
    }
    if path.starts_with(b"./") || path.starts_with(b"../") {
        return cwd.join(p);
    }
    let here = cwd.join(p);
    if here.exists() {
        return here;
    }
    Path::new(OsStr::from_bytes(from_dir)).join(p)
}

/// A store that reads each page from disk when it is asked for.
struct Disk;

impl Store for Disk {
    fn kept(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Option<&'static Page> {
        None
    }

    fn load(&self, path: &[u8], from_dir: &[u8], cwd: &[u8]) -> Result<&'static Page, Refusal> {
        let real = resolve(path, from_dir, cwd)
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

/// Runs a page from disk to its end, or to its refusal, and gives back the cells, block bytes and
/// objects left after it; none where the page does not compile.
fn left_after(page: &Path) -> Option<(usize, usize, usize)> {
    let dir = page.parent().unwrap().canonicalize().unwrap();
    let entry = Disk
        .load(
            page.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
        )
        .ok()?;
    let _ = whp::run(&Disk, entry, &mut Vec::new());
    Some((
        whp::live_cells(),
        whp::live_block_bytes(),
        whp::live_objects(),
    ))
}

/// Whether a page walks something by reference.
fn walks_by_reference(page: &Path) -> bool {
    let src = std::fs::read_to_string(page).unwrap_or_default();
    src.contains(" as &$") || src.contains("=> &$")
}

#[test]
fn every_request_leaves_no_cell_no_object_and_no_block_bytes() {
    let _counted = COUNTED.lock().unwrap_or_else(|e| e.into_inner());
    let mut pages: Vec<PathBuf> = [
        "../tests/pages",
        "../tests/refuse",
        "../tests/whp",
        "../tests/whp/refuse",
    ]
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
        let Some((cells, bytes, objects)) = left_after(page) else {
            continue;
        };
        by_reference += walks_by_reference(page) as usize;
        if cells != 0 || bytes != 0 || objects != 0 {
            left.push(format!(
                "{}: {cells} cells, {bytes} bytes, {objects} objects",
                page.display()
            ));
        }
    }
    assert!(left.is_empty(), "{}", left.join("\n"));
    assert!(
        by_reference >= 2,
        "the corpus runs {by_reference} pages that walk by reference"
    );
}

/// The bytes a page's request's blocks hold by its own count once the request has gone, run to
/// its end or to its refusal; none where the page does not compile.
fn held_after(page: &Path) -> Option<usize> {
    let dir = page.parent().unwrap().canonicalize().unwrap();
    let entry = Disk
        .load(
            page.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
        )
        .ok()?;
    let mut request = whp::Request::new(&Disk, entry);
    let held = request.held_bytes();
    loop {
        match request.resume(&mut Vec::new()) {
            Ok(whp::Step::Done(_)) | Err(_) => break,
            Ok(whp::Step::Wait(whp::Wait::Page {
                path,
                from_dir,
                cwd,
                ..
            })) => match Disk.load(&path, &from_dir, &cwd) {
                Ok(p) => request.loaded(p),
                Err(_) => break,
            },
            Ok(whp::Step::Wait(whp::Wait::Sleep(_))) => {}
            Ok(whp::Step::Wait(whp::Wait::Later(_))) => panic!("no plugin is compiled in"),
            Ok(whp::Step::Wait(whp::Wait::Append { .. })) => panic!("no page logs to a file"),
        }
    }
    drop(request);
    Some(held.get())
}

/// A request's own count of the bytes its blocks hold, which its host reads once it has gone,
/// is 0 then on every page: each block that went, a call's, a closure's or a generator's, was
/// taken off it as it went.
#[test]
fn every_request_s_own_count_of_its_block_bytes_ends_at_0() {
    let _counted = COUNTED.lock().unwrap_or_else(|e| e.into_inner());
    let mut pages: Vec<PathBuf> = [
        "../tests/pages",
        "../tests/refuse",
        "../tests/whp",
        "../tests/whp/refuse",
    ]
    .iter()
    .flat_map(|d| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(d);
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path())
    })
    .filter(|p| p.extension() == Some(OsStr::new("php")))
    .collect();
    pages.sort();
    let mut left = Vec::new();
    for page in &pages {
        if let Some(bytes) = held_after(page)
            && bytes != 0
        {
            left.push(format!("{}: {bytes} bytes", page.display()));
        }
    }
    assert!(left.is_empty(), "{}", left.join("\n"));
}

/// The cells a page's request still holds when it ends, read before the request goes: a page
/// that unsets every variable it made holds none.
fn cells_at_end(page: &Path) -> usize {
    let dir = page.parent().unwrap().canonicalize().unwrap();
    let entry = Disk
        .load(
            page.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
        )
        .expect("the page compiles");
    let mut request = whp::Request::new(&Disk, entry);
    loop {
        match request.resume(&mut Vec::new()).expect("the page runs") {
            whp::Step::Done(_) => return whp::live_cells(),
            whp::Step::Wait(whp::Wait::Page {
                path,
                from_dir,
                cwd,
                ..
            }) => request.loaded(
                Disk.load(&path, &from_dir, &cwd)
                    .expect("the page compiles"),
            ),
            whp::Step::Wait(whp::Wait::Sleep(_)) => {}
            whp::Step::Wait(whp::Wait::Later(_)) => panic!("no plugin is compiled in"),
            whp::Step::Wait(whp::Wait::Append { .. }) => panic!("no page logs to a file"),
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

/// A call that returns while a walk by reference is on an outer array it took by reference
/// frees the walk's hold, and leaves the elements' holders right: once the call has gone, an
/// element nothing else holds prints without `&`, as PHP prints it, and the request leaves no
/// cell, read as its blocks go. The expected bytes are PHP 8.5's for the same page.
#[test]
fn a_walk_left_by_return_frees_its_cell_and_leaves_the_holders_right() {
    let _counted = COUNTED.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cells_walk_return");
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join("walk_return.php");
    std::fs::write(
        &page,
        r#"<?php
function f(&$arr) {
    foreach ($arr as $k => &$v) {
        if ($k == 1) {
            return $v;
        }
        $v = $v * 10;
    }
    return -1;
}
function g(&$m) {
    foreach ($m['x'] as &$w) {
        foreach ($m['y'] as &$z) {
            return $w + $z;
        }
    }
    return 0;
}
function h(&$arr) {
    foreach ($arr as &$v) {
        $v++;
    }
    return count($arr);
}
$a = [1, 2, 3];
echo f($a), "\n";
var_dump($a);
$b = ['x' => [1, 2], 'y' => [3, 4]];
echo g($b), "\n";
var_dump($b);
$c = [5, 6];
$r = &$c[0];
echo f($c), "\n";
var_dump($c);
unset($r);
var_dump($c);
echo h($c), "\n";
var_dump($c);
"#,
    )
    .unwrap();
    let php = r#"2
array(3) {
  [0]=>
  int(10)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
4
array(2) {
  ["x"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  ["y"]=>
  array(2) {
    [0]=>
    int(3)
    [1]=>
    int(4)
  }
}
6
array(2) {
  [0]=>
  &int(50)
  [1]=>
  int(6)
}
array(2) {
  [0]=>
  int(50)
  [1]=>
  int(6)
}
2
array(2) {
  [0]=>
  int(51)
  [1]=>
  int(7)
}
"#;
    let dir = dir.canonicalize().unwrap();
    let entry = Disk
        .load(
            page.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
        )
        .expect("the page compiles");
    whp::take_ended_cells();
    let mut out = Vec::new();
    whp::run(&Disk, entry, &mut out).expect("the page runs");
    assert_eq!(String::from_utf8_lossy(&out), php);
    let ended = whp::take_ended_cells();
    assert_eq!(ended.left, 0, "the request left {} cells", ended.left);
    assert_eq!(whp::live_cells(), 0);
}

/// A request ended by `exit` deep in its calls, inside an include, a walk and a destructor, with
/// references, statics and objects held by objects, leaves no cell, no object and no block bytes.
#[test]
fn a_request_ended_by_exit_leaves_nothing() {
    let _counted = COUNTED.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cells_exit");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("inc.php"),
        "<?php $i = new D('i'); $r = &$i; foreach ([new D('w')] as $v) { f(new D('arg')); }\n",
    )
    .unwrap();
    let page = dir.join("exit.php");
    std::fs::write(
        &page,
        concat!(
            "<?php\n",
            "#[AllowDynamicProperties] class D { function __construct(public $n) {} ",
            "function __destruct() { echo '~', $this->n, \"\\n\"; ",
            "if ($this->n === 'l') { $GLOBALS['late'] = new D('late'); } } }\n",
            "function f($a) { static $s; $s = new D('s'); $l = new D('l'); ",
            "$l->kid = new D('kid'); ",
            "$x = [new D('t0'), g()]; }\n",
            "function g() { global $gl; $gl = new D('gl'); exit(4); }\n",
            "$g = new D('g'); $g2 = $g;\n",
            "include 'inc.php';\n",
        ),
    )
    .unwrap();
    assert_eq!(left_after(&page), Some((0, 0, 0)));
}
