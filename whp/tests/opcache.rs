// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's server runs a page through OPcache once its file is two seconds old, and its command
//! line never does; each kind of code OPcache answers otherwise gives the command line's bytes
//! under `whp run` and is refused by name under `whp serve`, and a page whose file is younger
//! gives the command line's bytes either way.

use std::time::SystemTime;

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

/// The page `src` at `/w/t.php`, as old as a page given no time.
fn page(src: &str) -> &'static Page {
    Box::leak(Box::new(compile_page(b"/w/t.php", src.as_bytes()).unwrap()))
}

/// The page `src`, its file modified just now.
fn fresh(src: &str) -> &'static Page {
    let p = compile_page(b"/w/t.php", src.as_bytes()).unwrap();
    Box::leak(Box::new(p.modified_at(SystemTime::now())))
}

/// What a request for `page` gives: its bytes, and how it ended.
fn request(page: &'static Page, served: bool) -> (String, Result<u8, Refusal>) {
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

/// `whp run` gives `cli`; `whp serve` refuses it as `what` at `line`, and gives `cli` where the
/// page's file is fresh.
fn kind(src: &str, cli: &str, what: &str, line: u32) {
    let (got, end) = request(page(src), false);
    assert_eq!((got.as_str(), end.map_err(|r| r.what)), (cli, Ok(0)), "run");
    let (_, end) = request(page(src), true);
    let r = end.expect_err("refused under serve");
    assert_eq!((r.what.as_str(), r.line), (what, line), "serve");
    let (got, end) = request(fresh(src), true);
    assert_eq!(
        (got.as_str(), end.map_err(|r| r.what)),
        (cli, Ok(0)),
        "serve, fresh"
    );
}

const OBJECT_ID: &str = "an object id PHP's server gives in OPcache's order";
const RELEASE_ORDER: &str =
    "a variable PHP's server lets go in OPcache's order, which only code OPcache removes names";
const FOLDED: &str = "a max() or min() PHP's server works out by OPcache's rule";
const ECHO_ARRAY: &str = "an array written as text beside other text, which PHP's server warns of as OPcache compiles the page";
const EARLY_CLASS: &str = "a class PHP's server declares as OPcache compiles its page";
const GC_COUNTS: &str =
    "the cycle collector's counts, which PHP's server keeps without OPcache's arrays";
const TOO_DEEP: &str = "code nested deeper than PHP's server compiles with OPcache";

/// A: an object stored in a function and never read is never made, so later ids move.
#[test]
fn a_new_nothing_reads_is_refused_where_its_id_shows() {
    kind(
        "<?php\nclass X { public $n = 0; }\nfunction t() { $a = new X; $p = new stdClass; echo spl_object_id($p), \"\\n\"; } t();\n",
        "2\n",
        OBJECT_ID,
        3,
    );
    // Read after, it is made: the same id either way.
    let src = "<?php\nclass X {}\nfunction t() { $a = new X; $p = new stdClass; echo spl_object_id($p), \"\\n\"; return $a; } t();\n";
    assert_eq!(request(page(src), true).0, "2\n");
}

/// B: a name only removed code mentions is not one of its scope's names, so the scope's
/// variables are let go in another order.
#[test]
fn a_name_only_removed_code_mentions_is_refused_as_its_scope_goes() {
    kind(
        concat!(
            "<?php\n",
            "class D { function __construct(public $n) {} function __destruct() { echo \"~\", $this->n, \"\\n\"; } }\n",
            "function f() { if (false) { $z = 0; } $b = new D('b'); $n = 'z'; $$n = new D('z'); $c = new D('c'); echo \"ret\\n\"; }\n",
            "f(); echo \"after\\n\";\n",
        ),
        "ret\n~z\n~b\n~c\nafter\n",
        RELEASE_ORDER,
        3,
    );
}

/// C: `max()` and `min()` of what OPcache knows while it compiles keep another argument where
/// two are equal.
#[test]
fn a_min_opcache_works_out_is_refused_where_the_two_rules_part() {
    kind(
        "<?php\nfunction f() { var_dump(min(1, 1.0)); }\nf();\n",
        "float(1)\n",
        FOLDED,
        2,
    );
    // Where neither rule keeps another, the same either way.
    let src = "<?php\nfunction f() { var_dump(min(2, 1.0), max(1, 2)); }\nf();\n";
    assert_eq!(request(page(src), true).0, "float(1)\nint(2)\n");
}

/// D: an array written as text beside other constant text is warned of as OPcache compiles the
/// page, its function run or not.
#[test]
fn an_array_written_beside_text_is_refused_as_the_page_begins() {
    kind(
        "<?php\necho \"first\\n\";\nfunction f() { echo [1], \"\\n\"; }\necho \"last\\n\";\n",
        "first\nlast\n",
        ECHO_ARRAY,
        3,
    );
}

/// E: a static call on a trait the page declares is made without the deprecation; whp refuses
/// the call either way, by the name of what each prints.
#[test]
fn a_static_call_on_a_trait_is_refused_by_what_each_prints() {
    let src =
        "<?php\ntrait T { static function sm() { return \"sm\"; } }\necho T::sm(), \"\\n\";\n";
    let run = request(page(src), false).1.unwrap_err();
    assert_eq!(
        (run.what.as_str(), run.line),
        (
            "a static method called on its trait, a deprecation PHP prints",
            3
        )
    );
    let served = request(page(src), true).1.unwrap_err();
    assert_eq!(
        (served.what.as_str(), served.line),
        (
            "a static method called on its trait, which PHP's server calls without its deprecation",
            3
        )
    );
}

/// F: a class whose parent the page declares later is declared with the page: found before its
/// statement, and declared where the command line fails to find its parent.
#[test]
fn a_class_opcache_declares_with_its_page_is_refused_where_that_shows() {
    kind(
        "<?php\necho class_exists(\"C\") ? \"y\" : \"n\", \"\\n\";\nclass C extends A {} class A {}\n",
        "n\n",
        EARLY_CLASS,
        2,
    );
    let src = "<?php\necho \"before\\n\";\nclass C extends B {} class B extends A {} class A {}\necho \"after\\n\";\n";
    let (got, end) = request(page(src), false);
    assert_eq!(
        (got.as_str(), end.map_err(|r| r.what)),
        (
            "before\n\nFatal error: Uncaught Error: Class \"B\" not found in /w/t.php:3\nStack trace:\n#0 {main}\n  thrown in /w/t.php on line 3\n",
            Ok(255)
        )
    );
    let r = request(page(src), true).1.unwrap_err();
    assert_eq!((r.what.as_str(), r.line), (EARLY_CLASS, 3));
}

/// F: a class OPcache links as it compiles the page that fails stops every request before the
/// page's first byte; the request that compiled the page says what PHP said compiling it first,
/// and the requests after find it compiled. The command line, and a fresh file, run the page to
/// the class's statement.
#[test]
fn a_class_opcache_links_that_fails_stops_every_request_before_the_page() {
    let src = "<?php\necho \"before\\n\";\n$s = \"\\777\";\nclass C extends A { function m(string $x) {} }\nclass A { function m(int $x) {} }\n";
    let said = "Octal escape sequence overflow \\777 is greater than \\377";
    let fatal = "Declaration of C::m(string $x) must be compatible with A::m(int $x)";
    let warned =
        format!("<br />\n<b>Warning</b>:  {said} in <b>/w/t.php</b> on line <b>3</b><br />\n");
    let failed = format!(
        "<br />\n<b>Fatal error</b>:  {fatal} in <b>/w/t.php</b> on line <b>4</b><br />\nStack trace:\n#0 {{main}}\n"
    );
    let cached = page(src);
    let (got, end) = request(cached, true);
    assert_eq!(
        (got, end.map_err(|r| r.what)),
        (format!("{warned}{failed}"), Ok(255)),
        "the request that compiles it"
    );
    let (got, end) = request(cached, true);
    assert_eq!(
        (got, end.map_err(|r| r.what)),
        (failed.clone(), Ok(255)),
        "a later request"
    );
    let (got, _) = request(fresh(src), true);
    assert_eq!(got, format!("{warned}before\n{failed}"), "a fresh file");
    let (got, _) = request(page(src), false);
    assert_eq!(
        got,
        format!(
            "\nWarning: {said} in /w/t.php on line 3\nbefore\n\nFatal error: {fatal} in /w/t.php on line 4\nStack trace:\n#0 {{main}}\n"
        )
    );
    // One that leaves an abstract method is raised at `E_ERROR`, whose HTML form has no trace.
    let src = "<?php\necho \"before\\n\";\nclass C extends A {}\nabstract class A { abstract function m(); }\n";
    let (got, _) = request(page(src), true);
    assert_eq!(
        got,
        "<br />\n<b>Fatal error</b>:  Class C contains 1 abstract method and must therefore be declared abstract or implement the remaining method (A::m) in <b>/w/t.php</b> on line <b>3</b><br />\n"
    );
}

/// F: a class that names an interface OPcache links at its statement, as the command line
/// does, so one that fails there fails after what the page printed before it.
#[test]
fn a_class_opcache_does_not_link_fails_at_its_statement() {
    let src = "<?php\necho \"before\\n\";\ninterface I {}\nclass C extends A implements I { function m() {} }\nclass A { final function m() {} }\n";
    let (got, end) = request(page(src), true);
    assert_eq!(
        (got.as_str(), end.map_err(|r| r.what)),
        (
            "before\n<br />\n<b>Fatal error</b>:  Cannot override final method A::m() in <b>/w/t.php</b> on line <b>4</b><br />\nStack trace:\n#0 {main}\n",
            Ok(255)
        )
    );
    // Its parent declared by OPcache with the page and not yet by the request's statements is
    // found by PHP's server alone.
    let src = "<?php\necho \"before\\n\";\nclass C extends A { function x() {} }\nabstract class A extends B {}\nabstract class B { abstract function m(); }\n";
    let r = request(page(src), true).1.unwrap_err();
    assert_eq!((r.what.as_str(), r.line), (EARLY_CLASS, 3));
}

/// The HTML form writes a parse error's message as HTML.
#[test]
fn a_parse_errors_html_form_writes_its_message_as_html() {
    let src = "<?php\necho \"a\\n\";\nf(,);\n";
    let (got, end) = request(page(src), true);
    assert_eq!(
        (got.as_str(), end.map_err(|r| r.what)),
        (
            "<br />\n<b>Parse error</b>:  syntax error, unexpected token &quot;,&quot; in <b>/w/t.php</b> on line <b>3</b><br />\n",
            Ok(255)
        )
    );
    let (got, _) = request(page(src), false);
    assert_eq!(
        got,
        "\nParse error: syntax error, unexpected token \",\" in /w/t.php on line 3\n"
    );
}

/// I: an array the page writes out whole never enters the collector's buffer under OPcache, so
/// the collector's counts differ from then on.
#[test]
fn the_collectors_counts_are_refused_once_opcache_would_count_otherwise() {
    let src = "<?php\n$a = [1, 2]; $b = $a; unset($b);\necho json_encode(gc_status()['roots']), \"\\n\";\n";
    assert_eq!(request(page(src), false).0, "1\n");
    let r = request(page(src), true).1.unwrap_err();
    assert_eq!((r.what.as_str(), r.line), (GC_COUNTS, 3));
    assert_eq!(request(fresh(src), true).0, "1\n");
    // With no such array, the counts are the same either way.
    let src = "<?php\n$a = []; $a[] = 1; $b = $a; unset($b);\necho json_encode(gc_status()['roots']), \"\\n\";\n";
    assert_eq!(request(page(src), true).0, "1\n");
}

/// L: a chain of `&&` longer than OPcache compiles in time is refused as the page begins.
#[test]
fn a_chain_longer_than_opcache_compiles_is_refused_as_the_page_begins() {
    let chain = vec!["$a"; 12_000].join(" && ");
    let src = format!("<?php\n$a = false;\nif (false) {{ $x = {chain}; }}\necho \"ok\\n\";\n");
    kind(&src, "ok\n", TOO_DEEP, 3);
}

/// PHP's server names itself in `PHP_SAPI`, and has no `PHP_CLI_PROCESS_TITLE`, `STDIN`,
/// `STDOUT` or `STDERR`, which its command line has.
#[test]
fn the_constants_a_server_has_are_its_own() {
    let src = "<?php\necho PHP_SAPI, \" \", defined('STDIN') ? 'y' : 'n', defined('PHP_CLI_PROCESS_TITLE') ? 'y' : 'n', \"\\n\";\n";
    assert_eq!(request(page(src), false).0, "cli yy\n");
    assert_eq!(request(page(src), true).0, "cli-server nn\n");
    let src = "<?php\necho STDIN;\n";
    let r = request(page(src), false).1.unwrap_err();
    assert_eq!(
        (r.what.as_str(), r.line),
        ("the constant STDIN, a resource", 2)
    );
    let (got, end) = request(page(src), true);
    assert!(got.contains("Undefined constant"), "{got}");
    assert_eq!(end.map_err(|r| r.what), Ok(255));
}

/// What PHP says as it compiles a page is printed by the request that compiles it, before the
/// page's first byte: through OPcache the first request of a page only, and every request of a
/// page whose file is fresh, as every run of `whp run`.
#[test]
fn what_php_says_compiling_a_page_is_printed_by_the_request_that_compiles_it() {
    let src = "<?php\necho \"first\\n\";\n$s = \"\\777\";\n";
    let text = "Octal escape sequence overflow \\777 is greater than \\377";
    let html = format!(
        "<br />\n<b>Warning</b>:  {text} in <b>/w/t.php</b> on line <b>3</b><br />\nfirst\n"
    );
    let cli = format!("\nWarning: {text} in /w/t.php on line 3\nfirst\n");
    let cached = page(src);
    assert_eq!(
        request(cached, true).0,
        html,
        "the request that compiles it"
    );
    assert_eq!(request(cached, true).0, "first\n", "a later request");
    let young = fresh(src);
    assert_eq!(request(young, true).0, html);
    assert_eq!(
        request(young, true).0,
        html,
        "a later request of a fresh page"
    );
    let run = page(src);
    assert_eq!(request(run, false).0, cli);
    assert_eq!(request(run, false).0, cli, "a later run");
}

/// What PHP says as it links a class whose statement runs is printed there by every request:
/// `whp run`'s, and `whp serve`'s through OPcache, the first and every later one.
#[test]
fn what_php_says_linking_a_class_is_printed_by_every_request() {
    let src =
        "<?php\necho \"a\\n\";\nclass B implements Countable { function count() { return 1; } }\n";
    let said = "Return type of B::count() should either be compatible with Countable::count(): int, \
                or the #[\\ReturnTypeWillChange] attribute should be used to temporarily suppress \
                the notice";
    assert_eq!(
        request(page(src), false).0,
        format!("a\n\nDeprecated: {said} in /w/t.php on line 3\n")
    );
    let html = format!(
        "a\n<br />\n<b>Deprecated</b>:  {said} in <b>/w/t.php</b> on line <b>3</b><br />\n"
    );
    let cached = page(src);
    assert_eq!(
        request(cached, true).0,
        html,
        "the request that compiles it"
    );
    assert_eq!(request(cached, true).0, html, "a later request");
    assert_eq!(request(fresh(src), true).0, html);
}
