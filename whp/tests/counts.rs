// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every array's, every cell's and every object's count of holders is exact: each page of the
//! corpus runs with the audit on, up to its end or its refusal, and no count differs from the
//! holders found.

#![cfg(feature = "count")]

use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use whp::{Page, Refusal, Request, Step, Store, Wait, compile_page};

/// Pages read from disk once and kept.
#[derive(Default)]
struct Files {
    kept: Mutex<HashMap<PathBuf, &'static Page>>,
}

fn resolve(path: &[u8], from_dir: &[u8]) -> Option<PathBuf> {
    let p = Path::new(OsStr::from_bytes(path));
    let p = if p.is_absolute() {
        p.to_path_buf()
    } else {
        Path::new(OsStr::from_bytes(from_dir)).join(p)
    };
    p.canonicalize().ok()
}

impl Store for Files {
    fn kept(&self, path: &[u8], from_dir: &[u8]) -> Option<&'static Page> {
        let real = resolve(path, from_dir)?;
        self.kept.lock().unwrap().get(&real).copied()
    }

    fn load(&self, path: &[u8], from_dir: &[u8]) -> Result<&'static Page, Refusal> {
        let real =
            resolve(path, from_dir).ok_or_else(|| Refusal::at("a page that cannot be found", 0))?;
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

/// Runs a page with the audit on, to its end or its refusal; a sleep is not waited.
fn audited(store: &Files, page: &Path, dir: &Path) {
    let Ok(entry) = store.load(page.as_os_str().as_bytes(), dir.as_os_str().as_bytes()) else {
        return;
    };
    let mut request = Request::new(store, entry);
    request.audit_counts();
    let mut out = Vec::new();
    loop {
        match request.resume(&mut out) {
            Ok(Step::Wait(Wait::Page { path, from_dir })) => match store.load(&path, &from_dir) {
                Ok(p) => request.loaded(p),
                Err(_) => return,
            },
            Ok(Step::Wait(Wait::Sleep(_))) => {}
            Ok(Step::Done(_)) | Err(_) => return,
        }
    }
}

#[test]
fn every_holder_count_is_exact_on_every_page() {
    let dirs: Vec<PathBuf> = ["../tests/pages", "../tests/refuse"]
        .iter()
        .map(|d| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(d)
                .canonicalize()
                .unwrap()
        })
        .collect();
    let mut pages: Vec<(PathBuf, &Path)> = dirs
        .iter()
        .flat_map(|dir| {
            std::fs::read_dir(dir)
                .unwrap()
                .map(|e| (e.unwrap().path(), dir.as_path()))
        })
        .filter(|(p, _)| p.extension() == Some(OsStr::new("php")))
        .collect();
    pages.sort();
    assert!(pages.len() >= 700, "the corpus is missing pages");
    let quiet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut wrong = Vec::new();
    for (page, dir) in &pages {
        let store = Files::default();
        if let Err(e) = catch_unwind(AssertUnwindSafe(|| audited(&store, page, dir))) {
            let why = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            wrong.push(format!("{}: {why}", page.display()));
        }
    }
    std::panic::set_hook(quiet);
    assert!(
        wrong.is_empty(),
        "{} of {} pages:\n{}",
        wrong.len(),
        pages.len(),
        wrong.join("\n")
    );
}

/// Objects held from variables, elements, properties, statics, globals, parameters taken by
/// reference and one another, made and freed in calls and moved out of them: every object's
/// count of holders is exact after every instruction, and the page runs to its end.
#[test]
fn every_object_holder_count_is_exact() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("counts_objects");
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join("objects.php");
    std::fs::write(
        &page,
        r#"<?php
class Node { public $next; public $v = 0; public $tags = []; }
function build($n) { $head = null; for ($i = 0; $i < $n; $i++) { $x = new Node; $x->v = $i; $x->tags[] = "t" . $i; $x->next = $head; $head = $x; } return $head; }
$list = build(5);
$c = 0; for ($p = $list; $p; $p = $p->next) { $c += $p->v; }
function keep() { static $s; $s ??= new stdClass; $s->n = ($s->n ?? 0) + 1; return $s->n; }
keep(); keep();
$g = null;
function setg() { global $g; $g = new stdClass; $g->made = str_repeat("ab", 2); }
setg();
function byref(&$r) { $r = new stdClass; $r->w = "in" . "side"; }
byref($q);
function arr() { $o = new stdClass; $o->s = "x" . "y"; return [$o, [$o]]; }
$a = arr();
function into($holder) { $o = new stdClass; $o->s = "deep" . "er"; $holder->child = $o; }
$h = new stdClass; into($h); $h->child->child = $h->child;
function loops() { $a = new stdClass; $b = new stdClass; $a->b = $b; $b->a = $a; $a->s = "cyc" . "le"; }
loops();
$arr = ['o' => new Node]; $arr2 = $arr; $arr2['o']->v = 9; $arr2['o']->next = $arr['o'];
$w = new stdClass; $w->x = [1, 2]; $w->x[] = 3; $w->x['k'] = 'v'; $w->x['k'] .= 'w'; $w->x[1]++;
$m = new stdClass; $m->p = new stdClass; $m->p->q = [new stdClass]; $m->p->q[] = $m;
unset($m->p->q[0], $m->p);
$v = (object) ['1' => 'a', 'b' => [new Node]]; $r = (array) $v; $v->b[] = $r; $t = (object) $r;
var_dump($v, $t);
print_r($list); unset($list->next->next);
$big = [new stdClass, new stdClass]; $big = null;
"#,
    )
    .unwrap();
    let store = Files::default();
    let dir = dir.canonicalize().unwrap();
    let entry = store
        .load(page.as_os_str().as_bytes(), dir.as_os_str().as_bytes())
        .expect("the page compiles");
    let mut request = Request::new(&store, entry);
    request.audit_counts();
    match request.resume(&mut Vec::new()) {
        Ok(Step::Done(_)) => {}
        other => panic!("the page stopped: {other:?}"),
    }
}
