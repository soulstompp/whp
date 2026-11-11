// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every array's and every cell's count of holders is exact: each page of the corpus runs with
//! the audit on, up to its end or its refusal, and no count differs from the holders found.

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
