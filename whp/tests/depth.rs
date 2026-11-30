// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! No walk over a page's values recurses on the thread's stack: each page here nests arrays or
//! objects deeply and runs on a thread with a small stack, so a walk left recursive overflows it
//! and fails the run. Where PHP itself fails past a depth, the deepest page PHP ran in every run
//! gives PHP's bytes and the next is refused by name, at the line PHP fails at.

use whp::{Page, Refusal, Request, Step, Store, Wait, compile_page};

/// The stack each page runs on.
const STACK: usize = 256 * 1024;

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

/// Runs `source` to its end or its refusal on a thread with a small stack: what it wrote, and
/// its refusal, if any.
fn run(source: String) -> (Vec<u8>, Option<Refusal>) {
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || {
            let page: &'static Page = Box::leak(Box::new(
                compile_page(b"/depth.php", source.as_bytes()).expect("the page compiles"),
            ));
            let store = One(page);
            let mut out = Vec::new();
            let mut request = Request::new(&store, page);
            let refused = loop {
                match request.resume(&mut out) {
                    Ok(Step::Done(_)) => break None,
                    Ok(Step::Wait(Wait::Sleep(_))) => {}
                    Ok(Step::Wait(Wait::Page { .. })) => panic!("the page includes nothing"),
                    Ok(Step::Wait(Wait::Later(_))) => panic!("no plugin is compiled in"),
                    Ok(Step::Wait(Wait::Append { .. })) => panic!("no page logs to a file"),
                    Err(r) => break Some(r),
                }
            };
            (out, refused)
        })
        .expect("a thread")
        .join()
        .expect("the page ran")
}

/// A page whose second line sets `$len`, then `lines`, one to a line.
fn page(len: usize, lines: &[&str]) -> String {
    format!("<?php\n$len = {len};\n{}\n", lines.join("\n"))
}

/// `$a`, and `$b` beside it where `two`, nested `$len` deep around an empty array, on line 4.
fn nested(len: usize, two: bool, then: &[&str]) -> String {
    let build = if two {
        "for ($i = 0; $i < $len; $i++) { $a = [$a]; $b = [$b]; }"
    } else {
        "for ($i = 0; $i < $len; $i++) { $a = [$a]; }"
    };
    let mut lines = vec!["$a = []; $b = [];", build];
    lines.extend_from_slice(then);
    page(len, &lines)
}

/// The page runs to its end and writes `want`.
fn runs(source: String, want: &str) {
    let (out, refused) = run(source);
    assert_eq!(refused, None);
    assert_eq!(String::from_utf8_lossy(&out), want);
}

/// The page is refused as `what` at line `line`, having written `before`.
fn refused(source: String, what: &str, line: u32, before: &str) {
    let (out, refused) = run(source);
    let r = refused.expect("a refusal");
    assert_eq!((r.what.as_str(), r.line), (what, line));
    assert_eq!(String::from_utf8_lossy(&out), before);
}

const FREEING: &str = "freeing values nested deeper than PHP can";
const COMPARING: &str = "a comparison nested deeper than PHP can, an error PHP throws";

#[test]
fn freeing_arrays_runs_to_phps_depth_and_no_further() {
    let free = |len| nested(len, false, &["$a = null;", "echo \"done\\n\";"]);
    runs(free(261_350), "done\n");
    refused(free(261_351), FREEING, 5, "");
}

#[test]
fn freeing_arrays_as_the_request_ends_runs_to_phps_depth_and_no_further() {
    let end = |len| nested(len, false, &["echo \"done\\n\";"]);
    runs(end(261_474), "done\n");
    refused(end(261_475), FREEING, 5, "done\n");
}

#[test]
fn comparing_arrays_runs_to_phps_depth_and_no_further() {
    let equal = |len| nested(len, true, &["var_dump($a == $b);", "echo \"done\\n\";"]);
    runs(equal(34_640), "bool(true)\ndone\n");
    refused(equal(34_641), COMPARING, 5, "");
    let identical = |len| nested(len, true, &["var_dump($a === $b);", "echo \"done\\n\";"]);
    runs(identical(64_950), "bool(true)\ndone\n");
    refused(identical(64_951), COMPARING, 5, "");
}

#[test]
fn counting_arrays_runs_to_phps_depth_and_no_further() {
    let count = |len| {
        nested(
            len,
            false,
            &[
                "echo count($a, COUNT_RECURSIVE), \"\\n\";",
                "echo \"done\\n\";",
            ],
        )
    };
    runs(count(129_900), "129900\ndone\n");
    refused(
        count(129_901),
        "count() of arrays nested deeper than PHP can, an error PHP throws",
        5,
        "",
    );
}

#[test]
fn encoding_arrays_runs_to_phps_depth_and_no_further() {
    let encode = |len| {
        nested(
            len,
            false,
            &[
                "$j = json_encode($a, 0, 2147483647);",
                "echo $j === false ? json_last_error() . \" \" . json_last_error_msg() : strlen($j), \"\\n\";",
                "echo \"done\\n\";",
            ],
        )
    };
    runs(encode(22_550), "45102\ndone\n");
    refused(
        encode(22_551),
        "json_encode() of arrays nested deeper than PHP can",
        5,
        "",
    );
    // Past the depth it is given, the answer is false whatever PHP's stack does.
    runs(
        nested(
            100_000,
            false,
            &[
                "var_dump(json_encode($a)); echo json_last_error(), \"\\n\";",
                "echo \"done\\n\";",
            ],
        ),
        "bool(false)\n1\ndone\n",
    );
}

#[test]
fn printing_arrays_writes_deep_values_and_refuses_past_phps_depth() {
    let dump = |len| nested(len, false, &["var_dump($a);", "echo \"done\\n\";"]);
    let (out, refused_at) = run(dump(3_000));
    assert_eq!(refused_at, None);
    assert!(out.starts_with(b"array(1) {\n  [0]=>\n  array(1) {\n"));
    assert!(out.ends_with(b"  }\n}\ndone\n"));
    refused(
        dump(51_950),
        "var_dump() of values nested deeper than PHP prints whole",
        5,
        "",
    );
    let print_r = |len| {
        nested(
            len,
            false,
            &[
                "echo strlen(print_r($a, true)), \"\\n\";",
                "echo \"done\\n\";",
            ],
        )
    };
    runs(print_r(1_650), "32712910\ndone\n");
    refused(
        print_r(1_700),
        "print_r() of a value whose text runs past PHP's memory_limit",
        5,
        "",
    );
    let export = |len| {
        nested(
            len,
            false,
            &[
                "echo strlen(var_export($a, true)), \"\\n\";",
                "echo \"done\\n\";",
            ],
        )
    };
    runs(export(3_300), "32736009\ndone\n");
    refused(
        export(3_350),
        "var_export() of a value whose text runs past PHP's memory_limit",
        5,
        "",
    );
}

#[test]
fn a_deep_array_settles_out_of_a_call() {
    runs(
        page(
            200_000,
            &[
                "function deep($len) { $a = []; for ($i = 0; $i < $len; $i++) { $a = [$a]; } return $a; }",
                "$a = deep($len);",
                "function keep($len) { global $g; $b = []; for ($i = 0; $i < $len; $i++) { $b = [$b]; } $g = $b; }",
                "keep($len);",
                "echo count($a), count($g), \"\\n\";",
                "echo \"done\\n\";",
            ],
        ),
        "11\ndone\n",
    );
}

#[test]
fn chains_of_objects_are_freed_and_printed_without_the_threads_stack() {
    let chain = |link: &str, what: &str| {
        page(
            1_500,
            &[
                "class Node { public $next; }",
                "$h = null;",
                &format!(
                    "for ($i = 0; $i < $len; $i++) {{ $n = new Node; $n->next = {link}; $h = $n; }}"
                ),
                "unset($n);",
                what,
                "echo \"done\\n\";",
            ],
        )
    };
    for link in ["$h", "[$h]"] {
        runs(chain(link, "$h = null;"), "done\n");
        runs(chain(link, ""), "done\n");
    }
    let (out, refused_at) = run(chain("$h", "var_dump($h);"));
    assert_eq!(refused_at, None);
    assert!(
        out.starts_with(b"object(Node)#1500 (1) {\n  [\"next\"]=>\n  object(Node)#1499 (1) {\n")
    );
    assert!(out.ends_with(b"  }\n}\ndone\n"));
}

#[test]
fn calls_run_within_the_count_of_phps_memory_and_no_further() {
    let calls = |n: usize| {
        format!("<?php\nfunction f() {{ static $n = {n}; if (--$n) f(); }} f(); echo \"ok\\n\";\n")
    };
    // PHP runs 915,009 and stops at 915,010 for its memory_limit; whp's count of the frames is
    // never below PHP's, so whp refuses before PHP stops, and runs well short of it.
    let (out, refused_at) = run(calls(600_000));
    assert_eq!(
        (String::from_utf8_lossy(&out).as_ref(), refused_at),
        ("ok\n", None)
    );
    let (out, refused_at) = run(calls(915_010));
    let r = refused_at.expect("refused");
    assert!(
        r.what
            .starts_with("a request whose memory, as whp counts what PHP would hold,"),
        "{r}"
    );
    assert_eq!(r.line, 2);
    assert_eq!(out, b"");
}
