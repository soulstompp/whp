// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! No walk over a page's code recurses on the caller's stack as deep as the code nests: each
//! page here nests its code deeply, or chains an operator, a member or an element along its first
//! operand, and is compiled and run from a thread with a small stack, so a walk left recursive
//! there overflows it and fails the run. Where PHP itself fails past a depth, the deepest page
//! PHP ran gives PHP's bytes and the next is refused by name, at the line PHP fails at.

use whp::{Page, Refusal, Request, Step, Store, Wait, compile_page};

/// The stack each page is compiled and run from.
const STACK: usize = 256 * 1024;

/// What a page nested deeper than PHP's parser takes is refused as.
const PARSES: &str = "code nested deeper than PHP parses";

/// What a page nested deeper than PHP's compiler goes is refused as.
const COMPILES: &str = "code nested deeper than PHP compiles";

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

/// Compiles `source` and runs it to its end or its refusal on a thread with a small stack: what
/// it wrote, and its refusal, if any.
fn run(source: String) -> (Vec<u8>, Option<Refusal>) {
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || {
            let page: &'static Page = match compile_page(b"/code.php", source.as_bytes()) {
                Ok(page) => Box::leak(Box::new(page)),
                Err(r) => return (Vec::new(), Some(r)),
            };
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

/// The page runs to its end and writes `want`.
fn runs(source: String, want: &str) {
    let (out, refused) = run(source);
    assert_eq!(refused, None);
    assert_eq!(String::from_utf8_lossy(&out), want);
}

/// The page is refused as `what` at line 2, having written nothing.
fn refused(source: String, what: &str) {
    let (out, refused) = run(source);
    let refused = refused.expect("refused");
    assert_eq!((refused.what.as_str(), refused.line), (what, 2));
    assert_eq!(String::from_utf8_lossy(&out), "");
}

/// `open` `n` times, then `middle`, then `close` `n` times.
fn nest(open: &str, n: usize, middle: &str, close: &str) -> String {
    format!("{}{middle}{}", open.repeat(n), close.repeat(n))
}

/// `$x = ` the value, then `$x` written by `show`, on the lines after `setup`: the value on line 2.
fn value(setup: &str, value: &str, show: &str) -> String {
    format!("<?php {setup}\n$x = {value};\n{show}\n")
}

/// `n` parentheses around `1`.
fn parens(n: usize) -> String {
    value("", &nest("(", n, "1", ")"), r#"echo $x, "\n";"#)
}

/// `n` statements `if (1) {` around `echo 1;`.
fn ifs(n: usize) -> String {
    format!(
        "<?php\n{}\necho \"\\n\";\n",
        nest("if (1) {", n, "echo 1;", "}")
    )
}

/// `terms` of `term` joined by `op`.
fn chain(term: &str, op: &str, terms: usize) -> String {
    let mut s = format!("{term}{op}").repeat(terms - 1);
    s.push_str(term);
    s
}

/// `$n` and `steps` steps after it, the first by `?->`, on a null `$n`: compiled whole, and the
/// first step ends it.
fn null_chain(setup: &str, step: &str, steps: usize) -> String {
    let chained = format!("$n?{step}{}", step.repeat(steps - 1));
    value(&format!("{setup}$n = null;"), &chained, "var_dump($x);")
}

#[test]
fn parentheses_to_php_s_parser_edge() {
    runs(parens(1_000), "1\n");
    runs(parens(9_993), "1\n");
    refused(parens(9_994), PARSES);
}

#[test]
fn statements_to_php_s_parser_edge() {
    runs(ifs(1_665), "1\n");
    refused(ifs(1_666), PARSES);
}

#[test]
fn literals_joined_by_dots() {
    let page = value("", &chain("1", " . ", 100_001), r#"echo strlen($x), "\n";"#);
    runs(page, "100001\n");
}

#[test]
fn operators_along_the_first_operand() {
    let strlen = r#"echo strlen($x), "\n";"#;
    runs(
        value("$a = 1;", &chain("$a", " . ", 51_950), strlen),
        "51950\n",
    );
    refused(
        value("$a = 1;", &chain("$a", " . ", 52_011), strlen),
        COMPILES,
    );
    let sum = r#"echo $x, "\n";"#;
    runs(value("", &chain("1", " + ", 51_961), sum), "51961\n");
    refused(value("", &chain("1", " + ", 52_001), sum), COMPILES);
    let and = value("$a = 1;", &chain("$a", " && ", 57_731), "var_dump($x);");
    runs(and, "bool(true)\n");
    runs(value("$a = 1;", &chain("$a", " ?: ", 39_962), sum), "1\n");
}

#[test]
fn members_and_elements_along_the_base() {
    let elements = format!("$s{}", "[0]".repeat(43_300));
    let count = r#"echo count($x), "\n";"#;
    runs(value("$s = [0]; $s[0] = &$s;", &elements, count), "1\n");
    runs(null_chain("", "->p", 30_000), "NULL\n");
    refused(null_chain("", "->p", 32_500), COMPILES);
    let class = "class C { function m() { return $this; } } $o = new C; ";
    runs(null_chain(class, "->m()", 9_600), "NULL\n");
    refused(null_chain(class, "->m()", 9_632), COMPILES);
}

#[test]
fn chains_read_quietly_and_written() {
    let props = format!("$n{}", "->p".repeat(20_000));
    let page = format!("<?php $n = null;\nvar_dump(isset({props}));\n");
    runs(page, "bool(false)\n");
    let page = format!("<?php $n = null;\necho {props} ?? \"none\", \"\\n\";\n");
    runs(page, "none\n");
    let elements = format!("$s{}", "[0]".repeat(20_000));
    let page = format!("<?php $s = [0]; $s[0] = &$s;\nvar_dump(isset({elements}[1]));\n");
    runs(page, "bool(false)\n");
    let page = format!("<?php $s = [0]; $s[0] = &$s;\n{elements} = 5;\necho $s, \"\\n\";\n");
    runs(page, "5\n");
}

#[test]
fn a_chain_in_a_function_s_body() {
    let body = chain("$a", " . ", 51_950);
    let page = format!("<?php\nfunction f($a) {{ return {body}; }}\necho strlen(f(1)), \"\\n\";\n");
    runs(page, "51950\n");
}

/// `if (false) { $x = $o<steps>; }` on line 2, then `ok`, as the oracle's edge pages write it.
fn unrun_chain(step: &str, steps: usize) -> String {
    format!(
        "<?php\nif (false) {{ $x = $o{}; }} echo \"ok\\n\";\n",
        step.repeat(steps)
    )
}

/// A class's name taken of `1 + 1 + …`, `terms` of them, which PHP works out while compiling.
fn class_of_sum(terms: usize) -> String {
    value(
        "",
        &format!("({})::class", chain("1", " + ", terms)),
        r#"echo $x, "\n";"#,
    )
}

#[test]
fn a_constant_chain_named_as_a_class_to_php_s_compiler_edge() {
    let (out, refused_as) = run(class_of_sum(51_950));
    assert_eq!(refused_as, None);
    let out = String::from_utf8_lossy(&out);
    assert!(
        out.contains(r#"Cannot use "::class" on int in /code.php on line 2"#),
        "{out}"
    );
    refused(class_of_sum(52_001), COMPILES);
}

#[test]
fn members_in_code_not_run_to_php_s_compiler_edge() {
    runs(unrun_chain("->p", 30_560), "ok\n");
    refused(unrun_chain("->p", 30_561), COMPILES);
    runs(unrun_chain("->m()", 9_610), "ok\n");
    refused(unrun_chain("->m()", 9_611), COMPILES);
}
