// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every page of the test plugin gives on the test host the bytes its plain-PHP twin gives on
//! PHP's own binary, as `pages/<page>.out` holds them; a call PHP warns in is refused by name; and
//! the host's settings and its library's refusals reach the plugin as declared.

use std::path::{Path, PathBuf};
use std::process::Command;

use whp::plugin::{Answer, Args, Call, Data, Function, Host, Stop};
use whp::{Page, Refusal, Store, compile_page};

/// The test plugin's pages.
fn pages() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("pages")
}

/// What `whp-test-host run <page>` writes, run from the pages' directory: stdout, stderr and its
/// status.
fn run(page: &str) -> (Vec<u8>, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_whp-test-host"))
        .arg("run")
        .arg(page)
        .current_dir(pages())
        .output()
        .unwrap();
    (
        out.stdout,
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

#[test]
fn every_page_gives_its_twin_s_bytes() {
    let mut names: Vec<String> = std::fs::read_dir(pages())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter_map(|n| n.strip_suffix(".php").map(str::to_string))
        .filter(|n| n != "warn")
        .collect();
    names.sort();
    assert!(names.len() >= 7, "the pages: {names:?}");
    for name in names {
        let want = std::fs::read(pages().join(format!("{name}.out"))).unwrap();
        let (got, err, status) = run(&format!("{name}.php"));
        assert_eq!(
            String::from_utf8_lossy(&got),
            String::from_utf8_lossy(&want),
            "{name}: {err}"
        );
        assert_eq!(status, Some(0), "{name}: {err}");
    }
}

/// A call PHP warns in is refused by name, naming the call and its extension, at its line, the
/// page so far gone out.
#[test]
fn a_warning_is_refused_by_name() {
    let (got, err, status) = run("warn.php");
    assert_eq!(status, Some(3));
    assert_eq!(got, b"before\n");
    assert!(err.contains("WhpTest\\warn(): careful"), "{err}");
    assert!(err.contains("of the extension whp_test"), "{err}");
    assert!(err.ends_with("warn.php:4\n"), "{err}");
}

/// A store of pages compiled from bytes, each kept as the process's.
struct Source(&'static Page);

impl Store for Source {
    fn kept(&self, _: &[u8], _: &[u8], _: &[u8]) -> Option<&'static Page> {
        Some(self.0)
    }
    fn load(&self, _: &[u8], _: &[u8], _: &[u8]) -> Result<&'static Page, Refusal> {
        Ok(self.0)
    }
}

/// `source` run as one request by `whp::run`, with `host`'s plugins.
fn run_with(host: Host, source: &str) -> Result<Vec<u8>, Refusal> {
    let host: &'static Host = Box::leak(Box::new(host));
    let page: &'static Page =
        Box::leak(Box::new(compile_page(b"/page.php", source.as_bytes()).unwrap()));
    let store = Source(page);
    let mut out = Vec::new();
    let mut request = whp::Request::new(&store, page);
    request.plugins(host);
    loop {
        match request.resume(&mut out)? {
            whp::Step::Done(_) => return Ok(out),
            whp::Step::Wait(whp::Wait::Later(later)) => {
                let what = format!("{} waited", later.function());
                return Err(Refusal::at(what, 0));
            }
            whp::Step::Wait(_) => {}
        }
    }
}

/// The host's settings are the plugin's view of them.
#[test]
fn the_host_s_setting_reaches_the_plugin() {
    let page = "<?php echo WhpTest\\greet('x'), \"\\n\";";
    let plain = Host::new().with(whp_test_plugin::Test);
    assert_eq!(run_with(plain, page).unwrap(), b"Hello, x!\n");
    let set = Host::new()
        .with(whp_test_plugin::Test)
        .set("whp_test.greeting", "Hi");
    assert_eq!(run_with(set, page).unwrap(), b"Hi, x!\n");
}

/// A plugin's wait is the host's: a request run on its own thread, with no runtime, refuses it
/// by the call, at its line, the page so far gone out.
#[test]
fn a_request_with_no_runtime_refuses_a_plugin_s_wait() {
    let host: &'static Host = Box::leak(Box::new(Host::new().with(whp_test_plugin::Test)));
    let page: &'static Page = Box::leak(Box::new(
        compile_page(b"/page.php", b"<?php\necho 'a';\necho WhpTest\\nap(1);\n").unwrap(),
    ));
    let store = Source(page);
    let mut out = Vec::new();
    let mut request = whp::Request::new(&store, page);
    request.plugins(host);
    let r = request.finish(&mut out).unwrap_err();
    assert!(r.what.contains("WhpTest\\nap()"), "{r}");
    assert!(r.what.contains("no runtime"), "{r}");
    assert_eq!((r.file.as_str(), r.line), ("/page.php", 3));
    assert_eq!(out, b"a");
}

fn nothing(_: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
    Ok(Data::Null.into())
}

whp::extension! {
    /// An extension taking the name of one of whp's own functions.
    struct Taking;
    name: "taking",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [Function::new("strlen", &[], nothing)],
    classes: [],
}

whp::extension! {
    /// An extension requiring one the host does not have.
    struct Needing;
    name: "needing",
    version: "1.0.0",
    requires: ["pdo"],
    settings: [],
    constants: [],
    functions: [],
    classes: [],
}

/// An extension that cannot be compiled in stops the host's start, naming why.
#[test]
fn a_plugin_takes_no_name_whp_has() {
    let taken = std::panic::catch_unwind(|| Host::new().with(Taking)).unwrap_err();
    let why = taken.downcast_ref::<String>().unwrap();
    assert!(why.contains("strlen() takes a name whp or a plugin compiled in has"), "{why}");
    let needs = std::panic::catch_unwind(|| Host::new().with(Needing)).unwrap_err();
    let why = needs.downcast_ref::<String>().unwrap();
    assert!(why.contains("requires pdo"), "{why}");
    let twice = std::panic::catch_unwind(|| {
        Host::new()
            .with(whp_test_plugin::Test)
            .with(whp_test_plugin::Test)
    })
    .unwrap_err();
    let why = twice.downcast_ref::<String>().unwrap();
    assert!(why.contains("whp_test cannot be compiled in"), "{why}");
}

/// Built with whp's `count`: every holder of every page is counted exactly after each of its
/// instructions, across each wait too, and each page still gives its twin's bytes.
#[cfg(feature = "count")]
#[test]
fn every_holder_count_is_exact_on_every_page() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let host: &'static Host = Box::leak(Box::new(Host::new().with(whp_test_plugin::Test)));
    let mut names: Vec<String> = std::fs::read_dir(pages())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter_map(|n| n.strip_suffix(".php").map(str::to_string))
        .filter(|n| n != "warn")
        .collect();
    names.sort();
    for name in names {
        let path = pages().join(format!("{name}.php"));
        let source = std::fs::read(&path).unwrap();
        let real = path.to_string_lossy().into_owned();
        let page: &'static Page =
            Box::leak(Box::new(compile_page(real.as_bytes(), &source).unwrap()));
        let store = Source(page);
        let mut request = whp::Request::new(&store, page);
        request.plugins(host);
        request.audit_counts();
        let mut out = Vec::new();
        loop {
            match request.resume(&mut out).unwrap() {
                whp::Step::Done(_) => break,
                whp::Step::Wait(whp::Wait::Later(later)) => {
                    request.answered(runtime.block_on(later));
                }
                whp::Step::Wait(whp::Wait::Sleep(d)) => std::thread::sleep(d),
                whp::Step::Wait(whp::Wait::Page { .. }) => panic!("{name} includes nothing"),
            }
        }
        let want = std::fs::read(pages().join(format!("{name}.out"))).unwrap();
        assert_eq!(String::from_utf8_lossy(&out), String::from_utf8_lossy(&want), "{name}");
    }
}
