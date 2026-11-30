// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A page's requests leave the process's resident memory where its first ones left it: run by
//! `whp run --repeat` on one worker, under the allocator tuned as the round reads it (no
//! per-thread cache of freed chunks, memory handed back only past 128 MB), every request from the
//! tenth on ends with the resident memory the tenth ended with, in each of three processes.
//! `random_randomizer_shown` puts objects in and out of the collector's buffer all through its
//! run.

#![cfg(feature = "round")]

use std::path::Path;
use std::process::{Command, Stdio};

const TUNED: &str = "glibc.malloc.tcache_count=0:glibc.malloc.trim_threshold=134217728";
const PAGES: [&str; 1] = ["random_randomizer_shown"];
const REPEAT: usize = 200;
const SETTLED: usize = 10;
const PROCESSES: usize = 3;

/// The value of `field` in one line of the round.
fn field(line: &str, field: &str) -> i64 {
    let key = format!("\"{field}\":");
    let at = line.find(&key).expect("the field") + key.len();
    let rest = &line[at..];
    let end = rest.find([',', '}']).expect("the field's end");
    rest[..end].parse().expect("a number")
}

#[test]
fn a_page_s_requests_leave_the_resident_memory_as_its_first_ones_did() {
    let pages = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/pages")
        .canonicalize()
        .unwrap();
    let mut grew = Vec::new();
    for page in PAGES {
        for process in 0..PROCESSES {
            let round = Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("resident-{page}-{process}.jsonl"));
            let status = Command::new(env!("CARGO_BIN_EXE_whp"))
                .env("GLIBC_TUNABLES", TUNED)
                .args([
                    "run",
                    "--repeat",
                    &REPEAT.to_string(),
                    "--workers",
                    "1",
                    "--round",
                ])
                .arg(&round)
                .arg(format!("{page}.php"))
                .current_dir(&pages)
                .stdout(Stdio::null())
                .status()
                .unwrap();
            assert!(status.success(), "{page}: whp ended {status}");
            let text = std::fs::read_to_string(&round).unwrap();
            let rows: Vec<(i64, i64)> = text
                .lines()
                .map(|l| (field(l, "request"), field(l, "rss_kb_after")))
                .collect();
            assert_eq!(rows.len(), REPEAT, "{page}: a row for each request");
            let settled = rows[SETTLED].1;
            if let Some(&(request, kb)) = rows[SETTLED..].iter().find(|r| r.1 != settled) {
                grew.push(format!(
                    "{page}, process {process}: {settled} kB after request {SETTLED}, {kb} kB after request {request}"
                ));
            }
        }
    }
    assert!(grew.is_empty(), "{}", grew.join("\n"));
}
