// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The settings of one process, read by every request it runs: what a page sets is the
//! request's own and goes with it, so each request starts from the process's settings, on the
//! command line's way and the server's alike.

use whp::ini::{Files, Host, Process, Way, start};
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

/// No php.ini at all.
struct NoFiles;

impl Files for NoFiles {
    fn read(&self, _: &[u8]) -> Option<Vec<u8>> {
        None
    }
    fn is_dir(&self, _: &[u8]) -> bool {
        false
    }
    fn files_in(&self, _: &[u8]) -> Vec<Vec<u8>> {
        Vec::new()
    }
    fn real(&self, _: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

/// The settings `-d` gives a process running pages `way`.
fn process(way: Way, d: &[&str]) -> Result<&'static Process, Refusal> {
    let d: Vec<Vec<u8>> = d.iter().map(|s| s.as_bytes().to_vec()).collect();
    let host = Host {
        way,
        cwd: b"/",
        c: None,
        n: true,
        d: &d,
        env: &|_| None,
    };
    let started = start(&host, &NoFiles)?;
    Ok(Box::leak(Box::new(Process::new(started, way)?)))
}

/// What one request of `page` gives, on the process's settings.
fn request(page: &'static Page, settings: &'static Process) -> Result<String, Refusal> {
    let mut out = Vec::new();
    let mut r = Request::new(&Nothing, page);
    if settings.way() == Way::Serve {
        r.served();
    }
    r.settings(settings);
    loop {
        match r.resume(&mut out)? {
            Step::Done(_) => return Ok(String::from_utf8(out).unwrap()),
            Step::Wait(Wait::Sleep(_)) => {}
            Step::Wait(_) => panic!("a wait the page does not make"),
        }
    }
}

const SETS: &str = "<?php
echo ini_get('date.timezone'), ' ', var_export(ini_get('user_agent'), true), ' ', error_reporting(), \"\\n\";
ini_set('date.timezone', 'Asia/Tokyo');
ini_set('user_agent', 'whp');
error_reporting(-1);
echo ini_get('date.timezone'), ' ', ini_get('user_agent'), ' ', error_reporting(), \"\\n\";
";

#[test]
fn nothing_a_page_sets_reaches_the_next_request() {
    let page: &'static Page = Box::leak(Box::new(
        compile_page(b"/w/t.php", SETS.as_bytes()).unwrap(),
    ));
    for way in [Way::Run, Way::Serve] {
        let settings = process(way, &["date.timezone=Europe/Lisbon"]).unwrap();
        let want = "Europe/Lisbon '' 30719\nAsia/Tokyo whp -1\n";
        assert_eq!(request(page, settings).unwrap(), want, "{way:?}");
        assert_eq!(request(page, settings).unwrap(), want, "{way:?}");
    }
}

#[test]
fn a_request_given_no_settings_has_php_s_own() {
    let page: &'static Page = Box::leak(Box::new(
        compile_page(
            b"/w/t.php",
            b"<?php echo ini_get('html_errors'), ini_get('max_execution_time');",
        )
        .unwrap(),
    ));
    let mut out = Vec::new();
    whp::run(&Nothing, page, &mut out).unwrap();
    assert_eq!(out, b"00");
    assert_eq!(
        request(page, process(Way::Serve, &[]).unwrap()).unwrap(),
        "130"
    );
}

#[test]
fn a_setting_whp_does_not_honour_is_refused_away_from_php_s_default() {
    let r = process(Way::Run, &["zend.enable_gc=0"]).unwrap_err();
    assert_eq!(
        r.what,
        "the setting zend.enable_gc = \"0\", which whp does not honour yet"
    );
    assert_eq!((r.file.as_str(), r.line), ("-d", 0));
    assert!(
        process(
            Way::Run,
            &["zend.enable_gc=On", "max_multipart_body_parts=-1"]
        )
        .is_ok()
    );
    assert!(process(Way::Serve, &["max_multipart_body_parts=60"]).is_err());
    let page: &'static Page = Box::leak(Box::new(
        compile_page(
            b"/w/t.php",
            b"<?php\necho 'a';\nini_set('zend.enable_gc', '0');\n",
        )
        .unwrap(),
    ));
    let r = request(page, process(Way::Run, &[]).unwrap()).unwrap_err();
    assert_eq!((r.file.as_str(), r.line), ("/w/t.php", 3));
}

/// A served request's input in hand before its page, `ago`, under `max_input_time` `limit`.
fn input_read(ago: u64, limit: &str) -> Result<String, Refusal> {
    let page: &'static Page = Box::leak(Box::new(
        compile_page(b"/w/t.php", b"<?php echo 'page';").unwrap(),
    ));
    let settings = process(Way::Serve, &[&format!("max_input_time={limit}")]).unwrap();
    let read = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(ago));
    let mut r = Request::new(&Nothing, page);
    r.http(whp::HttpRequest {
        input_read: read,
        ..Default::default()
    });
    r.settings(settings);
    let mut out = Vec::new();
    match r.resume(&mut out)? {
        Step::Done(_) => Ok(String::from_utf8(out).unwrap()),
        Step::Wait(_) => panic!("a wait the page does not make"),
    }
}

#[test]
fn running_out_of_memory_past_a_held_output_buffer_is_refused_under_the_server() {
    let page: &'static Page = Box::leak(Box::new(
        compile_page(
            b"/w/t.php",
            b"<?php\necho 'a';\necho str_repeat('x', PHP_INT_MAX);\n",
        )
        .unwrap(),
    ));
    let r = request(
        page,
        process(Way::Serve, &["output_buffering=4096"]).unwrap(),
    )
    .unwrap_err();
    assert_eq!(
        r.what,
        "a fatal error for memory while PHP's server holds the page in its output buffer, which it throws away"
    );
    assert_eq!(r.line, 3);
    let printed = request(page, process(Way::Serve, &[]).unwrap()).unwrap();
    assert!(
        printed.starts_with("a<br />\n<b>Fatal error</b>:  Allowed memory size"),
        "{printed}"
    );
}

#[test]
fn a_served_request_s_input_past_max_input_time_is_refused() {
    assert_eq!(input_read(0, "60").unwrap(), "page");
    assert_eq!(input_read(2, "-1").unwrap(), "page");
    assert_eq!(input_read(2, "0").unwrap(), "page");
    let r = input_read(2, "1").unwrap_err();
    assert_eq!(
        r.what,
        "a request whose input took longer than max_input_time to read"
    );
}

#[test]
fn the_two_limits_are_honoured_and_what_php_warns_about_refused() {
    assert!(process(Way::Run, &["memory_limit=64M", "max_execution_time=5"]).is_ok());
    assert!(process(Way::Serve, &["memory_limit=-1", "max_execution_time=0"]).is_ok());
    for warned in [
        &["memory_limit=1M"][..],
        &["memory_limit=12Q"],
        &["memory_limit=-2"],
        &["max_memory_limit=64M"],
        &["max_memory_limit=64M", "memory_limit=-1"],
    ] {
        let r = process(Way::Run, warned).unwrap_err();
        assert!(
            r.what.ends_with("which PHP warns about at startup"),
            "{warned:?}: {r}"
        );
    }
    if let Err(r) = process(Way::Run, &["max_memory_limit=256M", "memory_limit=200M"]) {
        panic!("{r}");
    }
    let page: &'static Page = Box::leak(Box::new(
        compile_page(
            b"/w/t.php",
            b"<?php\nvar_dump(ini_set('memory_limit', '64M'), ini_get('memory_limit'));\n",
        )
        .unwrap(),
    ));
    let out = request(page, process(Way::Run, &[]).unwrap()).unwrap();
    assert_eq!(out, "string(4) \"128M\"\nstring(3) \"64M\"\n");
    // Below the chunk PHP always holds, PHP keeps the limit, warning.
    let page: &'static Page = Box::leak(Box::new(
        compile_page(
            b"/w/t.php",
            b"<?php\necho 'a';\nini_set('memory_limit', '1M');\n",
        )
        .unwrap(),
    ));
    let r = request(page, process(Way::Run, &[]).unwrap()).unwrap_err();
    assert!(r.what.ends_with("which PHP warns about"), "{r}");
    assert_eq!((r.file.as_str(), r.line), ("/w/t.php", 3));
    let quiet = process(Way::Run, &["error_reporting=0"]).unwrap();
    let page: &'static Page = Box::leak(Box::new(
        compile_page(
            b"/w/t.php",
            b"<?php\nvar_dump(ini_set('memory_limit', '1M'), ini_get('memory_limit'));\n",
        )
        .unwrap(),
    ));
    assert_eq!(
        request(page, quiet).unwrap(),
        "bool(false)\nstring(4) \"128M\"\n"
    );
}

#[test]
fn a_setting_whp_honours_is_read_where_whp_reads_it() {
    let source = b"<?php\necho 1/3, ' ';\nini_set('serialize_precision', '3');\nvar_dump(1/3);";
    let page: &'static Page = Box::leak(Box::new(compile_page(b"/w/t.php", source).unwrap()));
    let four = process(Way::Run, &["precision=4"]).unwrap();
    assert_eq!(request(page, four).unwrap(), "0.3333 float(0.333)\n");
    assert_eq!(request(page, four).unwrap(), "0.3333 float(0.333)\n");
    let none = process(Way::Run, &[]).unwrap();
    assert_eq!(
        request(page, none).unwrap(),
        "0.33333333333333 float(0.333)\n"
    );
    // The page's precision is the one it was compiled at.
    let page: &'static Page = Box::leak(Box::new(
        compile_page(
            b"/w/t.php",
            b"<?php\necho 'a';\nini_set('precision', '4');\n",
        )
        .unwrap(),
    ));
    let r = request(page, process(Way::Run, &[]).unwrap()).unwrap_err();
    assert_eq!((r.file.as_str(), r.line), ("/w/t.php", 3));
}
