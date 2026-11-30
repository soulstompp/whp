// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Under `whp serve`, an Argon2 `password_hash` asking for more memory than the server's ceiling
//! is refused by name, so no page stops the server; within it, and under `whp run`, it hashes.

use whp::{Page, Refusal, Request, Step, Store, Wait, compile_page};

/// A store that holds nothing: the pages here include none.
struct Nothing;

impl Store for Nothing {
    fn kept(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Option<&'static Page> {
        None
    }
    fn load(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Result<&'static Page, Refusal> {
        Err(Refusal::at("no page to include", 0))
    }
}

/// What a request for the page `src` gives: its bytes, and how it ended.
fn request(src: &str, served: bool) -> (String, Result<u8, Refusal>) {
    let page: &'static Page =
        Box::leak(Box::new(compile_page(b"/w/t.php", src.as_bytes()).unwrap()));
    let mut out = Vec::new();
    let mut r = Request::new(&Nothing, page);
    if served {
        r.served();
    }
    let end = loop {
        match r.resume(&mut out) {
            Ok(Step::Done(o)) => break Ok(o.status),
            Ok(Step::Wait(Wait::Sleep(_))) => {}
            Ok(Step::Wait(Wait::Page { .. })) => panic!("an include"),
            Ok(Step::Wait(Wait::Later(_))) => panic!("no plugin is compiled in"),
            Ok(Step::Wait(Wait::Append { .. })) => panic!("no page logs to a file"),
            Err(e) => break Err(e),
        }
    };
    (String::from_utf8_lossy(&out).into_owned(), end)
}

const PAST: &str = "<?php\necho \"before\\n\";\necho strlen(password_hash('a', PASSWORD_ARGON2ID, ['memory_cost' => 131073, 'time_cost' => 1])), \"\\n\";\n";

const WITHIN: &str = "<?php\n$h = password_hash('a', PASSWORD_ARGON2I, ['memory_cost' => 64, 'time_cost' => 1]);\nvar_dump(password_verify('a', $h), substr($h, 0, 27));\n";

#[test]
fn argon2_past_the_ceiling_is_refused_under_serve() {
    let (out, end) = request(PAST, true);
    let r = end.expect_err("refused under serve");
    assert_eq!(out, "before\n");
    assert_eq!(
        (r.what.as_str(), r.line),
        (
            "password_hash() with an Argon2 memory_cost past whp serve's ceiling",
            3
        )
    );
}

#[test]
fn argon2_within_the_ceiling_hashes_either_way() {
    let want = "bool(true)\nstring(27) \"$argon2i$v=19$m=64,t=1,p=1$\"\n";
    for served in [false, true] {
        let (out, end) = request(WITHIN, served);
        assert_eq!(
            (out.as_str(), end.map_err(|r| r.what)),
            (want, Ok(0)),
            "served: {served}"
        );
    }
}
