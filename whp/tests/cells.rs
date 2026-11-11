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

#[test]
fn every_request_leaves_no_cell_and_no_block_bytes() {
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
    for page in &pages {
        let dir = page.parent().unwrap().canonicalize().unwrap();
        let Ok(entry) = Disk.load(page.as_os_str().as_bytes(), dir.as_os_str().as_bytes()) else {
            continue;
        };
        let _ = whp::run(&Disk, entry, &mut Vec::new());
        let (cells, bytes) = (whp::live_cells(), whp::live_block_bytes());
        if cells != 0 || bytes != 0 {
            left.push(format!("{}: {cells} cells, {bytes} bytes", page.display()));
        }
    }
    assert!(left.is_empty(), "{}", left.join("\n"));
}
