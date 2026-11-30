// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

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

/// Runs a page with the audit on, to its end or its refusal; a sleep is not waited.
fn audited(store: &Files, page: &Path, dir: &Path) {
    let Ok(entry) = store.load(
        page.as_os_str().as_bytes(),
        dir.as_os_str().as_bytes(),
        dir.as_os_str().as_bytes(),
    ) else {
        return;
    };
    let mut request = Request::new(store, entry);
    request.audit_counts();
    let mut out = Vec::new();
    loop {
        match request.resume(&mut out) {
            Ok(Step::Wait(Wait::Page {
                path,
                from_dir,
                cwd,
                ..
            })) => match store.load(&path, &from_dir, &cwd) {
                Ok(p) => request.loaded(p),
                Err(_) => return,
            },
            Ok(Step::Wait(Wait::Sleep(_))) => {}
            Ok(Step::Wait(Wait::Later(_))) => panic!("no plugin is compiled in"),
            Ok(Step::Wait(Wait::Append { .. })) => panic!("no page logs to a file"),
            Ok(Step::Done(_)) | Err(_) => return,
        }
    }
}

#[test]
fn every_holder_count_is_exact_on_every_page() {
    let dirs: Vec<PathBuf> = [
        "../tests/pages",
        "../tests/refuse",
        "../tests/whp",
        "../tests/whp/refuse",
    ]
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
        .load(
            page.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
        )
        .expect("the page compiles");
    let mut request = Request::new(&store, entry);
    request.audit_counts();
    match request.resume(&mut Vec::new()) {
        Ok(Step::Done(_)) => {}
        other => panic!("the page stopped: {other:?}"),
    }
}

/// Objects through methods: `$this` held by each call's frame, constructors with promoted
/// parameters, `new` made before its arguments, chains returning `$this`, `?->` on null, a
/// method's statics, `instanceof` and the casts. Every count of holders is exact after every
/// instruction, and the page gives PHP's bytes.
#[test]
fn every_holder_count_is_exact_through_methods() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("counts_methods");
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join("methods.php");
    std::fs::write(
        &page,
        r#"<?php
class Box { public $items = []; public $tag; function __construct(public $owner = null, $tag = "t") { $this->tag = $tag . "ag"; } function add($x) { $this->items[] = $x; return $this; } function first() { return $this->items[0] ?? null; } function self() { return $this; } }
class Node { public $next; function __construct(public $v) {} function link($n) { $this->next = $n; return $n; } function at($k) { return $k == 0 ? $this : $this->next?->at($k - 1); } }
function fill($b) { return $b->add(new Node(str_repeat("n", 2)))->add([new Node(1)]); }
$b = new Box(new Box, "x");
fill($b)->add($b->owner)->self()->add(new Box($b));
$h = new Node(0); $h->link(new Node(1))->link(new Node(2));
echo $h->at(2)->v, $h->at(5)?->v ?? "-", $b->first()->v, count($b->items), "\n";
class Keep { function hold($o) { static $kept = []; $kept[] = $o; return count($kept); } }
$k = new Keep; $k->hold(new Node("s")); $k->hold($h->next); echo (new Keep)->hold($k), "\n";
$n = null; var_dump($n?->add(new Box), $n?->items[0]->v);
$made = new Box(null, "y"); $made->owner = $made; unset($made);
$c = new Box((object) ['p' => new Node(3)]); $arr = (array) $c; settype($arr, "object"); var_dump($arr->owner->p->v);
var_dump($b->items[1][0] instanceof Node, $b instanceof $h, new Box() instanceof Box);
print_r($h);
"#,
    )
    .unwrap();
    let want = r#"2-nn4
3
NULL
NULL
int(3)
bool(true)
bool(false)
bool(true)
Node Object
(
    [next] => Node Object
        (
            [next] => Node Object
                (
                    [next] => 
                    [v] => 2
                )

            [v] => 1
        )

    [v] => 0
)
"#;
    let store = Files::default();
    let dir = dir.canonicalize().unwrap();
    let entry = store
        .load(
            page.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
        )
        .expect("the page compiles");
    let mut request = Request::new(&store, entry);
    request.audit_counts();
    let mut out = Vec::new();
    match request.resume(&mut out) {
        Ok(Step::Done(_)) => {}
        other => panic!("the page stopped: {other:?}"),
    }
    assert_eq!(String::from_utf8_lossy(&out), want);
}

/// Objects as values: `foreach` over objects by value and by reference, properties made and
/// unset as a walk goes, a reference left by a walk written through; comparisons of nested
/// objects; and the three printers on objects nested in arrays and objects, `*RECURSION*` among
/// them. Every count of holders is exact after every instruction, and the page gives PHP's bytes.
#[test]
fn every_holder_count_is_exact_through_objects_as_values() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("counts_values");
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join("values.php");
    std::fs::write(
        &page,
        r#"<?php
#[AllowDynamicProperties]
class P { public $a = 1; public $b = [2]; public $c; }
function walk($o) { $s = ""; foreach ($o as $k => $v) { $s .= $k; if ($k == "a") { $o->d = new P; unset($o->b); } } return $s; }
$p = new P; $p->c = new P; echo walk($p), "\n";
foreach ($p as $k => &$v) { if (is_int($v)) $v = $v * 10; } unset($v);
$pc = $p->c; foreach ($pc as $k => &$v) { $v = [$k]; } echo $p->c->a[0], "\n";
foreach ((object) ['x' => new stdClass, 'y' => 2] as $k => $v) { echo $k, gettype($v); } echo "\n";
function byref() { $o = new P; foreach ($o as &$v) { $v = new stdClass; } return $o; }
$r = byref(); unset($v);
$q = new P; $q->c = new P; $q2 = new P; $q2->c = new P;
var_dump($q == $q2, $q < $q2, $q <=> $q2, $q === $q2, $q == new stdClass, $q > "s", $q < [1], $q == null);
$q2->c->a = 2; var_dump($q == $q2, $q < $q2, $q2 <=> $q);
$s1 = (object) ['k' => [new P]]; $s2 = (object) ['k' => [new P]]; var_dump($s1 == $s2, in_array($s1, [$s2]), array_search($s1, ['z' => 0, 'w' => $s2], true));
var_export([$p, 'r' => $r, 's' => $s1]); echo "\n";
print_r($p); echo print_r($s1, true);
$n = new stdClass; $n->self = $n; $n->list = [$n, $q]; var_dump($n); print_r($n); echo "\n";
echo spl_object_id($q), " ", spl_object_hash($q), " ", get_class($q), " ", count(get_object_vars($p)), "\n";
var_dump(property_exists($p, 'd'), property_exists('P', 'd'), method_exists('p', 'nope'), get_class_methods($p));
"#,
    )
    .unwrap();
    let want = r#"acd
a
xobjectyinteger
bool(true)
bool(false)
int(0)
bool(false)
bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
bool(true)
int(1)
bool(true)
bool(true)
bool(false)
array (
  0 => 
  \P::__set_state(array(
     'a' => 10,
     'c' => 
    \P::__set_state(array(
       'a' => 
      array (
        0 => 'a',
      ),
       'b' => 
      array (
        0 => 'b',
      ),
       'c' => 2,
    )),
     'd' => 
    \P::__set_state(array(
       'a' => 1,
       'b' => 
      array (
        0 => 2,
      ),
       'c' => NULL,
    )),
  )),
  'r' => 
  \P::__set_state(array(
     'a' => 
    (object) array(
    ),
     'b' => 
    (object) array(
    ),
     'c' => 
    (object) array(
    ),
  )),
  's' => 
  (object) array(
     'k' => 
    array (
      0 => 
      \P::__set_state(array(
         'a' => 1,
         'b' => 
        array (
          0 => 2,
        ),
         'c' => NULL,
      )),
    ),
  ),
)
P Object
(
    [a] => 10
    [c] => P Object
        (
            [a] => Array
                (
                    [0] => a
                )

            [b] => Array
                (
                    [0] => b
                )

            [c] => 2
        )

    [d] => P Object
        (
            [a] => 1
            [b] => Array
                (
                    [0] => 2
                )

            [c] => 
        )

)
stdClass Object
(
    [k] => Array
        (
            [0] => P Object
                (
                    [a] => 1
                    [b] => Array
                        (
                            [0] => 2
                        )

                    [c] => 
                )

        )

)
object(stdClass)#16 (2) {
  ["self"]=>
  *RECURSION*
  ["list"]=>
  array(2) {
    [0]=>
    *RECURSION*
    [1]=>
    object(P)#8 (3) {
      ["a"]=>
      int(1)
      ["b"]=>
      array(1) {
        [0]=>
        int(2)
      }
      ["c"]=>
      object(P)#9 (3) {
        ["a"]=>
        int(1)
        ["b"]=>
        array(1) {
          [0]=>
          int(2)
        }
        ["c"]=>
        NULL
      }
    }
  }
}
stdClass Object
(
    [self] => stdClass Object
 *RECURSION*
    [list] => Array
        (
            [0] => stdClass Object
 *RECURSION*
            [1] => P Object
                (
                    [a] => 1
                    [b] => Array
                        (
                            [0] => 2
                        )

                    [c] => P Object
                        (
                            [a] => 1
                            [b] => Array
                                (
                                    [0] => 2
                                )

                            [c] => 
                        )

                )

        )

)

8 00000000000000080000000000000000 P 3
bool(true)
bool(false)
bool(false)
array(0) {
}
"#;
    let store = Files::default();
    let dir = dir.canonicalize().unwrap();
    let entry = store
        .load(
            page.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
        )
        .expect("the page compiles");
    let mut request = Request::new(&store, entry);
    request.audit_counts();
    let mut out = Vec::new();
    match request.resume(&mut out) {
        Ok(Step::Done(_)) => {}
        other => panic!("the page stopped: {other:?}"),
    }
    assert_eq!(String::from_utf8_lossy(&out), want);
}

/// A page whose destructors run at each of PHP's moments: `unset`, `= null`, a reassignment once
/// the new value is built, a discarded `new`, a discarded return value (let go before the call's
/// variables) and a kept one, a returning call's variables in the order its code names them, its
/// parameter first, temporaries before the `echo` that read them prints, removed elements, an
/// array's elements in order, an object before what it holds, a reference held once, destructors
/// that sleep, that make and drop objects, that keep `$this`, and that let go of another object,
/// a destructor called by hand, and the ids freed in PHP's order.
const DESTRUCTORS: &str = r#"<?php
#[AllowDynamicProperties]
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } function m() { $l = new D("m-local"); return $this->n; } }
class Nap { function __construct(public $n) {} function __destruct() { usleep(1000); echo "~nap", $this->n, " "; } }
class Maker { function __destruct() { echo "~maker "; $a = new D("made"); $b = [new D("in-arr")]; $b = null; echo "made-end "; } }
class Keeper { public $n = "kept"; function __destruct() { echo "~keeper "; $GLOBALS['saved'] = $this; } }
class Outer { public $in; function __construct() { $this->in = new D("inner"); } function __destruct() { echo "~outer "; } }
class Killer { function __destruct() { echo "~killer "; global $victim; $victim = null; echo "killer-end "; } }
function local() { $p = new D("p"); $q = new D("q"); echo "body "; }
function give() { $t = new D("tmp"); return new D("given"); }
function keep($arg) { $x = new D("x"); unset($x); $x = new D("x2"); $y = new D("y"); return "ret"; }
echo "unset: "; $a = new D(1); unset($a); echo "\n";
echo "null: "; $a = new D(2); $a = null; echo "\n";
echo "reassign: "; $a = new D(3); $a = new D(4); echo "| "; $a = 0; echo "\n";
echo "new: "; new D(5); echo "\n";
echo "return: "; give(); echo "| "; $g = give(); echo "| "; $g = null; echo "\n";
echo "locals: "; local(); echo "\n";
echo "order: "; echo keep(new D("arg")), "\n";
echo "temp: "; echo (new D(6))->n, " ", (new D(7))->m(), "\n";
echo "elem: "; $arr = ['x' => new D(8), 'y' => new D(9)]; unset($arr['x']); echo "| "; array_pop($arr); echo "\n";
echo "array: "; $arr = [new D(10), [new D(11), new D(12)], new D(13)]; $arr = null; echo "\n";
echo "holds: "; $o = new Outer; $o = null; echo "\n";
echo "ref: "; $r = new D(14); $s = &$r; unset($r); echo "| "; unset($s); echo "\n";
echo "nap: "; $z = new Nap(1); unset($z); echo "| "; function napper() { $l = new Nap(2); echo "in "; } napper(); echo "\n";
echo "maker: "; $m = new Maker; $m = null; echo "\n";
echo "keeper: "; $k = new Keeper; unset($k); echo $saved->n, " | "; unset($saved); echo "\n";
echo "nested: "; $victim = new D("victim"); $kl = new Killer; $kl = null; echo "\n";
echo "manual: "; $h = new D(15); $h->__destruct(); echo "| "; $h = null; echo "\n";
echo "ids: "; $i1 = new D("i1"); $i2 = new stdClass; $i3 = new D("i3"); $all = [$i1, $i2, $i3]; unset($i1, $i2, $i3); $all = null; $n = new stdClass; echo spl_object_id($n), "\n";
echo "end\n";
"#;

/// PHP's bytes for [`DESTRUCTORS`].
const DESTRUCTORS_OUT: &str = "unset: ~1 
null: ~2 
reassign: ~3 | ~4 
new: ~5 
return: ~given ~tmp | ~tmp | ~given 
locals: body ~p ~q 
order: ~x ~arg ~x2 ~y ret
temp: ~6 6 ~m-local ~7 7
elem: ~8 | ~9 
array: ~10 ~11 ~12 ~13 
holds: ~outer ~inner 
ref: | ~14 
nap: ~nap1 | in ~nap2 
maker: ~maker ~in-arr made-end ~made 
keeper: ~keeper kept | 
nested: ~killer ~victim killer-end 
manual: ~15 | ~15 
ids: ~i1 ~i3 3
end
";

/// Writes [`DESTRUCTORS`] to its own directory and gives back the page and the directory.
fn destructors_page(name: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join("destructors.php");
    std::fs::write(&page, DESTRUCTORS).unwrap();
    let dir = dir.canonicalize().unwrap();
    (page, dir)
}

/// Every destructor at its moment, each run as a call before the next instruction of the frame
/// whose release made it due: every count of holders is exact after every instruction, the
/// queue's and each destructor's `$this` among them, and the page gives PHP's bytes.
#[test]
fn every_holder_count_is_exact_through_destructors() {
    let (page, dir) = destructors_page("counts_destructors");
    let store = Files::default();
    let entry = store
        .load(
            page.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
        )
        .expect("the page compiles");
    let mut request = Request::new(&store, entry);
    request.audit_counts();
    let mut out = Vec::new();
    let mut sleeps = 0;
    loop {
        match request.resume(&mut out) {
            Ok(Step::Wait(Wait::Sleep(_))) => sleeps += 1,
            Ok(Step::Done(_)) => break,
            other => panic!("the page stopped: {other:?}"),
        }
    }
    assert_eq!(sleeps, 2, "each sleeping destructor waits once");
    assert_eq!(String::from_utf8_lossy(&out), DESTRUCTORS_OUT);
}

/// A request whose destructors sleep moves to another thread at each wait, the destructors'
/// frames and the releases owed after them with it, and still gives PHP's bytes.
#[test]
fn a_request_whose_destructor_sleeps_moves_between_threads() {
    let (page, dir) = destructors_page("counts_destructors_threads");
    let store = Files::default();
    let entry = store
        .load(
            page.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(),
        )
        .expect("the page compiles");
    let request = Request::new(&store, entry);
    let mut threads = Vec::new();
    let out = std::thread::scope(|s| {
        let (mut request, mut out) = (request, Vec::new());
        loop {
            let (step, back, there) = s
                .spawn(move || {
                    let step = request.resume(&mut out);
                    (step, (request, out), std::thread::current().id())
                })
                .join()
                .unwrap();
            (request, out) = back;
            threads.push(there);
            match step {
                Ok(Step::Wait(Wait::Sleep(_))) => {}
                Ok(Step::Done(_)) => break out,
                other => panic!("the page stopped: {other:?}"),
            }
        }
    });
    assert_eq!(threads.len(), 3, "the request waited at each sleep");
    assert!(threads.windows(2).all(|w| w[0] != w[1]));
    assert_eq!(String::from_utf8_lossy(&out), DESTRUCTORS_OUT);
}
