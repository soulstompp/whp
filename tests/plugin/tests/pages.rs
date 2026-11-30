// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Every page of the test plugin gives on the test host the bytes its plain-PHP twin gives on
//! PHP's own binary, as `pages/<page>.out` holds them; a call PHP warns in is refused by name; and
//! the host's settings and its library's refusals reach the plugin as declared.

use std::path::{Path, PathBuf};
use std::process::Command;

use whp::plugin::{Answer, Args, Call, Class, Data, Function, Host, Method, Param, Stop};
use whp::{Page, Refusal, Store, compile_page};

/// The test plugin's pages.
fn pages() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("pages")
}

/// The pages a throwable no one caught ends, with PHP's status.
const UNCAUGHT: &[&str] = &["uncaught"];

/// The directory the twins' outputs name their pages in: the oracle ran them from `/w`.
const TWIN_DIR: &str = "/w";

/// What a page gives with the pages' directory named as the oracle named its twin's.
fn as_twin(out: &[u8]) -> String {
    let dir = pages().canonicalize().unwrap();
    String::from_utf8_lossy(out).replace(&*dir.to_string_lossy(), TWIN_DIR)
}

/// The status a page ends with on PHP's own binary.
fn status_of(page: &str) -> i32 {
    if UNCAUGHT.contains(&page) { 255 } else { 0 }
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
    assert!(names.len() >= 13, "the pages: {names:?}");
    for name in names {
        let want = std::fs::read(pages().join(format!("{name}.out"))).unwrap();
        let (got, err, status) = run(&format!("{name}.php"));
        assert_eq!(
            as_twin(&got),
            String::from_utf8_lossy(&want),
            "{name}: {err}"
        );
        assert_eq!(status, Some(status_of(&name)), "{name}: {err}");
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
    let page: &'static Page = Box::leak(Box::new(
        compile_page(b"/page.php", source.as_bytes()).unwrap(),
    ));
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
    assert!(
        why.contains("strlen() takes a name whp or a plugin compiled in has"),
        "{why}"
    );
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

/// A plugin's class another of the plugin's extends.
struct Base {
    n: i64,
}

impl Base {
    fn value(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Int(self.n).into())
    }
}

impl Class for Base {
    const NAME: &'static str = "Base";
    const CONSTRUCTOR: &'static [Param] = &[Param::int("n")];
    const METHODS: &'static [Method<Self>] = &[Method::new("value", &[], Base::value)];

    fn construct(args: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Base { n: args.int(0) })
    }
}

/// A plugin's class extending `Base`, its state holding its parent's.
struct Child {
    base: Base,
}

impl Child {
    fn twice(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Int(self.base.n * 2).into())
    }
}

impl Class for Child {
    const NAME: &'static str = "Child";
    const PARENT: Option<&'static str> = Some("Base");
    const CONSTRUCTOR: &'static [Param] = &[Param::int("n")];
    const METHODS: &'static [Method<Self>] = &[Method::new("twice", &[], Child::twice)];

    fn construct(args: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Child {
            base: Base { n: args.int(0) },
        })
    }

    fn parent_state(&mut self) -> Option<&mut (dyn std::any::Any + Send)> {
        Some(&mut self.base)
    }
}

whp::extension! {
    /// An extension whose second class extends its first.
    struct Family;
    name: "family",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [Base, Child],
}

/// A plugin's class extending another plugin's: the method it inherits runs on the parent's
/// state its own holds.
#[test]
fn a_plugin_class_extends_a_plugin_class() {
    let page = "<?php\n$c = new Child(4);\necho $c->value(), ' ', $c->twice(), ' ', get_parent_class($c), \"\\n\";\nvar_dump($c instanceof Base);\n";
    let out = run_with(Host::new().with(Family), page).unwrap();
    assert_eq!(String::from_utf8_lossy(&out), "4 8 Base\nbool(true)\n");
}

/// A class extending one no one compiled in.
struct Orphan;

impl Class for Orphan {
    const NAME: &'static str = "Orphan";
    const PARENT: Option<&'static str> = Some("Missing");
}

/// A class implementing an interface whp does not have.
struct Json;

impl Class for Json {
    const NAME: &'static str = "Json";
    const INTERFACES: &'static [&'static str] = &["SplObserver"];
}

whp::extension! {
    /// An extension whose class extends a class no one compiled in.
    struct Orphans;
    name: "orphans",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [Orphan],
}

whp::extension! {
    /// An extension whose class implements an interface whp lacks.
    struct Serial;
    name: "serial",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [Json],
}

/// A plugin's class extends only a throwable of PHP's or a plugin's class, and implements only
/// PHP's interfaces whp has.
#[test]
fn a_plugin_class_names_only_what_whp_has() {
    let orphan = std::panic::catch_unwind(|| Host::new().with(Orphans)).unwrap_err();
    let why = orphan.downcast_ref::<String>().unwrap();
    assert!(why.contains("Orphan extends Missing"), "{why}");
    let serial = std::panic::catch_unwind(|| Host::new().with(Serial)).unwrap_err();
    let why = serial.downcast_ref::<String>().unwrap();
    assert!(why.contains("implements SplObserver"), "{why}");
}

/// A page's class extends a plugin's only on a page compiled for the host, and declares a
/// plugin's method again only with a signature that fits the plugin's.
#[test]
fn a_page_class_extends_a_plugin_class_on_its_host_s_page() {
    let page =
        "<?php\nclass Mine extends WhpTest\\Counter {}\n$m = new Mine(1);\necho $m->add();\n";
    let plain = Host::new().with(whp_test_plugin::Test);
    let r = run_with(plain, page).unwrap_err();
    assert!(r.what.contains("not compiled for its host"), "{r}");
    let host = Host::new().with(whp_test_plugin::Test);
    let over =
        "<?php\nclass Mine extends WhpTest\\Counter {\n    public function add($by = 1) {}\n}\n";
    assert!(host.compile_page(b"/page.php", over.as_bytes()).is_ok());
    let narrow = "<?php\nclass Mine extends WhpTest\\Counter {\n    public function add(string $by = '') {}\n}\n";
    let r = host
        .compile_page(b"/page.php", narrow.as_bytes())
        .unwrap_err();
    assert!(r.what.contains("a class PHP rejects"), "{r}");
    assert_eq!(r.line, 3);
}

/// The test host: both of the test plugin's extensions.
fn both() -> Host {
    Host::new()
        .with(whp_test_plugin::Test)
        .with(whp_test_plugin::More)
}

/// `source` compiled for `host` and run as one request by `whp::run`.
fn run_on(host: Host, source: &str) -> Result<Vec<u8>, Refusal> {
    let host: &'static Host = Box::leak(Box::new(host));
    let page = host.compile_page(b"/page.php", source.as_bytes())?;
    let page: &'static Page = Box::leak(Box::new(page));
    let store = Source(page);
    let mut out = Vec::new();
    let mut request = whp::Request::new(&store, page);
    request.plugins(host);
    request.finish(&mut out)?;
    Ok(out)
}

/// A method a page's class declares again over a plugin's is checked against the plugin's
/// signature as PHP checks one over PDO's: a parameter that takes less, or a real return type
/// left out or widened, PHP rejects; a tentative one left out or widened it notices, unless under
/// `#[\ReturnTypeWillChange]`; a static one made an object's it rejects.
#[test]
fn a_method_declared_again_fits_the_plugin_s_signature() {
    let class = |body: &str| {
        format!("<?php\nclass Mine extends WhpTest\\Shelf {{\n    {body}\n}}\necho 'ran';\n")
    };
    let rejected = [
        "public function put(int $item): int { return 1; }",
        "public function put(string $item) { return 1; }",
        "public function put(string $item): int|string { return 1; }",
        "public function put(): int { return 1; }",
        "public function put(string $item, $more): int { return 1; }",
        "public static function open(string $kind) { return null; }",
        "#[\\ReturnTypeWillChange] public static function open(string $kind) { return null; }",
        "public function open(string $kind): static { return $this; }",
        "private function put(string $item): int { return 1; }",
    ];
    for body in rejected {
        let r = both()
            .compile_page(b"/page.php", class(body).as_bytes())
            .unwrap_err();
        assert!(r.what.contains("a class PHP rejects"), "{body}: {r}");
        assert_eq!(r.line, 3, "{body}");
    }
    for body in [
        "public function items() { return []; }",
        "public function items(): string { return ''; }",
    ] {
        let r = both()
            .compile_page(b"/page.php", class(body).as_bytes())
            .unwrap_err();
        assert!(r.what.contains("a deprecation PHP prints"), "{body}: {r}");
    }
    for body in [
        "#[\\ReturnTypeWillChange] public function items() { return ['x']; }",
        "public function items(): array { return []; }",
        "public function put($item): int { return 1; }",
        "public static function open(string $kind): static { return parent::open($kind); }",
    ] {
        let out = run_on(both(), &class(body)).unwrap_or_else(|r| panic!("{body}: {r}"));
        assert_eq!(out, b"ran", "{body}");
    }
}

/// Reading a deprecated constant, a class's (its own or one another extension adds) or not, or
/// calling a deprecated method another extension adds or a deprecated function, PHP notices:
/// refused by name, the notice naming the class that declares it; `defined()` still finds it.
#[test]
fn what_is_deprecated_is_refused_by_name() {
    let cases = [
        (
            "echo WhpTest\\Shelf::OLD;",
            "Constant WhpTest\\Shelf::OLD is deprecated since 0.1, use WhpTest\\Shelf::WIDE instead",
        ),
        (
            "echo WhpTest\\TallShelf::OLD_LIMIT;",
            "Constant WhpTest\\Shelf::OLD_LIMIT is deprecated since 0.1, use WhpTest\\Shelf::TALL_LIMIT instead",
        ),
        (
            "echo constant('WhpTest\\Shelf::OLD');",
            "Constant WhpTest\\Shelf::OLD is deprecated",
        ),
        (
            "echo WhpTest\\OLD_ANSWER;",
            "Constant WhpTest\\OLD_ANSWER is deprecated since 0.1, use WhpTest\\ANSWER instead",
        ),
        (
            "echo constant('WhpTest\\OLD_ANSWER');",
            "Constant WhpTest\\OLD_ANSWER is deprecated since 0.1",
        ),
        (
            "$s = WhpTest\\Shelf::open('tall');\necho $s->oldPut('x');",
            "Method WhpTest\\Shelf::oldPut() is deprecated since 0.1, use WhpTest\\Shelf::put() instead",
        ),
        (
            "echo WhpTest\\old_live();",
            "Function WhpTest\\old_live() is deprecated, use WhpTest\\live() instead",
        ),
    ];
    for (code, notice) in cases {
        let page = format!("<?php\necho 'a';\n{code}\n");
        let r = run_on(both(), &page).unwrap_err();
        assert!(
            r.what.contains("a deprecation, which whp does not print"),
            "{code}: {r}"
        );
        assert!(r.what.contains(notice), "{code}: {r}");
    }
    let page = "<?php\nvar_dump(defined('WhpTest\\Shelf::OLD'), defined('WhpTest\\OLD_ANSWER'), WhpTest\\Shelf::WIDE);\n";
    let out = run_on(both(), page).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out),
        "bool(true)\nbool(true)\nint(2)\n"
    );
}

whp::extension! {
    /// An extension adding to a class no extension compiled in before it has.
    struct Adding;
    name: "adding",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [],
    adds: [whp::plugin::Addition::to::<whp_test_plugin::Shelf>(&[], &[])],
}

/// An extension adds only to a class compiled in before it.
#[test]
fn an_addition_needs_its_class() {
    let r = std::panic::catch_unwind(|| Host::new().with(Adding)).unwrap_err();
    let why = r.downcast_ref::<String>().unwrap();
    assert!(
        why.contains("adds to the class WhpTest\\Shelf, which no extension"),
        "{why}"
    );
    assert!(std::panic::catch_unwind(|| both().with(Adding)).is_ok());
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
    let host: &'static Host = Box::leak(Box::new(both()));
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
        let real = path.canonicalize().unwrap().to_string_lossy().into_owned();
        let page: &'static Page = Box::leak(Box::new(
            host.compile_page(real.as_bytes(), &source).unwrap(),
        ));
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
                whp::Step::Wait(whp::Wait::Append { .. }) => panic!("{name} logs to no file"),
            }
        }
        let want = std::fs::read(pages().join(format!("{name}.out"))).unwrap();
        assert_eq!(as_twin(&out), String::from_utf8_lossy(&want), "{name}");
    }
}

/// What `whp-test-host run <page>` writes for a page of `learn/`, run from that directory.
fn learn(page: &str) -> (String, String, Option<i32>) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("learn");
    let out = Command::new(env!("CARGO_BIN_EXE_whp-test-host"))
        .arg("run")
        .arg(page)
        .current_dir(dir)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// A plugin's extension is loaded after the base's twelve, in the host's order, with its own
/// version and its functions as it declares them.
#[test]
fn a_plugin_s_extension_is_loaded_after_the_base() {
    let (out, err, status) = learn("extensions.php");
    let want = "Core,date,lexbor,pcre,uri,json,hash,SPL,Zend OPcache,standard,random,Reflection,whp_test,\
                whp_test_more\n\
                Zend OPcache\n\
                bool(true)\nbool(true)\nstring(5) \"0.1.0\"\n\
                WhpTest\\greet,WhpTest\\shout,WhpTest\\kinds,WhpTest\\tally,WhpTest\\fail,WhpTest\\nap,\
                WhpTest\\live,WhpTest\\warn,WhpTest\\oops\n\
                bool(true)\nbool(false)\n";
    assert_eq!((out.as_str(), status), (want, Some(0)), "{err}");
}

/// `whp-test-host run -m` lists the plugin's extension among the base's, sorted as `php -m`
/// sorts.
#[test]
fn run_m_lists_the_plugin() {
    let out = Command::new(env!("CARGO_BIN_EXE_whp-test-host"))
        .args(["run", "-m"])
        .output()
        .unwrap();
    let want = "[PHP Modules]\nCore\ndate\nhash\njson\nlexbor\npcre\nrandom\nReflection\nSPL\n\
                standard\nuri\nwhp_test\nwhp_test_more\nZend OPcache\n\n[Zend Modules]\nZend OPcache\n\n";
    assert_eq!(String::from_utf8_lossy(&out.stdout), want);
    assert_eq!(out.status.code(), Some(0));
}

/// A plugin's class keeping a variable by reference, and the name of one it let go.
struct Stale {
    now: Option<whp::plugin::Kept>,
    old: Option<whp::plugin::Kept>,
}

impl Stale {
    /// `watch(&$v)`: `$v` kept, in place of the variable kept before, whose name it holds on to.
    fn watch(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        if let Some(k) = self.now.take() {
            call.let_go(k)?;
            self.old = Some(k);
        }
        self.now = Some(call.keep_ref(0)?);
        Ok(Data::Null.into())
    }

    /// `old()`: what the name of the variable let go reaches.
    fn old(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let k = self.old.expect("a variable let go");
        call.kept(k).map(Answer::Data)
    }

    /// `drop_old()`: the variable let go, let go again.
    fn drop_old(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let k = self.old.expect("a variable let go");
        call.let_go(k).map(|()| Data::Null.into())
    }
}

impl Class for Stale {
    const NAME: &'static str = "Kept\\Stale";
    const METHODS: &'static [Method<Self>] = &[
        Method::new("watch", &[Param::mixed("v").by_ref()], Stale::watch),
        Method::new("old", &[], Stale::old),
        Method::new("drop_old", &[], Stale::drop_old),
    ];

    fn construct(_: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Stale {
            now: None,
            old: None,
        })
    }
}

whp::extension! {
    /// An extension whose class holds the name of a variable it let go.
    struct Keeping;
    name: "keeping",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [Stale],
}

/// The name of a reference a plugin's object has let go never reaches what it keeps in the same
/// place next: reading it, or letting it go again, is refused by name, at its call's line.
#[test]
fn a_reference_let_go_is_never_reached_again() {
    let page = |call: &str| {
        format!(
            "<?php\n$h = new Kept\\Stale();\n$a = 1;\n$b = 2;\n$h->watch($a);\n$h->watch($b);\necho 'kept';\n$h->{call}();\n"
        )
    };
    for call in ["old", "drop_old"] {
        let r = run_on(Host::new().with(Keeping), &page(call)).unwrap_err();
        assert!(
            r.what.contains("a reference a plugin's object has let go"),
            "{call}: {r}"
        );
        assert!(
            r.what.contains(&format!("Kept\\Stale::{call}()")),
            "{call}: {r}"
        );
        assert_eq!(r.line, 8, "{call}: {r}");
    }
    let fine = "<?php\n$h = new Kept\\Stale();\n$a = 1;\n$h->watch($a);\n$b = 2;\n$h->watch($b);\necho 'ok';\n";
    assert_eq!(run_on(Host::new().with(Keeping), fine).unwrap(), b"ok");
}

/// whp's base is in every host: PHP's own classes that hold state run on a host with plugins as
/// on a request given none, and no page learns of the base as an extension.
#[test]
fn the_base_is_in_every_host() {
    let page = "<?php\n$e = new Random\\Engine\\Mt19937(7);\n$r = new Random\\Randomizer($e);\n\
                echo $r->getInt(1, 1000), ' ', strlen($e->generate()), ' ', get_class($r->engine), \"\\n\";\n\
                $c = clone $e;\necho strlen($c->generate()), ' ', json_encode($r), \"\\n\";\n\
                $h = hash_init('md5');\nhash_update($h, 'a');\n$k = clone $h;\necho hash_final($k), \"\\n\";\n\
                echo json_encode([in_array('base', get_loaded_extensions()), extension_loaded('base')]), \"\\n\";\n";
    let alone = run_with(Host::new(), page).unwrap();
    assert_eq!(run_on(both(), page).unwrap(), alone);
    assert_eq!(
        String::from_utf8(alone).unwrap(),
        "616 4 Random\\Engine\\Mt19937\n4 {\"engine\":{}}\n0cc175b9c0f1b6a831c399e269772661\n[false,false]\n"
    );
    assert!(Host::new().names().is_empty());
    assert_eq!(both().names(), ["whp_test", "whp_test_more"]);
}

/// A plugin's class that clones its state.
struct Cloning;

impl Class for Cloning {
    const NAME: &'static str = "Own\\Cloning";
    const CLONES: bool = true;
}

/// A plugin's class whose constructor is private.
struct Private;

impl Class for Private {
    const NAME: &'static str = "Own\\Private";
    const CONSTRUCTS: bool = false;
    const PRIVATE_CONSTRUCTOR: bool = true;
}

/// A plugin's class with a magic method only the base declares.
struct Magic;

impl Magic {
    fn info(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Null.into())
    }
}

impl Class for Magic {
    const NAME: &'static str = "Own\\Magic";
    const METHODS: &'static [Method<Self>] = &[Method::new("__debugInfo", &[], Magic::info)];
}

/// A plugin's class taking the name of one of PHP's own the base declares.
struct Taken;

impl Class for Taken {
    const NAME: &'static str = "Random\\Randomizer";
}

/// A plugin's class taking the name of one of the base's extensions' classes whp lacks yet.
struct Later;

impl Class for Later {
    const NAME: &'static str = "DateTime";
}

whp::extension! {
    /// Each of the classes only the base may declare, by its kind.
    struct OnlyBase;
    name: "only_base",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [Cloning],
}

whp::extension! {
    struct OnlyBasePrivate;
    name: "only_base_private",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [Private],
}

whp::extension! {
    struct OnlyBaseMagic;
    name: "only_base_magic",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [Magic],
}

whp::extension! {
    struct OnlyBaseTaken;
    name: "only_base_taken",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [Taken],
}

whp::extension! {
    struct OnlyBaseLater;
    name: "only_base_later",
    version: "1.0.0",
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [Later],
}

/// What the base may declare a plugin may not: state that clones, a private constructor, PHP's
/// magic methods, PHP's own class names.
#[test]
fn a_plugin_declares_nothing_only_the_base_may() {
    let why = |f: fn() -> Host| {
        let stop = std::panic::catch_unwind(f).unwrap_err();
        stop.downcast_ref::<String>().unwrap().clone()
    };
    let w = why(|| Host::new().with(OnlyBase));
    assert!(w.contains("only whp's base declares"), "{w}");
    let w = why(|| Host::new().with(OnlyBasePrivate));
    assert!(w.contains("only whp's base declares"), "{w}");
    let w = why(|| Host::new().with(OnlyBaseMagic));
    assert!(w.contains("__debugInfo() is not a name it may take"), "{w}");
    let w = why(|| Host::new().with(OnlyBaseTaken));
    assert!(
        w.contains("Random\\Randomizer takes a name whp or a plugin compiled in has"),
        "{w}"
    );
    let w = why(|| Host::new().with(OnlyBaseLater));
    assert!(w.contains("DateTime is one of PHP's own"), "{w}");
}
