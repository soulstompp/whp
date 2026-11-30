// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! whp's count of PHP's memory is never below PHP's own on a page holding PDO's statements: each
//! page of `tests/settings/refuse/` named `mem_pdo_*` prints a label and `memory_get_usage()` on
//! each line, and run with PDO compiled in and `memory_get_usage()` answering whp's count, every
//! line gives a number no smaller than the one PHP gave on that line, as `<page>.out` holds it;
//! and a line labelled `kept by each …`, what each of a thousand repeated steps left in the
//! count, gives no more than PHP's.

#![cfg(feature = "count")]

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use whp::plugin::Host;
use whp::{Page, Refusal, Request, Step, Store, Wait, compile_page};

/// A store holding one page, kept from the start.
struct One(&'static Page);

impl Store for One {
    fn kept(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Option<&'static Page> {
        Some(self.0)
    }

    fn load(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Result<&'static Page, Refusal> {
        Ok(self.0)
    }
}

/// Wakes the thread that waits on a future.
struct Unpark(std::thread::Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// What `future` gives, waited on by this thread.
fn wait_on<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::park(),
        }
    }
}

fn pages() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/settings/refuse");
    let mut pages: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.extension().is_some_and(|e| e == "php")
                && p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("mem_pdo_")
        })
        .collect();
    pages.sort();
    pages
}

/// What the page gives with PDO compiled in and `memory_get_usage()` answering whp's count.
fn counted(page: &Path, host: &'static Host) -> String {
    let source = std::fs::read(page).unwrap();
    let path = page.to_string_lossy().into_owned();
    let page: &'static Page = Box::leak(Box::new(
        compile_page(path.as_bytes(), &source).expect("the page compiles"),
    ));
    let store = One(page);
    let mut out = Vec::new();
    let mut request = Request::new(&store, page);
    request.plugins(host);
    request.count_memory();
    loop {
        match request.resume(&mut out) {
            Ok(Step::Done(_)) => break,
            Ok(Step::Wait(Wait::Sleep(_))) => {}
            Ok(Step::Wait(Wait::Later(later))) => request.answered(wait_on(later)),
            Ok(Step::Wait(_)) => panic!("the page waits on a page"),
            Err(r) => panic!("{path}: {r}"),
        }
    }
    String::from_utf8(out).unwrap()
}

/// A line's label and the number after it.
fn reading(line: &str) -> (&str, i64) {
    let (label, n) = line.rsplit_once(' ').expect("a label and a number");
    (label, n.parse().expect("a number"))
}

/// Whether whp's number on a line stands against PHP's: what each of a page's repeated steps
/// keeps (a line labelled `kept by each …`) never more than PHP's, the count never below.
fn stands(label: &str, ours: i64, theirs: i64) -> bool {
    match label.starts_with("kept by each ") {
        true => ours <= theirs,
        false => ours >= theirs,
    }
}

#[test]
fn the_count_is_never_below_phps_with_statements_held() {
    let host: &'static Host = Box::leak(Box::new(whp_pdo::compiled_in(Host::new())));
    let mut wrong = Vec::new();
    let mut awaiting = Vec::new();
    for page in pages() {
        let name = page.file_stem().unwrap().to_string_lossy().into_owned();
        let ours = counted(&page, host);
        let Ok(theirs) = std::fs::read_to_string(page.with_extension("out")) else {
            eprintln!("{name}, whp's count:\n{ours}");
            awaiting.push(name);
            continue;
        };
        let (ours, theirs): (Vec<&str>, Vec<&str>) =
            (ours.lines().collect(), theirs.lines().collect());
        if ours.len() != theirs.len() {
            wrong.push(format!(
                "{name}: {} lines, where PHP gave {}",
                ours.len(),
                theirs.len()
            ));
            continue;
        }
        for (o, t) in ours.iter().zip(&theirs) {
            let ((ol, on), (tl, tn)) = (reading(o), reading(t));
            if ol != tl || !stands(ol, on, tn) {
                wrong.push(format!("{name}: {o:?}, where PHP gave {t:?}"));
            }
        }
    }
    if !awaiting.is_empty() {
        eprintln!(
            "{} pages await their output from the oracle: {}",
            awaiting.len(),
            awaiting.join(", ")
        );
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
