// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Every page of the corpus gives PHP's own bytes, as `tests/pages/<page>.out` holds them.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use whp::{CommandLine, Outcome, Page, Refusal, Request, Step, Store, Wait, compile_page};

/// Pages read from disk once and kept.
#[derive(Default)]
struct Files {
    kept: Mutex<HashMap<PathBuf, &'static Page>>,
}

/// Where PHP looks for a page, as its real path: an absolute path as it is; `./` and `../` from the
/// working directory; any other relative path in the working directory, then beside the page
/// naming it.
fn resolve(path: &[u8], from_dir: &[u8], cwd: &[u8]) -> Option<PathBuf> {
    let p = Path::new(OsStr::from_bytes(path));
    let cwd = Path::new(OsStr::from_bytes(cwd));
    let p = if p.is_absolute() {
        p.to_path_buf()
    } else if path.starts_with(b"./") || path.starts_with(b"../") || cwd.join(p).exists() {
        cwd.join(p)
    } else {
        Path::new(OsStr::from_bytes(from_dir)).join(p)
    };
    p.canonicalize().ok()
}

impl Store for Files {
    fn kept(&self, path: &[u8], from_dir: &[u8], cwd: &[u8]) -> Option<&'static Page> {
        let real = resolve(path, from_dir, cwd)?;
        self.kept.lock().unwrap().get(&real).copied()
    }

    fn load(&self, path: &[u8], from_dir: &[u8], cwd: &[u8]) -> Result<&'static Page, Refusal> {
        let real = resolve(path, from_dir, cwd)
            .ok_or_else(|| Refusal::at("a page that cannot be found", 0))?;
        let mut kept = self.kept.lock().unwrap();
        if let Some(page) = kept.get(&real) {
            return Ok(page);
        }
        let source = std::fs::read(&real)
            .map_err(|e| Refusal::at(format!("a page that cannot be read: {e}"), 0))?;
        let page: &'static Page = Box::leak(Box::new(compile_page(
            real.as_os_str().as_bytes(),
            &source,
        )?));
        kept.insert(real, page);
        Ok(page)
    }
}

/// A store that keeps nothing: every include waits for its page, which is read again. It refuses
/// once it has loaded more pages than the corpus could ask for, so a request that asks for the
/// same page forever fails instead of running on.
#[derive(Default)]
struct Forgetful {
    files: Files,
    loads: std::sync::atomic::AtomicU64,
}

impl Store for Forgetful {
    fn kept(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Option<&'static Page> {
        None
    }

    fn load(&self, path: &[u8], from_dir: &[u8], cwd: &[u8]) -> Result<&'static Page, Refusal> {
        let n = self
            .loads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n >= 10_000 {
            return Err(Refusal::at("the same page asked for over and over", 0));
        }
        self.files.load(path, from_dir, cwd)
    }
}

fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/pages")
        .canonicalize()
        .unwrap()
}

/// A page of a corpus as every comparer runs it: named `<page>.php` from the corpus directory,
/// which is its working directory.
fn entry_of(store: &impl Store, page: &Path, dir: &Path) -> Result<&'static Page, Refusal> {
    let d = dir.as_os_str().as_bytes();
    store.load(page.file_name().unwrap().as_bytes(), d, d)
}

/// The environment every page of a corpus runs under, on PHP and on whp alike.
const PAGE_ENV: [(&str, &str); 5] = [
    ("PATH", "/usr/local/bin:/usr/bin:/bin"),
    ("HOME", "/home/whp"),
    ("X", "1"),
    ("a.b", "2"),
    ("EMPTY", ""),
];

/// A page's own arguments, after it on the command line: the list of strings in `<page>.args`
/// beside it, written as a nuon list (`["a" "b c"]`), or none.
fn page_args(page: &Path) -> Vec<Vec<u8>> {
    let Ok(text) = std::fs::read_to_string(page.with_extension("args")) else {
        return Vec::new();
    };
    let mut args = Vec::new();
    let mut chars = text
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut arg = String::new();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => arg.extend(chars.next()),
                c => arg.push(c),
            }
        }
        args.push(arg.into_bytes());
    }
    args
}

/// Runs a page of a corpus as one request to its end, as the comparers run it: named
/// `<page>.php` from its corpus directory, with its own arguments, under [`PAGE_ENV`].
fn run_page(
    store: &impl Store,
    entry: &'static Page,
    page: &Path,
    sink: &mut Vec<u8>,
) -> Result<Outcome, Refusal> {
    let mut request = Request::new(store, entry);
    request.command_line(CommandLine {
        path: page.file_name().unwrap().as_bytes().to_vec(),
        args: page_args(page),
        env: PAGE_ENV
            .iter()
            .map(|(k, v)| (k.as_bytes().to_vec(), v.as_bytes().to_vec()))
            .collect(),
        time: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap(),
    });
    loop {
        match request.resume(sink)? {
            Step::Done(outcome) => return Ok(outcome),
            Step::Wait(Wait::Sleep(d)) => std::thread::sleep(d),
            Step::Wait(Wait::Page {
                path,
                from_dir,
                cwd,
                include_path,
            }) => {
                let loaded = store
                    .load_on(&path, &from_dir, &cwd, &include_path)
                    .map_err(|r| request.failed(r))?;
                request.loaded(loaded);
            }
            Step::Wait(Wait::Later(_)) => panic!("no plugin is compiled in"),
            Step::Wait(Wait::Append { .. }) => panic!("no page logs to a file"),
        }
    }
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

/// A stored output as PHP gives it for a page run from `dir`: `'@@WHP_CORPUS:15@@...'` is a
/// trace's string argument holding the directory's path, cut to its first 15 bytes, and
/// `@@WHP_CORPUS@@` is the directory's path.
fn expanded(stored: &[u8], dir: &Path) -> Vec<u8> {
    let d = dir.as_os_str().as_bytes();
    assert!(
        d.len() >= 15,
        "a corpus directory's path shorter than 15 bytes"
    );
    let cut = [b"'", &d[..15], b"...'"].concat();
    let once = replaced(stored, b"'@@WHP_CORPUS:15@@...'", &cut);
    replaced(&once, b"@@WHP_CORPUS@@", d)
}

#[test]
fn every_page_gives_phps_bytes() {
    every_page_on(&Files::default());
}

#[test]
fn every_page_runs_on_a_store_that_keeps_nothing() {
    every_page_on(&Forgetful::default());
}

fn every_page_on(store: &impl Store) {
    let dir = corpus();
    let mut pages: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension() == Some(OsStr::new("php")))
        .collect();
    pages.sort();
    assert!(
        pages.len() >= 13,
        "the corpus is missing pages: {}",
        pages.len()
    );
    let mut wrong = Vec::new();
    for page in &pages {
        // A page staged before the oracle wrote its output is named, and the rest still run.
        let Ok(stored) = std::fs::read(page.with_extension("out")) else {
            wrong.push(format!("{}: awaiting .out", page.display()));
            continue;
        };
        let want = expanded(&stored, &dir);
        let entry = entry_of(store, page, &dir);
        let mut got = Vec::new();
        let result = entry.and_then(|p| run_page(store, p, page, &mut got));
        match result {
            Ok(_) if got == want => {}
            Ok(_) => wrong.push(format!(
                "{}: differs at byte {}",
                page.display(),
                got.iter()
                    .zip(&want)
                    .position(|(a, b)| a != b)
                    .unwrap_or(got.len().min(want.len()))
            )),
            Err(r) => wrong.push(format!("{}: {r}", page.display())),
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} pages:\n{}",
        wrong.len(),
        pages.len(),
        wrong.join("\n")
    );
}

#[test]
fn nan_written_as_text_is_warned_of_before_it_is_printed() {
    let store = Files::default();
    let page: &'static Page = Box::leak(Box::new(
        compile_page(b"/t.php", b"<?php echo 'a'; echo NAN;").unwrap(),
    ));
    let mut got = Vec::new();
    whp::run(&store, page, &mut got).unwrap();
    assert_eq!(
        got,
        b"a\nWarning: unexpected NAN value was coerced to string in /t.php on line 1\nNAN"
    );
}

#[test]
fn nan_joined_to_a_constant_string_is_refused_while_compiling() {
    let err = compile_page(b"/t.php", b"<?php echo 'a';\necho 'x' . NAN;").unwrap_err();
    assert_eq!(err.line, 2);
    assert!(err.what.contains("NAN"), "{err}");
}

#[test]
fn a_class_is_refused_before_anything_runs() {
    let err = compile_page(
        b"/t.php",
        b"<?php echo 'a'; class A implements SplObserver {}",
    )
    .unwrap_err();
    assert_eq!(err.what, "a class implementing SplObserver", "{err}");
}

/// The line a refusal page says whp refuses it at, if it says one: the line holding
/// `// refused here`, or N where a line says `// refused at line N`.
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

/// Every page of the refusal corpus gives PHP's bytes, as `tests/refuse/<page>.out` holds them
/// with the exit status `.exit` holds, or is refused at the line it marks.
#[test]
fn every_refusal_page_gives_phps_bytes_or_is_refused_at_its_line() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/refuse")
        .canonicalize()
        .unwrap();
    let mut pages: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension() == Some(OsStr::new("php")))
        .collect();
    pages.sort();
    assert!(pages.len() >= 100, "the refusal corpus is missing pages");
    let mut wrong = Vec::new();
    for page in &pages {
        let src = std::fs::read_to_string(page).unwrap();
        let name = page.file_stem().unwrap().to_string_lossy();
        // A page staged before the oracle wrote its output is named, and the rest still run;
        // one refused at the line it marks needs none.
        let (want, exit) = match (
            std::fs::read(page.with_extension("out")),
            std::fs::read_to_string(page.with_extension("exit")),
        ) {
            (Ok(out), Ok(exit)) => (expanded(&out, &dir), exit),
            _ if refused_at(&src).is_some() => (Vec::new(), String::new()),
            _ => {
                wrong.push(format!("{name}: awaiting .out"));
                continue;
            }
        };
        let store = Files::default();
        let mut got = Vec::new();
        let result = entry_of(&store, page, &dir).and_then(|p| run_page(&store, p, page, &mut got));
        match (refused_at(&src), result) {
            (Some(line), Err(r)) if r.line == line => {}
            (Some(line), Err(r)) => {
                wrong.push(format!("{name}: refused at {}, not {line}: {r}", r.line))
            }
            (Some(line), Ok(_)) => {
                wrong.push(format!("{name}: ran, where it is refused at {line}"))
            }
            (None, Ok(o)) if got == want && exit.trim() == o.status.to_string() => {}
            (None, Ok(o)) => wrong.push(format!(
                "{name}: gave {:?} and {}, where PHP gave {:?} and {}",
                String::from_utf8_lossy(&got),
                o.status,
                String::from_utf8_lossy(&want),
                exit.trim()
            )),
            (None, Err(r)) => wrong.push(format!(
                "{name}: refused, where PHP's bytes are wanted: {r}"
            )),
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} pages:\n{}",
        wrong.len(),
        pages.len(),
        wrong.join("\n")
    );
}

/// No page of either corpus makes whp panic, compiling or running: each gives bytes or a refusal,
/// and every page that panics is named, not only the first.
#[test]
fn no_page_of_either_corpus_panics() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests");
    let mut pages = Vec::new();
    for corpus in ["pages", "refuse"] {
        let dir = root.join(corpus).canonicalize().unwrap();
        for e in std::fs::read_dir(&dir).unwrap() {
            let p = e.unwrap().path();
            if p.extension() == Some(OsStr::new("php")) {
                pages.push((dir.clone(), p));
            }
        }
    }
    pages.sort();
    assert!(pages.len() >= 113, "the corpora are missing pages");
    let panicked: Vec<String> = pages
        .iter()
        .filter(|(dir, page)| {
            std::panic::catch_unwind(|| {
                let store = Files::default();
                let mut got = Vec::new();
                let _ =
                    entry_of(&store, page, dir).and_then(|p| run_page(&store, p, page, &mut got));
            })
            .is_err()
        })
        .map(|(_, page)| page.display().to_string())
        .collect();
    assert!(
        panicked.is_empty(),
        "{} of {} pages panicked:\n{}",
        panicked.len(),
        pages.len(),
        panicked.join("\n")
    );
}

/// A loop of `.=` on an element grows its string where the element's value lives, in place: the
/// request's blocks hold about as many bytes as the string, never every string on the way to it.
#[test]
fn dot_equals_on_an_element_grows_in_place() {
    let store = Files::default();
    for src in [
        "<?php $a = ['k' => '']; for ($i = 0; $i < 20000; $i++) { $a['k'] .= 'x'; } echo strlen($a['k']);",
        "<?php $a = ['p' => ['k' => '']]; $r = &$a['p']['k']; for ($i = 0; $i < 20000; $i++) { $a['p']['k'] .= 'x'; } echo strlen($r);",
        "<?php function f($p) { for ($i = 0; $i < 20000; $i++) { $p['k'] .= 'x'; } return strlen($p['k']); } $a = ['k' => '']; echo f($a);",
    ] {
        let page: &'static Page =
            Box::leak(Box::new(compile_page(b"/t.php", src.as_bytes()).unwrap()));
        let mut got = Vec::new();
        let done = whp::run(&store, page, &mut got).unwrap();
        assert_eq!(got, b"20000", "{src}");
        assert!(
            done.peak_bytes < 200_000,
            "{src}: {} bytes at the peak",
            done.peak_bytes
        );
    }
}

/// A loop of `+=` of two arrays adds to the array where it lives, in place: the request's blocks
/// hold about as many bytes as the array, never a copy of it for every step.
#[test]
fn plus_equals_of_arrays_grows_in_place() {
    let store = Files::default();
    for src in [
        "<?php $a = []; for ($i = 0; $i < 2000; $i++) { $a += [$i => $i]; } echo count($a);",
        "<?php $a = ['k' => []]; for ($i = 0; $i < 2000; $i++) { $a['k'] += [$i => $i]; } echo count($a['k']);",
        "<?php function f($p) { for ($i = 0; $i < 2000; $i++) { $p += [$i => $i]; } return count($p); } echo f([]);",
    ] {
        let page: &'static Page =
            Box::leak(Box::new(compile_page(b"/t.php", src.as_bytes()).unwrap()));
        let mut got = Vec::new();
        let done = whp::run(&store, page, &mut got).unwrap();
        assert_eq!(got, b"2000", "{src}");
        assert!(
            done.peak_bytes < 4_000_000,
            "{src}: {} bytes at the peak",
            done.peak_bytes
        );
    }
}

/// `settype` and the four that push and pop an array, on the edges the oracle showed: the next key
/// after each, references kept, a shared array copied, and walks by reference going on.
#[test]
fn the_built_ins_by_reference_give_phps_bytes() {
    let src = r#"<?php
function show($a) { foreach ($a as $k => $v) { echo $k, "=", var_export($v, true), " "; } echo "\n"; }
echo "p1a: "; $a = [5 => 1, 2 => 2]; array_pop($a); $a[] = 'n'; show($a);
echo "p1b: "; $a = [0 => 1, 5 => 2, 3 => 3]; array_pop($a); $a[] = 'n'; show($a);
echo "p1c: "; $a = ['x' => 1]; array_pop($a); $a[] = 'n'; show($a);
echo "p1d: "; $a = [1, 2, 3]; unset($a[2]); var_dump(array_pop($a)); $a[] = 'n'; show($a);
echo "p1e: "; $a = [1, 2, 'k' => 3]; array_pop($a); $a[] = 'n'; show($a);
echo "p1f: "; $a = [-5 => 1, -3 => 2]; array_pop($a); $a[] = 'n'; show($a);
echo "p1g: "; $a = [1, 2, 3]; unset($a[1]); array_pop($a); $a[] = 'n'; show($a);
echo "p1h: "; $a = ['a' => 1, 'b' => 2]; array_shift($a); $a[] = 'n'; show($a);
echo "p1i: "; $a = [5 => 'a', 'k' => 'b', 9 => 'c']; array_shift($a); $a[] = 'n'; show($a);
echo "p1j: "; $a = ['k' => 1, 3 => 2]; array_unshift($a, 'z'); $a[] = 'n'; show($a);
echo "p1k: "; $a = []; var_dump(array_shift($a)); $a[] = 'n'; show($a);
echo "p1l: "; $a = [7 => 1]; array_pop($a); $a[] = 'n'; show($a);
echo "p1m: "; $a = [7 => 1]; array_shift($a); $a[] = 'n'; show($a);
echo "p1n: "; $x = 1; $a = [2, &$x]; array_shift($a); $a[0] = 9; echo $x, "\n";
echo "p1o: "; $x = 1; $a = [&$x]; array_unshift($a, 0); $a[1] = 9; echo $x, "\n";
echo "p1p: "; $x = 1; $a = [2, &$x]; $y = array_pop($a); $y = 5; echo $x, "\n";
echo "p1q: "; settype($u, "int"); var_dump($u);
echo "p1r: "; $s = "1e3"; settype($s, "int"); var_dump($s);
echo "p1s: "; $s = 1.0; settype($s, "string"); var_dump($s);
echo "p1t: "; $s = [1, 2]; settype($s, "array"); var_dump($s);
echo "p1u: "; $s = "abc"; settype($s, "float"); var_dump($s);
echo "p1v: "; $a = [1]; $b = $a; array_push($b, 2); show($a); show($b);
echo "p1w: "; $a = [1, 2]; $b = &$a; array_pop($b); show($a);
echo "p1x: "; $a = [3 => 1]; array_unshift($a); show($a); $a[] = 'n'; show($a);
echo "p1y: "; $a = [3 => 1]; echo array_unshift($a), "\n";
echo "p1z: "; $s = null; settype($s, "string"); var_dump($s);
echo "p2a: "; $a = [5 => 1, 'k' => 2]; array_shift($a); $a[] = 'n'; show($a);
echo "p2b: "; $a = [1]; unset($a[0]); var_dump(array_shift($a)); $a[] = 'n'; show($a);
echo "p2c: "; $a = [1]; unset($a[0]); var_dump(array_pop($a)); $a[] = 'n'; show($a);
echo "p2d: "; $a = [1]; unset($a[0]); echo array_unshift($a), " "; $a[] = 'n'; show($a);
echo "p2e: "; $a = [3 => 1]; echo array_push($a), " "; $a[] = 'n'; show($a);
echo "p2W1: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 3) { array_pop($a); $a[] = 9; } } unset($v); echo "\n";
echo "p2W2: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { array_pop($a); $a[] = 9; } } unset($v); echo "\n";
echo "p2W3: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 2) { array_pop($a); array_pop($a); } } unset($v); echo "\n";
echo "p2W4: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { $b = $a; array_push($a, 4); } } unset($v); echo "\n";
echo "p2W5: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { $b = $a; array_pop($a); } } unset($v); echo "\n";
echo "p2W6: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 3) { array_pop($a); array_push($a, 8, 9); } } unset($v); echo "\n";
echo "p2W7: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 2) { array_pop($a); array_push($a, 9); } } unset($v); echo "\n";
echo "p2W8: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { unset($a[2]); array_pop($a); array_push($a, 9); } } unset($v); echo "\n";
echo "p2W9: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { unset($a[1]); array_pop($a); array_push($a, 9); } } unset($v); echo "\n";
echo "p3a: "; $a = ['a' => 1, 'b' => 2]; array_shift($a); $a[-5] = 1; $a[] = 2; show($a);
echo "p3b: "; $a = ['a' => 1]; array_unshift($a); $a[-5] = 1; $a[] = 2; show($a);
echo "p3c: "; $a = []; array_unshift($a); $a[-5] = 1; $a[] = 2; show($a);
echo "p3d: "; $a = [-3 => 1, -1 => 2]; array_shift($a); show($a); $a[] = 'n'; show($a);
echo "p3e: "; $a = [1, 2]; echo array_push($a, [3], 'x'), " "; show($a);
echo "p4a: "; $a = ['a' => 1]; array_shift($a); $a[-5] = 1; $a[] = 2; show($a);
echo "p4b: "; $a = [7 => 1]; array_shift($a); $a[-5] = 1; $a[] = 2; show($a);
echo "p4c: "; $a = ['a' => 1, 'b' => 2]; array_unshift($a, 'z'); $a[-5] = 1; $a[] = 2; show($a);
echo "p4d: "; $a = [7 => 1]; array_pop($a); $a[-5] = 1; $a[] = 2; show($a);
echo "p4e: "; $a = [0 => 1]; array_pop($a); $a[-5] = 1; $a[] = 2; show($a);
echo "p4f: "; $a = [-5 => 1, 'k' => 2]; array_shift($a); $a[-5] = 1; $a[] = 2; show($a);"#;
    let want = r#"p1a: 5=1 6='n' 
p1b: 0=1 5=2 6='n' 
p1c: 0='n' 
p1d: int(2)
0=1 3='n' 
p1e: 0=1 1=2 2='n' 
p1f: -5=1 -3='n' 
p1g: 0=1 2='n' 
p1h: b=2 0='n' 
p1i: k='b' 0='c' 1='n' 
p1j: 0='z' k=1 1=2 2='n' 
p1k: NULL
0='n' 
p1l: 7='n' 
p1m: 0='n' 
p1n: 9
p1o: 9
p1p: 1
p1q: int(0)
p1r: int(1000)
p1s: string(1) "1"
p1t: array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
p1u: float(0)
p1v: 0=1 
0=1 1=2 
p1w: 0=1 
p1x: 0=1 
0=1 1='n' 
p1y: 1
p1z: string(0) ""
p2a: k=2 0='n' 
p2b: NULL
1='n' 
p2c: NULL
1='n' 
p2d: 0 0='n' 
p2e: 1 3=1 4='n' 
p2W1: 01 12 23 29 
p2W2: 01 12 29 
p2W3: 01 12 
p2W4: 01 12 23 34 
p2W5: 01 12 
p2W6: 01 12 23 28 39 
p2W7: 01 12 29 
p2W8: 01 39 
p2W9: 01 29 
p3a: b=2 -5=1 0=2 
p3b: a=1 -5=1 -4=2 
p3c: -5=1 -4=2 
p3d: 0=2 
0=2 1='n' 
p3e: 4 0=1 1=2 2=array (
  0 => 3,
) 3='x' 
p4a: -5=1 0=2 
p4b: -5=1 0=2 
p4c: 0='z' a=1 b=2 -5=1 1=2 
p4d: -5=1 7=2 
p4e: -5=1 0=2 
p4f: k=2 -5=1 0=2 
"#;
    let store = Files::default();
    let page: &'static Page = Box::leak(Box::new(compile_page(b"/t.php", src.as_bytes()).unwrap()));
    let mut got = Vec::new();
    whp::run(&store, page, &mut got).unwrap();
    assert_eq!(String::from_utf8_lossy(&got), want);
}

/// `exit` ends the request with its status, as PHP's process keeps it, after the frames' and the
/// request's destructors; a page that runs to its end ends with 0.
#[test]
fn exit_gives_its_status() {
    let status = |src: &[u8]| {
        let page: &'static Page = Box::leak(Box::new(compile_page(b"/t.php", src).unwrap()));
        let mut got = Vec::new();
        let outcome = whp::run(&Files::default(), page, &mut got).unwrap();
        (String::from_utf8_lossy(&got).into_owned(), outcome.status)
    };
    let d = "class D { function __destruct() { echo \"~D\\n\"; } }";
    let page = format!("<?php {d} $d = new D; echo \"a\\n\"; exit(3);");
    assert_eq!(status(page.as_bytes()), ("a\n~D\n".into(), 3));
    assert_eq!(status(b"<?php exit(1000);"), ("".into(), 232));
    assert_eq!(status(b"<?php die(\"bye\");"), ("bye".into(), 0));
    assert_eq!(status(b"<?php echo 1;"), ("1".into(), 0));
}

/// Under `whp serve`, an object id is refused where the page prints it once PHP's server, never
/// making the objects OPcache leaves out, gives another; `whp run` gives the command line's bytes.
#[test]
fn an_id_opcache_moves_is_refused_only_where_the_request_is_served() {
    let dir = corpus();
    let page = dir.join("obj_release_order.php");
    let want = std::fs::read(page.with_extension("out")).unwrap();
    let store = Files::default();
    let entry = entry_of(&store, &page, &dir).unwrap();
    let mut got = Vec::new();
    whp::run(&store, entry, &mut got).unwrap();
    assert_eq!(got, expanded(&want, &dir));

    let mut got = Vec::new();
    let mut request = whp::Request::new(&store, entry);
    request.served();
    let err = loop {
        match request.resume(&mut got) {
            Ok(whp::Step::Done(_)) => panic!("a served page ran to its end"),
            Ok(whp::Step::Wait(whp::Wait::Sleep(_))) => {}
            Ok(whp::Step::Wait(whp::Wait::Page { .. })) => panic!("an include"),
            Ok(whp::Step::Wait(whp::Wait::Later(_))) => panic!("no plugin is compiled in"),
            Ok(whp::Step::Wait(whp::Wait::Append { .. })) => panic!("no page logs to a file"),
            Err(r) => break r,
        }
    };
    assert_eq!(
        err.what,
        "an object id PHP's server gives in OPcache's order"
    );
    assert_eq!(err.line, 6);
    assert_eq!(got, b"f1:\n");
}

/// A throwable no frame caught, under `whp serve`, is printed in the HTML form of PHP's server:
/// the output before it first, its text escaped but for the path and line it was thrown at, and
/// the request's end after it. On the command line the plain form, and the status 255 either way.
#[test]
fn an_uncaught_throwable_is_printed_as_phps_server_prints_it_where_served() {
    let src = concat!(
        "<?php\n",
        "// served\n",
        "class D { function __construct(public $n) {} function __destruct() { echo \"~\", $this->n, \"\\n\"; } }\n",
        "class M { function go($s) { throw new LogicException(\"msg <b>&amp;</b> 'q' \\\"dq\\\"\\nline2\", 0, new Exception(\"inner <i>\")); } }\n",
        "$a = new D('a');\n",
        "echo \"before\\n\";\n",
        "(new M)->go(\"<arg>&\");\n",
    );
    let trace = "Stack trace:\n#0 /w/u.php(7): M->go('<arg>&')\n#1 {main}";
    let served = format!(
        "before\n<br />\n<b>Fatal error</b>:  Uncaught Exception: inner &lt;i&gt; in /w/u.php:4\n{h}\n\nNext LogicException: msg &lt;b&gt;&amp;amp;&lt;/b&gt; 'q' &quot;dq&quot;\nline2 in /w/u.php:4\n{h}\n  thrown in <b>/w/u.php</b> on line <b>4</b><br />\n~a\n",
        h = trace
            .replace("->", "-&gt;")
            .replace("<arg>&", "&lt;arg&gt;&amp;"),
    );
    let plain = format!(
        "before\n\nFatal error: Uncaught Exception: inner <i> in /w/u.php:4\n{trace}\n\nNext LogicException: msg <b>&amp;</b> 'q' \"dq\"\nline2 in /w/u.php:4\n{trace}\n  thrown in /w/u.php on line 4\n~a\n",
    );
    let page: &'static Page =
        Box::leak(Box::new(compile_page(b"/w/u.php", src.as_bytes()).unwrap()));
    let store = Files::default();
    for (serve, want) in [(true, served), (false, plain)] {
        let mut got = Vec::new();
        let mut request = whp::Request::new(&store, page);
        if serve {
            request.served();
        }
        let whp::Step::Done(outcome) = request.resume(&mut got).unwrap() else {
            panic!("a page that waits")
        };
        assert_eq!(String::from_utf8_lossy(&got), want);
        assert_eq!(outcome.status, 255);
    }
}

/// Under `whp serve`, a warning is printed in the HTML form of PHP's server, its text as it is,
/// where the command line prints its own form; `display_errors=stderr` writes it into the page
/// there, and `html_errors` turned off gives the command line's form. PHP 8.5.13's bytes, read
/// under `php -S` and on its command line.
#[test]
fn a_warning_is_printed_as_phps_server_prints_it_where_served() {
    let w = |n: &str, file: &str, line: u32| {
        format!(
            "<br />\n<b>Warning</b>:  Undefined variable ${n} in <b>/w/{file}.php</b> on line <b>{line}</b><br />\n"
        )
    };
    let basic = concat!(
        "<?php\n",
        "echo \"a\";\n",
        "$x = $u1;\n",
        "echo \"b\\n\";\n",
        "$y = $u2;\n",
        "echo \"c\";\n",
        "$z = $u3 . $u4;\n",
        "echo \"\\nend\\n\";\n",
    );
    let served = format!(
        "a{}b\n{}c{}{}\nend\n",
        w("u1", "form_basic", 3),
        w("u2", "form_basic", 5),
        w("u3", "form_basic", 7),
        w("u4", "form_basic", 7),
    );
    let plain = "a\nWarning: Undefined variable $u1 in /w/form_basic.php on line 3\nb\n\nWarning: \
                 Undefined variable $u2 in /w/form_basic.php on line 5\nc\nWarning: Undefined \
                 variable $u3 in /w/form_basic.php on line 7\n\nWarning: Undefined variable $u4 \
                 in /w/form_basic.php on line 7\n\nend\n";
    let ctl = concat!(
        "<?php\n",
        "echo \"a\\n\";\n",
        "ini_set('display_errors', 'stderr');\n",
        "$x = $u1;\n",
        "ini_set('display_errors', '1');\n",
        "ini_set('html_errors', '0');\n",
        "$x = $u2;\n",
        "ini_set('html_errors', '1');\n",
        "// the log is a later step's\n",
        "$x = $u3;\n",
        "echo \"end\\n\";\n",
    );
    let ctl_served = format!(
        "a\n{}\nWarning: Undefined variable $u2 in /w/srv_ctl.php on line 7\n{}end\n",
        w("u1", "srv_ctl", 4),
        w("u3", "srv_ctl", 10),
    );
    let keys = concat!(
        "<?php\n",
        "$a = [];\n",
        "echo $a['<b>&\"x\"'] ?? '', \"\\n\";\n",
        "$x = $a['<b>&\"x\"'];\n",
        "echo \"end\\n\";\n",
    );
    let keys_served = "\n<br />\n<b>Warning</b>:  Undefined array key \"<b>&\"x\"\" in \
                       <b>/w/form_html_chars.php</b> on line <b>4</b><br />\nend\n";
    let store = Files::default();
    let cases = [
        ("/w/form_basic.php", basic, true, served),
        ("/w/form_basic.php", basic, false, plain.to_string()),
        ("/w/srv_ctl.php", ctl, true, ctl_served),
        (
            "/w/form_html_chars.php",
            keys,
            true,
            keys_served.to_string(),
        ),
    ];
    for (path, src, serve, want) in cases {
        let page: &'static Page = Box::leak(Box::new(
            compile_page(path.as_bytes(), src.as_bytes()).unwrap(),
        ));
        let mut got = Vec::new();
        let mut request = whp::Request::new(&store, page);
        if serve {
            request.served();
        }
        let whp::Step::Done(outcome) = request.resume(&mut got).unwrap() else {
            panic!("a page that waits")
        };
        assert_eq!(
            String::from_utf8_lossy(&got),
            want,
            "{path}, served: {serve}"
        );
        assert_eq!(outcome.status, 0);
        assert!(request.stderr().is_empty());
    }
}

/// Under `whp serve`, a message that is not UTF-8 is printed with U+FFFD for each piece that is
/// not, as PHP's server prints it.
#[test]
fn an_uncaught_message_not_utf8_is_printed_as_phps_server_prints_it() {
    let cases = [
        "\\xC3",
        "\\xE2\\x82",
        "\\xF0\\x9F\\x98",
        "\\x80",
        "\\xC0\\xAF",
        "\\xED\\xA0\\x80",
        "\\xF4\\x90\\x80\\x80",
        "\\xFF",
        "\\xE2\\x82\\xAC",
        "\\xC3\\xC3\\xA9",
        "\\xE2\\x28\\xA1",
        "\\xF0\\x28\\x8C\\xBC",
        "\\xC1\\xBF",
        "\\xE0\\x80\\xAF",
        "\\xF8\\x88\\x80\\x80\\x80",
        "\\xEF\\xBF\\xBF",
        "\\xF0\\x90\\x80",
    ];
    let message: Vec<String> = cases
        .iter()
        .enumerate()
        .map(|(i, c)| format!("[{i}:\" . \"{c}\" . \"]"))
        .collect();
    let src = format!("<?php\nthrow new Exception(\"{}\");\n", message.join(""));
    let page: &'static Page =
        Box::leak(Box::new(compile_page(b"/w/u.php", src.as_bytes()).unwrap()));
    let store = Files::default();
    let mut got = Vec::new();
    let mut request = whp::Request::new(&store, page);
    request.served();
    while !matches!(request.resume(&mut got).unwrap(), whp::Step::Done(_)) {}
    let r = "\u{fffd}";
    let want = format!(
        "<br />\n<b>Fatal error</b>:  Uncaught Exception: [0:{r}][1:{r}][2:{r}][3:{r}][4:{r}{r}][5:{r}][6:{r}][7:{r}][8:\u{20ac}][9:{r}\u{e9}][10:{r}({r}][11:{r}({r}{r}][12:{r}{r}][13:{r}][14:{r}{r}{r}{r}{r}][15:\u{ffff}][16:{r}] in /w/u.php:2\nStack trace:\n#0 {{main}}\n  thrown in <b>/w/u.php</b> on line <b>2</b><br />\n"
    );
    assert_eq!(String::from_utf8_lossy(&got), want);
}

/// Served with no HTTP request given, nothing fills the superglobals: a page that reaches one, or
/// `$GLOBALS` as a whole, is refused at the line that does, by name; `$argv` and `$argc` are
/// plain variables, as under PHP's server.
#[test]
fn the_superglobals_are_refused_where_the_host_fills_none() {
    let store = Files::default();
    let served = |src: &str| {
        let page: &'static Page =
            Box::leak(Box::new(compile_page(b"/w/s.php", src.as_bytes()).unwrap()));
        let mut got = Vec::new();
        let mut request = Request::new(&store, page);
        request.served();
        let result = loop {
            match request.resume(&mut got) {
                Ok(Step::Done(_)) => break Ok(()),
                Ok(_) => {}
                Err(r) => break Err(r),
            }
        };
        (String::from_utf8_lossy(&got).into_owned(), result)
    };
    let unfilled = ", which the request's host does not fill";
    for (src, what, line) in [
        ("<?php\necho 'a';\necho $_GET['x'] ?? 'b';", "$_GET", 3),
        (
            "<?php\necho 'a';\nfunction f() { return count($_SERVER); }\necho f();",
            "$_SERVER",
            3,
        ),
        (
            "<?php\necho 'a';\necho count($GLOBALS);",
            "$GLOBALS as a whole",
            3,
        ),
        (
            "<?php\necho 'a';\n$n = '_ENV';\necho isset($$n) ? 'y' : 'n';",
            "$_ENV",
            4,
        ),
    ] {
        let (out, result) = served(src);
        let r = result.expect_err(src);
        let what = format!("{what}{unfilled}");
        assert_eq!(
            (out.as_str(), r.what.as_str(), r.line),
            ("a", what.as_str(), line),
            "{src}"
        );
    }
    let (out, result) = served("<?php echo isset($argv) ? 'y' : 'n', isset($argc) ? 'y' : 'n';");
    assert!(result.is_ok());
    assert_eq!(out, "nn");
}

/// What `whp serve` hands a request fills it as PHP's server fills it: `$_SERVER` in its order,
/// with the headers joined and keyed and the credentials read; `$_GET` and `$_COOKIE` read off the
/// query and the `Cookie` header, `$_POST` and `$_FILES` off a `POST`'s form; `$_REQUEST` the
/// query, the form and the cookies merged; `$GLOBALS` holding the four made for every request,
/// then the rest as the page names them. A request holding more input variables than PHP takes is
/// refused before its page.
#[test]
fn an_http_request_fills_the_superglobals_as_phps_server_does() {
    let store = Files::default();
    let given = |query: &str, headers: &[(&str, &str)]| whp::HttpRequest {
        document_root: b"/w".to_vec(),
        remote_addr: b"127.0.0.1".to_vec(),
        remote_port: 40000,
        software: b"whp/test".to_vec(),
        protocol: b"HTTP/1.0".to_vec(),
        server_name: b"127.0.0.1".to_vec(),
        server_port: 8000,
        target: format!("/s.php/x?{query}").into_bytes(),
        method: b"GET".to_vec(),
        script_name: b"/s.php".to_vec(),
        path_info: Some(b"/x".to_vec()),
        query: query.as_bytes().to_vec(),
        headers: headers
            .iter()
            .map(|(n, v)| (n.as_bytes().to_vec(), v.as_bytes().to_vec()))
            .collect(),
        env: vec![(b"X".to_vec(), b"1".to_vec())],
        time: std::time::Duration::from_secs(1_700_000_000),
        input_read: None,
        form: whp::Form::default(),
    };
    let served = |src: &str, http: whp::HttpRequest| {
        let page: &'static Page =
            Box::leak(Box::new(compile_page(b"/w/s.php", src.as_bytes()).unwrap()));
        let mut got = Vec::new();
        let mut request = Request::new(&store, page);
        request.http(http);
        let result = loop {
            match request.resume(&mut got) {
                Ok(Step::Done(_)) => break Ok(()),
                Ok(_) => {}
                Err(r) => break Err(r),
            }
        };
        (String::from_utf8_lossy(&got).into_owned(), result)
    };
    let page = concat!(
        "<?php\n",
        "echo implode(',', array_keys($GLOBALS)), \"\\n\";\n",
        "foreach ($_SERVER as $k => $v) echo $k, '=', $v, \"\\n\";\n",
        "echo json_encode([$_GET, $_COOKIE, $_REQUEST, $_ENV]), \"\\n\";\n",
    );
    let headers = [
        ("Host", "h"),
        ("X-Foo", "1"),
        ("Cookie", "a=c; c[]=1; a=2; g=%41+b"),
        ("x-foo", "2"),
        ("Content-Type", "t"),
        ("Proxy", "p"),
        ("Authorization", "Basic dXNlcjpwYXNz"),
    ];
    let (out, result) = served(page, given("a=g&b.c[d]=1&e[]=x&e[]=y", &headers));
    assert!(result.is_ok(), "{result:?}");
    let want = concat!(
        "_GET,_POST,_COOKIE,_FILES,_SERVER,_REQUEST,_ENV\n",
        "DOCUMENT_ROOT=/w\nREMOTE_ADDR=127.0.0.1\nREMOTE_PORT=40000\nSERVER_SOFTWARE=whp/test\n",
        "SERVER_PROTOCOL=HTTP/1.0\nSERVER_NAME=127.0.0.1\nSERVER_PORT=8000\n",
        "REQUEST_URI=/s.php/x?a=g&b.c[d]=1&e[]=x&e[]=y\nREQUEST_METHOD=GET\nSCRIPT_NAME=/s.php\n",
        "SCRIPT_FILENAME=/w/s.php\nPATH_INFO=/x\nPHP_SELF=/s.php/x\n",
        "QUERY_STRING=a=g&b.c[d]=1&e[]=x&e[]=y\n",
        "HTTP_HOST=h\nHTTP_X_FOO=1, 2\nHTTP_COOKIE=a=c; c[]=1; a=2; g=%41+b\n",
        "CONTENT_TYPE=t\nHTTP_CONTENT_TYPE=t\nHTTP_AUTHORIZATION=Basic dXNlcjpwYXNz\n",
        "PHP_AUTH_USER=user\nPHP_AUTH_PW=pass\nREQUEST_TIME_FLOAT=1700000000\nREQUEST_TIME=1700000000\n",
        "[{\"a\":\"g\",\"b_c\":{\"d\":\"1\"},\"e\":[\"x\",\"y\"]},",
        "{\"a\":\"c\",\"c\":[\"1\"],\"g\":\"A+b\"},",
        "{\"a\":\"c\",\"b_c\":{\"d\":\"1\"},\"e\":[\"x\",\"y\"],\"c\":[\"1\"],\"g\":\"A+b\"},",
        "{\"X\":\"1\"}]\n",
    );
    assert_eq!(out, want);

    let bare = "<?php echo implode(',', array_keys($GLOBALS)), isset($argv) ? 'y' : 'n';";
    let (out, result) = served(bare, given("", &[]));
    assert!(result.is_ok());
    assert_eq!(out, "_GET,_POST,_COOKIE,_FILESn");

    // A query past max_input_vars keeps its first 1000, and PHP warns before the page.
    let many = (1..=1001)
        .map(|i| format!("v{i}=1"))
        .collect::<Vec<_>>()
        .join("&");
    let count = "<?php echo count($_GET);";
    let (out, result) = served(count, given(&many, &[]));
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        out,
        "<br />\n<b>Warning</b>:  PHP Request Startup: Input variables exceeded 1000. To increase \
         the limit change max_input_vars in php.ini. in <b>Unknown</b> on line <b>0</b><br />\n1000"
    );
    let (_, result) = served(page, given(&vec!["v=1"; 1000].join("&"), &[]));
    assert!(result.is_ok());

    // A POST's form: `$_POST` read off it and merged into `$_REQUEST` between the query and the
    // cookies, each array into the one before, and `$_FILES` its file parts' six keys each.
    let post = "<?php echo json_encode([$_POST, $_REQUEST, $_FILES]);";
    let mut http = given("a[]=g1&a[x]=gx&s=g", &[("Cookie", "s=c")]);
    http.method = b"POST".to_vec();
    http.form = whp::read_form(&whp::BodyForm::Urlencoded, b"a[]=p1&s[]=p").unwrap();
    let (out, result) = served(post, http);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        out,
        "[{\"a\":[\"p1\"],\"s\":[\"p\"]},{\"a\":{\"0\":\"p1\",\"x\":\"gx\"},\"s\":\"c\"},[]]"
    );
    let body = concat!(
        "--B\r\nContent-Disposition: form-data; name=\"f\"; filename=\"d/x.txt\"\r\n",
        "Content-Type: text/plain\r\n\r\nhello\r\n",
        "--B\r\nContent-Disposition: form-data; name=\"g[a][]\"; filename=\"\"\r\n\r\n\r\n",
        "--B\r\nContent-Disposition: form-data; name=\"k\"\r\n\r\nv\r\n--B--\r\n",
    );
    let mut http = given("", &[]);
    http.method = b"POST".to_vec();
    http.form = whp::read_form(&whp::BodyForm::Multipart(b"B".to_vec()), body.as_bytes()).unwrap();
    http.form.uploads[0].tmp_name = b"/t/phpX".to_vec();
    let (out, result) = served(post, http);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        out,
        concat!(
            "[{\"k\":\"v\"},{\"k\":\"v\"},{\"f\":{\"name\":\"x.txt\",\"full_path\":\"d\\/x.txt\",",
            "\"type\":\"text\\/plain\",\"tmp_name\":\"\\/t\\/phpX\",\"error\":0,\"size\":5},",
            "\"g\":{\"name\":{\"a\":[\"\"]},\"full_path\":{\"a\":[\"\"]},\"type\":{\"a\":[\"\"]},",
            "\"tmp_name\":{\"a\":[\"\"]},\"error\":{\"a\":[4]},\"size\":{\"a\":[0]}}}]"
        )
    );
}
