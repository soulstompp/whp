// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What a page learns of the extensions loaded where PHP's command line and its server answer
//! apart, as PHP 8.5.13 answers under `php -S`: the server lists its own extension after the
//! others, has no `dl()`, and has three functions of `standard` the command line lacks. The
//! corpus holds the answers both give alike.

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

/// What a request for the page `src`, its file modified just now, gives: its bytes, and how it
/// ended.
fn request(src: &str, served: bool) -> (String, Result<u8, Refusal>) {
    let page = compile_page(b"/w/t.php", src.as_bytes()).unwrap();
    let page: &'static Page = Box::leak(Box::new(page.modified_at(SystemTime::now())));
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

const LOADED: &str = r#"<?php
echo implode(",", get_loaded_extensions()), "\n";
var_dump(extension_loaded('cli_server'), phpversion('cli_server'), get_extension_funcs('cli_server'), function_exists('dl'), function_exists('getallheaders'), count(get_extension_funcs('standard')), in_array('dl', get_extension_funcs('standard')));
"#;

const BASE: &str =
    "Core,date,lexbor,pcre,uri,json,hash,SPL,Zend OPcache,standard,random,Reflection";

/// Under PHP's server: `cli_server` after the others, no `dl()`, and `getallheaders()`.
#[test]
fn the_server_lists_its_own_and_has_no_dl() {
    let want = format!(
        "{BASE},cli_server\nbool(true)\nstring(6) \"8.5.13\"\nbool(false)\nbool(false)\n\
         bool(true)\nint(547)\nbool(false)\n"
    );
    assert_eq!(request(LOADED, true), (want, Ok(0)));
}

/// On PHP's command line: no `cli_server`, `dl()` among `standard`'s, no `getallheaders()`.
#[test]
fn the_command_line_has_dl_and_no_server() {
    let want = format!(
        "{BASE}\nbool(false)\nbool(false)\nbool(false)\nbool(true)\nbool(false)\nint(545)\n\
         bool(true)\n"
    );
    assert_eq!(request(LOADED, false), (want, Ok(0)));
}

/// `dl()` is no function under PHP's server, and is refused by name on the command line, where
/// whp loads nothing at run time.
#[test]
fn dl_is_undefined_served_and_refused_on_the_command_line() {
    let src = "<?php\ntry { dl('x'); } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), \"\\n\"; }\n";
    assert_eq!(
        request(src, true),
        (
            "Error: Call to undefined function dl()\n".to_string(),
            Ok(0)
        )
    );
    let (out, end) = request(src, false);
    let r = end.expect_err("refused on the command line");
    assert_eq!(out, "");
    assert_eq!(
        (r.what.as_str(), r.line),
        (
            "dl(): whp loads nothing at run time; its plugins are compiled in",
            2
        )
    );
}

/// A function PHP's server alone has is refused there as one whp does not have, and is
/// undefined on the command line, as there.
#[test]
fn the_server_s_own_functions_are_refused_there() {
    let src =
        "<?php\ntry { getallheaders(); } catch (Error $e) { echo $e->getMessage(), \"\\n\"; }\n";
    let (_, end) = request(src, true);
    let r = end.expect_err("refused under the server");
    assert_eq!(
        (r.what.as_str(), r.line),
        ("a call to getallheaders(), which whp does not have", 2)
    );
    assert_eq!(
        request(src, false),
        (
            "Call to undefined function getallheaders()\n".to_string(),
            Ok(0)
        )
    );
}

/// Every question of whether a name exists answers whp's own truth, served or not: a function, a
/// class, an interface, an enum, a trait or a constant of an extension whp lacks is none, so a
/// page picks its fallback; a name of the base stays PHP's answer.
#[test]
fn a_name_of_an_extension_whp_lacks_does_not_exist() {
    let src = r#"<?php
echo function_exists('mb_strlen') ? mb_strlen('abc') : strlen('abc'), "\n";
var_dump(function_exists('MB_STRLEN'), function_exists('strlen'), function_exists('array_map'));
var_dump(class_exists('PDO'), class_exists('\Pdo\Sqlite'), class_exists('Exception'));
var_dump(interface_exists('DOMChildNode'), interface_exists('Countable'));
var_dump(enum_exists('PDO'), trait_exists('PDO'));
var_dump(defined('MB_CASE_UPPER'), defined('PDO_ATTR_X'), defined('PHP_EXTENSION_DIR'), defined('E_ALL'));
$declared = get_declared_classes();
var_dump(in_array('PDO', $declared), in_array('SimpleXMLElement', $declared), in_array('Exception', $declared));
"#;
    let want = "3\nbool(false)\nbool(true)\nbool(true)\nbool(false)\nbool(false)\nbool(true)\n\
                bool(false)\nbool(true)\nbool(false)\nbool(false)\nbool(false)\nbool(false)\n\
                bool(true)\nbool(true)\nbool(false)\nbool(false)\nbool(true)\n";
    for served in [false, true] {
        assert_eq!(
            request(src, served),
            (want.to_string(), Ok(0)),
            "served: {served}"
        );
    }
}
