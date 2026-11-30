// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The copiler: a page's statements into whp's own instructions, once per page. A compiled page
//! is kept by the store and only read by the requests that run it.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;
use std::time::SystemTime;

use crate::Refusal;
use crate::builtins;
use crate::interfaces::OWN;
use crate::opcache::{Dropped, Plain};
use crate::parse::{
    AsValue, Attribute, BinOp, CastTo, ClassKind, ClassRef, EXIT, Expr, Form, IncludeKind, Item,
    Member, MemberName, Modifiers, Param, Part, Pattern, Stmt, StmtKind, TOO_DEEP, Target, Type,
    TypeDecl, UnOp, Visibility, parse_page, significant,
};
use crate::said::{E_COMPILE_WARNING, E_DEPRECATED, Said, When};
use crate::types::Declared;

/// One step of a place, from its variable outward: an element's key (none for `[]`), or a
/// property's name.
enum Step<'a, 's> {
    Key(Option<&'a Expr<'s>>),
    Prop(&'a MemberName<'s>),
}

/// What an array's element taken by reference to a call's result meets.
const REFERENCES: &str = "an array element taken by reference to a call's result";
const LONG_PLACE: &str = "a place of more than 32 elements and properties";
const REJECTED: &str = "a class PHP rejects as it is declared";
/// What a class meets whose methods PHP cannot check against those they stand for, a class their
/// types name found nowhere: PHP links it as its statement runs, and stops there.
const UNAVAILABLE: &str =
    "a class PHP cannot check against its parent, a class its types name found nowhere";
/// What a method with a variadic parameter meets where its signature is checked against another.
const VARIADIC_VARIANCE: &str =
    "a method with a variadic parameter checked against the signature it stands for";
/// What a method declared again over one of a plugin's class's meets.
const OVER_PLUGIN: &str = "a method declared again over a plugin's method";
const VARIADIC_PROMOTED: &str = "a variadic promoted parameter, a compile error PHP raises";
const POSITIONAL_AFTER_NAMED: &str =
    "a positional argument after a named one, a compile error PHP raises";
const SPREAD_AFTER_NAMED: &str = "a spread after a named argument, a compile error PHP raises";
const POSITIONAL_AFTER_SPREAD: &str =
    "a positional argument after a spread, a compile error PHP raises";
/// The position an argument instruction names for the named argument being passed, which the
/// call finds by its name.
pub const NAMED: u32 = u32::MAX;
/// What a write through a property of a temporary object meets: PHP's compile error.
const TEMP_WRITE: &str = "a write to a temporary value";
/// What an attribute whp does not take is first found as, by its line: the refusal names it in
/// the page's words ([`spelled`]).
const ATTRIBUTE: &str = "an attribute";
/// What a class extending or implementing one of PHP's own classes whp does not run is first
/// found as, by its line: the refusal names the class in the page's words ([`spelled`]).
const PHP_KIN: &str = "a class extending or implementing one of PHP's own classes";
/// The magic methods of [`MAGIC`], each as a refusal names it.
const MAGIC_NAMED: [&str; 5] = [
    "the magic method __sleep()",
    "the magic method __wakeup()",
    "the magic method __serialize()",
    "the magic method __unserialize()",
    "the magic method __set_state()",
];
/// What a `new` in a parameter's default meets other than of a named class with constant
/// arguments, or beside other values.
const NEW_IN_DEFAULT: &str =
    "new in a parameter default, other than alone, of a named class, with constant arguments";
/// What `self`, `parent` or `static` meets outside a method.
const OUTSIDE_METHOD: &str = "self, parent or static outside a method";
/// What an `(object)` cast or an `instanceof` meets in a constant expression.
const OBJECT_IN_CONSTANT: &str =
    "an (object) cast or instanceof in a constant expression, which PHP does not take as one";
/// What a write (`writing`) or a reference through the property `x` meets where it does not
/// start where whp runs one: named by where it starts.
fn through(x: &Expr<'_>, writing: bool) -> &'static str {
    let mut at = x;
    loop {
        match at {
            Expr::Prop { nullsafe: true, .. } | Expr::MethodCall { nullsafe: true, .. } => {
                return match writing {
                    true => "?-> in a write",
                    false => "?-> in a reference",
                };
            }
            Expr::Prop { base, .. } | Expr::Dim(base, _, _) => at = base,
            _ => break,
        }
    }
    let call = matches!(
        at,
        Expr::Call { .. }
            | Expr::MethodCall { .. }
            | Expr::StaticCall { .. }
            | Expr::CallValue { .. }
    );
    let this = matches!(at, Expr::Var(name, _) if *name == b"this");
    match (call, this, writing) {
        (true, _, true) => "a write through a call's result",
        (true, _, false) => "a reference through a call's result",
        (_, true, true) => "a write through $this outside a method",
        (_, true, false) => "a reference through $this outside a method",
        (_, _, true) => "a write through a property of a value that is not a variable",
        (_, _, false) => "a reference through a property of a value that is not a variable",
    }
}

/// What a namespaced function is refused as where a call of its name in its namespace already
/// reached the global function of that name.
pub(crate) const FELL_BACK: &str =
    "a namespaced function declared after a call fell back to the global one";
/// What a `return` meets where its method's return type rejects it: a value from a void method,
/// or none from one of any other type.
const RETURN_REJECTED: &str =
    "a return its return type rejects, which PHP rejects as it compiles the page";
/// What a generator meets whose declared return type no Generator fits.
const GENERATOR_TYPE: &str =
    "a generator whose return type no Generator fits, which PHP rejects as it compiles the page";
/// What a `yield` meets outside a function.
const YIELD_OUTSIDE: &str = "yield outside a function, which PHP rejects as it compiles the page";
/// What a generator that yields by reference meets yielding anything but a variable, an
/// element or a property.
pub(crate) const YIELD_NOT_A_VARIABLE: &str =
    "a generator yielding by reference a value that is no variable, a notice PHP prints";
/// How deeply a constant expression may nest for whp to compute it.
const CONST_DEPTH: u32 = 64;

/// An interface a class names: one the page declares, by its place among the page's classes, or
/// one of PHP's own, by its place in [`OWN`].
#[derive(Clone, Copy)]
enum Iface {
    Page(usize),
    Own(usize),
}

/// What a deprecation PHP prints as it declares a class is refused as.
const DEPRECATED: &str = "a deprecation PHP prints";

/// What a promoted parameter whose default is null where its type holds no null meets.
const PROMOTED_NULL: &str =
    "a promoted parameter whose type holds no null defaulting to null, a compile error PHP raises";

/// Where linking a class to its parent stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Linking {
    Not,
    Now,
    Done,
}

/// How narrowly a visibility lets a member be reached: public, then protected, then private.
fn rank(v: Visibility) -> u8 {
    match v {
        Visibility::Public => 0,
        Visibility::Protected => 1,
        Visibility::Private => 2,
    }
}

/// A property's name as `(array)` writes it: as it is where public, `"\0*\0name"` where
/// protected, `"\0Class\0name"` where private to `class`.
fn mangled(vis: Visibility, class: &[u8], name: &[u8]) -> Box<[u8]> {
    match vis {
        Visibility::Public => name.into(),
        Visibility::Protected => [b"\0*\0", name].concat().into(),
        Visibility::Private => [b"\0", class, b"\0", name].concat().into(),
    }
}

/// What a magic constant gives in the body `e` compiles: the class's name, the function's, or
/// both as `C::m`; empty outside them, `__METHOD__` in a class outside its methods too.
fn magic(e: &Emitter, m: crate::lex::Magic) -> Vec<u8> {
    use crate::lex::Magic;
    let class = e.class_name.as_deref().unwrap_or(b"");
    let func = e.func.as_deref().unwrap_or(b"");
    let written = e.trait_name.as_deref().unwrap_or(class);
    match m {
        Magic::Class => class.to_vec(),
        Magic::Trait => e.trait_name.as_deref().unwrap_or(b"").to_vec(),
        Magic::Function => func.to_vec(),
        Magic::Method if written.is_empty() || func.is_empty() || e.closure => func.to_vec(),
        Magic::Method => [written, b"::", func].concat(),
        _ => Vec::new(),
    }
}
/// The names PHP keeps from classes, in lowercase.
pub(crate) const RESERVED: &[&[u8]] = &[
    b"int",
    b"float",
    b"bool",
    b"string",
    b"true",
    b"false",
    b"null",
    b"void",
    b"iterable",
    b"object",
    b"mixed",
    b"never",
    b"self",
    b"parent",
];
/// The magic methods whp does not run yet. `__invoke` a class may declare; calling an object as a
/// function is refused where a page does it.
const MAGIC: &[&[u8]] = &[
    b"__sleep",
    b"__wakeup",
    b"__serialize",
    b"__unserialize",
    b"__set_state",
];

/// What a match with no arm for its value meets where whp does not know the line PHP throws on.
const UNMATCHED_UNPLACED: &str =
    "a match with no arm for its value, an error PHP throws on a line whp does not place";

/// `$GLOBALS`: indexed, `$GLOBALS[k]` is the request's variable named k; read whole, a copy of
/// the request's variables.
pub(crate) const GLOBALS: &[u8] = b"GLOBALS";
const GLOBALS_WRITTEN: &str = "$GLOBALS written as a whole, which PHP refuses";
const GLOBALS_REFERENCE: &str = "a reference to $GLOBALS as a whole, which PHP refuses";
const GLOBALS_APPEND: &str = "[] on $GLOBALS, which PHP refuses";

/// The superglobals: variables of the request that every scope reaches by its name, as
/// `$GLOBALS[name]` reaches it. `$_SESSION` is the session extension's, and refused.
pub(crate) const SUPERGLOBALS: &[&[u8]] = &[
    b"_GET",
    b"_POST",
    b"_COOKIE",
    b"_FILES",
    b"_SERVER",
    b"_ENV",
    b"_REQUEST",
];

/// The variables PHP's extensions define, which a page that names one is refused for.
pub(crate) const PREDEFINED: &[&[u8]] = &[b"_SESSION", b"http_response_header"];

/// What a page that names one of [`PREDEFINED`] is refused as.
fn predefined(name: &[u8]) -> &'static str {
    match name {
        b"_SESSION" => "$_SESSION: sessions are an extension",
        _ => "$http_response_header, which PHP's http stream wrapper makes",
    }
}

/// A compiled page: what [`compile_page`] makes of a page's source, kept by a
/// [`Store`](crate::Store) and only read by the requests that run it.
#[derive(Debug)]
pub struct Page {
    /// The page's path, resolved, as `__FILE__` gives it and `include_once` knows it.
    pub(crate) path: Box<[u8]>,
    pub(crate) dir: Box<[u8]>,
    pub(crate) main: Code,
    pub(crate) functions: Vec<Function>,
    /// The classes the page declares at its top level, in the order it writes them.
    pub(crate) classes: Vec<Class>,
    pub(crate) names: Vec<Box<[u8]>>,
    pub(crate) lits: Vec<Lit>,
    /// When its file was last modified, as its host read it: none for a page compiled from
    /// bytes alone, which PHP's server would run through OPcache.
    pub(crate) modified: Option<SystemTime>,
    /// What PHP's server meets in the whole page as OPcache compiles it, and the line: code
    /// nested deeper than OPcache compiles, or an array written as text beside other text.
    pub(crate) whole: Option<(&'static str, u32)>,
    /// The superglobals the page names, in the order PHP's compiler meets them: those a request
    /// makes only once a page names them are made as the page begins.
    pub(crate) superglobals: Vec<&'static [u8]>,
    /// Whether its file declares `strict_types=1`: the mode of every call and return its code
    /// makes.
    pub(crate) strict: bool,
    /// What PHP's server rejects in a page whose shebang line its command line skips: a
    /// declaration that must come first, after it, and the line.
    pub(crate) served_unrun: Option<(&'static str, u32)>,
    /// The host's page of plugin classes the page was compiled for, whose classes its own may
    /// extend: none for a page compiled with no host.
    pub(crate) host: Option<HostPage>,
    /// The most PHP's compiled code for the page takes of its memory.
    pub(crate) memory: u64,
    /// What PHP says as it compiles the page, in its order: printed as a run of the page begins.
    pub(crate) said: Vec<Said>,
    /// Whether a request PHP's server ran the page through OPcache for has printed what PHP says
    /// as it compiles the page: OPcache compiles it once, and the requests after find it
    /// compiled.
    pub(crate) said_once: AtomicBool,
    /// The error PHP raises as it reads or compiles the page, where it raises one: how it prints
    /// it, its message and its line (0 where PHP names no file). Nothing of the page runs; every
    /// run says what PHP said before it, then the error.
    pub(crate) fails: Option<(crate::Compiled, Box<[u8]>, u32)>,
    /// The class PHP's server, running the page through OPcache, links as it compiles the page
    /// and that fails as it is linked, where one does: no code of the page runs under OPcache,
    /// and every run there fails with its error.
    pub(crate) linked_fails: Option<LinkedFails>,
    /// Where the data after its `__halt_compiler();` begins, `__COMPILER_HALT_OFFSET__` in it,
    /// where the page halts.
    pub(crate) halt: Option<i64>,
}

/// A class that fails as it is linked: PHP's message, where whp knows it, and how PHP prints
/// it; the check that failed; and its line.
pub(crate) type LinkedFails = (Option<(crate::Compiled, Box<[u8]>)>, &'static str, u32);

/// A host's page of plugin classes, as a page compiled for it names it.
#[derive(Clone, Copy)]
pub(crate) struct HostPage(pub &'static Page);

impl std::fmt::Debug for HostPage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HostPage({})", String::from_utf8_lossy(&self.0.path))
    }
}

impl Page {
    /// The page, its file last modified at `time`: PHP's server runs a file through OPcache
    /// once the file is two seconds old, and `whp serve` refuses what OPcache changes only in
    /// such a page. A page given no time is taken as old.
    pub fn modified_at(self, time: SystemTime) -> Page {
        Page {
            modified: Some(time),
            ..self
        }
    }
}

/// A class as whp runs it: its name, its parent, its properties in their order (its parent's
/// first, then its own), each with its default and who may reach it, its methods, its constants
/// and static properties, and whether its objects take properties it does not declare without a
/// word.
#[derive(Debug)]
pub struct Class {
    pub name: Box<[u8]>,
    /// The name, lowercased: classes are found without regard to case.
    pub key: Box<[u8]>,
    /// The class it extends.
    pub parent: Option<Parent>,
    pub props: Vec<Box<[u8]>>,
    /// Beside each property: who may reach it, and who declares it.
    pub info: Vec<PropInfo>,
    pub defaults: Vec<Konst>,
    /// `stdClass`, its subclasses, or a class marked `#[AllowDynamicProperties]`, or one whose
    /// parent is.
    pub dynamic: bool,
    /// Its own methods in the order it declares them.
    pub methods: Vec<Function>,
    /// Every method it has, by lowercased name, as PHP lists them: its own in the order it
    /// declares them, then those it inherits in its parent's order.
    pub table: Vec<MethodEntry>,
    /// `__construct`, its own or inherited.
    pub ctor: Option<MethodRef>,
    /// `__destruct`, its own or inherited.
    pub dtor: Option<MethodRef>,
    /// Its own constants, in the order it declares them.
    pub consts: Vec<ClassConst>,
    /// Its own static properties, in the order it declares them.
    pub statics: Vec<StaticProp>,
    /// Whether it is declared with its page, before its statement: one at the page's top level
    /// with no parent, or a parent declared with the page before it. Any other is declared when
    /// its statement runs.
    pub hoisted: bool,
    /// Whether it is declared `final`.
    pub is_final: bool,
    /// Whether PHP's server, through OPcache, declares it with its page, where PHP's command
    /// line declares it at its statement: a class at the page's top level that OPcache links as
    /// it compiles the page (`PageCompiler::opcache_linked`).
    pub early: bool,
    /// Its kind, and what it is beside its members.
    pub kin: Kin,
    /// An enum's cases, in the order it declares them.
    pub cases: Vec<EnumCase>,
}

/// What a class is beside its members: its kind, whether it is abstract, the interfaces it
/// implements and the traits it uses, and what its statement finds or rejects.
#[derive(Debug, Default)]
pub struct Kin {
    pub kind: ClassKind,
    pub is_abstract: bool,
    /// Every interface it implements, those it inherits among them, by lowercased name and as
    /// declared, in the order `class_implements` lists them. An interface's are those it extends.
    pub interfaces: Vec<Named>,
    /// Whether it is declared `readonly`, every property of it so.
    pub is_readonly: bool,
    /// An enum's backing type, where it is backed.
    pub backing: Option<Backing>,
    /// How many of its own methods it declares itself, before those its traits give it.
    pub own_methods: u32,
    /// The traits it uses itself, by name as declared, in the order it uses them.
    pub traits: Vec<Box<[u8]>>,
    /// The interfaces and traits its statement must find declared.
    pub needs: Vec<Need>,
    /// The first check PHP makes as it links the class that fails, and its line: made when the
    /// class's statement runs, for a class not declared with its page.
    pub rejected: Option<(&'static str, u32)>,
    /// PHP's message for that check, where whp knows it: the fatal error its statement raises,
    /// and how PHP prints it.
    pub(crate) says: Option<(crate::Compiled, Box<[u8]>)>,
    /// Its place among the page's class statements, in the order the page writes them.
    pub order: u32,
    /// Whether it is a plugin's class whose objects answer the page's reads of their members
    /// themselves (`plugin::Class::ANSWERS`), set as its host is made.
    pub answers: bool,
    /// What PHP says as it links the class when its statement runs: each method of its own whose
    /// return type does not fit the one an interface of PHP's declares.
    pub(crate) said: Vec<Said>,
}

/// A class by its lowercased name and as declared.
pub type Named = (Box<[u8]>, Box<[u8]>);

/// An interface or a trait a class's statement must find declared: by lowercased name and as
/// written, the kind it must be, and its place among the page's classes where the page declares
/// it once.
#[derive(Debug)]
pub struct Need {
    pub key: Box<[u8]>,
    pub name: Box<[u8]>,
    pub kind: ClassKind,
    pub on_page: Option<u32>,
}

/// The class a class extends: by its lowercased name and as written, with its place among the
/// page's classes where the page declares it.
#[derive(Debug)]
pub struct Parent {
    pub key: Box<[u8]>,
    pub name: Box<[u8]>,
    pub on_page: Option<u32>,
}

/// Who may reach a property, and the classes it belongs to by lowercased name: the one that
/// declares it, and the first of its line of declarations, which a protected one is reached
/// through. Its key is its name as `(array)` writes it: `"\0*\0name"` for a protected property,
/// `"\0Class\0name"` for a private one.
#[derive(Debug, Clone)]
pub struct PropInfo {
    pub vis: Visibility,
    pub owner: Box<[u8]>,
    /// The class that declares it, by its name as declared.
    pub owner_name: Box<[u8]>,
    pub root: Box<[u8]>,
    pub key: Box<[u8]>,
    /// Its declared type, if any.
    pub ty: Option<PropType>,
    /// Whether it is `readonly`: written once, from code that may set it.
    pub readonly: bool,
    /// Who may write it, where that is narrower than who may read it: `private(set)`,
    /// `protected(set)`, or what `readonly` implies.
    pub set_vis: Option<Visibility>,
    /// Whether no subclass may redeclare it: `final`, or `private(set)`.
    pub is_final: bool,
}

/// A property's declared type: the set, and the type as PHP prints it.
#[derive(Debug, Clone, PartialEq)]
pub struct PropType {
    pub set: Declared,
    pub shown: Box<[u8]>,
}

impl PropType {
    /// The type of the kinds `kinds`, printed `shown`.
    pub fn of(kinds: u16, shown: &[u8]) -> PropType {
        PropType {
            set: Declared {
                kinds,
                ..Declared::default()
            },
            shown: shown.into(),
        }
    }

    /// The type naming one class, lowercased `key`, or null where `nullable`, printed `shown`.
    pub fn class(key: &[u8], nullable: bool, shown: &[u8]) -> PropType {
        let name = shown.strip_prefix(b"?").unwrap_or(shown);
        PropType {
            set: Declared {
                kinds: if nullable { crate::types::NULL } else { 0 },
                classes: vec![(name.into(), key.into())],
                ..Declared::default()
            },
            shown: shown.into(),
        }
    }

    /// Whether it takes a value of kind `k` as it is.
    pub fn has(&self, k: u16) -> bool {
        self.set.has(k)
    }
}

/// An enum's backing type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backing {
    Int,
    Str,
}

/// An enum's case: its name, its value where the enum is backed, and its place among the enum's
/// constants.
#[derive(Debug)]
pub struct EnumCase {
    pub name: Box<[u8]>,
    pub value: Option<CExpr>,
    pub konst: u32,
}

/// A method as a class has it: the class that declares it, by its place among the page's
/// classes, and its place among that class's own methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodRef {
    pub class: u32,
    pub method: u32,
}

/// The class of a [`MethodRef`] to a method of one of PHP's own interfaces that a class leaves
/// abstract: its method is the interface's place in [`OWN`] times 8, plus the method's among its
/// own.
pub const OWN_CLASS: u32 = u32::MAX;

/// The first class of a [`MethodRef`] to a method of one of PHP's throwables, which a class of
/// another page inherits: the class is this plus its place on the page of throwables.
pub const PRELUDE_CLASS: u32 = 1 << 30;

/// The first class of a [`MethodRef`] to a method of a class a host's plugins declare, which a
/// class of a page compiled for that host inherits: the class is this plus its place on the
/// host's page of plugin classes.
pub const HOST_CLASS: u32 = 1 << 29;

thread_local! {
    /// Whether the thread compiles the page of PHP's throwables, which declares PHP's own names
    /// and calls whp's own steps.
    static PRELUDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// What the thread compiles for: a host's page of plugin classes, whose names may be PHP's
    /// own (`Some(None)`), or a page for a host whose plugin classes are on that page
    /// (`Some(Some(page))`).
    static HOST: std::cell::Cell<Option<Option<&'static Page>>> =
        const { std::cell::Cell::new(None) };
    /// Where the data after the page's `__halt_compiler();` begins, the byte PHP names
    /// `__COMPILER_HALT_OFFSET__` in the page, where it halts.
    static HALT: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
}

/// The byte after the three tokens PHP reads past `__halt_compiler`, where the page has one.
fn halt_offset(tokens: &[crate::lex::Token]) -> Option<i64> {
    use crate::lex::{Kind, Kw};
    let at = tokens
        .iter()
        .position(|t| t.kind == Kind::Keyword(Kw::HaltCompiler))?;
    let read = tokens[at + 1..]
        .iter()
        .filter(|t| !matches!(t.kind, Kind::Whitespace | Kind::Comment | Kind::DocComment));
    read.take(3).nth(2).map(|t| t.end as i64)
}

fn in_prelude() -> bool {
    PRELUDE.with(|p| p.get())
}

/// Whether the thread compiles a host's page of plugin classes.
fn in_host_page() -> bool {
    HOST.with(|h| matches!(h.get(), Some(None)))
}

/// The host's page of plugin classes the page being compiled is compiled for.
fn host_page() -> Option<&'static Page> {
    HOST.with(|h| h.get().flatten())
}

/// Whether PHP has a class of lowercased name `key` that the page being compiled does not
/// declare: none, for the page of throwables, which declares them, nor for a host's page of
/// plugin classes, which may declare an extension's classes PHP names; none either that a
/// plugin of the host the page is compiled for declares.
fn php_has(key: &[u8]) -> bool {
    !in_prelude() && !in_host_page() && host_at(key).is_none() && builtins::php_has_class(key)
}

/// Where the methods of a class at place `j` live as a class of the page names them: on the
/// page (0), on the host's page of plugin classes ([`HOST_CLASS`]) or on the page of throwables
/// ([`PRELUDE_CLASS`]).
fn base_of(j: usize) -> u32 {
    match j {
        _ if j >= PRELUDE_CLASS as usize => PRELUDE_CLASS,
        _ if j >= HOST_CLASS as usize => HOST_CLASS,
        _ => 0,
    }
}

/// A method of a parent's table as its child on another page names it: one of a class on the
/// parent's own page by its class's place from `base` on ([`base_of`]); one the parent's page
/// names on another page already, as it names it.
fn exported_ref(at: MethodRef, base: u32) -> MethodRef {
    match base != 0 && at.class != OWN_CLASS && at.class < HOST_CLASS {
        true => MethodRef {
            class: at.class + base,
            ..at
        },
        false => at,
    }
}

/// An entry of a parent's table as its child names it ([`exported_ref`]).
fn exported(m: &MethodEntry, base: u32) -> MethodEntry {
    MethodEntry {
        at: exported_ref(m.at, base),
        ..m.clone()
    }
}

/// The place on the page of throwables of the class lowercased `key` names, outside that page.
fn prelude_at(key: &[u8]) -> Option<usize> {
    if in_prelude() {
        return None;
    }
    crate::throwables::class_at(key)
}

/// The place on the host's page of plugin classes of the class lowercased `key` names, on a
/// page compiled for that host.
fn host_at(key: &[u8]) -> Option<usize> {
    host_page()?.classes.iter().position(|c| *c.key == *key)
}

/// The place, from [`HOST_CLASS`] or [`PRELUDE_CLASS`] on, of the class lowercased `key` names
/// that is on no page but the one being compiled: a plugin's class, or one of PHP's throwables.
fn outer_at(key: &[u8]) -> Option<usize> {
    host_at(key)
        .map(|k| HOST_CLASS as usize + k)
        .or_else(|| prelude_at(key).map(|k| PRELUDE_CLASS as usize + k))
}

/// The class at place `j` from [`HOST_CLASS`] on: a plugin's class or one of PHP's throwables.
fn outer_class(j: usize) -> &'static Class {
    match j.checked_sub(PRELUDE_CLASS as usize) {
        Some(k) => &crate::throwables::page().classes[k],
        None => &host_page().expect("a host's page").classes[j - HOST_CLASS as usize],
    }
}

/// A method in a class's table: its lowercased name and its name as declared, who may call it,
/// the classes it belongs to by lowercased name (as [`PropInfo`] has them), whether it is static,
/// and where it is.
#[derive(Debug, Clone)]
pub struct MethodEntry {
    pub key: Box<[u8]>,
    pub name: Box<[u8]>,
    pub vis: Visibility,
    pub owner: Box<[u8]>,
    pub root: Box<[u8]>,
    pub is_static: bool,
    pub is_abstract: bool,
    pub is_final: bool,
    pub at: MethodRef,
}

/// A class constant: its name, who may read it, whether it is `final`, its value as a constant
/// expression, computed at its first use, and its line.
#[derive(Debug)]
pub struct ClassConst {
    pub name: Box<[u8]>,
    pub vis: Visibility,
    pub is_final: bool,
    pub value: CExpr,
    pub line: u32,
    /// Its declared type, if any.
    pub ty: Option<PropType>,
    /// What PHP prints as it reads it, where it is a plugin's constant marked deprecated.
    pub deprecated: Option<Box<str>>,
}

/// A static property: its name, who may reach it, and its default, computed at the class's first
/// use of its static properties.
#[derive(Debug)]
pub struct StaticProp {
    pub name: Box<[u8]>,
    pub vis: Visibility,
    /// None for a typed one declared without a default, which is not set until written.
    pub default: Option<CExpr>,
    /// Its declared type, if any.
    pub ty: Option<PropType>,
    /// Who may write it, where narrower than who may read it.
    pub set_vis: Option<Visibility>,
    /// Whether no subclass may redeclare it.
    pub is_final: bool,
}

/// A constant expression, as a class constant, a static property's default or a property's
/// default holds one: computed when it is first needed, in the class that declares it.
#[derive(Debug, Clone)]
pub enum CExpr {
    Lit(Lit),
    /// The items in order, each with its key where it names one.
    Array(Vec<(Option<CExpr>, CExpr)>),
    Unary(UnOp, Box<CExpr>),
    Bin(BinOp, Box<CExpr>, Box<CExpr>),
    Ternary(Box<CExpr>, Option<Box<CExpr>>, Box<CExpr>),
    Coalesce(Box<CExpr>, Box<CExpr>),
    Dim(Box<CExpr>, Box<CExpr>),
    /// A class's constant: the class by its lowercased name, or, where `parent`, that class's
    /// parent; the constant's name; and its line.
    Const {
        class: Box<[u8]>,
        parent: bool,
        name: Box<[u8]>,
        line: u32,
    },
    /// An enum's case, by its place among the enum's cases.
    Case(u32),
    /// A property of an object, `->` or `?->`: an enum case's name or value.
    Prop {
        base: Box<CExpr>,
        name: Box<[u8]>,
        nullsafe: bool,
        line: u32,
    },
    /// A constant that is not a class's, and its line.
    Global(ConstRef, u32),
}

/// A constant that is not a class's, where a page reads it: its key (its namespace part
/// lowercased, its last part as written), the global name besides for an unqualified name in a
/// namespace, and its full name as the page writes it.
#[derive(Debug, Clone)]
pub struct ConstRef {
    pub key: Box<[u8]>,
    pub global: Option<Box<[u8]>>,
    pub spelled: Box<[u8]>,
}

/// The key of the constant of full name `full`: its namespace part, all before its last `\`,
/// lowercased, and its last part as written.
pub(crate) fn const_key(full: &[u8]) -> Vec<u8> {
    let at = full.iter().rposition(|&b| b == b'\\').map_or(0, |p| p + 1);
    let mut key = full[..at].to_ascii_lowercase();
    key.extend_from_slice(&full[at..]);
    key
}

/// What a namespaced constant is refused as where it is declared after a read of its name in
/// its namespace fell back to the global one.
pub(crate) const CONST_FELL_BACK: &str =
    "a namespaced constant declared after a read of its name fell back to the global one";

/// What a constant is refused as where its value is or holds an object, or holds a reference.
pub(crate) const CONST_OBJECT: &str = "an object or a reference as a constant's value";

/// Whether an expression is one PHP takes as a global constant's value: a constant
/// expression, classes' constants and magic constants among it.
fn const_expr(x: &Expr<'_>) -> bool {
    let mut parts = vec![x];
    while let Some(x) = parts.pop() {
        match x {
            Expr::ClassConst {
                class: ClassRef::Named(_),
                name: MemberName::Named(_),
                ..
            }
            | Expr::ClassName(ClassRef::Named(_), _)
            | Expr::Magic(..) => {}
            Expr::Array(items, _, _) => {
                for item in items {
                    if item.by_ref.is_some() {
                        return false;
                    }
                    parts.extend(&item.key);
                    parts.push(&item.value);
                }
            }
            Expr::Unary(_, a, _) => parts.push(a),
            Expr::Bin(_, a, b, _) | Expr::Coalesce(a, b) | Expr::Dim(a, Some(b), _) => {
                parts.push(a);
                parts.push(b);
            }
            Expr::Ternary(c, t, o) => {
                parts.push(c);
                parts.extend(t.as_deref());
                parts.push(o);
            }
            x if constant(x) => {}
            _ => return false,
        }
    }
    true
}

impl Class {
    /// The place among the declared properties of the one named `name` that the class itself
    /// sees: its own, or one it inherits that is not private.
    pub fn declared(&self, name: &[u8]) -> Option<usize> {
        self.props.iter().zip(&self.info).rposition(|(p, i)| {
            **p == *name && (i.vis != Visibility::Private || i.owner == self.key)
        })
    }

    /// The method `key`, lowercased, names in the class's table.
    pub fn method(&self, key: &[u8]) -> Option<&MethodEntry> {
        self.table.iter().find(|m| *m.key == *key)
    }
}

/// `stdClass`, which every page has: no properties of its own, and any made on its objects.
pub static STD_CLASS: std::sync::LazyLock<Class> = std::sync::LazyLock::new(|| Class {
    name: b"stdClass".as_slice().into(),
    key: b"stdclass".as_slice().into(),
    parent: None,
    props: Vec::new(),
    info: Vec::new(),
    defaults: Vec::new(),
    dynamic: true,
    methods: Vec::new(),
    table: Vec::new(),
    ctor: None,
    dtor: None,
    consts: Vec::new(),
    statics: Vec::new(),
    hoisted: true,
    early: false,
    is_final: false,
    kin: Kin::default(),
    cases: Vec::new(),
});

/// `Closure`, every closure's class: final, with no properties, and none made on its objects.
pub static CLOSURE_CLASS: std::sync::LazyLock<Class> = std::sync::LazyLock::new(|| Class {
    name: b"Closure".as_slice().into(),
    key: b"closure".as_slice().into(),
    parent: None,
    props: Vec::new(),
    info: Vec::new(),
    defaults: Vec::new(),
    dynamic: false,
    methods: Vec::new(),
    table: Vec::new(),
    ctor: None,
    dtor: None,
    consts: Vec::new(),
    statics: Vec::new(),
    hoisted: true,
    early: false,
    is_final: true,
    kin: Kin::default(),
    cases: Vec::new(),
});

/// `Generator`, every generator's class: final, an `Iterator`, with no properties, and none made
/// on its objects.
pub static GENERATOR_CLASS: std::sync::LazyLock<Class> = std::sync::LazyLock::new(|| Class {
    name: b"Generator".as_slice().into(),
    key: b"generator".as_slice().into(),
    parent: None,
    props: Vec::new(),
    info: Vec::new(),
    defaults: Vec::new(),
    dynamic: false,
    methods: Vec::new(),
    table: Vec::new(),
    ctor: None,
    dtor: None,
    consts: Vec::new(),
    statics: Vec::new(),
    hoisted: true,
    early: false,
    is_final: true,
    kin: Kin {
        interfaces: vec![
            (b"iterator".as_slice().into(), b"Iterator".as_slice().into()),
            (
                b"traversable".as_slice().into(),
                b"Traversable".as_slice().into(),
            ),
        ],
        ..Kin::default()
    },
    cases: Vec::new(),
});

/// A property's default: a literal, an array of them, or a constant expression computed when an
/// object is made.
#[derive(Debug, Clone)]
pub enum Konst {
    Lit(Lit),
    /// The items in order, each with its key where it names one.
    Array(Vec<(Option<Lit>, Konst)>),
    Expr(CExpr),
    /// No default: a typed property is not set until written.
    Unset,
}

#[derive(Debug)]
pub struct Function {
    /// Its full name as declared: a function in a namespace is named with the namespace as its
    /// block writes it.
    pub name: Box<[u8]>,
    /// The name, lowercased: functions are found without regard to case.
    pub key: Box<[u8]>,
    /// The line of its `function` keyword.
    pub line: u32,
    /// Whether the page declares it as it is reached, at its top level; a function declared
    /// inside a block or a function is declared when its statement runs.
    pub hoisted: bool,
    /// The class a method is declared in, by its name as written; none for a function.
    pub class: Option<Box<[u8]>>,
    /// That class's place among the page's classes.
    pub class_at: Option<u32>,
    /// Whether the method is static.
    pub is_static: bool,
    /// Who may call the method.
    pub vis: Visibility,
    pub params: Vec<u32>,
    /// The line of each parameter, where PHP reports a call that leaves it out.
    pub lines: Vec<u32>,
    /// Which parameters are taken by reference.
    pub by_ref: Vec<bool>,
    pub required: usize,
    /// Whether its last parameter is variadic, collecting the arguments past those before it.
    pub variadic: bool,
    /// Whether it returns by reference.
    pub returns_ref: bool,
    /// Its return type.
    pub returns: Returns,
    /// A function's declared type of each parameter, where it declares one.
    pub types: Vec<Option<Declared>>,
    /// A function's declared return type, where it declares one.
    pub ret: Option<Declared>,
    pub code: Code,
    /// A method of a plugin's class: the signature its plugin declares, which a method declared
    /// again over it is checked against, and whether its return type is tentative.
    pub signed: Option<(&'static Function, bool)>,
    /// A closure's code: what it takes where it is made, and its statics.
    pub closure: Option<ClosureDef>,
    /// Whether its body yields, so that a call of it makes a generator, and whether that
    /// generator yields by reference.
    pub generator: bool,
    pub yields_ref: bool,
}

/// What a closure's code takes where the closure is made: the variables, by name, each with
/// whether by reference, in order; whether it is an arrow function, which takes only those set
/// then; the line each variable its `use` takes is written on; whether it is `static`, binding no
/// `$this`; and its statics in the order its code declares them, each by its number on the page,
/// its name, and the literal it starts as where PHP knows it before the closure runs.
#[derive(Debug, Clone, Default)]
pub struct ClosureDef {
    pub captures: Vec<(u32, bool)>,
    pub use_lines: Vec<u32>,
    pub arrow: bool,
    pub is_static: bool,
    pub statics: Vec<(u32, u32, Option<u32>)>,
}

/// A method's return type, of those whp runs: none, none under `#[\ReturnTypeWillChange]`,
/// or one of the types a method of PHP's interfaces returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Returns {
    #[default]
    Untyped,
    WillChange,
    Mixed,
    Void,
    Bool,
    Int,
    Str,
    /// One of PHP's interfaces, by its lowercased name.
    Iface(&'static [u8]),
}

impl Function {
    /// The name as PHP writes it in a message: `f`, or `C::m` for a method.
    pub fn shown(&self) -> String {
        match &self.class {
            Some(c) => format!(
                "{}::{}",
                String::from_utf8_lossy(c),
                String::from_utf8_lossy(&self.name)
            ),
            None => String::from_utf8_lossy(&self.name).into_owned(),
        }
    }
}

#[derive(Debug, Default)]
pub struct Code {
    pub ops: Vec<Op>,
    pub lines: Vec<u32>,
    /// Its `try` statements, in the order they begin.
    pub tries: Vec<TryRegion>,
    /// The instructions a jump out of a try statement makes once it has left the statement,
    /// which the statement does not hold though they lie inside it: by instruction, with the
    /// statement's region.
    pub left: Vec<(u32, u32)>,
    /// A function's variables, by name, in the order a returning call lets them go: its
    /// parameters, then the others in the order PHP numbers them. A page's, in the order its code
    /// first names them, as the request's end walks them.
    pub vars: Vec<u32>,
    /// The `new`s whose objects OPcache may never make, by instruction, and how sure whp is.
    pub dropped: Vec<(u32, Dropped)>,
    /// The calls of `max()` and `min()` OPcache may work out while it compiles, by instruction.
    pub folds: Vec<u32>,
    /// The calls of `min()` by its name with two arguments written, neither spread nor named,
    /// which take the second of two equal values, by instruction.
    pub pairs: Vec<u32>,
    /// The calls of `sprintf()` PHP compiles as an instruction of its own, which its trace shows
    /// no frame for, by instruction: true where whp tells it does, false where whp cannot tell.
    pub sprintfs: Vec<(u32, bool)>,
    /// The callables found for a `call_user_func()` given a spread or a named argument, which PHP
    /// calls from inside its call of `call_user_func()`, by instruction.
    pub user_calls: Vec<u32>,
    /// The lines of the steps of the places whose steps are on more than one line, as their
    /// paths name them.
    pub steps: Vec<Vec<u32>>,
    /// The instructions whose line whp cannot tell, by instruction: their last operand is a class
    /// constant on another line than its class's, which PHP may work out as it compiles.
    pub unsure_lines: Vec<u32>,
    /// The callables a `call_user_func()` finds by a function's name, lowercased, on the line it
    /// calls them on, which is another where PHP knew the function as it compiled the page: one
    /// another page declared before it. By instruction.
    pub user_found: Vec<(u32, Box<[u8]>)>,
    /// The concatenations whose string goes back into the variable their left side read, by
    /// instruction.
    pub onto: Vec<u32>,
    /// The variables only code OPcache removes names, which it leaves out of the body's own.
    pub unnamed: Vec<u32>,
    /// The jumps back to the top of a `while` or `for` loop, by instruction, each with the line
    /// its body begins on, where PHP goes on as it takes the jump.
    pub loops: Vec<(u32, u32)>,
    /// The instructions that may make a value PHP holds in a place of its frame of its own: all
    /// but those that read a literal or a variable, jump, write the page, pass an argument,
    /// return, bind a static or let a value go, and those whose value is let go at once.
    pub temps: u32,
    /// The same, with those whose value is let go at once: the places a generator's frame,
    /// which PHP keeps whole while the generator lives, holds.
    pub kept_temps: u32,
}

impl Code {
    /// Counts the instructions that may make a value PHP holds in a place of the frame, with
    /// and without those whose value is let go at once.
    fn count_temps(&mut self) {
        let ops = &self.ops;
        let makes = |i: usize| {
            !matches!(
                ops[i],
                Op::Lit(_)
                    | Op::Load(_)
                    | Op::LoadQuiet(_)
                    | Op::LoadAsked(_)
                    | Op::Reread(_)
                    | Op::KeyVar(..)
                    | Op::ByName
                    | Op::Pop
                    | Op::Put(_)
                    | Op::CheckClass
                    | Op::Jump(_)
                    | Op::JumpIfFalse(_)
                    | Op::JumpIfTrue(_)
                    | Op::AssertSkip(_)
                    | Op::Echo
                    | Op::Shebang(_)
                    | Op::CheckParam(_)
                    | Op::Arg { .. }
                    | Op::ArgValue { .. }
                    | Op::PassNamed
                    | Op::Return
                    | Op::Returned(_)
                    | Op::OffTheEnd(_)
                    | Op::StaticBind { .. }
                    | Op::StaticInit { .. }
                    | Op::Settle
                    | Op::CheckReturn(_)
                    | Op::Unset(_)
                    | Op::PopIter
                    | Op::DeclareFunction(_)
                    | Op::DeclareConst(_)
            )
        };
        self.kept_temps = (0..ops.len()).filter(|&i| makes(i)).count() as u32;
        self.temps = (0..ops.len())
            .filter(|&i| makes(i) && !matches!(ops.get(i + 1), Some(Op::Pop)))
            .count() as u32;
    }
}

/// A `try` statement's instructions: its body from `start`, its catches tested from `catches`,
/// to `end`, and its `finally` from the first of `finally` to its `FastRet`, the second. A throw
/// caught there leaves the operand stack and the walks as deep as they were at the statement,
/// `stack` and `walks` above its frame's own.
#[derive(Debug, Clone, Copy, Default)]
pub struct TryRegion {
    pub start: u32,
    pub catches: Option<u32>,
    pub end: u32,
    pub finally: Option<(u32, u32)>,
    pub stack: u32,
    pub walks: u32,
}

impl TryRegion {
    /// Whether the instruction at `at` is in its body, its catches or its `finally`.
    pub fn holds(&self, at: u32) -> bool {
        at >= self.start && at < self.finally.map_or(self.end, |(_, ret)| ret)
    }
}

/// A literal a page holds.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Lit {
    Null,
    Bool(bool),
    Int(i64),
    /// A float, by its bits, so that literals compare and hash exactly.
    Float(u64),
    Str(Box<[u8]>),
}

/// How PHP holds an array literal: one written out whole of literals, `[]`, or one of
/// constant expressions PHP may hold either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrayLit {
    Whole,
    Empty,
    Unsure,
}

/// whp's instructions. Values move through an operand stack; names and literals are the page's,
/// by index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Lit(u32),
    Load(u32),
    /// A variable that may be unset, for `??`, `isset` and `empty`: null when it is.
    LoadQuiet(u32),
    /// As [`Op::LoadQuiet`], for the variable whose element `isset` or `empty` asks after last
    /// at a variable's key: pushes first whether the variable holds a reference, then its value.
    LoadAsked(u32),
    /// After the key of an element [`Op::LoadAsked`] began: the variable as the key left it, in
    /// place of the value read before. An array read before stands. A variable the key made a
    /// reference gives null, as PHP then finds no element; any other gives its value, where
    /// only an object or a string is asked after.
    Reread(u32),
    /// A variable that is a key of a place a write, `++`/`--` or an argument reaches, the step of
    /// the place it is the key of second: null where it is not set, and PHP's warning for it
    /// raised by the place's instruction as it comes to that step. A step past the place's keys
    /// is the value an assignment writes, warned of as the place is written.
    KeyVar(u32, u32),
    /// Pops a value into a variable and pushes it back: an assignment is an expression.
    Store(u32),
    /// Pops a key and pushes the request's variable it names, `$GLOBALS[key]`; one not set is
    /// refused, as PHP warns, or read as null where `quiet`.
    Global {
        quiet: bool,
    },
    /// `$GLOBALS` read whole: pushes a copy of the request's variables.
    GlobalsWhole,
    /// `global $var;`: the variable bound to the request's variable of its name, made as null
    /// where it is not set.
    GlobalBind(u32),
    /// Pops a name and pushes the running scope's variable of that name, `$$name` or `${expr}`;
    /// one not set is refused, as PHP warns, or read as null where `quiet`.
    Named {
        quiet: bool,
    },
    /// `global $$name;`: pops a name and binds the variable of that name as [`Op::GlobalBind`]
    /// binds one.
    GlobalNamed,
    /// Pops a key and a container, pushes the element.
    Dim,
    /// Pushes again the value `n` places under the top.
    Pick(u32),
    /// Lets go of the `n` values under the top, keeping the top.
    DropUnder(u32),
    DimQuiet,
    /// As [`Op::DimQuiet`], for `isset` and `empty`, which ask without a word where `??` speaks.
    DimAsk,
    /// As [`Op::DimAsk`], for the last element `isset` asks after: of an `ArrayAccess` object,
    /// only whether it exists, true or null.
    DimIsset,
    /// As [`Op::DimAsk`], for the last element `empty` asks after: of an object whose class
    /// answers for its members, whether the class finds it full.
    DimEmpty,
    /// Checks the value on top of the stack, about to be returned, against the method's return
    /// type.
    CheckReturn(Returns),
    /// Pops a value and the place's keys under it; writes the value into the place, and pushes
    /// it back.
    StoreDim(Path),
    IncDec {
        var: u32,
        pre: bool,
        inc: bool,
    },
    /// Pops a value and pushes whether it is not null: `isset`.
    NotNull,
    /// Pops the place's keys and unsets it.
    Unset(Path),
    Echo,
    Print,
    Pop,
    Dup,
    /// Pops a value into the place of the one `n` below it, which it takes the place of.
    Put(u32),
    /// Finds the class the value on top names, leaving it: what PHP throws for one it does not
    /// find, before it reads the method's name.
    CheckClass,
    Bin(BinOp),
    /// `$var op= value`, the value on the stack: the variable is read after the value, as PHP
    /// reads it, and the result stored, and pushed when `keep`.
    Compound {
        var: u32,
        op: BinOp,
        keep: bool,
    },
    /// `place op= value`, the place's keys under the value: the element is read after the value,
    /// as PHP reads it, through the arrays on its path made writable; the result written into
    /// the element's home, and pushed when `keep`. Where the value is a variable, `late`, it is
    /// on the stack read quietly, and what PHP warns of reading it is raised once the element is
    /// reached.
    CompoundDim {
        place: Path,
        op: BinOp,
        keep: bool,
        late: Option<u32>,
    },
    /// `++` or `--` on an element, its keys on the stack, as [`Op::IncDec`] on a variable.
    IncDecDim {
        place: Path,
        pre: bool,
        inc: bool,
    },
    /// The first half of `place ??= value`, the place's keys on the stack: reads the element
    /// quietly, and where it is not null pops the keys, pushes it and jumps; else leaves the keys
    /// for the value and its [`Op::StoreDim`].
    CoalesceDim {
        place: Path,
        end: u32,
    },
    Unary(UnOp),
    /// `@` begins: while its operand runs, only the fatal levels `error_reporting` holds are
    /// reported.
    Silence,
    /// `@` ends: the level it began with comes back, unless the operand changed it.
    Unsilence,
    Cast(CastTo),
    ToBool,
    Concat(u32),
    Jump(u32),
    JumpIfFalse(u32),
    JumpIfTrue(u32),
    /// Jumps keeping the value when it is truthy; else pops it.
    JumpIfTruthyKeep(u32),
    /// Jumps keeping the value when it is not null; else pops it.
    JumpIfNotNullKeep(u32),
    /// Jumps when the parameter was given; its default is computed otherwise.
    JumpIfBound(u32, u32),
    /// Converts the parameter at this position to its declared type, in the mode of the call,
    /// once it has taken its default.
    CheckParam(u32),
    /// Converts the value about to be returned to the function's declared return type, in the
    /// mode of the function's file; true where the `return` is written across lines.
    Returned(bool),
    /// Runs off the end of a function typed other than `void`: of a `never` one where true.
    OffTheEnd(bool),
    /// A page's shebang line, by its literal: printed by PHP's server, skipped by its command
    /// line.
    Shebang(u32),
    /// `$this` read where there is none, which PHP throws for.
    NoThis,
    /// Pushes the constant named by its key, `key` (its namespace part lowercased, its last part
    /// as written); `spelled` is its full name as the page writes it, which PHP's error names.
    Const {
        key: u32,
        spelled: u32,
    },
    /// Pushes the constant an unqualified name in a namespace names: the namespace's by its key,
    /// or else the global one by `global`, as written.
    ConstOrGlobal {
        key: u32,
        global: u32,
        spelled: u32,
    },
    /// Declares the constant by its key, as [`Op::Const`] names it, with the value on the stack,
    /// where its `const` runs.
    DeclareConst(u32),
    /// Finds the function a call names, by its lowercased name, before its arguments run, as PHP
    /// finds it; `spelled` is its name as the page writes it.
    Find {
        key: u32,
        spelled: u32,
    },
    /// Finds the function an unqualified name in a namespace names, as [`Op::Find`]: the
    /// namespace's function by its full name `key`, or else the global one by `global`; `spelled`
    /// is the full name as the page writes it.
    FindOrGlobal {
        key: u32,
        global: u32,
        spelled: u32,
    },
    /// Declares the page's function at its place among the page's functions, where its statement
    /// runs.
    DeclareFunction(u32),
    /// The argument at position `n` that is a place, its keys on the stack: its slot made for a
    /// write and passed as its cell where the function found takes `n` by reference, and its
    /// value read otherwise.
    Arg {
        n: u32,
        place: Path,
    },
    /// The argument at position `n` that is a variable, read as [`Op::Arg`] reads it once every
    /// argument of the call has run, into the place held for it under the `back` arguments above
    /// it: a call PHP makes as an instruction of its own reads its variables itself. Where
    /// `unsure`, whp cannot tell whether PHP makes it such an instruction, and one not set is
    /// refused.
    LateArg {
        n: u32,
        place: Path,
        back: u32,
        unsure: bool,
    },
    /// After the argument at position `n` that is neither a place nor a call: where the function
    /// found takes `n` by reference, what PHP throws for it where `thrown` (an expression that is
    /// no variable), and refused otherwise.
    ArgValue {
        n: u32,
        thrown: bool,
    },
    /// After the argument at position `n` that is a call: the cell it returned passed where the
    /// function found takes `n` by reference, and its value otherwise.
    ArgCall(u32),
    /// Pops the value of a spread, `...value`, and passes what it holds: each element under a
    /// whole number by position, each under a string by its name. `plain` is how many plain
    /// arguments the call was given before.
    Spread(u32),
    /// Before the argument passed by the name `name`: the parameter it goes to found, after the
    /// call's `plain` arguments by position.
    NameArg {
        name: u32,
        plain: u32,
    },
    /// After the argument passed by name: it goes to its parameter, or PHP throws for it.
    PassNamed,
    /// Before a call given a spread or a named argument: its arguments laid out by position, those
    /// none was given for taking their defaults, those a variadic collects by name after them.
    Settle,
    /// Calls the function [`Op::Find`] found with the arguments on the stack. Where `want_ref`,
    /// a cell the call returns by reference is kept for the instruction after it.
    Call {
        name: u32,
        argc: u32,
        want_ref: bool,
    },
    /// `exit`: ends the request, with the value on the stack as its status or its message where
    /// it was given one.
    Exit(bool),
    Return,
    /// `return place;` in a function that returns by reference, the place's keys on the stack:
    /// the place made for a write, and its cell returned.
    ReturnRef(Path),
    /// `return call();` in a function that returns by reference: the cell the call returned, or
    /// where it returned none, its value as [`Op::ReturnTemp`] returns it.
    ReturnCall,
    /// A value that is no variable returned from a function that returns by reference, on the
    /// stack: returned in a reference of its own, with PHP's notice.
    ReturnTemp,
    /// `place = &call()`, the place's keys under the call's value: the place bound to the cell
    /// the call returned, refused where it returned none.
    BindReturned(Path),
    /// Refuses the page when it is reached, as PHP stops or speaks only there.
    Refuse(&'static str),
    /// An `assert()` begins: where `zend.assertions` does not run assertions, `true` is pushed
    /// and the call skipped, its arguments with it, to the target.
    AssertSkip(u32),
    /// `throw`: pops a throwable and throws it.
    Throw,
    /// One of whp's own steps the page of PHP's throwables calls: it pops its argument, if it
    /// takes one, and pushes what it gives.
    Intrinsic(crate::throwables::Intrinsic),
    /// Jumps to `to` where the throwable caught is of the class lowercased name `class` names.
    Catch {
        class: u32,
        to: u32,
    },
    /// Pushes the throwable caught: a catch took it.
    Caught,
    /// Throws on the throwable caught, which no catch took.
    Rethrow,
    /// Runs the `finally` of try statement `region`, from `to`, then comes back to the next
    /// instruction; where `value`, the value on top of the stack is kept until it comes back.
    FastCall {
        to: u32,
        region: u32,
        value: bool,
    },
    /// The end of the `finally` of try statement `region`: back where it was run from, or the
    /// throwable it ran for thrown on.
    FastRet(u32),
    /// Leaves the `finally` of try statement `region` running, for good: what it ran for is let
    /// go.
    FastDiscard(u32),
    /// `static $var = …;`, the static numbered `id` on its page: where it is set, the variable is
    /// bound to it and the initializer jumped over, to `end`. A function's statics are the
    /// request's; a page's top-level ones (`top`) belong to that run of the page.
    StaticBind {
        var: u32,
        id: u32,
        top: bool,
        end: u32,
    },
    /// Pops the initializer's value: the static is made of it where it is still not set, else
    /// the value is let go, so the first initializer to finish is kept. The variable is bound
    /// to the static.
    StaticInit {
        var: u32,
        id: u32,
        top: bool,
    },
    NewArray,
    /// Says how PHP holds the array literal on top of the stack, just made: as an array the
    /// page's code writes out whole, as `[]`, or in a way whp cannot tell.
    MarkArray(ArrayLit),
    ArrayPush,
    ArraySet,
    /// Pops the keys of `place`, then of `source`, from under them: makes the source a reference,
    /// binds the place to it, and pushes its value. `place = &source`.
    AssignRef {
        place: Path,
        source: Path,
    },
    /// Pops a source's keys and appends a reference to it to the array literal under them:
    /// `[&source]`.
    ArrayPushRef(Path),
    /// Pops a source's keys and a key, and sets that key of the array literal under them to a
    /// reference to the source: `[key => &source]`.
    ArraySetRef(Path),
    IterInit,
    /// Starts a walk by reference: over the place `path` names, its keys on the stack, or over
    /// the value on the stack where there is none. `foreach (subject as &$v)`.
    IterInitRef(Option<Path>),
    IterNext {
        key: Option<u32>,
        value: u32,
        end: u32,
    },
    /// The next step of a walk whose value a list takes: its key pushed where `key`, then, by
    /// value, its value pushed, or, by reference, its element's cell made the list's source.
    /// Jumps to `end` when the walk is done.
    IterList {
        key: bool,
        end: u32,
    },
    PopIter,
    Include(IncludeKind),
    Unmatched,
    /// A binary operator whose operands PHP may take in the other order in what it throws for
    /// one it does not take, whp not knowing which: that throw is refused.
    BinUnsure(BinOp),
    /// Moves the value under the top `n` values of the stack up to its top.
    Raise(u32),
    /// After a pipe's value, passed as the only argument of the call on its right: refused where
    /// the function found takes it by reference.
    PipeArg,
    /// Pops a pipe's callable and the value under it, and finds what the callable calls as
    /// [`Op::FindValue`] does, the value then pushed as its only argument: refused where the
    /// function found takes it by reference.
    PipeValue,
    /// Pops a key and pushes that element of the value under it, which stays: one place of a
    /// list read by value. A null value gives null.
    ListGet,
    /// Pops a place's keys and makes the place, made for a write, the source of a list whose
    /// places are bound by reference.
    ListSource(Path),
    /// Pops a key and makes that element of the innermost list's source the source of what comes
    /// next: a place bound to it, or a list inside the list. The source becomes an array first
    /// where it is null, unset or false, and the element is made null where it is not there.
    ListCell,
    /// Pops a key and pushes that element of the innermost list's source, as it is now: a place
    /// of a list bound by reference that is itself read by value.
    ListGetRef,
    /// Pops a place's keys and binds the place to the element [`Op::ListCell`] made the source.
    ListBind(Path),
    /// After the call a list bound by reference destructures: where it returned by reference,
    /// its value popped and the cell it returned made the list's source; otherwise a jump to
    /// the target, its value left on the stack.
    ListOfCall(u32),
    /// Pops a key and makes a reference of its own holding that element of the value under it,
    /// which stays, the source of the place bound next, with PHP's notice: a place of a list
    /// bound by reference to a value that is no variable.
    ListTemp,
    /// Ends the innermost list's source; its value pushed where `keep`.
    ListEnd {
        keep: bool,
    },
    /// `new C`, `new self`, `new parent`, `new static`, or `new` of the class named by the value
    /// it pops (a string, or an object of it): an object of it, its properties at their
    /// defaults, pushed, and its constructor found for the arguments after it.
    New(ClassSpec),
    /// Pops a method's name where none is given, and finds the method of the object on the
    /// stack it names by its lowercased name `key`, before the call's arguments run; `spelled` is
    /// the name as the page writes it, which `__call` is given.
    FindMethod {
        key: Option<u32>,
        spelled: u32,
    },
    /// Calls the method [`Op::FindMethod`] or [`Op::New`] found, on the object under its `argc`
    /// arguments, which it pops unless `keep`, as `new` keeps its object.
    CallMethod {
        argc: u32,
        keep: bool,
    },
    /// `C::name(…)`: finds the method the class has by the lowercased name given, or by the name
    /// it pops, before the call's arguments run; a class named by a value is popped before the
    /// name. `spelled` is the name as the page writes it, which `__call` and `__callStatic` are
    /// given.
    FindStatic {
        class: ClassSpec,
        name: Option<u32>,
        spelled: u32,
    },
    /// Pops the array of properties `clone($o, [...])` sets where `with`, and the value under it,
    /// and pushes a shallow copy of that object: its `__clone` run on the copy first, then the
    /// properties set.
    Clone {
        with: bool,
    },
    /// As [`Op::PropAsk`], for the last property `isset` asks after: of an object whose class has
    /// `__isset`, only what that says, true or null.
    PropIsset,
    /// As [`Op::PropAsk`], for the last property `empty` asks after: of an object whose class has
    /// `__isset`, what `__get` gives where that says it is there; of one without, null.
    PropEmpty,
    /// Jumps where the function the innermost running call found takes the argument at position
    /// `n` by reference: to the code that passes a property as its place.
    JumpIfByRef {
        n: u32,
        to: u32,
    },
    /// Calls the method [`Op::FindStatic`] found with the `argc` arguments on the stack.
    CallStatic(u32),
    /// Pops a class where it is named by a value, and the value under it, and pushes whether the
    /// value is an object of that class or of one that extends it.
    InstanceOf(ClassSpec),
    /// Pushes a class's constant, by the name given or by the one it pops.
    ClassConst {
        class: ClassSpec,
        name: Option<u32>,
    },
    /// Pushes a class's name: `static::class`, `parent::class`, or `$o::class` of the object it
    /// pops.
    ClassName(ClassSpec),
    /// Pushes a class's static property, by the name given or by the one it pops; where `quiet`,
    /// as `??`, `isset` and `empty` read it, null where it is not there.
    StaticProp {
        class: ClassSpec,
        name: Option<u32>,
        quiet: bool,
    },
    /// A constructor's promoted parameter: the variable written to the property of its name.
    Promote(u32),
    /// Jumps keeping the value when it is null: a `?->` on null.
    JumpIfNull(u32),
    /// Pops a property's name and the value under it, pushes the property: `base->name`.
    Prop,
    /// As [`Op::Prop`], for `??` and `??=`: null where the property or the object is not there.
    PropQuiet,
    /// As [`Op::PropQuiet`], for `isset` and `empty`.
    PropAsk,
    /// Pops a value and pushes it as an object: `(object) value`.
    ObjectCast,
    /// The top-level class numbered `n` on the page, reached: declared already, unless another
    /// class of its name was there first, which PHP rejects here.
    DeclareClass(u32),
    /// After the argument at position `n` that is a property or an element of one: refused where
    /// the function found takes `n` by reference.
    ArgProp(u32),
    /// Makes a closure of the page's function at this place among its functions, taking what it
    /// takes from the running scope, and pushes it.
    MakeClosure(u32),
    /// `$this` read in a closure: PHP throws where it is bound to no object.
    NeedThis,
    /// Throws as PHP does for `call_user_func()` or `call_user_func_array()`, which `via` names,
    /// where `disable_functions` takes it away, before its arguments run.
    Undisabled(Via),
    /// Pops a callable and finds what it calls before the call's arguments run: an object it
    /// calls a method of, or a closure, is left on the stack under them.
    FindValue(Via),
    /// After [`Op::FindValue`] of a string PHP's compiler takes as the name of the function
    /// `call_user_func()` or `call_user_func_array()` calls: the call is that function's call by
    /// its name, not a call of a value.
    ByName,
    /// Calls what [`Op::FindValue`] found with the `argc` arguments on the stack. Where
    /// `want_ref`, a cell the call returns by reference is kept for the instruction after it.
    CallValue {
        argc: u32,
        want_ref: bool,
    },
    /// Pops `call_user_func_array()`'s array of arguments and passes what it holds, each element
    /// under a whole number by position, each under a string by its name.
    SpreadArgs,
    /// A first-class callable, `f(...)`: makes the closure of what the innermost call found, and
    /// pushes it in place of what was left on the stack for the call.
    MakeFcc,
    /// The end of a generator's arguments and their defaults: the call gives a new generator,
    /// which holds the frame and runs on from the next instruction when first asked.
    Generate,
    /// `yield`: pops the value, and the key under it where `key`, and suspends the generator;
    /// once resumed, pushes what it was sent.
    Yield {
        key: bool,
    },
    /// `yield` of a place by a generator that yields by reference: pops the place's keys, and
    /// the key under them where `key`, and suspends the generator holding the place's cell.
    YieldRef {
        key: bool,
        place: Path,
    },
    /// `yield from`: pops what it yields from. A generator is delegated to, the instruction at
    /// its `end` given that generator's return value; an array or a Traversable is walked by the
    /// instructions after it.
    YieldFrom(u32),
    /// A step of `yield from` over an array or a Traversable: pops the value and the key under
    /// it and suspends the generator, the key counting for nothing; once resumed, pushes what it
    /// was sent.
    YieldThrough,
}

/// How a callable reached [`Op::FindValue`]: called as a value, or handed to
/// `call_user_func()` or `call_user_func_array()`, which pass their arguments by value; or
/// handed to `set_error_handler()`, which keeps it to call later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    Value,
    CallUserFunc,
    CallUserFuncArray,
    ErrorHandler,
}

/// A place as an instruction names it: its variable, how many keys follow it, and whether the
/// last is `[]`, which appends. Its keys are on the stack, `[]` taking none. Its root says where
/// it starts. A key on the stack is a property's name rather than an element's key where its bit
/// in `props` is set, the first key pushed being bit 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Path {
    pub var: u32,
    pub depth: u32,
    pub append: bool,
    pub root: Root,
    pub props: u32,
    /// Where a step before the last is on another line than the last, the line of each step,
    /// from the first, at this place in the code's `steps`, counted from 1; else 0.
    pub steps: u32,
}

/// Where a place starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Root {
    /// The variable `var` names, in the running scope.
    Var,
    /// `$GLOBALS[k]…`: the first key names the request's variable it starts from, and `var` names
    /// nothing.
    Globals,
    /// `$$name…` or `${expr}…`: the first key is the name of the running scope's variable it
    /// starts from, and `var` names nothing.
    Named,
    /// `C::$name…`: the class's static property `var` names, or, where `named`, the one a key
    /// names; a class named by a value is the first key, and the name the one after it.
    Static { class: ClassSpec, named: bool },
}

/// The class an instruction names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClassSpec {
    /// By its lowercased name, and its name as the page writes it.
    Named(u32, u32),
    /// `self`: the class whose method runs.
    Own,
    /// `parent`: that class's parent.
    Parent,
    /// `static`: the class called.
    Called,
    /// By a value on the stack: a string, or an object of it.
    Dynamic,
}

impl Root {
    /// How many of a place's keys the root takes, before the place's own steps.
    pub fn leading(self) -> u32 {
        match self {
            Root::Var => 0,
            Root::Globals | Root::Named => 1,
            Root::Static { class, named } => {
                u32::from(class == ClassSpec::Dynamic) + u32::from(named)
            }
        }
    }
}

impl Path {
    /// How many keys the place pops.
    pub fn keys(self) -> usize {
        (self.depth - self.append as u32) as usize
    }
}

/// The stack a page is parsed on: it holds the most deeply nested page PHP parses, in a build
/// with debug assertions too, which takes more of it for each part a page nests.
#[cfg(not(debug_assertions))]
const PARSE_STACK: usize = 128 * 1024 * 1024;
#[cfg(debug_assertions)]
const PARSE_STACK: usize = 384 * 1024 * 1024;

/// The stack the walks over a parsed page run on, before what its code's nesting adds: a chain
/// along its first operands, however long, takes none of its own. A build with debug assertions
/// takes more of both.
#[cfg(not(debug_assertions))]
const WALK_STACK: usize = 256 * 1024;
#[cfg(debug_assertions)]
const WALK_STACK: usize = 1024 * 1024;

/// What each symbol held at once while the page was parsed ([`crate::parse::deepest`]) adds to
/// [`WALK_STACK`].
#[cfg(not(debug_assertions))]
const WALK_PER_SYMBOL: usize = 4 * 1024;
#[cfg(debug_assertions)]
const WALK_PER_SYMBOL: usize = 8 * 1024;

/// Compiles one page from its source. `path` is the page's resolved path. It is parsed on a
/// thread of its own, whose stack holds the most deeply nested page PHP parses, and compiled on
/// another, whose stack holds the page's nesting, whatever stack the caller runs on.
pub fn compile_page(path: &[u8], source: &[u8]) -> Result<Page, Refusal> {
    compile_page_with(path, source, Options::PHP)
}

/// What a process's settings change in how its pages compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Whether `<?` alone opens code, as `short_open_tag` says.
    pub short_open_tag: bool,
    /// The `precision` a float literal joined to a string as the page is read is written at.
    pub precision: i64,
}

impl Options {
    /// As PHP compiles a page with no setting given.
    pub const PHP: Options = Options {
        short_open_tag: true,
        precision: crate::print::PRECISION,
    };

    /// As the process's settings compile its pages.
    pub fn of(process: &crate::ini::Process) -> Options {
        Options {
            short_open_tag: process.on(b"short_open_tag"),
            precision: process.int(b"precision"),
        }
    }
}

/// Compiles one page as [`compile_page`] does, under the settings `options` holds.
pub fn compile_page_with(path: &[u8], source: &[u8], options: Options) -> Result<Page, Refusal> {
    on_thread(path, PARSE_STACK, || {
        parsed(path, source, false, None, options)
    })
}

/// Compiles one page as [`compile_page_with`] does, for a host whose plugins declare the classes
/// on `host`: a class of the page may extend one of them.
pub(crate) fn compile_for(
    path: &[u8],
    source: &[u8],
    host: &'static Page,
    options: Options,
) -> Result<Page, Refusal> {
    on_thread(path, PARSE_STACK, || {
        parsed(path, source, false, Some(Some(host)), options)
    })
}

/// Compiles a host's page of plugin classes, which may declare an extension's classes PHP
/// names.
pub(crate) fn compile_host(path: &[u8], source: &[u8]) -> Result<Page, Refusal> {
    on_thread(path, PARSE_STACK, || {
        parsed(path, source, false, Some(None), Options::PHP)
    })
}

/// Compiles the page of PHP's throwables, which declares PHP's own classes and calls whp's own
/// steps by name.
pub(crate) fn compile_prelude(source: &[u8]) -> Result<Page, Refusal> {
    on_thread(b"", PARSE_STACK, || {
        parsed(b"", source, true, None, Options::PHP)
    })
}

/// Runs `f` on a thread of its own with `stack`, and gives back what it gives.
fn on_thread<T: Send>(
    path: &[u8],
    stack: usize,
    f: impl FnOnce() -> Result<T, Refusal> + Send,
) -> Result<T, Refusal> {
    std::thread::scope(|scope| {
        let compiling = std::thread::Builder::new()
            .name("whp-compile".into())
            .stack_size(stack)
            .spawn_scoped(scope, f);
        match compiling {
            Ok(thread) => thread
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
            Err(e) => Err(Refusal {
                what: format!("a page that could not be compiled, no thread to compile it on: {e}"),
                file: String::from_utf8_lossy(path).into_owned(),
                line: 0,
                thrown: None,
                fatal: None,
            }),
        }
    })
}

/// Parses a page, then compiles it on a thread whose stack holds its nesting. A page refused
/// here is let go here, on the parser's stack.
fn parsed(
    path: &[u8],
    source: &[u8],
    prelude: bool,
    host: Option<Option<&'static Page>>,
    options: Options,
) -> Result<Page, Refusal> {
    let refuse = |what: String, line: u32| Refusal {
        what,
        file: String::from_utf8_lossy(path).into_owned(),
        line,
        thrown: None,
        fatal: None,
    };
    let tokens = crate::lex::lex_with(source, options.short_open_tag)
        .map_err(|e| refuse(e.what.to_string(), e.line))?;
    let sig = significant(source, &tokens);
    crate::parse::join_at(options.precision);
    let (stmts, unparsed) = parse_page(&sig);
    // PHP parses no further than its height, and runs nothing of a page it cannot parse.
    if let Some(e) = &unparsed
        && e.what == TOO_DEEP
    {
        return Err(refuse(e.what.clone(), e.line));
    }
    // A parse error PHP raises as it reads the page's tokens, unless whp stops reading before it.
    let misread = crate::parse::misread(source, &tokens, &sig)
        .filter(|(_, line)| unparsed.as_ref().is_none_or(|e| e.line >= *line));
    let read = crate::said::take();
    let stops = crate::said::take_stops();
    let stack = WALK_STACK + crate::parse::deepest() as usize * WALK_PER_SYMBOL;
    let halt = halt_offset(&tokens);
    on_thread(path, stack, move || {
        PRELUDE.with(|p| p.set(prelude));
        HOST.with(|h| h.set(host));
        HALT.with(|h| h.set(halt));
        if let Some((message, line)) = misread {
            return Ok(failing(path, crate::Compiled::Parse, message, line));
        }
        crate::said::clear();
        let mut noted = read;
        let mut page = match compiled(path, stmts, unparsed, stops) {
            Ok(page) => page,
            Err(r) if r.compiled_how().is_some() => {
                let how = r
                    .compiled_how()
                    .expect("an error PHP raises as it compiles");
                let message = r.fatal.map(|f| f.message).unwrap_or_default();
                noted.extend(crate::said::take());
                let line = r.line;
                let mut page = failing(path, how, message, line);
                if how != crate::Compiled::Parse {
                    page.said = crate::said::ordered(noted);
                    page.said.retain(|s| s.line <= line);
                }
                return Ok(page);
            }
            Err(r) => return Err(r),
        };
        noted.extend(crate::said::take());
        page.said = crate::said::ordered(noted);
        Ok(page)
    })
    .map(|mut page| {
        page.main.count_temps();
        for f in &mut page.functions {
            f.code.count_temps();
        }
        for c in &mut page.classes {
            for m in &mut c.methods {
                m.code.count_temps();
            }
        }
        let methods: usize = page.classes.iter().map(|c| c.methods.len()).sum();
        page.memory = crate::block::compiled_memory(
            source.len(),
            page.functions.len() + methods,
            page.classes.len(),
        );
        page
    })
}

/// Compiles a parsed page, and lets its tree go, or gives the error that stops it as PHP reads or
/// compiles it, `stops` those the reader met: one PHP raises as it reads the page before any it
/// raises as it compiles it, and each kind the first by its line. A refusal met before it
/// refuses the page.
fn compiled(
    path: &[u8],
    stmts: Vec<Stmt<'_>>,
    unparsed: Option<crate::parse::ParseError>,
    stops: Vec<crate::said::Stop>,
) -> Result<Page, Refusal> {
    let written = crate::stops::written(&stmts);
    let mut resolved = Vec::new();
    // Where whp reads no further, PHP may meet a parse error, which comes before anything it
    // compiles: only what it rejects as it reads the page before there stands.
    let unparsed_at = unparsed.as_ref().map(|e| e.line);
    let result = compiled_page(path, stmts, unparsed, &mut resolved);
    let first = |v: Vec<crate::said::Stop>| v.into_iter().min_by_key(|s| s.line);
    let (read, compile): (Vec<_>, Vec<_>) = stops
        .into_iter()
        .chain(written.reading)
        .chain(written.compiling)
        .chain(resolved)
        .filter(|s| unparsed_at.is_none_or(|at| s.how != crate::Compiled::Traced && s.line < at))
        .partition(|s| s.how != crate::Compiled::Traced);
    let reading = !read.is_empty();
    let Some(stop) = first(read).or_else(|| first(compile)) else {
        return match written.refused.into_iter().min_by_key(|&(_, l)| l) {
            Some((what, line)) => Err(Refusal::at(what, line).in_file(path)),
            None => result,
        };
    };
    if let Some(&(what, line)) = written.refused.iter().min_by_key(|&&(_, l)| l)
        && line < stop.line
    {
        return Err(Refusal::at(what, line).in_file(path));
    }
    // Code nested deeper than PHP compiles stops PHP's compiler in it, before anything it
    // would say of the rest of its line.
    let deep = |r: &Refusal| r.line == stop.line && r.what == crate::tree::TOO_DEEP_TO_COMPILE;
    match result {
        Err(r) if (r.line < stop.line || deep(&r)) && (r.compiled_how().is_none() || !reading) => {
            Err(r)
        }
        _ => Err(Refusal::compiled(stop.how, stop.text, stop.line).in_file(path)),
    }
}

/// Compiles a parsed page as [`compiled`] does, the errors PHP raises in it once its names are
/// full put in `stops`. Its names are made full names first, each where it stands.
fn compiled_page(
    path: &[u8],
    mut stmts: Vec<Stmt<'_>>,
    unparsed: Option<crate::parse::ParseError>,
    stops: &mut Vec<crate::said::Stop>,
) -> Result<Page, Refusal> {
    let resolved = crate::names::resolve(&mut stmts);
    let mut stmts: Vec<Stmt<'_>> = stmts;
    crate::names::write(&mut stmts, &resolved);
    *stops = crate::stops::resolved(&stmts);
    let shebang = shebang_line(&mut stmts);
    let (strict, declare_error) = declares(&stmts);
    let served_unrun = shebang.and_then(|_| served_unrun(&stmts));
    let refuse = |what: String, line: u32| Refusal {
        what,
        file: String::from_utf8_lossy(path).into_owned(),
        line,
        thrown: None,
        fatal: None,
    };
    // What PHP rejects as it reads the page comes first, then what it says as it compiles its
    // classes by themselves, unless a class declared with the page fails as it is linked
    // before that.
    if let Some(line) = modifier_error(&stmts) {
        return Err(refuse(REJECTED.to_string(), line));
    }
    if unparsed.is_none()
        && let Some((what, line)) = declared_error(&stmts)
    {
        let early = linked_before(path, &stmts, line);
        return Err(early.unwrap_or_else(|| refuse(what.to_string(), line)));
    }
    // The first construct read and not run refuses the page ahead of everything else on it,
    // a statement after it that does not parse included, unless a class declared with the page
    // fails as it is linked before that. A namespace PHP rejects where it stands, and an import
    // it rejects, are such constructs.
    let first = [
        first_unrun(&stmts),
        namespace_error(&stmts),
        resolved.error,
        declare_error,
    ]
    .into_iter()
    .flatten()
    .min_by_key(|&(_, line)| line);
    if let Some((what, line)) = first {
        let early = linked_before(path, &stmts, line);
        return Err(early.unwrap_or_else(|| refuse(spelled(&stmts, what, line), line)));
    }
    if let Some(e) = unparsed {
        return Err(refuse(e.what, e.line));
    }
    if let Some(line) = crate::tree::too_deep_to_compile(&stmts) {
        return Err(refuse(crate::tree::TOO_DEEP_TO_COMPILE.to_string(), line));
    }
    // What PHP's server meets in the whole page as OPcache compiles it.
    let whole = crate::tree::too_deep_for_opcache(&stmts)
        .map(|line| (crate::opcache::TOO_DEEP, line))
        .or_else(|| {
            crate::opcache::echo_array(&stmts).map(|line| (crate::opcache::ECHO_ARRAY, line))
        });
    // The superglobals the page names, then each written as the request's variable it is.
    let superglobals = superglobals_named(&stmts);
    crate::tree::superglobals_as_globals(&mut stmts);
    let mut pc = page_compiler(path, &stmts);
    let dir = pc.dir.clone();
    let result = (|| {
        let marks = crate::opcache::body_marks(&stmts, &[], false, &pc.plain);
        let mut main = Emitter {
            folds: marks.folds,
            top: true,
            ..Default::default()
        };
        if let Some(line) = shebang {
            main.at_line(1);
            let l = pc.lit(Lit::Str(line.into()));
            main.emit(Op::Shebang(l));
        }
        let mut hoisted = Vec::new();
        top_classes(&stmts, &mut None, &mut hoisted);
        let mut decls = Vec::new();
        top_class_decls(&stmts, &mut decls);
        for c in decls {
            let key = c.name.to_ascii_lowercase();
            pc.top_classes
                .entry(key.into())
                .or_insert_with(|| TopClass::of(c));
        }
        for (c, ns) in hoisted {
            pc.ns = ns.unwrap_or_default().to_vec();
            pc.class(c, true)?;
        }
        let mut functions = Vec::new();
        top_functions(&stmts, &mut None, &mut functions);
        for (f, ns) in &functions {
            pc.ns = ns.unwrap_or_default().to_vec();
            let key = pc.in_namespace(f.name).to_ascii_lowercase();
            pc.top_ends.insert(key.into(), f.end);
        }
        for (f, ns) in functions {
            pc.ns = ns.unwrap_or_default().to_vec();
            pc.function(f, true)?;
        }
        pc.ns.clear();
        for s in &stmts {
            pc.stmt(&mut main, s)?;
        }
        let one = pc.lit(Lit::Int(1));
        main.emit(Op::Lit(one));
        main.emit(Op::Return);
        pc.link()?;
        let mut named: Vec<&[u8]> = Vec::new();
        named_vars(&stmts, &mut named);
        if let Some(line) = take_unworked() {
            return Err(Refusal::at(UNWORKED_CONDITION, line));
        }
        let mut code = main.code;
        code.vars = named.into_iter().map(|n| pc.name(n)).collect();
        code.unnamed = marks.unnamed.into_iter().map(|n| pc.name(n)).collect();
        Ok(code)
    })();
    let main = result.map_err(|r: Refusal| Refusal {
        file: String::from_utf8_lossy(path).into_owned(),
        ..r
    })?;
    Ok(Page {
        path: path.into(),
        dir: dir.into(),
        main,
        functions: pc.functions,
        classes: pc.classes,
        names: pc.names,
        lits: pc.lits,
        modified: None,
        whole,
        superglobals,
        strict,
        served_unrun,
        host: host_page().map(HostPage),
        memory: 0,
        said: Vec::new(),
        said_once: AtomicBool::new(false),
        fails: None,
        linked_fails: pc.linked_fails,
        halt: HALT.with(|h| h.get()),
    })
}

/// The page PHP compiles no further than the error it raises as it reads or compiles it: no code
/// of it runs.
fn failing(path: &[u8], how: crate::Compiled, message: Vec<u8>, line: u32) -> Page {
    let dir = match path.iter().rposition(|&b| b == b'/') {
        Some(0) => b"/".to_vec(),
        Some(p) => path[..p].to_vec(),
        None => b".".to_vec(),
    };
    let mut main = Code::default();
    main.lines.push(line);
    main.ops.push(Op::Return);
    Page {
        path: path.into(),
        dir: dir.into(),
        main,
        functions: Vec::new(),
        classes: Vec::new(),
        names: Vec::new(),
        lits: Vec::new(),
        modified: None,
        whole: None,
        superglobals: Vec::new(),
        strict: false,
        served_unrun: None,
        host: host_page().map(HostPage),
        memory: 0,
        said: Vec::new(),
        said_once: AtomicBool::new(false),
        fails: Some((how, message.into(), line)),
        linked_fails: None,
        halt: None,
    }
}

/// What a page's `declare(strict_types=…)` and its other directives say, and what PHP rejects in
/// them, or warns about, with the line: strict mode where one among the page's first statements
/// is 1; any other placement, a value but a literal 0 or 1, and block mode rejected; a directive
/// but `strict_types` and `ticks` warned about. The first by its line.
fn declares(stmts: &[Stmt<'_>]) -> (bool, Option<(&'static str, u32)>) {
    let mut strict = false;
    let mut found = Vec::new();
    for s in crate::tree::statements(stmts) {
        let StmtKind::Declare {
            directives,
            block,
            place,
        } = &s.kind
        else {
            continue;
        };
        for d in directives {
            match &d.name.to_ascii_lowercase()[..] {
                b"strict_types" => {
                    let literal = matches!(d.value, Expr::Int(_) | Expr::Float(_) | Expr::Str(_))
                        || matches!(&d.value, Expr::Interp(parts, _) if parts.iter().all(|p| matches!(p, Part::Text(_))));
                    if *place == crate::parse::Place::Later {
                        found.push((NOT_FIRST, s.line));
                    } else if block.is_some() {
                        found.push((
                            "a strict_types declaration in block mode, a compile error PHP raises",
                            s.line,
                        ));
                    }
                    match d.value {
                        Expr::Int(v @ (0 | 1)) => strict |= v == 1 && *place != crate::parse::Place::Later,
                        _ if literal => found.push(("a strict_types value but 0 or 1, a compile error PHP raises", s.line)),
                        _ => found.push(("a strict_types value that is not a literal, a compile error PHP raises", s.line)),
                    }
                }
                b"ticks" => {}
                _ => found.push((
                    "a declare directive but strict_types and ticks (PHP warns)",
                    s.line,
                )),
            }
        }
    }
    (strict, found.into_iter().min_by_key(|&(_, line)| line))
}

/// What a `strict_types` declaration that is not among its page's first statements is refused as.
const NOT_FIRST: &str = "a strict_types declaration that is not first";

/// Takes a page's shebang line off its first statement, where the page begins with one: PHP's
/// command line skips it. Gives back the line.
fn shebang_line<'s>(stmts: &mut Vec<Stmt<'s>>) -> Option<&'s [u8]> {
    let first = stmts.first_mut()?;
    let StmtKind::Html(text) = &mut first.kind else {
        return None;
    };
    let whole: &'s [u8] = text;
    if !whole.starts_with(b"#!") {
        return None;
    }
    let cut = whole
        .iter()
        .position(|&c| c == b'\n')
        .map_or(whole.len(), |n| n + 1);
    let (line, rest) = whole.split_at(cut);
    if rest.is_empty() {
        stmts.remove(0);
    } else {
        *text = rest;
    }
    Some(line)
}

/// What PHP's server rejects in a page whose shebang line was taken off, which its command line
/// runs: a `strict_types` declaration or a namespace's among its first statements, which must
/// come before any text.
fn served_unrun(stmts: &[Stmt<'_>]) -> Option<(&'static str, u32)> {
    for s in stmts {
        match &s.kind {
            StmtKind::Declare { directives, .. }
                if directives
                    .iter()
                    .any(|d| d.name.eq_ignore_ascii_case(b"strict_types")) =>
            {
                return Some((NOT_FIRST, s.line));
            }
            StmtKind::Declare { block: None, .. } => {}
            StmtKind::Block(b) if b.is_empty() => {}
            StmtKind::Namespace { .. } => {
                return Some((
                    "a namespace after a shebang line, which PHP's server rejects",
                    s.line,
                ));
            }
            _ => return None,
        }
    }
    None
}

/// A compiler for the page at `path` whose statements are `stmts`, nothing compiled yet.
fn page_compiler<'d, 'w>(path: &[u8], stmts: &'d [Stmt<'w>]) -> PageCompiler<'d, 'w> {
    let dir = match path.iter().rposition(|&b| b == b'/') {
        Some(0) => b"/".to_vec(),
        Some(p) => path[..p].to_vec(),
        None => b".".to_vec(),
    };
    let mut asts: HashMap<Box<[u8]>, Vec<&'d crate::parse::Class<'w>>> = HashMap::new();
    let mut order = HashMap::new();
    for (n, c) in crate::tree::classes(stmts).into_iter().enumerate() {
        order.insert(std::ptr::from_ref(c) as usize, n as u32);
        asts.entry(c.name.to_ascii_lowercase().into())
            .or_default()
            .push(c);
    }
    PageCompiler {
        asts,
        order,
        path: path.to_vec(),
        dir,
        names: Vec::new(),
        name_index: HashMap::new(),
        lits: Vec::new(),
        lit_index: HashMap::new(),
        functions: Vec::new(),
        classes: Vec::new(),
        class_at: HashMap::new(),
        class_lines: Vec::new(),
        statics: 0,
        plain: crate::opcache::plain_classes(stmts),
        ns: Vec::new(),
        says: std::cell::RefCell::new(None),
        linked_fails: None,
        late: false,
        name_late: false,
        late_name: None,
        read_keys: false,
        key_vars: false,
        top_ends: HashMap::new(),
        top_classes: HashMap::new(),
    }
}

/// What PHP's linking of the classes declared with the page refuses it as before `line`, where
/// one of those written before it, whp running all their code, fails a check as it is linked.
fn linked_before(path: &[u8], stmts: &[Stmt<'_>], line: u32) -> Option<Refusal> {
    let mut top = Vec::new();
    top_classes(stmts, &mut None, &mut top);
    let mut pc = page_compiler(path, stmts);
    for (c, ns) in top {
        if c.end >= line || c.kind == ClassKind::Enum || unrun_decl(c).is_some() {
            continue;
        }
        pc.ns = ns.unwrap_or_default().to_vec();
        pc.class(c, true).ok()?;
    }
    match pc.link() {
        Err(r) if r.line < line => Some(Refusal {
            file: String::from_utf8_lossy(path).into_owned(),
            ..r
        }),
        _ => None,
    }
}

struct PageCompiler<'d, 'w> {
    /// Every class, interface and trait the page declares, wherever it stands, by lowercased
    /// name: where a class takes a trait's members from.
    asts: HashMap<Box<[u8]>, Vec<&'d crate::parse::Class<'w>>>,
    /// The place of each class statement, by the place of its declaration in the page's tree,
    /// in the order the page writes them.
    order: HashMap<usize, u32>,
    path: Vec<u8>,
    dir: Vec<u8>,
    names: Vec<Box<[u8]>>,
    name_index: HashMap<Vec<u8>, u32>,
    lits: Vec<Lit>,
    lit_index: HashMap<Lit, u32>,
    functions: Vec<Function>,
    classes: Vec<Class>,
    /// Each class statement compiled, by the place of its declaration in the page's tree, with
    /// its number among the page's classes.
    class_at: HashMap<usize, u32>,
    /// Beside each class compiled, the lines of its declaration and its members.
    class_lines: Vec<ClassLines>,
    /// The classes whose unread `new` OPcache leaves out, by lowercased name.
    plain: HashMap<Box<[u8]>, Plain>,
    /// The statics numbered so far, across the page's functions and its top level.
    statics: u32,
    /// The namespace of the code being compiled, as its block writes it: empty for the global
    /// namespace.
    ns: Vec<u8>,
    /// PHP's message for the check that failed last as a class was linked, where whp knows it,
    /// and how PHP prints it.
    says: std::cell::RefCell<Option<(crate::Compiled, Vec<u8>)>>,
    /// The class PHP's server links as OPcache compiles the page that fails as it is linked,
    /// where one does ([`Page::linked_fails`]).
    linked_fails: Option<LinkedFails>,
    /// Whether the place being compiled leaves its outermost key a null to be put in its stead
    /// once the value assigned is computed ([`late_key`]).
    late: bool,
    /// Whether the place being compiled, rooted at `$$name` with `$name` a variable, leaves that
    /// name to be read once the value assigned is computed, as PHP reads it.
    name_late: bool,
    /// The variable such a place left to be read, put in by the assignment once its value is
    /// computed.
    late_name: Option<u32>,
    /// Whether the place being compiled is read by its instruction, which reads its keys that
    /// are variables after its own variable, as PHP reads them ([`Op::KeyVar`]).
    read_keys: bool,
    /// The same, for the keys [`Self::keys`] is about to compile.
    key_vars: bool,
    /// The functions the page declares at its top level, by lowercased name, each with the line
    /// its declaration ends on, after which PHP knows it as it compiles the rest of the page.
    top_ends: HashMap<Box<[u8]>, u32>,
    /// The classes and interfaces the page declares at its top level, by lowercased name, as
    /// [`TopClass`] holds them.
    top_classes: HashMap<Box<[u8]>, TopClass>,
}

/// A class or an interface a page declares at its top level, as far as PHP may know it as it
/// compiles the rest of the page: the lines it begins and ends on; its parent, lowercased;
/// whether it is an interface; whether PHP declares it as it compiles it, which it does for one
/// that implements nothing, uses no trait, and has no parent or a class it knows (an interface
/// extending none); whether its constants are its own declarations alone, a trait's none; and
/// its constants, each with its line, whether it is public, and whether it holds a value written
/// as a constant.
struct TopClass {
    begins: u32,
    ends: u32,
    parent: Option<Box<[u8]>>,
    plain: bool,
    own: bool,
    consts: Vec<(Box<[u8]>, u32, bool, bool)>,
}

/// The classes a page declares at its top level, in the order it writes them, their names full;
/// one in a bare block PHP declares as it runs.
fn top_class_decls<'a, 's>(stmts: &'a [Stmt<'s>], out: &mut Vec<&'a crate::parse::Class<'s>>) {
    for s in stmts {
        if let StmtKind::Class(c) = &s.kind {
            out.push(c);
        }
    }
}

impl TopClass {
    fn of(c: &crate::parse::Class<'_>) -> TopClass {
        let traits = c.members.iter().any(|m| matches!(m, Member::Use(_)));
        let is_interface = c.kind == ClassKind::Interface;
        let parent = match is_interface {
            true => None,
            false => c.extends.first().map(|p| p.to_ascii_lowercase().into()),
        };
        // An enum or a trait PHP declares as it runs.
        let plain = matches!(c.kind, ClassKind::Class | ClassKind::Interface)
            && !traits
            && c.implements.is_empty()
            && !(is_interface && !c.extends.is_empty());
        let mut consts = Vec::new();
        for m in &c.members {
            if let Member::Const(k) = m {
                let public = matches!(k.modifiers.visibility, None | Some(Visibility::Public));
                for (name, value) in &k.items {
                    consts.push(((*name).into(), k.line, public, konst(value).is_some()));
                }
            }
        }
        TopClass {
            begins: c.line,
            ends: c.end,
            parent,
            plain,
            own: !traits && c.kind != ClassKind::Trait,
            consts,
        }
    }
}

/// The variable naming the outermost key or property of `place`, written `= value`, where PHP
/// reads it after the value: a property's name always, an element's key where the value is not
/// a variable, which PHP reads after the key.
fn late_key<'a>(place: &'a Expr<'_>, value: &Expr<'_>) -> Option<(&'a [u8], u32)> {
    let read = |x: &'a Expr<'_>| match x {
        Expr::Var(n, l) if *n != b"this" && *n != GLOBALS => Some((*n, *l)),
        _ => None,
    };
    // Only a place rooted at a variable: its root computes nothing before its keys.
    let mut root = place;
    while let Expr::Dim(base, ..) | Expr::Prop { base, .. } = root {
        root = base;
    }
    if !matches!(root, Expr::Var(..)) {
        return None;
    }
    match place {
        Expr::Prop {
            base,
            name: MemberName::Dynamic(x),
            nullsafe: false,
            ..
        } if !is_globals(base) => read(x),
        Expr::Dim(base, Some(k), _) if !is_globals(base) && !matches!(value, Expr::Var(..)) => {
            read(k)
        }
        _ => None,
    }
}

/// Whether the callable handed to `call_user_func()` or `call_user_func_array()` is a string
/// written out naming `func_get_args` or `func_num_args`, any case, which PHP's compiler calls by
/// that name, so that they read the arguments of the call they are written in.
fn by_name(callback: &Expr<'_>) -> bool {
    match konst(callback) {
        Some(Konst::Lit(Lit::Str(s))) => {
            matches!(
                &s.to_ascii_lowercase()[..],
                b"func_get_args" | b"func_num_args"
            )
        }
        _ => false,
    }
}

/// Whether a place of elements and members is rooted at a variable of the page's own, neither
/// `$this` nor `$GLOBALS`.
fn plain_root(place: &Expr<'_>) -> bool {
    let mut root = place;
    while let Expr::Dim(base, ..)
    | Expr::Prop {
        base,
        nullsafe: false,
        ..
    } = root
    {
        root = base;
    }
    matches!(root, Expr::Var(n, _) if *n != b"this" && *n != GLOBALS)
}

/// Where a class and its own members are declared, for the checks PHP makes as it links the
/// class to its parent.
struct ClassLines {
    /// The line of its keyword.
    class: u32,
    props: Vec<u32>,
    /// Beside each of its methods, its traits' among them: the line of its `function` keyword,
    /// and whether a trait gave it.
    methods: Vec<u32>,
    from_trait: Vec<bool>,
    /// Beside each of its methods, the trait that gave it, as declared.
    trait_of: Vec<Option<Box<[u8]>>>,
    consts: Vec<u32>,
    /// Whether it names an interface it implements or a trait it uses.
    named_needs: bool,
}

/// One body's instructions as they are written, and the loops open around the next one.
#[derive(Default)]
struct Emitter {
    code: Code,
    line: u32,
    loops: Vec<Loop>,
    /// Whether the body is a function's that returns by reference.
    returns_ref: bool,
    /// Whether the body is a function's, rather than the page's top level.
    in_function: bool,
    /// Whether the statement being compiled stands at the page's top level, or in a bare block
    /// there: a function declared there is declared with its page.
    top: bool,
    /// The variables the body declares static.
    statics: Vec<u32>,
    /// The class whose method the body is, by its lowercased name: `$this` and `self` are
    /// there.
    class: Option<Box<[u8]>>,
    /// That class's name as declared, and its parent's as its declaration writes it.
    class_name: Option<Box<[u8]>>,
    parent_name: Option<Box<[u8]>>,
    /// The trait the body was written in, as declared, where a trait gave its class the method.
    trait_name: Option<Box<[u8]>>,
    /// Whether the method is static: it has no `$this`.
    is_static: bool,
    /// The function's or the method's name as declared.
    func: Option<Box<[u8]>>,
    /// The jumps of the `?->` met in the chain being compiled, to its end.
    null_jumps: Vec<usize>,
    /// The method's return type, which each of its returns is checked against.
    returns: Returns,
    /// A function's declared return type, which each of its returns is converted to.
    ret: Option<Declared>,
    /// The try statements open around the next instruction, the innermost last.
    tries: Vec<TryCtx>,
    /// The `FastCall`s a return or a jump made through a `finally` not yet compiled: its try
    /// statement's region, and the instruction.
    fast_calls: Vec<(u32, usize)>,
    /// The `new`s whose objects OPcache may never make, by the place of their expressions.
    news: HashMap<usize, Dropped>,
    /// The calls of `max()` and `min()` OPcache may work out, by the place of their arguments.
    folds: HashSet<usize>,
    /// Whether the body is a closure's, whose `$this`, `self`, `parent` and `static` are what it
    /// is bound to when called.
    closure: bool,
    /// The statics the body declares, in order: each one's number, its name, and its literal
    /// where it starts as one.
    static_ids: Vec<(u32, u32, Option<u32>)>,
    /// Whether the body is a generator's: it yields. And whether it yields by reference, as a
    /// function declared `&` does.
    generator: bool,
    yields_ref: bool,
}

/// A try statement open around the instructions being compiled: its region, how many loops were
/// open around it, which of its parts is being compiled, and whether it has a `finally`.
#[derive(Clone, Copy)]
struct TryCtx {
    region: u32,
    loops: usize,
    part: TryPart,
    finally: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TryPart {
    Body,
    Catch,
    Finally,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoopKind {
    Plain,
    /// A `foreach`, whose walk a jump out of it pops.
    Foreach,
    /// A `switch`, whose subject a jump out of it pops.
    Switch,
}

struct Loop {
    kind: LoopKind,
    breaks: Vec<usize>,
    continues: Vec<usize>,
}

/// Whether PHP holds an operand as a constant once it has compiled it, as far as whp tells.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fixed {
    Constant,
    Computed,
    Unknown,
}

/// How many levels into an operand whp looks to tell whether it is a constant.
const FIXED_DEPTH: u32 = 8;

/// What `x` is once PHP has compiled it: a literal is a constant, and so is an array of them; a
/// variable, and anything whp sees computed from one, is computed. Past `depth` levels down it
/// is not known.
fn fixed(x: &Expr, depth: u32) -> Fixed {
    if depth == 0 {
        return Fixed::Unknown;
    }
    let of = |xs: &mut dyn Iterator<Item = &Expr>| {
        let mut all = Fixed::Constant;
        for x in xs {
            match fixed(x, depth - 1) {
                Fixed::Computed => return Fixed::Computed,
                Fixed::Unknown => all = Fixed::Unknown,
                Fixed::Constant => {}
            }
        }
        all
    };
    let computed = |x: &Expr| fixed(x, depth - 1) == Fixed::Computed;
    match x {
        Expr::Null | Expr::Bool(_) | Expr::Int(_) | Expr::Float(_) | Expr::Str(_) => {
            Fixed::Constant
        }
        Expr::Unary(UnOp::Neg | UnOp::Plus, n, _)
            if matches!(**n, Expr::Int(_) | Expr::Float(_)) =>
        {
            Fixed::Constant
        }
        Expr::Var(..)
        | Expr::VarVar(..)
        | Expr::Interp(..)
        | Expr::New { .. }
        | Expr::Assign(..)
        | Expr::AssignRef(..)
        | Expr::AssignOp(..)
        | Expr::AssignCoalesce(..)
        | Expr::IncDec { .. } => Fixed::Computed,
        Expr::Array(items, _, _) if items.iter().all(|i| i.by_ref.is_none()) => {
            of(&mut items.iter().flat_map(|i| i.key.iter().chain([&i.value])))
        }
        Expr::Dim(b, _, _) | Expr::Prop { base: b, .. } | Expr::MethodCall { base: b, .. }
            if computed(b) =>
        {
            Fixed::Computed
        }
        Expr::Call { args, .. } if args.iter().any(computed) => Fixed::Computed,
        Expr::Unary(_, a, _) | Expr::Cast(_, a, _) if computed(a) => Fixed::Computed,
        Expr::Bin(_, a, b, _) if computed(a) || computed(b) => Fixed::Computed,
        _ => Fixed::Unknown,
    }
}

/// What a `.` of a constant NAN with another constant meets: PHP works it out while compiling and
/// prints its warning before the page.
const NAN_FOLDED: &str =
    "NAN joined to a constant string while compiling, a warning PHP prints before the page";

/// Whether `a . b` is NAN joined to a constant, which PHP works out while compiling: one side
/// NAN, the other a constant too. Where the other side is too long to read, it is taken as one.
fn nan_folded(a: &Expr, b: &Expr) -> bool {
    match (nan_constant(a), nan_constant(b)) {
        (true, _) => folded(b),
        (_, true) => folded(a),
        _ => false,
    }
}

/// Whether `x` is the constant NAN, signed or not.
fn nan_constant(mut x: &Expr) -> bool {
    loop {
        match x {
            Expr::Unary(UnOp::Neg | UnOp::Plus, a, _) => x = a,
            Expr::ConstName { name, .. } => return *name == b"NAN",
            Expr::Float(f) => return f.is_nan(),
            _ => return false,
        }
    }
}

/// Whether `x` is a constant PHP works out while compiling: literals, NAN and INF, signed and
/// joined by `.`. One past a few thousand parts is taken as one.
fn folded(x: &Expr) -> bool {
    let mut todo = vec![x];
    let mut read = 0;
    while let Some(x) = todo.pop() {
        read += 1;
        if read > 4096 {
            return true;
        }
        match x {
            Expr::Null | Expr::Bool(_) | Expr::Int(_) | Expr::Float(_) | Expr::Str(_) => {}
            Expr::ConstName { name, .. } if matches!(*name, b"NAN" | b"INF") => {}
            Expr::Unary(UnOp::Neg | UnOp::Plus, a, _) => todo.push(a),
            Expr::Bin(BinOp::Concat, a, b, _) => {
                todo.push(a);
                todo.push(b);
            }
            _ => return false,
        }
    }
    true
}

/// The order of a binary operator's operands in what PHP throws for one it does not take.
enum Order {
    AsWritten,
    /// `*`, `&`, `|` and `^` with a constant first and a computed operand second take the
    /// second first; so do `==`, `!=`, `===` and `!==` with a constant first.
    Swapped,
    Unknown,
}

fn operand_order(op: BinOp, a: &Expr, b: &Expr) -> Order {
    // `==`, `!=`, `===` and `!==` with a constant first and anything else second compare the
    // second with the first: an array met again inside the second is met on the left side.
    if matches!(
        op,
        BinOp::Equal | BinOp::NotEqual | BinOp::Identical | BinOp::NotIdentical
    ) {
        return match konst(a).is_some() && konst(b).is_none() {
            true => Order::Swapped,
            false => Order::AsWritten,
        };
    }
    if !matches!(
        op,
        BinOp::Mul | BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor
    ) {
        return Order::AsWritten;
    }
    match (fixed(a, FIXED_DEPTH), fixed(b, FIXED_DEPTH)) {
        (Fixed::Computed, _) | (Fixed::Constant, Fixed::Constant) => Order::AsWritten,
        (Fixed::Constant, Fixed::Computed) => Order::Swapped,
        _ => Order::Unknown,
    }
}

/// What is left of a step of a chain once its first operand is compiled, kept by
/// [`PageCompiler::chain`]. A step of a chain of members and elements keeps whether it is read
/// quietly (and how), whether it is itself the base of a step, and how many `?->` jumps were
/// open before it.
enum Then<'a, 's> {
    And(&'a Expr<'s>),
    Or(&'a Expr<'s>),
    /// A binary operator, its first operand and its second.
    Bin(BinOp, &'a Expr<'s>, &'a Expr<'s>, u32),
    /// A ternary's `then`, none for `?:`, and its `else`.
    Ternary(Option<&'a Expr<'s>>, &'a Expr<'s>),
    InstanceOf(&'a ClassRef<'s>, u32),
    Dim {
        key: &'a Expr<'s>,
        line: u32,
        quiet: Option<bool>,
        in_chain: bool,
        mark: usize,
    },
    Prop {
        name: &'a MemberName<'s>,
        nullsafe: bool,
        line: u32,
        quiet: Option<bool>,
        in_chain: bool,
        mark: usize,
    },
    MethodCall {
        name: &'a MemberName<'s>,
        args: &'a [Expr<'s>],
        nullsafe: bool,
        line: u32,
        in_chain: bool,
        mark: usize,
    },
}

impl Emitter {
    fn emit(&mut self, op: Op) -> usize {
        self.code.ops.push(op);
        self.code.lines.push(self.line);
        self.code.ops.len() - 1
    }

    fn here(&self) -> u32 {
        self.code.ops.len() as u32
    }

    /// The jump at `back` goes back to the top of a loop whose body begins at `begins`: where the
    /// body has an instruction of its own, its line is where PHP goes on as it takes the jump.
    fn loop_back(&mut self, back: usize, begins: u32) {
        if (begins as usize) < back {
            let line = self.code.lines[begins as usize];
            self.code.loops.push((back as u32, line));
        }
    }

    /// Points the jump at `at` to `target`.
    fn patch(&mut self, at: usize, target: u32) {
        self.code.ops[at] = match self.code.ops[at] {
            Op::Jump(_) => Op::Jump(target),
            Op::JumpIfFalse(_) => Op::JumpIfFalse(target),
            Op::JumpIfTrue(_) => Op::JumpIfTrue(target),
            Op::JumpIfTruthyKeep(_) => Op::JumpIfTruthyKeep(target),
            Op::JumpIfNotNullKeep(_) => Op::JumpIfNotNullKeep(target),
            Op::JumpIfNull(_) => Op::JumpIfNull(target),
            Op::AssertSkip(_) => Op::AssertSkip(target),
            Op::JumpIfBound(p, _) => Op::JumpIfBound(p, target),
            Op::JumpIfByRef { n, .. } => Op::JumpIfByRef { n, to: target },
            Op::ListOfCall(_) => Op::ListOfCall(target),
            Op::IterNext { key, value, .. } => Op::IterNext {
                key,
                value,
                end: target,
            },
            Op::IterList { key, .. } => Op::IterList { key, end: target },
            Op::CoalesceDim { place, .. } => Op::CoalesceDim { place, end: target },
            Op::StaticBind { var, id, top, .. } => Op::StaticBind {
                var,
                id,
                top,
                end: target,
            },
            Op::Catch { class, .. } => Op::Catch { class, to: target },
            Op::YieldFrom(_) => Op::YieldFrom(target),
            Op::FastCall { region, value, .. } => Op::FastCall {
                to: target,
                region,
                value,
            },
            op => unreachable!("patching {op:?}"),
        };
    }

    fn at_line(&mut self, line: u32) {
        if line > 0 {
            self.line = line;
        }
    }
}

impl<'d, 'w> PageCompiler<'d, 'w> {
    fn name(&mut self, n: &[u8]) -> u32 {
        if let Some(&i) = self.name_index.get(n) {
            return i;
        }
        let i = self.names.len() as u32;
        self.names.push(n.into());
        self.name_index.insert(n.to_vec(), i);
        i
    }

    fn lit(&mut self, l: Lit) -> u32 {
        if let Some(&i) = self.lit_index.get(&l) {
            return i;
        }
        let i = self.lits.len() as u32;
        self.lits.push(l.clone());
        self.lit_index.insert(l, i);
        i
    }

    fn refuse<T>(&self, e: &Emitter, what: impl Into<String>) -> Result<T, Refusal> {
        Err(Refusal::at(what, e.line))
    }

    /// A variable a page names, refused where it is `$this` or one PHP itself defines.
    fn var(&mut self, e: &Emitter, name: &[u8]) -> Result<u32, Refusal> {
        if name == b"this" {
            return self.refuse(e, "$this");
        }
        // Indexed, `$GLOBALS` is a place's root, and read whole a copy, neither of which comes
        // here: what does is a write to it.
        if name == GLOBALS {
            return self.refuse(e, GLOBALS_WRITTEN);
        }
        if PREDEFINED.contains(&name) {
            return self.refuse(e, predefined(name));
        }
        Ok(self.name(name))
    }

    /// `$this`, read: the variable a method's call binds to its object. Anywhere else, outside a
    /// class or in a static method, PHP throws when the read is reached.
    fn this(&mut self, e: &mut Emitter) -> Result<u32, Refusal> {
        if e.closure {
            // A closure's `$this` is the object it is bound to when called, if any.
            e.emit(Op::NeedThis);
        } else if e.class.is_none() || e.is_static {
            e.emit(Op::NoThis);
        }
        Ok(self.name(b"this"))
    }

    /// The class a `new`, a `::` or an `instanceof` names: by its lowercased name as written, or
    /// `self`, `parent` or `static` as the running method finds them, or by a value. Outside a
    /// class, and `parent` in a class with none, PHP rejects as the page is compiled.
    fn class_spec(&mut self, e: &Emitter, class: &ClassRef<'_>) -> Result<ClassSpec, Refusal> {
        Ok(match class {
            ClassRef::Named(n) => {
                let spelled = self.name(n.strip_prefix(b"\\").unwrap_or(n));
                ClassSpec::Named(self.name(&n.to_ascii_lowercase()), spelled)
            }
            // A closure's scope is the class it is bound to when called.
            _ if e.class.is_none() && !e.closure && !matches!(class, ClassRef::Dynamic(_)) => {
                return self.refuse(e, "self, parent or static outside a class");
            }
            ClassRef::SelfClass => ClassSpec::Own,
            ClassRef::Parent if e.parent_name.is_none() && e.trait_name.is_none() && !e.closure => {
                return self.refuse(e, REJECTED);
            }
            ClassRef::Parent => ClassSpec::Parent,
            ClassRef::Static => ClassSpec::Called,
            ClassRef::Dynamic(_) => ClassSpec::Dynamic,
        })
    }

    /// A class, an interface or a trait, which [`first_unrun`] has let through, with its own
    /// members and those its traits give it: its properties in order with their defaults, a
    /// constructor's promoted parameters among them, then its traits'; its methods, its traits'
    /// after its own; its constants and static properties. An interface's methods and an
    /// abstract method are kept without a body. [`Self::link`] adds what it inherits. One
    /// `hoisted` is declared with its page, where nothing but its parent is to be found first.
    fn class(&mut self, c: &crate::parse::Class<'_>, hoisted: bool) -> Result<(), Refusal> {
        underscore_says(c);
        let key: Box<[u8]> = c.name.to_ascii_lowercase().into();
        let index = self.classes.len() as u32;
        let is_interface = c.kind == ClassKind::Interface;
        let parent = match is_interface {
            true => None,
            false => c.extends.first().map(|p| Parent {
                key: p.to_ascii_lowercase().into(),
                name: (*p).into(),
                on_page: None,
            }),
        };
        let found = match is_interface {
            true => &c.extends,
            false => &c.implements,
        };
        let mut needs: Vec<Need> = found
            .iter()
            .map(|n| Need {
                key: n.to_ascii_lowercase().into(),
                name: (*n).into(),
                kind: ClassKind::Interface,
                on_page: None,
            })
            .collect();
        let uses: Vec<&crate::parse::TraitUse<'_>> = c
            .members
            .iter()
            .filter_map(|m| match m {
                Member::Use(u) => Some(u),
                _ => None,
            })
            .collect();
        let mut rejected = None;
        let mut traits = Vec::new();
        let own_methods: Vec<&[u8]> = c
            .members
            .iter()
            .filter_map(|m| match m {
                Member::Method(m) => Some(m.name),
                _ => None,
            })
            .collect();
        // PHP's message for the first check that fails, where whp knows it.
        let mut says: Option<Vec<u8>> = None;
        let taken = match (c.kind, uses.is_empty()) {
            (ClassKind::Trait, _) | (_, true) => Taken::default(),
            _ => match compose(&self.asts, &uses, &own_methods, 0) {
                Ok(t) => t,
                Err(Composing::Missing) => Taken::default(),
                Err(Composing::Rejected(what)) => {
                    rejected = Some((what, c.keyword));
                    Taken::default()
                }
                Err(Composing::Unfit(abstract_one, concrete)) => {
                    rejected = Some((REJECTED, concrete.1.line));
                    let shown = |(t, m): (&[u8], &crate::parse::Method<'_>)| {
                        let owner: &[u8] = if m.body.is_some() { c.name } else { t };
                        written_signature(owner, m, c.name)
                    };
                    if let (Some(a), Some(b)) = (shown(concrete), shown(abstract_one)) {
                        says = Some(
                            [
                                &b"Declaration of "[..],
                                &a,
                                b" must be compatible with ",
                                &b,
                            ]
                            .concat(),
                        );
                    }
                    Taken::default()
                }
            },
        };
        // What the traits a trait uses give it, for the checks PHP makes of it as it declares it.
        let inner = match (c.kind, uses.is_empty()) {
            (ClassKind::Trait, false) => compose(&self.asts, &uses, &own_methods, 0).ok(),
            _ => None,
        };
        for u in &uses {
            for t in &u.traits {
                let k = t.to_ascii_lowercase();
                match self.asts.get(k.as_slice()).map(|v| &v[..]) {
                    Some([t]) => traits.push(t.name.into()),
                    _ => traits.push((*t).into()),
                }
                if !needs.iter().any(|n| *n.key == *k) {
                    needs.push(Need {
                        key: k.into(),
                        name: (*t).into(),
                        kind: ClassKind::Trait,
                        on_page: None,
                    });
                }
            }
        }
        let mut lines = ClassLines {
            class: c.keyword,
            props: Vec::new(),
            methods: Vec::new(),
            from_trait: Vec::new(),
            trait_of: Vec::new(),
            consts: Vec::new(),
            named_needs: !needs.is_empty(),
        };
        let mut props: Vec<Box<[u8]>> = Vec::new();
        let mut info = Vec::new();
        let mut defaults = Vec::new();
        let mut methods = Vec::new();
        let mut consts = Vec::new();
        let mut cases = Vec::new();
        let mut statics = Vec::new();
        let mut ctor = None;
        let mut dtor = None;
        let class_readonly = c.modifiers.is_readonly;
        let parent_name: Option<Box<[u8]>> = parent.as_ref().map(|p| p.name.clone());
        let own = |m: &Modifiers, ty: Option<&TypeDecl<'_>>, name: &[u8], from: Option<&[u8]>| {
            let vis = vis_of(m);
            let readonly = m.is_readonly || class_readonly;
            PropInfo {
                vis,
                owner: key.clone(),
                owner_name: c.name.into(),
                root: key.clone(),
                key: mangled(vis, c.name, name),
                ty: ty.and_then(|t| {
                    prop_type(t, from.is_none().then_some(c.name), parent_name.as_deref()).ok()
                }),
                readonly,
                set_vis: set_vis_of(m, readonly),
                is_final: m.is_final || m.set_visibility == Some(Visibility::Private),
            }
        };
        // A trait's own members are copied into each class that uses it, and kept there.
        let members: &[Member<'_>] = match c.kind {
            ClassKind::Trait => {
                trait_says(c);
                &[]
            }
            _ => &c.members,
        };
        // The class's own members, then those its traits give it, each in the class's place.
        let mut sources: Vec<(Option<&[u8]>, &Member<'_>)> =
            members.iter().map(|m| (None, m)).collect();
        let mut trait_methods = Vec::new();
        // An enum takes no property from a trait.
        if c.kind == ClassKind::Enum
            && taken
                .members
                .iter()
                .any(|(_, m)| matches!(m, Member::Property(_)))
            && rejected.is_none()
        {
            rejected = Some((REJECTED, c.keyword));
        }
        let composed = |a: &[u8], b: &[u8], k: &[u8]| -> Vec<u8> {
            [
                a, b" and ", b, b" define the same constant (", k, b") in the composition of ", a,
                b". However, the definition differs and is considered incompatible. Class was composed",
            ]
            .concat()
        };
        let literal = |e: &Expr<'_>| {
            matches!(
                e,
                Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Bool(_) | Expr::Null
            )
        };
        // A trait's own constant and one a trait it uses gives it are declared alike.
        if let Some(inner) = &inner
            && rejected.is_none()
        {
            'own: for m in &c.members {
                let Member::Const(k) = m else {
                    continue;
                };
                for (name, value) in &k.items {
                    for (from, t) in &inner.members {
                        let Member::Const(tk) = t else {
                            continue;
                        };
                        let Some((_, tv)) = tk.items.iter().find(|(n, _)| n == name) else {
                            continue;
                        };
                        let modifiers = vis_of(&k.modifiers) == vis_of(&tk.modifiers)
                            && k.modifiers.is_final == tk.modifiers.is_final;
                        if modifiers && value == tv {
                            continue;
                        }
                        rejected = Some((REJECTED, c.keyword));
                        if !modifiers || (literal(value) && literal(tv)) {
                            says = Some(composed(c.name, from, name));
                        }
                        break 'own;
                    }
                }
            }
        }
        // The names of the constants the class declares itself.
        let own_consts: Vec<&[u8]> = members
            .iter()
            .filter_map(|m| match m {
                Member::Const(k) => Some(k.items.iter().map(|(n, _)| *n)),
                _ => None,
            })
            .flatten()
            .collect();
        for (from, m) in &taken.members {
            match m {
                Member::Method(_) => {}
                _ => sources.push((Some(from), m)),
            }
        }
        for t in &taken.methods {
            let mine = c.members.iter().find_map(|m| match m {
                Member::Method(own) if own.name.eq_ignore_ascii_case(&t.name) => Some(own),
                _ => None,
            });
            if mine.is_none() {
                trait_methods.push(t);
            }
        }
        // PHP checks a method against a trait's abstract one it takes the place of; whp runs it
        // where the two declare the same types.
        for u in &uses {
            for name in &u.traits {
                let k = name.to_ascii_lowercase();
                let Some([t]) = self.asts.get(k.as_slice()).map(|v| &v[..]) else {
                    continue;
                };
                for m in &t.members {
                    let Member::Method(theirs) = m else {
                        continue;
                    };
                    let own = c.members.iter().find_map(|m| match m {
                        Member::Method(own) if own.name.eq_ignore_ascii_case(theirs.name) => {
                            Some(own)
                        }
                        _ => None,
                    });
                    // A static method stands only for a static one.
                    if let Some(own) = own
                        && theirs.body.is_none()
                        && own.modifiers.is_static != theirs.modifiers.is_static
                    {
                        if rejected.is_none() {
                            let (was, now) = match theirs.modifiers.is_static {
                                true => ("static", "non static"),
                                false => ("non static", "static"),
                            };
                            rejected = Some((REJECTED, own.line));
                            says = Some(
                                [
                                    format!("Cannot make {was} method ").as_bytes(),
                                    t.name,
                                    b"::",
                                    theirs.name,
                                    format!("() {now} in class ").as_bytes(),
                                    c.name,
                                ]
                                .concat(),
                            );
                        }
                        continue;
                    }
                    if let Some(own) = own
                        && theirs.body.is_none()
                        && !same_signature(own, theirs)
                    {
                        let mut e = Emitter::default();
                        e.at_line(own.line);
                        return self.refuse(&e, TRAIT_ABSTRACT);
                    }
                }
            }
        }
        // Each property named so far, the trait that gave it, and whether it is static.
        type Seen<'n> = (Box<[u8]>, Option<&'n [u8]>, bool);
        let mut own_props: Vec<Seen<'_>> = Vec::new();
        for (from, m) in sources {
            let at_member = Emitter {
                line: c.line,
                class: Some(key.clone()),
                class_name: Some(c.name.into()),
                parent_name: parent.as_ref().map(|p| p.name.clone()),
                trait_name: from.map(Into::into),
                ..Default::default()
            };
            match m {
                Member::Property(p) => {
                    let vis = p.modifiers.visibility.unwrap_or(Visibility::Public);
                    for (name, default) in &p.items {
                        let is_static = p.modifiers.is_static;
                        if let Some(&(_, theirs, was_static)) =
                            own_props.iter().find(|(n, _, _)| **n == **name)
                        {
                            // A property both a class and its trait, or two traits, declare must
                            // be declared alike.
                            let same = from.is_some()
                                && was_static == is_static
                                && self.declared_alike(c, theirs, from, name);
                            if !same && rejected.is_none() {
                                rejected = Some((REJECTED, c.keyword));
                            }
                            continue;
                        }
                        own_props.push(((*name).into(), from, is_static));
                        // A readonly class takes no property from a trait that is not readonly.
                        if class_readonly
                            && let Some(t) = from
                            && !p.modifiers.is_readonly
                            && rejected.is_none()
                        {
                            rejected = Some((REJECTED, c.keyword));
                            says = Some(
                                [
                                    &b"Readonly class "[..],
                                    c.name,
                                    b" cannot use trait with a non-readonly property ",
                                    t,
                                    b"::$",
                                    name,
                                ]
                                .concat(),
                            );
                        }
                        let ty = p.ty.as_ref().and_then(|t| {
                            prop_type(t, from.is_none().then_some(c.name), parent_name.as_deref())
                                .ok()
                        });
                        if is_static {
                            let default = match default {
                                Some(d) => Some(match self.fold(&at_member, d) {
                                    Some(Konst::Lit(l)) => CExpr::Lit(typed_lit(l, ty.as_ref())),
                                    _ => self.cexpr(&at_member, d, 0)?,
                                }),
                                None if ty.is_some() => None,
                                None => Some(CExpr::Lit(Lit::Null)),
                            };
                            statics.push(StaticProp {
                                name: (*name).into(),
                                vis,
                                default,
                                set_vis: set_vis_of(&p.modifiers, false),
                                is_final: p.modifiers.is_final,
                                ty,
                            });
                            continue;
                        }
                        props.push((*name).into());
                        info.push(own(&p.modifiers, p.ty.as_ref(), name, from));
                        lines.props.push(p.line);
                        defaults.push(match default {
                            Some(d) => match self.fold(&at_member, d) {
                                Some(Konst::Lit(l)) => Konst::Lit(typed_lit(l, ty.as_ref())),
                                Some(k) => k,
                                None => Konst::Expr(self.cexpr(&at_member, d, 0)?),
                            },
                            None if ty.is_some() => Konst::Unset,
                            None => Konst::Lit(Lit::Null),
                        });
                    }
                }
                Member::Const(k) => {
                    let vis = k.modifiers.visibility.unwrap_or(Visibility::Public);
                    for (name, value) in &k.items {
                        let value = self.cexpr(&at_member, value, 0)?;
                        if let Some(n) = consts.iter().position(|c: &ClassConst| *c.name == **name)
                        {
                            let theirs: &ClassConst = &consts[n];
                            let alike = from.is_some()
                                && theirs.vis == vis
                                && theirs.is_final == k.modifiers.is_final
                                && matches!((&theirs.value, &value),
                                    (CExpr::Lit(a), CExpr::Lit(b)) if a == b);
                            if !alike {
                                if from.is_none() {
                                    let mut e = Emitter::default();
                                    e.at_line(k.line);
                                    return self.refuse(&e, REJECTED);
                                }
                                if rejected.is_none() {
                                    rejected = Some((REJECTED, c.keyword));
                                    // Against the class's own constant PHP names the two.
                                    let differs = theirs.vis != vis
                                        || theirs.is_final != k.modifiers.is_final
                                        || matches!(
                                            (&theirs.value, &value),
                                            (CExpr::Lit(_), CExpr::Lit(_))
                                        );
                                    if own_consts.contains(name)
                                        && differs
                                        && let Some(t) = from
                                    {
                                        says = Some(composed(c.name, t, name));
                                    }
                                }
                            }
                            continue;
                        }
                        let ty =
                            k.ty.as_ref()
                                .and_then(|t| const_type(t, c.name, parent_name.as_deref()).ok());
                        let value = match value {
                            CExpr::Lit(l) => CExpr::Lit(typed_lit(l, ty.as_ref())),
                            v => v,
                        };
                        consts.push(ClassConst {
                            name: (*name).into(),
                            vis,
                            is_final: k.modifiers.is_final,
                            value,
                            line: k.line,
                            ty,
                            deprecated: None,
                        });
                        lines.consts.push(k.line);
                    }
                }
                Member::Method(m) => {
                    let f = self.method(c, index, &key, m, None, parent.as_ref())?;
                    if *f.key == *b"__construct" {
                        ctor = Some(methods.len());
                    }
                    if *f.key == *b"__destruct" {
                        dtor = Some(methods.len());
                    }
                    for p in m.params.iter().filter(|p| p.modifiers.any()) {
                        props.push(p.param.name.into());
                        info.push(own(&p.modifiers, p.param.ty.as_ref(), p.param.name, None));
                        lines.props.push(p.param.line);
                        defaults.push(match p.param.ty {
                            Some(_) => Konst::Unset,
                            None => Konst::Lit(Lit::Null),
                        });
                        own_props.push((p.param.name.into(), None, false));
                    }
                    lines.methods.push(m.keyword);
                    lines.from_trait.push(false);
                    lines.trait_of.push(None);
                    methods.push((
                        f,
                        m.modifiers.is_final,
                        m.modifiers.is_abstract || m.body.is_none(),
                    ));
                }
                Member::Case { name, value, line } => {
                    let value = match value {
                        Some(v) => Some(self.cexpr(&at_member, v, 0)?),
                        None => None,
                    };
                    cases.push(EnumCase {
                        name: (*name).into(),
                        value,
                        konst: consts.len() as u32,
                    });
                    consts.push(ClassConst {
                        name: (*name).into(),
                        vis: Visibility::Public,
                        is_final: true,
                        value: CExpr::Case(cases.len() as u32 - 1),
                        line: *line,
                        ty: None,
                        deprecated: None,
                    });
                    lines.consts.push(*line);
                }
                Member::Use(_) => {}
            }
        }
        let declared_methods = methods.len() as u32;
        for t in trait_methods {
            let m = t.method;
            let f = self.method(c, index, &key, m, Some(t), parent.as_ref())?;
            if *f.key == *b"__construct" {
                ctor = Some(methods.len());
                for p in m.params.iter().filter(|p| p.modifiers.any()) {
                    if own_props.iter().any(|(n, _, _)| **n == *p.param.name) {
                        continue;
                    }
                    props.push(p.param.name.into());
                    info.push(own(
                        &p.modifiers,
                        p.param.ty.as_ref(),
                        p.param.name,
                        Some(t.from),
                    ));
                    lines.props.push(p.param.line);
                    defaults.push(match p.param.ty {
                        Some(_) => Konst::Unset,
                        None => Konst::Lit(Lit::Null),
                    });
                }
            }
            if *f.key == *b"__destruct" {
                dtor = Some(methods.len());
            }
            lines.methods.push(m.keyword);
            lines.from_trait.push(true);
            lines.trait_of.push(Some(t.from.into()));
            methods.push((f, t.fin, m.modifiers.is_abstract || m.body.is_none()));
        }
        let at = |i: usize| MethodRef {
            class: index,
            method: i as u32,
        };
        let table = methods
            .iter()
            .enumerate()
            .map(|(i, (f, is_final, is_abstract))| MethodEntry {
                key: f.key.clone(),
                name: f.name.clone(),
                vis: f.vis,
                owner: key.clone(),
                root: key.clone(),
                is_static: f.is_static,
                is_abstract: *is_abstract,
                is_final: *is_final,
                at: at(i),
            })
            .collect();
        let methods = methods.into_iter().map(|(f, _, _)| f).collect();
        let backing = c
            .backing
            .map(|b| match b.name.eq_ignore_ascii_case(b"int") {
                true => Backing::Int,
                false => Backing::Str,
            });
        // An enum's case holds its name and, where the enum is backed, its value, each a public
        // readonly property.
        if c.kind == ClassKind::Enum {
            let mut add = |name: &'static [u8], of: u16, shown: &'static [u8]| {
                props.push(name.into());
                info.push(PropInfo {
                    vis: Visibility::Public,
                    owner: key.clone(),
                    owner_name: c.name.into(),
                    root: key.clone(),
                    key: name.into(),
                    ty: Some(PropType::of(of, shown)),
                    readonly: true,
                    set_vis: Some(Visibility::Private),
                    is_final: true,
                });
                defaults.push(Konst::Unset);
            };
            add(b"name", crate::types::STRING, b"string");
            match backing {
                Some(Backing::Int) => add(b"value", crate::types::INT, b"int"),
                Some(Backing::Str) => add(b"value", crate::types::STRING, b"string"),
                None => {}
            }
        }
        let place = std::ptr::from_ref(c) as usize;
        self.class_at.insert(place, index);
        self.class_lines.push(lines);
        self.classes.push(Class {
            name: c.name.into(),
            key,
            parent,
            props,
            info,
            defaults,
            dynamic: !c.attributes.is_empty(),
            methods,
            table,
            ctor: ctor.map(at),
            dtor: dtor.map(at),
            consts,
            statics,
            hoisted,
            early: hoisted,
            is_final: c.modifiers.is_final,
            kin: Kin {
                kind: c.kind,
                is_abstract: c.modifiers.is_abstract,
                interfaces: Vec::new(),
                is_readonly: c.modifiers.is_readonly,
                backing,
                own_methods: declared_methods,
                traits,
                needs,
                rejected,
                says: says.map(|m| (crate::Compiled::Traced, m.into_boxed_slice())),
                order: self.order.get(&place).copied().unwrap_or(u32::MAX),
                answers: false,
                said: Vec::new(),
            },
            cases,
        });
        Ok(())
    }

    /// Whether the property `name` the class `c` or the trait `theirs` declares (none for the
    /// class) is declared as the trait `from` declares it: the same visibility and the same
    /// default, neither typed.
    fn declared_alike(
        &mut self,
        c: &crate::parse::Class<'_>,
        theirs: Option<&[u8]>,
        from: Option<&[u8]>,
        name: &[u8],
    ) -> bool {
        type Decl = (Modifiers, Option<Lit>, Option<(Vec<(Vec<u8>, u16)>, bool)>);
        let decl = |this: &Self, t: Option<&[u8]>| -> Option<Decl> {
            let members: Vec<&Member<'_>> = match t {
                None => c.members.iter().collect(),
                Some(t) => {
                    let k = t.to_ascii_lowercase();
                    let [found] = this.asts.get(k.as_slice()).map(|v| &v[..])? else {
                        return None;
                    };
                    found.members.iter().collect()
                }
            };
            members.into_iter().find_map(|m| match m {
                Member::Property(p) => {
                    let (_, d) = p.items.iter().find(|(n, _)| **n == *name)?;
                    let lit = match d {
                        None => Some(Lit::Null),
                        Some(d) => match konst(d) {
                            Some(Konst::Lit(l)) => Some(l),
                            _ => None,
                        },
                    };
                    let ty = p.ty.as_ref().map(|t| (t.spelled(), t.nullable));
                    Some((p.modifiers, lit, ty))
                }
                _ => None,
            })
        };
        let (Some(a), Some(b)) = (decl(self, theirs), decl(self, from)) else {
            return false;
        };
        a.0.visibility.unwrap_or(Visibility::Public) == b.0.visibility.unwrap_or(Visibility::Public)
            && a.0.is_static == b.0.is_static
            && a.0.is_readonly == b.0.is_readonly
            && a.1.is_some()
            && a.1 == b.1
            && a.2 == b.2
    }

    /// One method of class `c`, numbered `index`, with its lowercased name `key`: its own, or one
    /// a trait gives it, named as the class takes it, with the trait's name where its code says
    /// `__TRAIT__` and `__METHOD__`. An abstract method or an interface's is kept without a body.
    fn method(
        &mut self,
        c: &crate::parse::Class<'_>,
        index: u32,
        key: &[u8],
        m: &crate::parse::Method<'_>,
        taken: Option<&Took<'_, '_>>,
        parent: Option<&Parent>,
    ) -> Result<Function, Refusal> {
        let promoted: Vec<&[u8]> = m
            .params
            .iter()
            .filter(|p| p.modifiers.any())
            .map(|p| p.param.name)
            .collect();
        let mut e = Emitter {
            line: m.line,
            returns_ref: m.by_ref.is_some(),
            in_function: true,
            class: Some(key.into()),
            class_name: Some(c.name.into()),
            parent_name: parent.map(|p| p.name.clone()),
            trait_name: taken.map(|t| t.from.into()),
            is_static: m.modifiers.is_static,
            func: Some(m.name.into()),
            returns: method_returns(m),
            ..Default::default()
        };
        let params: Vec<&Param<'_>> = m.params.iter().map(|p| &p.param).collect();
        let body = m.body.as_deref().unwrap_or(&[]);
        let scope = crate::types::Scope {
            class: Some(c.name),
            parent: parent.map(|p| &p.name[..]),
            prop: false,
        };
        if let Some((what, line)) =
            crate::types::signature_error(&params, m.returns.as_ref(), body, m.line, scope)
        {
            e.at_line(line);
            return self.refuse(&e, what);
        }
        // A promoted parameter is a property too, which PHP gives no null its type does not hold.
        for p in m.params.iter().filter(|p| p.modifiers.any()) {
            if let (Some(t), Some(d)) = (&p.param.ty, &p.param.default)
                && crate::types::declared(t, true, scope)
                    .is_ok_and(|t| crate::types::implicitly_nullable(&t, d, p.param.default_names))
            {
                e.at_line(p.param.line);
                return self.refuse(&e, PROMOTED_NULL);
            }
        }
        e.ret = m
            .returns
            .as_ref()
            .and_then(|t| crate::types::declared(t, false, scope).ok());
        let promoted = match m.body {
            Some(_) => promoted,
            None => Vec::new(),
        };
        let mut f = self.routine(&mut e, m.name, &params, &promoted, body, m.end)?;
        f.class = Some(c.name.into());
        f.class_at = Some(index);
        f.is_static = m.modifiers.is_static;
        f.vis = m.modifiers.visibility.unwrap_or(Visibility::Public);
        if let Some(t) = taken {
            f.name = t.name.clone();
            f.key = t.name.to_ascii_lowercase().into();
            f.vis = t.vis;
        }
        Ok(f)
    }

    /// Links each class the page declares to its parent, the interfaces it implements and the
    /// traits it uses, where the page declares them too, those first: what it inherits added to
    /// what it declares, and PHP's checks made as it links them. A class declared with its page
    /// that fails one is refused here, as PHP refuses the page as it compiles it; any other
    /// fails when its statement runs.
    fn link(&mut self) -> Result<(), Refusal> {
        let mut state = vec![Linking::Not; self.classes.len()];
        for i in 0..self.classes.len() {
            self.link_one(i, &mut state)?;
        }
        // The classes PHP's server declares with the page through OPcache where its command line
        // declares them at their statements, and the one that fails as OPcache links it.
        let top: Vec<bool> = self.classes.iter().map(|c| c.early).collect();
        let (linked, fails) = self.opcache_linked(&top);
        for (c, early) in self.classes.iter_mut().zip(linked) {
            c.early = early;
        }
        self.linked_fails = fails;
        Ok(())
    }

    /// The classes PHP's server, through OPcache, links as it compiles the page where its command
    /// line links them at their statements, by their places, and the one of them that fails as
    /// it is linked, where one does; `top` the classes at the page's top level. Once through
    /// those in the order the page writes them, a class with a parent, naming no interface or
    /// trait and without `__toString`, is linked where its parent is declared with the page, is
    /// PHP's, or was linked before it on the way; the first of them that fails is the page's. One
    /// whose types name a class found nowhere is linked when its statement runs.
    fn opcache_linked(&self, top: &[bool]) -> (Vec<bool>, Option<LinkedFails>) {
        let mut order: Vec<usize> = (0..self.classes.len()).filter(|&i| top[i]).collect();
        order.sort_by_key(|&i| self.classes[i].kin.order);
        let mut linked = vec![false; self.classes.len()];
        for i in order {
            let c = &self.classes[i];
            if c.hoisted
                || c.kin.kind != ClassKind::Class
                || self.class_lines[i].named_needs
                || c.methods.iter().any(|f| *f.key == *b"__tostring")
            {
                continue;
            }
            let Some(p) = &c.parent else {
                continue;
            };
            let found = match p.on_page {
                Some(j) => self.classes[j as usize].hoisted || linked[j as usize],
                None => outer_at(&p.key).is_some(),
            };
            match c.kin.rejected {
                _ if !found => {}
                None => linked[i] = true,
                Some((what, _)) if what == UNAVAILABLE => {}
                Some((what, line)) => return (linked, Some((c.kin.says.clone(), what, line))),
            }
        }
        (linked, None)
    }

    /// The one class the page declares by lowercased name `key`, by its place.
    fn on_page(&self, key: &[u8]) -> Result<Option<usize>, ()> {
        let mut found = (0..self.classes.len()).filter(|&j| *self.classes[j].key == *key);
        match (found.next(), found.next()) {
            (None, _) => Ok(None),
            (Some(j), None) => Ok(Some(j)),
            _ => Err(()),
        }
    }

    fn link_one(&mut self, i: usize, state: &mut [Linking]) -> Result<(), Refusal> {
        match state[i] {
            Linking::Done | Linking::Now => return Ok(()),
            Linking::Not => state[i] = Linking::Now,
        }
        let class_line = self.class_lines[i].class;
        let refuse_at = |this: &Self, what: &str, line: u32| {
            let mut e = Emitter::default();
            e.at_line(line);
            this.refuse::<()>(&e, what)
        };
        // The interfaces and traits it needs, found on the page where it declares them once, or
        // among PHP's own interfaces whp runs, which every page has.
        let mut ifaces = Vec::new();
        let mut own_needs = Vec::new();
        for n in 0..self.classes[i].kin.needs.len() {
            let need = &self.classes[i].kin.needs[n];
            let (k, kind) = (need.key.clone(), need.kind);
            let Ok(found) = self.on_page(&k) else {
                return refuse_at(
                    self,
                    "a class whose interface or trait the page declares more than once",
                    class_line,
                );
            };
            if let Some(j) = found {
                self.link_one(j, state)?;
                self.classes[i].kin.needs[n].on_page = Some(j as u32);
                if kind == ClassKind::Interface {
                    ifaces.push(Iface::Page(j));
                }
            } else if kind == ClassKind::Interface
                && let Some(o) = crate::interfaces::own_at(&k)
            {
                ifaces.push(Iface::Own(o));
                own_needs.push(n);
            } else if kind == ClassKind::Interface && matches!(&*k, b"unitenum" | b"backedenum") {
                // Rejected as the class is linked.
            } else if kind == ClassKind::Interface && php_has(&k) {
                let why = match crate::extensions::lacking_class(&k) {
                    Some(why) => why.to_string(),
                    None => kin_named(self.classes[i].kin.kind, false, &need.name),
                };
                return refuse_at(self, &why, class_line);
            }
        }
        // Its parent, found on the page where it declares it once.
        let parent = match &self.classes[i].parent {
            None => None,
            Some(p) if *p.key == *b"stdclass" => {
                self.classes[i].dynamic = true;
                None
            }
            Some(p) => {
                let pkey = p.key.clone();
                match self.on_page(&pkey) {
                    Ok(Some(j)) => {
                        self.link_one(j, state)?;
                        // A parent still linking is one of a cycle, which PHP finds undeclared
                        // when the statement runs.
                        (state[j] == Linking::Done).then_some(j)
                    }
                    // One of PHP's throwables, which every page has, or a class a plugin of the
                    // host the page is compiled for declares.
                    Ok(None) if outer_at(&pkey).is_some() => outer_at(&pkey),
                    Ok(None) if php_has(&pkey) => {
                        let why = match crate::extensions::lacking_class(&pkey) {
                            Some(why) => why.to_string(),
                            None => kin_named(ClassKind::Class, true, &p.name),
                        };
                        return refuse_at(self, &why, class_line);
                    }
                    Ok(None) => {
                        // Its parent is found when its statement runs.
                        self.classes[i].hoisted = false;
                        None
                    }
                    Err(()) => {
                        return refuse_at(
                            self,
                            "a class whose parent the page declares more than once",
                            class_line,
                        );
                    }
                }
            }
        };
        if self.classes[i].parent.is_some()
            && parent.is_none()
            && *self.classes[i].parent.as_ref().map_or(&b""[..], |p| &p.key) != *b"stdclass"
        {
            self.classes[i].hoisted = false;
        }
        // A class with `__toString` implements `Stringable`, and is declared at its statement as
        // one that names an interface is.
        let stringable = self.classes[i]
            .methods
            .iter()
            .any(|f| *f.key == *b"__tostring");
        let hoisted = self.classes[i].hoisted
            && parent
                .is_none_or(|j| j >= HOST_CLASS as usize || (self.classes[j].hoisted && j < i))
            && self.classes[i].kin.needs.is_empty()
            && self.classes[i].kin.kind != ClassKind::Enum
            && !stringable;
        self.says.replace(None);
        let checked = self.link_checks(i, parent, &ifaces, stringable, state);
        // PHP's message for the check that failed, where whp knows it.
        let says = match &checked {
            Err(_) => self
                .says
                .take()
                .map(|(how, m)| (how, m.into_boxed_slice()))
                .or_else(|| self.classes[i].kin.says.clone()),
            Ok(()) => None,
        };
        let c = &mut self.classes[i];
        c.hoisted = hoisted;
        // PHP's own interfaces are there for every statement.
        for &n in own_needs.iter().rev() {
            c.kin.needs.remove(n);
        }
        if let Some(j) = parent
            && j < HOST_CLASS as usize
            && let Some(p) = &mut c.parent
        {
            p.on_page = Some(j as u32);
        }
        match checked {
            // What PHP says as it links a class declared with its page it says as it compiles
            // the page, which whp does not yet.
            Ok(()) if hoisted && !c.kin.said.is_empty() => {
                let line = c.kin.said[0].line;
                return refuse_at(self, DEPRECATED, line);
            }
            Ok(()) => {}
            // One PHP cannot check as it compiles the page it links as its statement runs.
            Err(what) if what.0 == UNAVAILABLE => {
                c.hoisted = false;
                if c.kin.rejected.is_none() {
                    c.kin.rejected = Some(what);
                    c.kin.says = says;
                }
            }
            // A class declared with its page that fails stops the page as PHP compiles it.
            Err(what) if hoisted => {
                return match says {
                    Some((how, m)) => {
                        Err(Refusal::compiled(how, m.to_vec(), what.1).in_file(&self.path))
                    }
                    None => refuse_at(self, what.0, what.1),
                };
            }
            Err(what) => {
                if c.kin.rejected.is_none() {
                    c.kin.rejected = Some(what);
                    c.kin.says = says;
                }
            }
        }
        state[i] = Linking::Done;
        Ok(())
    }

    /// Notes PHP's message for the check that fails now as a class is linked.
    fn say(&self, text: Vec<u8>) {
        self.says.replace(Some((crate::Compiled::Traced, text)));
    }

    /// Notes PHP's message for a class that leaves abstract methods unimplemented, which PHP
    /// raises at `E_ERROR`.
    fn say_left(&self, text: Vec<u8>) {
        self.says.replace(Some((crate::Compiled::Linked, text)));
    }

    /// A class PHP must find to check method `f` of class `i` against `g`, the one it stands
    /// for, and finds nowhere, as written: named by a parameter's type and not by `g`'s, where
    /// `g` declares one, or by the return type and not by `g`'s, where `g` declares one but
    /// `mixed`; an intersection only where it names no class PHP finds and none `g`'s names. An
    /// error where whp cannot tell: a class the page declares that PHP may not have declared yet.
    #[allow(clippy::type_complexity)]
    fn unavailable(&self, i: usize, f: &Function, g: &Function) -> Option<Result<Box<[u8]>, ()>> {
        let order = self.classes[i].kin.order;
        // Found, found nowhere, or declared on the page where PHP may not have it yet.
        let found = |k: &[u8]| -> Option<bool> {
            match self.on_page(k) {
                Ok(Some(j))
                    if j == i || (j < self.classes.len() && self.classes[j].kin.order < order) =>
                {
                    Some(true)
                }
                Ok(Some(_)) | Err(()) => None,
                Ok(None) => Some(
                    outer_at(k).is_some()
                        || k == b"stdclass"
                        || crate::interfaces::own(k).is_some()
                        || builtins::php_has_class(k),
                ),
            }
        };
        let missing = |mine: &Declared, theirs: &Declared| -> Option<Result<Box<[u8]>, ()>> {
            let has = |k: &[u8]| {
                theirs
                    .classes
                    .iter()
                    .chain(theirs.groups.iter().flat_map(|(_, g)| g.iter()))
                    .any(|(_, h)| **h == *k)
            };
            for (shown, k) in mine.classes.iter().filter(|(_, k)| !has(k)) {
                match found(k) {
                    Some(true) => {}
                    Some(false) => return Some(Ok(shown.clone())),
                    None => return Some(Err(())),
                }
            }
            for (_, g) in &mine.groups {
                let seen: Vec<Option<bool>> = g.iter().map(|(_, k)| found(k)).collect();
                if seen.contains(&Some(true)) || g.iter().any(|(_, k)| has(k)) {
                    continue;
                }
                return Some(match seen.contains(&None) {
                    true => Err(()),
                    false => Ok(g[0].0.clone()),
                });
            }
            None
        };
        // A parameter's type is checked from the one it stands for, a return type from its own;
        // two PHP finds apart whatever the classes are it does not look for.
        for k in 0..f.params.len().min(g.params.len()) {
            if let (Some(Some(mine)), Some(Some(theirs))) = (f.types.get(k), g.types.get(k))
                && !apart(theirs, mine)
                && let Some(x) = missing(theirs, mine).or_else(|| missing(mine, theirs))
            {
                return Some(x);
            }
        }
        match (&f.ret, &g.ret) {
            (Some(mine), Some(theirs))
                if !theirs.has(crate::types::MIXED) && !apart(mine, theirs) =>
            {
                missing(mine, theirs).or_else(|| missing(theirs, mine))
            }
            _ => None,
        }
    }

    /// Notes PHP's message where it cannot check method `mine`, named in `mine_owner`, against
    /// `theirs`, named in `theirs_owner`, for the class `x` it finds nowhere.
    fn could_not_check(
        &self,
        mine: MethodRef,
        mine_owner: &[u8],
        theirs: MethodRef,
        theirs_owner: &[u8],
        x: &[u8],
    ) {
        if let (Some(a), Some(b)) = (
            self.signature(mine, mine_owner),
            self.signature(theirs, theirs_owner),
        ) {
            self.say(
                [
                    &b"Could not check compatibility between "[..],
                    &a,
                    b" and ",
                    &b,
                    b", because class ",
                    x,
                    b" is not available",
                ]
                .concat(),
            );
        }
    }

    /// The name of the class of the page whose method `at` names, as declared.
    fn page_class_name(&self, at: MethodRef) -> Option<&[u8]> {
        (at.class < HOST_CLASS)
            .then(|| self.classes.get(at.class as usize).map(|c| &c.name[..]))
            .flatten()
    }

    /// The line of the `function` keyword of the method of the page `at` names.
    fn page_method_line(&self, at: MethodRef) -> Option<u32> {
        self.class_lines
            .get(at.class as usize)?
            .methods
            .get(at.method as usize)
            .copied()
    }

    /// The abstract constructor a constructor of the page stands for, where it stands for one:
    /// the constructor of the class it first declared, where that one is abstract.
    fn abstract_root(&self, theirs: &MethodEntry) -> Option<MethodEntry> {
        if theirs.root == theirs.owner {
            return None;
        }
        let j = self.on_page(&theirs.root).ok().flatten()?;
        let root = self.classes[j]
            .table
            .iter()
            .find(|m| m.key == theirs.key && m.owner == theirs.root)?;
        root.is_abstract.then(|| root.clone())
    }

    /// Notes PHP's message for a method that does not fit the one it stands for: method `mine`,
    /// named in class `mine_owner`, must be compatible with `theirs`, named in `theirs_owner`.
    /// Noted only where whp is sure PHP finds `mine` unfit ([`PageCompiler::sure_unfit`]) as
    /// class `i` is linked.
    fn declaration(
        &self,
        i: usize,
        mine: MethodRef,
        mine_owner: &[u8],
        theirs: MethodRef,
        theirs_owner: &[u8],
    ) {
        if !self.sure_unfit(i, self.method_of(mine), self.method_of(theirs)) {
            return;
        }
        if let (Some(a), Some(b)) = (
            self.signature(mine, mine_owner),
            self.signature(theirs, theirs_owner),
        ) {
            self.say(
                [
                    &b"Declaration of "[..],
                    &a,
                    b" must be compatible with ",
                    &b,
                ]
                .concat(),
            );
        }
    }

    /// Whether whp is sure PHP finds method `f`, which whp finds unfit for `g`, unfit as class
    /// `i` is linked: by the parameters it takes, needs or takes by reference, by the reference
    /// it returns, by a return type left out, or by two types apart whatever their classes are
    /// ([`apart`]), a parameter's typed where theirs takes anything; or where every type of the
    /// two names only PHP's own kinds but `callable`, and classes the page declares before class
    /// `i`, or `i` itself, `static` only where `i` is not final.
    fn sure_unfit(&self, i: usize, f: &Function, g: &Function) -> bool {
        let shape = f.params.len() < g.params.len()
            || f.required > g.required
            || g.by_ref.iter().zip(&f.by_ref).any(|(a, b)| a != b)
            || (g.returns_ref && !f.returns_ref)
            || (g.ret.is_some() && f.ret.is_none());
        let none = None;
        let params_apart = (0..f.params.len().min(g.params.len())).any(|k| {
            match (
                f.types.get(k).unwrap_or(&none),
                g.types.get(k).unwrap_or(&none),
            ) {
                (Some(mine), Some(theirs)) => apart(theirs, mine),
                // A parameter typed where the one it stands for takes anything.
                (Some(mine), None) => !mine.has(crate::types::MIXED),
                (None, _) => false,
            }
        });
        let ret_apart =
            matches!((&f.ret, &g.ret), (Some(mine), Some(theirs)) if apart(mine, theirs));
        if shape || params_apart || ret_apart {
            return true;
        }
        let order = self.classes[i].kin.order;
        let before = |k: &[u8]| match self.on_page(k) {
            Ok(Some(j)) => j == i || (j < self.classes.len() && self.classes[j].kin.order < order),
            _ => false,
        };
        // `static` in a final class is the class itself, which whp does not weigh yet.
        let fin = self.classes[i].is_final;
        let plain = |d: &Declared| {
            !(fin && d.has(crate::types::STATIC))
                && !d.has(crate::types::CALLABLE)
                && d.classes
                    .iter()
                    .chain(d.groups.iter().flat_map(|(_, g)| g.iter()))
                    .all(|(_, k)| before(k))
        };
        f.types
            .iter()
            .chain(&g.types)
            .flatten()
            .chain(&f.ret)
            .chain(&g.ret)
            .all(plain)
    }

    /// The signature of the method of the page `at` names, as PHP's messages print it, named in
    /// class `owner`: its types as PHP shows them, each default as PHP shows it. None where whp
    /// does not know how PHP shows one.
    fn signature(&self, at: MethodRef, owner: &[u8]) -> Option<Vec<u8>> {
        let ci = at.class as usize;
        let c = self.classes.get(ci).filter(|_| at.class < HOST_CLASS)?;
        let f = c.methods.get(at.method as usize)?;
        // The method as written, for its defaults: in the trait that gave it, or in the class.
        let from = self
            .class_lines
            .get(ci)?
            .trait_of
            .get(at.method as usize)?
            .clone();
        let written: &[u8] = from.as_deref().unwrap_or(&c.name);
        let ast = match self
            .asts
            .get(&written.to_ascii_lowercase()[..])
            .map(|v| &v[..])
        {
            Some([one]) => one.members.iter().find_map(|m| match m {
                Member::Method(m) if m.name.eq_ignore_ascii_case(&f.name) => Some(m),
                _ => None,
            }),
            _ => None,
        };
        let mut out = Vec::new();
        if f.returns_ref {
            out.extend_from_slice(b"& ");
        }
        out.extend_from_slice(owner);
        out.extend_from_slice(b"::");
        out.extend_from_slice(&f.name);
        out.push(b'(');
        for k in 0..f.params.len() {
            if k > 0 {
                out.extend_from_slice(b", ");
            }
            if let Some(Some(t)) = f.types.get(k) {
                out.extend_from_slice(&t.shown());
                out.push(b' ');
            }
            if f.by_ref.get(k).copied().unwrap_or(false) {
                out.push(b'&');
            }
            if f.variadic && k + 1 == f.params.len() {
                out.extend_from_slice(b"...");
            }
            let name = &self.names[f.params[k] as usize];
            if !name.starts_with(b"$") {
                out.push(b'$');
            }
            out.extend_from_slice(name);
            // A default before a parameter the call must give PHP does not print.
            let default = match ast {
                _ if k < f.required => None,
                Some(m) => m
                    .params
                    .get(k)?
                    .param
                    .default
                    .as_ref()
                    .map(|d| (d, m.params[k].param.default_names)),
                None if f.variadic && k + 1 == f.params.len() => None,
                None => return None,
            };
            if let Some((d, names)) = default {
                out.extend_from_slice(b" = ");
                out.extend_from_slice(&default_shown(d, names)?);
            }
        }
        out.push(b')');
        if let Some(t) = &f.ret {
            out.extend_from_slice(b": ");
            out.extend_from_slice(&t.shown());
        }
        Some(out)
    }

    /// PHP's checks as class `i` is linked to its parent `parent` and the interfaces `ifaces`,
    /// each on the page and linked, in PHP's order, and what it inherits added to what it
    /// declares where they pass: the first that fails, and its line.
    fn link_checks(
        &mut self,
        i: usize,
        parent: Option<usize>,
        named: &[Iface],
        stringable: bool,
        state: &[Linking],
    ) -> Result<(), (&'static str, u32)> {
        let lines = &self.class_lines[i];
        let class_line = lines.class;
        let rejected = |line: u32| Err((REJECTED, line));
        let c = &self.classes[i];
        if let Some((what, line)) = c.kin.rejected {
            return Err((what, line));
        }
        let method_line = |this: &Self, at: MethodRef| -> u32 {
            this.class_lines[at.class as usize].methods[at.method as usize]
        };
        let ifaces: Vec<usize> = named
            .iter()
            .filter_map(|n| match n {
                Iface::Page(j) => Some(*j),
                Iface::Own(_) => None,
            })
            .collect();
        // What it extends and implements must be of the kind it names.
        if let Some(j) = parent {
            let p = self.cls(j);
            if p.kin.kind != ClassKind::Class || p.is_final {
                return rejected(class_line);
            }
            // A readonly class extends only a readonly class, and a readonly class only another.
            if p.kin.is_readonly != c.kin.is_readonly {
                return rejected(class_line);
            }
        }
        for &j in &ifaces {
            if self.classes[j].kin.kind != ClassKind::Interface {
                return rejected(class_line);
            }
        }
        let declared: Vec<&[u8]> = c
            .kin
            .needs
            .iter()
            .filter(|n| n.kind == ClassKind::Interface)
            .map(|n| &*n.key)
            .collect();
        if (1..declared.len()).any(|n| declared[..n].contains(&declared[n])) {
            return rejected(class_line);
        }
        // Its interfaces, in `class_implements`'s order: its parent's, then those it names, then
        // what each of those extends, nearest last. A class that names none, and declares no
        // `__toString` of its own, takes its parent's the other way round.
        let names_its_own = !named.is_empty()
            || c.methods
                .iter()
                .zip(&lines.from_trait)
                .any(|(f, &t)| !t && *f.key == *b"__tostring");
        let mut interfaces: Vec<Named> = match parent {
            Some(j) if names_its_own => self.cls(j).kin.interfaces.clone(),
            Some(j) => self.cls(j).kin.interfaces.iter().rev().cloned().collect(),
            None => Vec::new(),
        };
        let add = |list: &mut Vec<Named>, k: &[u8], n: &[u8]| {
            if !list.iter().any(|(have, _)| **have == *k) {
                list.push((k.into(), n.into()));
            }
        };
        for n in named {
            match *n {
                Iface::Page(j) => add(&mut interfaces, &self.classes[j].key, &self.classes[j].name),
                Iface::Own(o) => add(&mut interfaces, OWN[o].key, OWN[o].name),
            }
        }
        if stringable {
            add(&mut interfaces, b"stringable", b"Stringable");
        }
        // An enum is a `UnitEnum`, and a backed one a `BackedEnum`.
        if c.kin.kind == ClassKind::Enum {
            add(&mut interfaces, b"unitenum", b"UnitEnum");
            if c.kin.backing.is_some() {
                add(&mut interfaces, b"backedenum", b"BackedEnum");
            }
        }
        for n in named {
            match *n {
                Iface::Page(j) => {
                    for (k, n) in self.classes[j].kin.interfaces.iter().rev() {
                        add(&mut interfaces, k, n);
                    }
                }
                Iface::Own(o) => {
                    for k in OWN[o].extends.iter().rev() {
                        let e = crate::interfaces::own(k).expect("one of PHP's interfaces");
                        add(&mut interfaces, e.key, e.name);
                    }
                }
            }
        }
        // The classes it is of, to check its methods' types against those it inherits: itself,
        // its interfaces, and its parent's line.
        let mut this_up: Vec<Box<[u8]>> = vec![c.key.clone()];
        this_up.extend(interfaces.iter().map(|(k, _)| k.clone()));
        let up_known = match parent {
            Some(j) => self
                .ancestors_at(j, state)
                .map(|up| this_up.extend(up))
                .is_some(),
            None => true,
        };
        let this_key = c.key.clone();
        let iface_at: Vec<usize> = interfaces
            .iter()
            .filter_map(|(k, _)| self.on_page(k).ok().flatten())
            .collect();
        let (mut props, mut info, mut defaults) = match parent {
            Some(j) => {
                let p = self.cls(j);
                (p.props.clone(), p.info.clone(), p.defaults.clone())
            }
            None => (c.props.clone(), c.info.clone(), c.defaults.clone()),
        };
        let mut table = c.table.clone();
        if let Some(j) = parent {
            let p = self.cls(j);
            let base = base_of(j);
            // Properties: the parent's first; one redeclared takes the parent's place.
            for (n, name) in c.props.iter().enumerate() {
                let mine = &c.info[n];
                if let Some((k, at)) = self.static_in_line(j, name)
                    && self.classes[k].statics[at].vis != Visibility::Private
                {
                    return rejected(class_line);
                }
                match (0..props.len())
                    .find(|&k| props[k] == *name && info[k].vis != Visibility::Private)
                {
                    Some(k) => {
                        // One redeclared keeps the parent's reach or widens it, who may set it
                        // likewise, its type and whether it is readonly; a final one is never
                        // redeclared.
                        let theirs = &info[k];
                        let sets = |p: &PropInfo| rank(p.set_vis.unwrap_or(p.vis));
                        if rank(mine.vis) > rank(theirs.vis)
                            || theirs.is_final
                            || mine.readonly != theirs.readonly
                            || !same_type(mine.ty.as_ref(), theirs.ty.as_ref())
                            || sets(mine) > sets(theirs)
                        {
                            return rejected(class_line);
                        }
                        info[k] = PropInfo {
                            root: info[k].root.clone(),
                            ..mine.clone()
                        };
                        defaults[k] = c.defaults[n].clone();
                    }
                    None => {
                        props.push(name.clone());
                        info.push(mine.clone());
                        defaults.push(c.defaults[n].clone());
                    }
                }
            }
            // Static properties: one redeclared keeps the parent's reach or widens it.
            for s in &c.statics {
                if p.props
                    .iter()
                    .zip(&p.info)
                    .any(|(n, i)| *n == s.name && i.vis != Visibility::Private)
                {
                    return rejected(class_line);
                }
                if let Some((k, at)) = self.static_in_line(j, &s.name) {
                    let theirs = &self.classes[k].statics[at];
                    if theirs.vis != Visibility::Private
                        && (rank(s.vis) > rank(theirs.vis)
                            || theirs.is_final
                            || !same_type(s.ty.as_ref(), theirs.ty.as_ref()))
                    {
                        return rejected(class_line);
                    }
                }
            }
            // Constants: a final one is never redeclared, and one redeclared keeps its reach and
            // its type.
            for k in &c.consts {
                if let Some(theirs) = self.const_in_line(j, &k.name)
                    && theirs.vis != Visibility::Private
                    && (theirs.is_final
                        || rank(k.vis) > rank(theirs.vis)
                        || (theirs.ty.is_some() && !same_type(k.ty.as_ref(), theirs.ty.as_ref())))
                {
                    return rejected(class_line);
                }
            }
            // Methods, in the parent's order: final, then static, then visibility, then the
            // signature. A trait's abstract method the parent has is the parent's.
            for theirs in &p.table {
                // A private constructor declared final is never declared again.
                if theirs.vis == Visibility::Private
                    && theirs.is_final
                    && *theirs.key == *b"__construct"
                    && let Some(mine) = table
                        .iter()
                        .find(|m| m.key == theirs.key && m.owner == c.key)
                {
                    let at = exported(theirs, base).at;
                    if let Some(owner) = self.page_class_name(at) {
                        let g = self.method_of(at);
                        self.say(
                            [
                                &b"Cannot override final method "[..],
                                owner,
                                b"::",
                                &g.name,
                                b"()",
                            ]
                            .concat(),
                        );
                    }
                    return rejected(method_line(self, mine.at));
                }
                // A method of PHP's interfaces the parent leaves abstract is checked against the
                // interface below.
                if theirs.vis == Visibility::Private || theirs.at.class == OWN_CLASS {
                    continue;
                }
                let Some(n) = table
                    .iter()
                    .position(|m| m.key == theirs.key && m.owner == c.key)
                else {
                    continue;
                };
                let mine = &table[n];
                let traits = self.class_lines[i].from_trait[mine.at.method as usize];
                if mine.is_abstract && traits && !theirs.is_abstract {
                    // The parent's method stands for the trait's abstract one, and must fit it.
                    let at = exported(theirs, base).at;
                    let (f, g) = (self.method_of(at), &c.methods[mine.at.method as usize]);
                    let is_a = |a: &[u8], b: &[u8]| {
                        self.key_is_a(a, b, (&this_key, &this_up, up_known), state)
                    };
                    if !f.variadic && !g.variadic && !fits(f, g, &this_key, &is_a) {
                        let trait_name =
                            self.class_lines[i].trait_of[mine.at.method as usize].clone();
                        if let (Some(owner), Some(t)) = (self.page_class_name(at), trait_name) {
                            self.declaration(i, at, owner, mine.at, &t);
                        }
                        return rejected(self.page_method_line(at).unwrap_or(class_line));
                    }
                    table[n] = exported(theirs, base);
                    continue;
                }
                let line = method_line(self, mine.at);
                let f = &c.methods[mine.at.method as usize];
                // A constructor's signature is checked only against an abstract one, the
                // abstract one it stands for where it stands for one.
                let mut theirs = theirs;
                let root = (*mine.key == *b"__construct" && !theirs.is_abstract)
                    .then(|| self.abstract_root(theirs))
                    .flatten();
                if let Some(r) = &root {
                    theirs = r;
                }
                let g = self.method_of(exported(theirs, base).at);
                let signed = *mine.key != *b"__construct" || theirs.is_abstract;
                let theirs_at = exported(theirs, base).at.class;
                // A plugin's method is checked against the signature its plugin declares, a
                // tentative return type of it as PHP checks one of its own.
                let (g, tentative) = match (HOST_CLASS..PRELUDE_CLASS).contains(&theirs_at) {
                    true if signed => match g.signed {
                        Some((s, tentative)) => (s, tentative),
                        None => return Err((OVER_PLUGIN, line)),
                    },
                    _ => (g, false),
                };
                if signed && (f.variadic || g.variadic) {
                    return Err((VARIADIC_VARIANCE, line));
                }
                let is_a = |a: &[u8], b: &[u8]| {
                    self.key_is_a(a, b, (&this_key, &this_up, up_known), state)
                };
                let theirs_ref = exported(theirs, base).at;
                let owner = (theirs_at < HOST_CLASS)
                    .then(|| self.page_class_name(theirs_ref))
                    .flatten();
                if theirs.is_final {
                    if let Some(owner) = owner {
                        self.say(
                            [
                                &b"Cannot override final method "[..],
                                owner,
                                b"::",
                                &g.name,
                                b"()",
                            ]
                            .concat(),
                        );
                    }
                    return rejected(line);
                }
                if theirs.is_static != mine.is_static {
                    if let Some(owner) = owner {
                        let (was, now): (&[u8], &[u8]) = match theirs.is_static {
                            true => (b"static", b" non static"),
                            false => (b"non static", b" static"),
                        };
                        self.say(
                            [
                                &b"Cannot make "[..],
                                was,
                                b" method ",
                                owner,
                                b"::",
                                &g.name,
                                b"()",
                                now,
                                b" in class ",
                                &c.name,
                            ]
                            .concat(),
                        );
                    }
                    return rejected(line);
                }
                if rank(mine.vis) > rank(theirs.vis) {
                    return rejected(line);
                }
                // A class PHP must find to check the two and finds nowhere stops the class as its
                // statement runs.
                if signed && let Some(x) = self.unavailable(i, f, g) {
                    let Ok(x) = x else {
                        return rejected(line);
                    };
                    if let Some(owner) = owner {
                        self.could_not_check(mine.at, &c.name, theirs_ref, owner, &x);
                    }
                    return Err((UNAVAILABLE, line));
                }
                if signed && !fits_params(f, g, &this_key, &is_a) {
                    if let Some(owner) = owner {
                        self.declaration(i, mine.at, &c.name, theirs_ref, owner);
                    }
                    return rejected(line);
                }
                if signed && !fits_return(f, g, &this_key, &is_a) {
                    if !tentative {
                        if let Some(owner) = owner {
                            self.declaration(i, mine.at, &c.name, theirs_ref, owner);
                        }
                        return rejected(line);
                    }
                    if f.returns != Returns::WillChange {
                        return Err((DEPRECATED, line));
                    }
                }
                // A constructor begins a line of its own unless it implements an abstract one,
                // so a protected one is reached only from its own class's line.
                if signed {
                    table[n].root = theirs.root.clone();
                }
            }
            for theirs in &p.table {
                if !table.iter().any(|m| m.key == theirs.key) {
                    table.push(exported(theirs, base));
                }
            }
        }
        // The interfaces' constants: one named by two of its lines is ambiguous, and a final one
        // is never redeclared.
        for &j in &iface_at {
            for k in &self.classes[j].consts {
                if let Some(mine) = c.consts.iter().find(|m| m.name == k.name) {
                    if k.is_final || mine.vis != Visibility::Public {
                        return rejected(class_line);
                    }
                    // A constant redeclared with no type where the interface declares one.
                    if let Some(t) = &k.ty
                        && mine.ty.is_none()
                    {
                        self.say(
                            [
                                &b"Type of "[..],
                                &c.name,
                                b"::",
                                &k.name,
                                b" must be compatible with ",
                                &self.classes[j].name,
                                b"::",
                                &k.name,
                                b" of type ",
                                &t.shown,
                            ]
                            .concat(),
                        );
                        return rejected(class_line);
                    }
                    continue;
                }
                let from_parent = parent.and_then(|p| self.const_from(p, &k.name));
                let from_ifaces = iface_at
                    .iter()
                    .filter(|&&o| self.classes[o].consts.iter().any(|o| o.name == k.name))
                    .count();
                if from_parent.is_some_and(|p| p != j) || from_ifaces > 1 {
                    return rejected(class_line);
                }
            }
        }
        // The interfaces' methods: one it has must be public, of the same kind and fit; any
        // other it inherits, without a body.
        for &j in &iface_at {
            for theirs in self.classes[j]
                .table
                .iter()
                .filter(|m| m.owner == self.classes[j].key)
            {
                match table.iter().position(|m| m.key == theirs.key) {
                    Some(n) => {
                        let mine = &table[n];
                        // An abstract method it inherits was checked where it was declared; one
                        // it declares itself, an interface's among them, is checked here.
                        if mine.is_abstract && (mine.owner != c.key || mine.at.class != i as u32) {
                            continue;
                        }
                        let line = match mine.at.class >= HOST_CLASS {
                            true => class_line,
                            false => method_line(self, mine.at),
                        };
                        let f = self.method_of(mine.at);
                        let g = &self.classes[j].methods[theirs.at.method as usize];
                        if f.variadic || g.variadic {
                            return Err((VARIADIC_VARIANCE, line));
                        }
                        let is_a = |a: &[u8], b: &[u8]| {
                            self.key_is_a(a, b, (&this_key, &this_up, up_known), state)
                        };
                        if theirs.is_static != mine.is_static || mine.vis != Visibility::Public {
                            return rejected(line);
                        }
                        let named = if mine.at.class as usize == i {
                            Some(&c.name[..])
                        } else {
                            self.page_class_name(mine.at)
                        };
                        if let Some(x) = self.unavailable(i, f, g) {
                            let Ok(x) = x else {
                                return rejected(line);
                            };
                            if let Some(owner) = named {
                                self.could_not_check(
                                    mine.at,
                                    owner,
                                    theirs.at,
                                    &self.classes[j].name,
                                    &x,
                                );
                            }
                            return Err((UNAVAILABLE, line));
                        }
                        if !fits(f, g, &this_key, &is_a) {
                            if let Some(owner) = named {
                                self.declaration(
                                    i,
                                    mine.at,
                                    owner,
                                    theirs.at,
                                    &self.classes[j].name,
                                );
                            }
                            return rejected(line);
                        }
                    }
                    None => table.push(theirs.clone()),
                }
            }
        }
        // An enum declares no magic method but `__call`, `__callStatic` and `__invoke`, and none
        // of the methods PHP gives it.
        if c.kin.kind == ClassKind::Enum
            && c.methods
                .iter()
                .any(|f| enum_forbids(&f.key, c.kin.backing.is_some()))
        {
            return rejected(class_line);
        }
        // Only an enum is a `UnitEnum` or a `BackedEnum`.
        if c.kin.kind != ClassKind::Enum
            && c.kin
                .needs
                .iter()
                .any(|n| matches!(&*n.key, b"unitenum" | b"backedenum"))
        {
            return rejected(class_line);
        }
        let said = self.own_checks(i, &interfaces, &mut table)?;
        // An abstract method left in a class not declared abstract, or in an enum; and a trait's
        // private abstract method left in a class declared abstract, which no class below it
        // can declare.
        let left: Vec<&MethodEntry> = match c.kin.kind {
            ClassKind::Class | ClassKind::Enum if !c.kin.is_abstract => {
                table.iter().filter(|m| m.is_abstract).collect()
            }
            ClassKind::Class => table
                .iter()
                .filter(|m| {
                    m.is_abstract
                        && m.vis == Visibility::Private
                        && m.at.class == i as u32
                        && self.class_lines[i].from_trait[m.at.method as usize]
                })
                .collect(),
            _ => Vec::new(),
        };
        if !left.is_empty() {
            // Each by the class it is named in: one a trait gave is the class's own.
            let named: Option<Vec<Vec<u8>>> = left
                .iter()
                .take(3)
                .map(|m| {
                    let owner: &[u8] = match m.at.class {
                        k if k == i as u32 => &c.name,
                        _ => self.page_class_name(m.at)?,
                    };
                    let f = self.method_of(m.at);
                    Some([owner, b"::", &f.name].concat())
                })
                .collect();
            if let Some(named) = named {
                let n = left.len();
                let s: &[u8] = if n == 1 { b"" } else { b"s" };
                let more: &[u8] = if n > 3 { b", ..." } else { b"" };
                let list = [&b" ("[..], &named.join(&b", "[..]), more, b")"].concat();
                let count = n.to_string();
                // A class not declared abstract contains them; an enum, or an abstract class
                // left a trait's private one, must implement them.
                let text = match (c.kin.kind, c.kin.is_abstract) {
                    (ClassKind::Class, false) => [
                        &b"Class "[..], &c.name, b" contains ", count.as_bytes(), b" abstract method", s,
                        b" and must therefore be declared abstract or implement the remaining method", s, &list,
                    ]
                    .concat(),
                    (kind, _) => {
                        let kind: &[u8] = if kind == ClassKind::Enum { b"Enum " } else { b"Class " };
                        [kind, &c.name, b" must implement ", count.as_bytes(), b" abstract method", s, &list].concat()
                    }
                };
                self.say_left(text);
            }
            return rejected(class_line);
        }
        let (ctor, dtor) = match parent {
            Some(j) => {
                let p = self.cls(j);
                let out = |at: Option<MethodRef>| at.map(|at| exported_ref(at, base_of(j)));
                (c.ctor.or(out(p.ctor)), c.dtor.or(out(p.dtor)))
            }
            None => (c.ctor, c.dtor),
        };
        let dynamic = c.dynamic || parent.is_some_and(|j| self.cls(j).dynamic);
        let c = &mut self.classes[i];
        (c.props, c.info, c.defaults, c.table) = (props, info, defaults, table);
        (c.ctor, c.dtor, c.dynamic) = (ctor, dtor, dynamic);
        c.kin.interfaces = interfaces;
        c.kin.said = said;
        Ok(())
    }

    /// PHP's checks of class `i` against those of PHP's own interfaces among its `interfaces`, in
    /// their order: a class that is `Traversable` must be an `Iterator` or an
    /// `IteratorAggregate`, and not both; each method of theirs it has is public, not static and
    /// fits, and declares theirs return type or `#[\ReturnTypeWillChange]`; each it does not have
    /// is left in its `table`, abstract. A method of its own that declares a return type and is
    /// none of theirs whp does not run yet. What PHP deprecates on the way it gives back, in
    /// order.
    fn own_checks(
        &self,
        i: usize,
        interfaces: &[Named],
        table: &mut Vec<MethodEntry>,
    ) -> Result<Vec<Said>, (&'static str, u32)> {
        let mut said = Vec::new();
        let c = &self.classes[i];
        let class_line = self.class_lines[i].class;
        let has = |k: &[u8]| interfaces.iter().any(|(have, _)| **have == *k);
        if c.kin.kind == ClassKind::Class {
            let (iterator, aggregate) = (has(b"iterator"), has(b"iteratoraggregate"));
            if (iterator && aggregate)
                || (!c.kin.is_abstract && has(b"traversable") && !iterator && !aggregate)
            {
                return Err((REJECTED, class_line));
            }
        }
        // An enum that is `Traversable` is an `Iterator` or an `IteratorAggregate`; PHP names no
        // file where it says so.
        if c.kin.kind == ClassKind::Enum
            && has(b"traversable")
            && !has(b"iterator")
            && !has(b"iteratoraggregate")
        {
            self.say(
                [
                    &b"Enum "[..], &c.name,
                    b" must implement interface Traversable as part of either Iterator or IteratorAggregate",
                ]
                .concat(),
            );
            return Err((REJECTED, 0));
        }
        let line_of =
            |at: MethodRef| self.class_lines[at.class as usize].methods[at.method as usize];
        for (key, _) in interfaces {
            let Some(o) = crate::interfaces::own_at(key) else {
                continue;
            };
            for (n, theirs) in OWN[o].methods.iter().enumerate() {
                match table.iter().position(|m| *m.key == *theirs.key) {
                    // One a throwable of PHP's gives was checked as PHP declared it.
                    Some(at) if table[at].is_abstract || table[at].at.class >= HOST_CLASS => {}
                    Some(at) => {
                        let mine = &table[at];
                        let f =
                            &self.classes[mine.at.class as usize].methods[mine.at.method as usize];
                        let line = line_of(mine.at);
                        // PHP's interfaces' parameters are all `mixed`.
                        let narrowed = f
                            .types
                            .iter()
                            .take(theirs.params)
                            .any(|t| t.as_ref().is_some_and(|t| !t.has(crate::types::MIXED)));
                        if mine.is_static
                            || mine.vis != Visibility::Public
                            || f.params.len() < theirs.params
                            || f.required > theirs.params
                            || f.by_ref.iter().take(theirs.params).any(|&r| r)
                            || narrowed
                        {
                            return Err((REJECTED, line));
                        }
                        let declared = f.ret.is_some()
                            && !crate::interfaces::fits_own_return(theirs.key, f.returns);
                        if f.returns == Returns::Untyped || declared {
                            // A type whp does not read it cannot weigh against theirs.
                            let own = match &f.ret {
                                None => Vec::new(),
                                Some(_) if f.returns == Returns::Untyped => {
                                    return Err((DEPRECATED, line));
                                }
                                Some(t) => [&b": "[..], &t.shown()].concat(),
                            };
                            // A parent on the page that takes the interface was checked as it was
                            // linked.
                            let owner = &self.classes[mine.at.class as usize];
                            if mine.at.class as usize != i
                                && owner.kin.interfaces.iter().any(|(k, _)| **k == **key)
                            {
                                continue;
                            }
                            let text = [
                                &b"Return type of "[..],
                                &owner.name,
                                b"::",
                                &f.name,
                                b"()",
                                &own,
                                b" should either be compatible with ",
                                OWN[o].name,
                                b"::",
                                theirs.name,
                                b"(): ",
                                crate::interfaces::returns_shown(theirs.returns),
                                b", or the #[\\ReturnTypeWillChange] attribute should be used to \
                                  temporarily suppress the notice",
                            ]
                            .concat();
                            said.push(Said {
                                level: E_DEPRECATED,
                                text: text.into(),
                                line,
                            });
                        }
                    }
                    None => table.push(MethodEntry {
                        key: theirs.key.into(),
                        name: theirs.name.into(),
                        vis: Visibility::Public,
                        owner: OWN[o].key.into(),
                        root: OWN[o].key.into(),
                        is_static: false,
                        is_abstract: true,
                        is_final: false,
                        at: MethodRef {
                            class: OWN_CLASS,
                            method: (o * 8 + n) as u32,
                        },
                    }),
                }
            }
        }
        let own_method = |key: &[u8]| {
            interfaces.iter().any(|(k, _)| {
                crate::interfaces::own(k).is_some_and(|o| o.methods.iter().any(|m| *m.key == *key))
            })
        };
        if c.kin.kind == ClassKind::Trait {
            return Ok(said);
        }
        for f in &c.methods {
            let typed = !matches!(f.returns, Returns::Untyped | Returns::WillChange);
            if typed && f.ret.is_none() && !own_method(&f.key) {
                return Err(("a method's declared return type", f.line));
            }
        }
        Ok(said)
    }

    /// The class at place `j`: one of the page's, or, from [`HOST_CLASS`] on, a plugin's class or
    /// one of PHP's throwables.
    fn cls(&self, j: usize) -> &Class {
        match j >= HOST_CLASS as usize {
            true => outer_class(j),
            false => &self.classes[j],
        }
    }

    /// The method a class's table names, on the page, among a host's plugin classes or among
    /// PHP's throwables.
    fn method_of(&self, at: MethodRef) -> &Function {
        &self.cls(at.class as usize).methods[at.method as usize]
    }

    /// The lowercased names of the classes the class at place `j` is of, linked: itself, its
    /// interfaces and its parents'; none where one of them is not known.
    fn ancestors_at(&self, j: usize, state: &[Linking]) -> Option<Vec<Box<[u8]>>> {
        if j >= HOST_CLASS as usize {
            let mut up = Vec::new();
            let mut at = Some(outer_class(j));
            while let Some(c) = at {
                up.push(c.key.clone());
                up.extend(c.kin.interfaces.iter().map(|(k, _)| k.clone()));
                at = c
                    .parent
                    .as_ref()
                    .and_then(|p| outer_at(&p.key))
                    .map(outer_class);
            }
            return Some(up);
        }
        if state[j] != Linking::Done {
            return None;
        }
        let c = &self.classes[j];
        let mut up: Vec<Box<[u8]>> = vec![c.key.clone()];
        up.extend(c.kin.interfaces.iter().map(|(k, _)| k.clone()));
        match &c.parent {
            None => {}
            Some(p) if *p.key == *b"stdclass" => up.push(p.key.clone()),
            Some(p) => {
                let at = match p.on_page {
                    Some(at) => at as usize,
                    None => outer_at(&p.key)?,
                };
                up.extend(self.ancestors_at(at, state)?);
            }
        }
        Some(up)
    }

    /// Whether the class lowercased `a` is the class or interface lowercased `b` or is of it, the
    /// class being linked (lowercased `this`) being of those `up` names, all of them where
    /// `known`; none where `a` is not known.
    fn key_is_a(
        &self,
        a: &[u8],
        b: &[u8],
        (this, up, known): (&[u8], &[Box<[u8]>], bool),
        state: &[Linking],
    ) -> Option<bool> {
        if a == b {
            return Some(true);
        }
        let ups: Vec<Box<[u8]>> = if a == this {
            if !known {
                return None;
            }
            up.to_vec()
        } else if let Ok(Some(j)) = self.on_page(a) {
            self.ancestors_at(j, state)?
        } else if let Some(k) = outer_at(a) {
            self.ancestors_at(k, state)?
        } else if a == b"stdclass" {
            vec![a.into()]
        } else {
            let o = crate::interfaces::own(a)?;
            let mut up: Vec<Box<[u8]>> = vec![o.key.into()];
            up.extend(o.extends.iter().map(|&k| k.into()));
            up
        };
        Some(ups.iter().any(|k| **k == *b))
    }

    /// The static property `name` of class `i` or of the nearest of its parents the page declares
    /// that declares it: the class's place, and the property's among its own.
    fn static_in_line(&self, i: usize, name: &[u8]) -> Option<(usize, usize)> {
        let mut at = Some(i).filter(|&k| k < HOST_CLASS as usize);
        while let Some(k) = at {
            let c = &self.classes[k];
            if let Some(n) = c.statics.iter().position(|s| *s.name == *name) {
                return Some((k, n));
            }
            at = c
                .parent
                .as_ref()
                .and_then(|p| p.on_page)
                .map(|p| p as usize);
        }
        None
    }

    /// The constant `name` of class `i` or of the nearest of its parents the page declares that
    /// declares it.
    fn const_in_line(&self, i: usize, name: &[u8]) -> Option<&ClassConst> {
        let mut at = Some(i).filter(|&k| k < HOST_CLASS as usize);
        while let Some(k) = at {
            let c = &self.classes[k];
            if let Some(found) = c.consts.iter().find(|s| *s.name == *name) {
                return Some(found);
            }
            at = c
                .parent
                .as_ref()
                .and_then(|p| p.on_page)
                .map(|p| p as usize);
        }
        None
    }

    /// The class that declares the constant `name` class `i`, linked, has: itself, a parent the
    /// page declares (a private one not inherited), or an interface of its.
    fn const_from(&self, i: usize, name: &[u8]) -> Option<usize> {
        if i >= HOST_CLASS as usize {
            return None;
        }
        let c = &self.classes[i];
        let mut at = Some(i);
        while let Some(k) = at {
            if let Some(found) = self.classes[k].consts.iter().find(|s| *s.name == *name) {
                return (k == i || found.vis != Visibility::Private).then_some(k);
            }
            at = self.classes[k]
                .parent
                .as_ref()
                .and_then(|p| p.on_page)
                .map(|p| p as usize);
        }
        c.kin.interfaces.iter().find_map(|(k, _)| {
            let j = self.on_page(k).ok().flatten()?;
            self.classes[j]
                .consts
                .iter()
                .any(|s| *s.name == *name)
                .then_some(j)
        })
    }

    /// A property's default as a literal or an array of them, with `C::class` and `self::class`
    /// read as the names they give.
    fn fold(&mut self, e: &Emitter, x: &Expr<'_>) -> Option<Konst> {
        if let Expr::ClassName(c, _) = x {
            return match self.cexpr(e, x, 0) {
                Ok(CExpr::Lit(l)) if matches!(c, ClassRef::Named(_) | ClassRef::SelfClass) => {
                    Some(Konst::Lit(l))
                }
                _ => None,
            };
        }
        if let Expr::Array(items, _, _) = x {
            let mut out = Vec::new();
            for item in items {
                if item.by_ref.is_some() {
                    return None;
                }
                let key = match &item.key {
                    None => None,
                    Some(k) => match self.fold(e, k)? {
                        Konst::Lit(l) => Some(l),
                        _ => return None,
                    },
                };
                out.push((key, self.fold(e, &item.value)?));
            }
            return Some(Konst::Array(out));
        }
        konst(x)
    }

    /// A constant expression, in the class `e` names: what PHP rejects in one is refused as it
    /// rejects the class.
    fn cexpr(&mut self, e: &Emitter, x: &Expr<'_>, depth: u32) -> Result<CExpr, Refusal> {
        let mut at = Emitter::default();
        at.at_line(e.line);
        if depth > CONST_DEPTH {
            return self.refuse(&at, "a constant expression nested deeper than whp computes");
        }
        let d = depth + 1;
        let sub = |this: &mut Self, x: &Expr<'_>| this.cexpr(e, x, d).map(Box::new);
        Ok(match x {
            Expr::Null => CExpr::Lit(Lit::Null),
            Expr::Bool(b) => CExpr::Lit(Lit::Bool(*b)),
            Expr::Int(i) => CExpr::Lit(Lit::Int(*i)),
            Expr::Float(f) => CExpr::Lit(Lit::Float(f.to_bits())),
            Expr::Str(s) => CExpr::Lit(Lit::Str(s.as_slice().into())),
            Expr::Interp(parts, _) if parts.iter().all(|p| matches!(p, Part::Text(_))) => {
                let mut s = Vec::new();
                for p in parts {
                    if let Part::Text(t) = p {
                        s.extend_from_slice(t);
                    }
                }
                CExpr::Lit(Lit::Str(s.into()))
            }
            Expr::Dir => CExpr::Lit(Lit::Str(self.dir.as_slice().into())),
            Expr::File => CExpr::Lit(Lit::Str(self.path.as_slice().into())),
            Expr::Line(n) => CExpr::Lit(Lit::Int(*n as i64)),
            Expr::Magic(m, _) => CExpr::Lit(Lit::Str(self.magic(e, *m).into())),
            Expr::ConstName { name, form, line } => {
                at.at_line(*line);
                if let Some(offset) = self.halt_read(name, *form) {
                    return Ok(CExpr::Lit(Lit::Int(offset)));
                }
                match self.constant_ref(name, *form) {
                    Ok(c) => CExpr::Global(c, *line),
                    Err(what) => return self.refuse(&at, what),
                }
            }
            Expr::Refused { what, line } => {
                at.at_line(*line);
                return self.refuse(&at, *what);
            }
            Expr::Unary(UnOp::Silence, ..) => return self.refuse(&at, REJECTED),
            Expr::Unary(op, a, _) => CExpr::Unary(*op, sub(self, a)?),
            Expr::Bin(BinOp::Concat, a, b, line) if nan_folded(a, b) => {
                at.at_line(*line);
                return self.refuse(&at, NAN_FOLDED);
            }
            Expr::Bin(op, a, b, _) => CExpr::Bin(*op, sub(self, a)?, sub(self, b)?),
            Expr::Coalesce(a, b) => CExpr::Coalesce(sub(self, a)?, sub(self, b)?),
            Expr::Dim(a, Some(b), _) => CExpr::Dim(sub(self, a)?, sub(self, b)?),
            Expr::Ternary(c, t, o) => CExpr::Ternary(
                sub(self, c)?,
                match t {
                    Some(t) => Some(sub(self, t)?),
                    None => None,
                },
                sub(self, o)?,
            ),
            Expr::Array(items, _, _) => {
                let mut out = Vec::new();
                for item in items {
                    if item.by_ref.is_some() {
                        return self.refuse(&at, REJECTED);
                    }
                    let key = match &item.key {
                        Some(k) => Some(self.cexpr(e, k, d)?),
                        None => None,
                    };
                    out.push((key, self.cexpr(e, &item.value, d)?));
                }
                CExpr::Array(out)
            }
            Expr::ClassName(c, line) => {
                at.at_line(*line);
                CExpr::Lit(Lit::Str(match c {
                    ClassRef::Named(n) => (*n).into(),
                    ClassRef::SelfClass => match &e.class_name {
                        Some(n) => n.clone(),
                        None => return self.refuse(&at, REJECTED),
                    },
                    ClassRef::Parent => match &e.parent_name {
                        Some(n) => n.clone(),
                        None => return self.refuse(&at, REJECTED),
                    },
                    _ => return self.refuse(&at, REJECTED),
                }))
            }
            Expr::ClassConst {
                class,
                name: MemberName::Named(name),
                line,
                ..
            } => {
                at.at_line(*line);
                let (class, parent) = match class {
                    ClassRef::Named(n) => (n.to_ascii_lowercase().into(), false),
                    ClassRef::SelfClass | ClassRef::Parent => match &e.class {
                        Some(k) if *class == ClassRef::SelfClass => (k.clone(), false),
                        Some(k) if e.parent_name.is_some() => (k.clone(), true),
                        _ => return self.refuse(&at, REJECTED),
                    },
                    _ => return self.refuse(&at, REJECTED),
                };
                CExpr::Const {
                    class,
                    parent,
                    name: (*name).into(),
                    line: *line,
                }
            }
            // An enum case's `->name` or `->value`, or `?->`.
            Expr::Prop {
                base,
                name: MemberName::Named(name),
                nullsafe,
                line,
            } => CExpr::Prop {
                base: sub(self, base)?,
                name: (*name).into(),
                nullsafe: *nullsafe,
                line: *line,
            },
            _ => return self.refuse(&at, REJECTED),
        })
    }

    /// Compiles function `f`, declared in the current namespace under its full name: with its
    /// page where `hoisted`, else when its statement runs.
    fn function(&mut self, f: &crate::parse::Function<'_>, hoisted: bool) -> Result<(), Refusal> {
        let name = self.in_namespace(f.name);
        let mut e = Emitter {
            line: f.line,
            returns_ref: f.by_ref.is_some(),
            in_function: true,
            func: Some(name.clone().into()),
            ret: f
                .returns
                .as_ref()
                .and_then(|t| crate::types::declared(t, false, Default::default()).ok()),
            ..Default::default()
        };
        if let Some((what, line)) = f.refused {
            e.at_line(line);
            return self.refuse(&e, what);
        }
        if let (Some(_), Some(t)) = (f.by_ref, &f.returns) {
            e.at_line(t.line);
            return self.refuse(&e, "a typed return by reference");
        }
        let key: Box<[u8]> = name.to_ascii_lowercase().into();
        // No namespace may declare an `assert()`, whose calls PHP compiles as its own.
        if f.name.eq_ignore_ascii_case(b"assert") {
            e.at_line(f.line);
            return self.refuse(
                &e,
                "the fatal error PHP raises there: Defining a custom assert() function is not \
                 allowed, as the function has special semantics",
            );
        }
        // One declared when its statement runs is refused there, if it runs.
        if hoisted && builtins::php_has(&key) {
            return self.refuse(&e, builtins::declares_php_s(&key, f.name));
        }
        let params: Vec<&Param<'_>> = f.params.iter().collect();
        let mut func = self.routine(&mut e, &name, &params, &[], &f.body, f.end)?;
        if hoisted && self.functions.iter().any(|g| g.hoisted && g.key == key) {
            e.at_line(f.line);
            return self.refuse(&e, "a function declared twice");
        }
        func.line = f.line;
        func.hoisted = hoisted;
        self.functions.push(func);
        Ok(())
    }

    /// The full name of `name` declared in the current namespace, as its block writes it.
    fn in_namespace(&self, name: &[u8]) -> Vec<u8> {
        if self.ns.is_empty() {
            name.to_vec()
        } else {
            [&self.ns[..], b"\\", name].concat()
        }
    }

    /// The constant `name` names, written as `form` in the current namespace: its full name, and
    /// for an unqualified name in a namespace the global name besides. A global name of a
    /// constant PHP has that whp refuses wherever it is read is refused here.
    fn constant_ref(&self, name: &[u8], form: Form) -> Result<ConstRef, String> {
        let full = match form {
            Form::Fully => name.to_vec(),
            _ => self.in_namespace(name),
        };
        if !full.contains(&b'\\')
            && let Some(why) = builtins::php_refuses(&full)
        {
            return Err(why);
        }
        Ok(ConstRef {
            key: const_key(&full).into(),
            global: (form == Form::Unqualified && !self.ns.is_empty()).then(|| name.into()),
            spelled: full.into(),
        })
    }

    /// `__COMPILER_HALT_OFFSET__`'s value where `name`, written as `form`, reads it in a page that
    /// halts: unqualified or from the root, in any namespace.
    fn halt_read(&self, name: &[u8], form: Form) -> Option<i64> {
        let offset = HALT.with(|h| h.get())?;
        (name == b"__COMPILER_HALT_OFFSET__" && matches!(form, Form::Fully | Form::Unqualified))
            .then_some(offset)
    }

    /// The instruction that pushes the constant `name` names, written as `form`.
    fn constant_op(&mut self, name: &[u8], form: Form) -> Result<Op, String> {
        if let Some(offset) = self.halt_read(name, form) {
            return Ok(Op::Lit(self.lit(Lit::Int(offset))));
        }
        let c = self.constant_ref(name, form)?;
        let key = self.name(&c.key);
        let spelled = self.name(&c.spelled);
        Ok(match c.global {
            Some(g) => Op::ConstOrGlobal {
                key,
                global: self.name(&g),
                spelled,
            },
            None => Op::Const { key, spelled },
        })
    }

    /// `const A = value, …;` in the current namespace: each declared in turn, its value computed
    /// first, as PHP declares it when the statement runs.
    fn const_statement(
        &mut self,
        e: &mut Emitter,
        items: &[(&[u8], Expr<'_>, u32)],
    ) -> Result<(), Refusal> {
        for (name, value, line) in items {
            e.at_line(*line);
            if [&b"true"[..], b"false", b"null"]
                .iter()
                .any(|n| name.eq_ignore_ascii_case(n))
            {
                return self.refuse(e, "a constant named true, false or null, which PHP rejects");
            }
            if matches!(value, Expr::New { .. }) {
                return self.refuse(e, CONST_OBJECT);
            }
            if !const_expr(value) {
                return self.refuse(e, "a constant's value that is not a constant expression");
            }
            if let Some(l) = object_cast_in(value) {
                e.at_line(l);
                return self.refuse(e, OBJECT_IN_CONSTANT);
            }
            self.expr(e, value)?;
            let full = self.in_namespace(name);
            let key = self.name(&const_key(&full));
            e.at_line(*line);
            e.emit(Op::DeclareConst(key));
        }
        Ok(())
    }

    /// What a magic constant gives in the body `e` compiles: `__NAMESPACE__` the current
    /// namespace.
    fn magic(&self, e: &Emitter, m: crate::lex::Magic) -> Vec<u8> {
        match m {
            crate::lex::Magic::Namespace => self.ns.clone(),
            _ => magic(e, m),
        }
    }

    /// The default of parameter `p`, the `n`th, the variable `idx`: computed where its argument
    /// was not given.
    fn param_default(
        &mut self,
        e: &mut Emitter,
        p: &Param<'_>,
        n: usize,
        idx: u32,
    ) -> Result<(), Refusal> {
        let Some(d) = &p.default else {
            return Ok(());
        };
        let jump = e.emit(Op::JumpIfBound(idx, 0));
        self.expr(e, d)?;
        e.emit(Op::Store(idx));
        e.emit(Op::Pop);
        // A default naming a constant is converted to its type as the call takes it.
        if p.ty.is_some() {
            let at = e.line;
            e.at_line(p.line);
            e.emit(Op::CheckParam(n as u32));
            e.at_line(at);
        }
        let here = e.here();
        e.patch(jump, here);
        Ok(())
    }

    /// The body of a function or a method named `name`: its parameters bound, each default
    /// computed where its argument was not given, the parameters `promoted` written to the
    /// object's properties of their names, then its statements.
    fn routine(
        &mut self,
        e: &mut Emitter,
        name: &[u8],
        given: &[&Param<'_>],
        promoted: &[&[u8]],
        body: &[Stmt<'_>],
        end: u32,
    ) -> Result<Function, Refusal> {
        if crate::tree::yields(body) {
            // A generator's declared return type names what the call gives, a Generator, and
            // its returns give `getReturn()` a value of any type.
            if let Some(t) = &e.ret {
                let fits = t.has(crate::types::OBJECT)
                    || t.has(crate::types::MIXED)
                    || t.classes
                        .iter()
                        .any(|(_, k)| matches!(&**k, b"generator" | b"iterator" | b"traversable"));
                if !fits || !t.groups.is_empty() {
                    return self.refuse(e, GENERATOR_TYPE);
                }
            }
            e.generator = true;
            e.yields_ref = e.returns_ref;
            e.returns_ref = false;
        }
        let mut params = Vec::new();
        let mut required = 0;
        let scope = crate::types::Scope {
            class: e.class_name.as_deref(),
            parent: e.parent_name.as_deref(),
            prop: false,
        };
        let mut types = param_types(given, scope);
        // PHP says what it deprecates in the signature as it compiles it, once: a trait's method
        // where the trait is compiled, not in each class that takes it. A closure is shown by
        // its own name, which names where it is.
        if e.trait_name.is_none() || e.closure {
            let shown = match &e.class_name {
                Some(c) if !e.closure => [&c[..], b"::", name].concat(),
                _ => name.to_vec(),
            };
            signature_says(&shown, given, &types);
        }
        let last_required = last_required(given);
        for (n, p) in given.iter().enumerate() {
            if SUPERGLOBALS.contains(&p.name) {
                return self.refuse(e, "a superglobal as a parameter, which PHP rejects");
            }
            let idx = self.var(e, p.name)?;
            if params.contains(&idx) {
                return self.refuse(e, "a parameter named twice");
            }
            params.push(idx);
            if p.variadic {
                if p.default.is_some() {
                    return self.refuse(e, crate::types::VARIADIC_DEFAULT);
                }
                if n + 1 < given.len() {
                    return self.refuse(e, crate::types::VARIADIC_NOT_LAST);
                }
                continue;
            }
            match &p.default {
                Some(d) if !constant(d) && !new_default(d) => {
                    return self.refuse(e, "a parameter default that is not a constant expression");
                }
                Some(d) if object_cast_in(d).is_some() => {
                    e.at_line(object_cast_in(d).unwrap_or(e.line));
                    return self.refuse(e, OBJECT_IN_CONSTANT);
                }
                Some(_) if implicitly_nullable(p, types[n].as_ref()) => {
                    // PHP takes null where its type holds none.
                    if let Some(t) = &mut types[n] {
                        t.kinds |= crate::types::NULL;
                    }
                    self.param_default(e, p, n, idx)?;
                }
                // PHP takes one before a required parameter as required: its default is never
                // taken.
                Some(_) if last_required.is_some_and(|r| r > n) => {}
                Some(_) => self.param_default(e, p, n, idx)?,
                None => required = n + 1,
            }
        }
        for p in promoted {
            let idx = self.name(p);
            e.emit(Op::Promote(idx));
        }
        // A generator's call takes its arguments and their defaults, then gives the generator,
        // which runs its body from here.
        if e.generator {
            e.emit(Op::Generate);
        }
        let names: Vec<&[u8]> = given.iter().map(|p| p.name).collect();
        let marks = crate::opcache::body_marks(body, &names, true, &self.plain);
        e.news = marks.news;
        e.folds = marks.folds;
        for s in body {
            self.stmt(e, s)?;
        }
        if e.generator {
            let null = self.lit(Lit::Null);
            e.emit(Op::Lit(null));
            e.emit(Op::Return);
        } else if e.returns_ref {
            // Running off the end of a function that returns by reference returns null, which
            // PHP notices at its closing brace.
            let null = self.lit(Lit::Null);
            e.emit(Op::Lit(null));
            e.at_line(end);
            e.emit(Op::ReturnTemp);
        } else {
            let null = self.lit(Lit::Null);
            e.emit(Op::Lit(null));
            if !matches!(e.returns, Returns::Untyped | Returns::WillChange) {
                e.at_line(end);
            }
            self.check_return(e);
            // Running off the end of a function typed other than `void` throws there.
            match &e.ret {
                Some(t) if t.has(crate::types::NEVER) => {
                    e.at_line(end);
                    e.emit(Op::OffTheEnd(true));
                }
                Some(t) if !t.has(crate::types::VOID) => {
                    e.at_line(end);
                    e.emit(Op::OffTheEnd(false));
                }
                _ => {}
            }
            e.emit(Op::Return);
        }
        let mut named: Vec<&[u8]> = Vec::new();
        for p in given {
            name_var(p.name, &mut named);
        }
        named_vars(body, &mut named);
        if let Some(line) = take_unworked() {
            return Err(Refusal::at(UNWORKED_CONDITION, line));
        }
        let mut code = std::mem::take(&mut e.code);
        code.vars = named.into_iter().map(|n| self.name(n)).collect();
        code.unnamed = marks.unnamed.into_iter().map(|n| self.name(n)).collect();
        Ok(Function {
            name: name.into(),
            key: name.to_ascii_lowercase().into(),
            line: e.line,
            hoisted: false,
            class: None,
            class_at: None,
            is_static: false,
            vis: Visibility::Public,
            params,
            lines: given.iter().map(|p| p.line).collect(),
            by_ref: given.iter().map(|p| p.by_ref.is_some()).collect(),
            required,
            variadic: given.last().is_some_and(|p| p.variadic),
            returns_ref: e.returns_ref,
            returns: e.returns,
            types,
            ret: e.ret.clone(),
            code,
            signed: None,
            closure: None,
            generator: e.generator,
            yields_ref: e.yields_ref,
        })
    }

    /// Before a return of the method `e` compiles: the value checked against its return type,
    /// where that is one whp checks.
    fn check_return(&mut self, e: &mut Emitter) {
        if e.ret.is_none()
            && matches!(
                e.returns,
                Returns::Bool | Returns::Int | Returns::Str | Returns::Iface(_)
            )
        {
            e.emit(Op::CheckReturn(e.returns));
        }
    }

    fn body(&mut self, e: &mut Emitter, stmts: &[Stmt<'_>]) -> Result<(), Refusal> {
        for s in stmts {
            self.stmt(e, s)?;
        }
        Ok(())
    }

    fn stmt(&mut self, e: &mut Emitter, s: &Stmt<'_>) -> Result<(), Refusal> {
        let top = e.top;
        match &s.kind {
            // A function at the page's top level was declared with its page; any other is
            // declared when its statement runs.
            StmtKind::Function(_) if top => return Ok(()),
            StmtKind::Function(f) => {
                e.at_line(s.line);
                let n = self.functions.len() as u32;
                self.function(f, false)?;
                e.emit(Op::DeclareFunction(n));
                return Ok(());
            }
            StmtKind::Namespace { name, .. } => {
                self.ns = name.unwrap_or_default().to_vec();
                return Ok(());
            }
            StmtKind::NamespaceEnd => {
                self.ns.clear();
                return Ok(());
            }
            // What it imports was read where it stands; the page keeps the full names.
            StmtKind::Use(_) => return Ok(()),
            StmtKind::Const(items) => return self.const_statement(e, items),
            _ => {}
        }
        e.top = top && matches!(s.kind, StmtKind::Block(_));
        let r = self.stmt_here(e, s);
        e.top = top;
        r
    }

    fn stmt_here(&mut self, e: &mut Emitter, s: &Stmt<'_>) -> Result<(), Refusal> {
        e.at_line(s.line);
        match &s.kind {
            // Only a top-level class that whp runs comes this far; it was declared with its page.
            StmtKind::Class(c) => {
                let at = std::ptr::from_ref(c) as usize;
                let n = match self.class_at.get(&at) {
                    Some(&n) => n,
                    None => {
                        self.class(c, false)?;
                        self.classes.len() as u32 - 1
                    }
                };
                e.at_line(c.keyword);
                e.emit(Op::DeclareClass(n));
            }
            StmtKind::Try {
                body,
                catches,
                finally,
            } => self.try_stmt(e, body, catches, finally.as_deref())?,
            StmtKind::Html(text) => {
                let l = self.lit(Lit::Str((*text).into()));
                e.emit(Op::Lit(l));
                e.emit(Op::Echo);
            }
            // A directive does nothing as it runs; a block's statements run.
            StmtKind::Declare { block, .. } => {
                if let Some(b) = block {
                    self.body(e, b)?;
                }
            }
            StmtKind::Echo(args) => {
                for a in args {
                    self.expr(e, a)?;
                    e.emit(Op::Echo);
                }
            }
            // A compound assignment whose value is not used keeps nothing but its place.
            StmtKind::Expr(Expr::AssignOp(op, place, value, line)) => {
                self.assign_op(e, *op, place, value, *line, false)?;
            }
            // A variable standing alone as a statement PHP never reads.
            StmtKind::Expr(Expr::Var(name, _)) if *name != b"this" => {}
            StmtKind::Expr(x) => {
                self.expr(e, x)?;
                e.emit(Op::Pop);
            }
            StmtKind::If { arms, otherwise } => {
                let mut ends = Vec::new();
                for (cond, body) in arms {
                    self.expr(e, cond)?;
                    let skip = e.emit(Op::JumpIfFalse(0));
                    self.body(e, body)?;
                    ends.push(e.emit(Op::Jump(0)));
                    let here = e.here();
                    e.patch(skip, here);
                }
                if let Some(body) = otherwise {
                    self.body(e, body)?;
                }
                let here = e.here();
                for j in ends {
                    e.patch(j, here);
                }
            }
            StmtKind::While { cond, body } => {
                let top = e.here();
                self.expr(e, cond)?;
                let exit = e.emit(Op::JumpIfFalse(0));
                e.loops.push(Loop {
                    kind: LoopKind::Plain,
                    breaks: vec![exit],
                    continues: Vec::new(),
                });
                let begins = e.here();
                self.body(e, body)?;
                let back = e.emit(Op::Jump(top));
                e.loop_back(back, begins);
                self.close_loop(e, top);
            }
            StmtKind::DoWhile { body, cond } => {
                let top = e.here();
                e.loops.push(Loop {
                    kind: LoopKind::Plain,
                    breaks: Vec::new(),
                    continues: Vec::new(),
                });
                self.body(e, body)?;
                let cont = e.here();
                self.expr(e, cond)?;
                e.emit(Op::JumpIfTrue(top));
                self.close_loop(e, cont);
            }
            StmtKind::For {
                init,
                cond,
                step,
                body,
            } => {
                for x in init {
                    self.expr(e, x)?;
                    e.emit(Op::Pop);
                }
                let top = e.here();
                let mut exit = None;
                for (n, x) in cond.iter().enumerate() {
                    self.expr(e, x)?;
                    if n + 1 < cond.len() {
                        e.emit(Op::Pop);
                    } else {
                        exit = Some(e.emit(Op::JumpIfFalse(0)));
                    }
                }
                e.loops.push(Loop {
                    kind: LoopKind::Plain,
                    breaks: exit.into_iter().collect(),
                    continues: Vec::new(),
                });
                let begins = e.here();
                self.body(e, body)?;
                let cont = e.here();
                for x in step {
                    self.expr(e, x)?;
                    e.emit(Op::Pop);
                }
                let back = e.emit(Op::Jump(top));
                e.loop_back(back, begins);
                self.close_loop(e, cont);
            }
            StmtKind::Foreach {
                subject,
                key,
                value,
                by_ref,
                body,
            } => {
                // A list with a place bound by reference walks by reference.
                let by_ref = by_ref.is_some()
                    || matches!(value, AsValue::List(pattern) if pattern.has_ref());
                match by_ref {
                    // A variable or an element is walked in its slot; anything else is a
                    // temporary the walk holds alone.
                    true if is_place(subject)
                        || (through_prop(subject) && place_rooted(e, subject)) =>
                    {
                        let place = self.path(e, subject, false)?;
                        e.at_line(s.line);
                        e.emit(Op::IterInitRef(Some(place)));
                    }
                    // What a function returns by reference is walked in its slot.
                    true => {
                        match subject {
                            Expr::Call {
                                name,
                                form,
                                args,
                                line,
                                ends,
                                callable,
                            } => {
                                self.call(e, name, *form, args, (*line, *ends, *callable), true)?;
                            }
                            Expr::CallValue { callee, args, line } => {
                                self.call_value(e, callee, args, *line, true)?;
                            }
                            _ => self.expr(e, subject)?,
                        }
                        e.at_line(s.line);
                        e.emit(Op::IterInitRef(None));
                    }
                    false => {
                        self.expr(e, subject)?;
                        e.emit(Op::IterInit);
                    }
                }
                // A key or a value written to a variable whose name is computed is written as a
                // list's places are, from a step that pushes them.
                let (key, named_key) = match key {
                    None => (None, None),
                    Some(AsValue::Var(k)) => (Some(self.var(e, k)?), None),
                    Some(AsValue::Named(x) | AsValue::Place(x)) => (None, Some(x)),
                    Some(AsValue::List(_)) => unreachable!("a key is never a list"),
                };
                let pushes_key = key.is_some() || named_key.is_some();
                let next = e.here();
                let iter = match value {
                    AsValue::Var(v) if named_key.is_none() => {
                        let value = self.var(e, v)?;
                        e.emit(Op::IterNext { key, value, end: 0 })
                    }
                    AsValue::Var(_) | AsValue::Named(_) | AsValue::Place(_) => {
                        let var;
                        let place = match value {
                            AsValue::Var(v) => {
                                var = Expr::Var(v, s.line);
                                &var
                            }
                            AsValue::Named(x) | AsValue::Place(x) => x,
                            AsValue::List(_) => unreachable!("a variable"),
                        };
                        let iter = e.emit(Op::IterList {
                            key: pushes_key,
                            end: 0,
                        });
                        if by_ref {
                            let to = self.path(e, place, false)?;
                            e.at_line(s.line);
                            e.emit(Op::ListBind(to));
                        } else {
                            self.put(e, place, s.line)?;
                        }
                        self.foreach_key(e, key, named_key, s.line)?;
                        iter
                    }
                    // The value is written to the list's places first, then the key.
                    AsValue::List(pattern) => {
                        let iter = e.emit(Op::IterList {
                            key: pushes_key,
                            end: 0,
                        });
                        if by_ref {
                            self.unpack_ref(e, pattern)?;
                            e.emit(Op::ListEnd { keep: false });
                        } else {
                            self.unpack(e, pattern)?;
                            e.emit(Op::Pop);
                        }
                        self.foreach_key(e, key, named_key, s.line)?;
                        iter
                    }
                };
                e.loops.push(Loop {
                    kind: LoopKind::Foreach,
                    breaks: vec![iter],
                    continues: Vec::new(),
                });
                self.body(e, body)?;
                e.emit(Op::Jump(next));
                // The loop's end pops its walk; a break lands there too.
                let lp = e.loops.pop().expect("the loop");
                let end = e.here();
                e.emit(Op::PopIter);
                for b in lp.breaks {
                    e.patch(b, end);
                }
                for c in lp.continues {
                    e.patch(c, next);
                }
            }
            StmtKind::Break(levels) => self.jump_out(e, *levels, true, 0)?,
            StmtKind::Continue(levels, at) => self.jump_out(e, *levels, false, *at)?,
            StmtKind::Return(..) if e.returns_ref && !e.tries.is_empty() => {
                return self.refuse(e, "a return by reference from inside a try statement");
            }
            StmtKind::Return(x, _) if e.returns_ref => match x {
                Some(x) if is_place(x) => {
                    let place = self.path(e, x, false)?;
                    e.at_line(s.line);
                    e.emit(Op::ReturnRef(place));
                }
                Some(Expr::Call {
                    name,
                    form,
                    args,
                    line,
                    ends,
                    callable,
                }) => {
                    self.call(e, name, *form, args, (*line, *ends, *callable), true)?;
                    e.at_line(s.line);
                    e.emit(Op::ReturnCall);
                }
                Some(Expr::CallValue { callee, args, line }) => {
                    self.call_value(e, callee, args, *line, true)?;
                    e.at_line(s.line);
                    e.emit(Op::ReturnCall);
                }
                // PHP returns the value, and notices.
                Some(x) if no_variable(x) => {
                    self.expr(e, x)?;
                    e.at_line(s.line);
                    e.emit(Op::ReturnTemp);
                }
                Some(x) => {
                    self.expr(e, x)?;
                    e.at_line(s.line);
                    e.emit(Op::Refuse(
                        "a property or a method's result returned by reference",
                    ));
                }
                None => {
                    let null = self.lit(Lit::Null);
                    e.emit(Op::Lit(null));
                    e.at_line(s.line);
                    e.emit(Op::ReturnTemp);
                }
            },
            StmtKind::Return(x, at) => {
                // PHP rejects a value returned from a void method, and a bare `return` from one
                // that declares any other type.
                let typed = !matches!(e.returns, Returns::Untyped | Returns::WillChange);
                if typed && !e.generator && x.is_some() == (e.returns == Returns::Void) {
                    return self.refuse(e, RETURN_REJECTED);
                }
                match x {
                    Some(x) => self.expr(e, x)?,
                    None => {
                        let null = self.lit(Lit::Null);
                        e.emit(Op::Lit(null));
                    }
                }
                // A generator's return is its value for `getReturn()`, of any type.
                if !e.generator {
                    self.check_return(e);
                }
                if !e.generator
                    && x.is_some()
                    && e.ret.as_ref().is_some_and(|t| !t.has(crate::types::VOID))
                {
                    // PHP names the line of the value returned, which whp reads where the value
                    // stands on one line.
                    e.at_line(if *at == 0 { s.line } else { *at });
                    e.emit(Op::Returned(*at == 0));
                }
                // A return passes every `finally` around it, innermost first.
                self.leave_tries(e, 0, true);
                e.emit(Op::Return);
            }
            StmtKind::Function(_)
            | StmtKind::Namespace { .. }
            | StmtKind::NamespaceEnd
            | StmtKind::Use(_)
            | StmtKind::Const(_) => {
                unreachable!("compiled by stmt")
            }
            StmtKind::Unset(places) => {
                for p in places {
                    if let Expr::Var(name, line) = p
                        && *name == GLOBALS
                    {
                        e.at_line(*line);
                        return self.refuse(e, GLOBALS_WRITTEN);
                    }
                    let place = self.path(e, p, false)?;
                    e.emit(Op::Unset(place));
                }
            }
            StmtKind::Block(b) => self.body(e, b)?,
            StmtKind::Static(decls) => {
                for (name, init) in decls {
                    e.at_line(s.line);
                    let var = self.var(e, name)?;
                    // PHP refuses the page before it runs.
                    if e.statics.contains(&var) {
                        return self.refuse(e, "a static variable declared twice");
                    }
                    e.statics.push(var);
                    let id = self.statics;
                    self.statics += 1;
                    let starts = match init.as_ref() {
                        None => Some(self.lit(Lit::Null)),
                        Some(Expr::Null) => Some(self.lit(Lit::Null)),
                        Some(Expr::Bool(b)) => Some(self.lit(Lit::Bool(*b))),
                        Some(Expr::Int(i)) => Some(self.lit(Lit::Int(*i))),
                        Some(Expr::Float(x)) => Some(self.lit(Lit::Float(x.to_bits()))),
                        Some(Expr::Str(s)) => Some(self.lit(Lit::Str(s.as_slice().into()))),
                        Some(_) => None,
                    };
                    e.static_ids.push((id, var, starts));
                    let top = !e.in_function;
                    let bind = e.emit(Op::StaticBind {
                        var,
                        id,
                        top,
                        end: 0,
                    });
                    match init {
                        Some(x) => self.expr(e, x)?,
                        None => {
                            let null = self.lit(Lit::Null);
                            e.emit(Op::Lit(null));
                        }
                    }
                    e.at_line(s.line);
                    e.emit(Op::StaticInit { var, id, top });
                    let here = e.here();
                    e.patch(bind, here);
                }
            }
            StmtKind::Global(names) => {
                for name in names {
                    match name {
                        Expr::Var(name, line) => {
                            e.at_line(*line);
                            let var = self.var(e, name)?;
                            e.emit(Op::GlobalBind(var));
                        }
                        Expr::VarVar(name, line) => {
                            self.expr(e, name)?;
                            e.at_line(*line);
                            e.emit(Op::GlobalNamed);
                        }
                        _ => unreachable!("global names a variable"),
                    }
                }
            }
            StmtKind::Switch { subject, cases } => {
                // The subject stays on the stack while the cases are compared with it in turn.
                self.expr(e, subject)?;
                let mut tests = Vec::new();
                for (cond, _) in cases {
                    if let Some(c) = cond {
                        e.emit(Op::Dup);
                        self.expr(e, c)?;
                        e.emit(Op::Bin(BinOp::Equal));
                        tests.push(Some(e.emit(Op::JumpIfTrue(0))));
                    } else {
                        tests.push(None);
                    }
                }
                let no_match = e.emit(Op::Jump(0));
                e.loops.push(Loop {
                    kind: LoopKind::Switch,
                    breaks: vec![no_match],
                    continues: Vec::new(),
                });
                for (n, (_, body)) in cases.iter().enumerate() {
                    let here = e.here();
                    match tests[n] {
                        Some(j) => e.patch(j, here),
                        None => {
                            let lp = e.loops.last_mut().expect("the switch");
                            lp.breaks.retain(|&b| b != no_match);
                            e.patch(no_match, here);
                        }
                    }
                    self.body(e, body)?;
                }
                let lp = e.loops.pop().expect("the switch");
                let end = e.here();
                e.emit(Op::Pop);
                for b in lp.breaks {
                    e.patch(b, end);
                }
            }
        }
        Ok(())
    }

    /// Closes the innermost loop: breaks land after it, continues at `cont`.
    fn close_loop(&mut self, e: &mut Emitter, cont: u32) {
        let lp = e.loops.pop().expect("the loop");
        let end = e.here();
        for b in lp.breaks {
            e.patch(b, end);
        }
        for c in lp.continues {
            e.patch(c, cont);
        }
    }

    /// A try statement: its body, then each catch tested in turn against the throwable caught,
    /// which a catch that takes none of them throws on, then its `finally`, which the body and
    /// each catch run as they end, and a throw from either runs on its way out.
    fn try_stmt(
        &mut self,
        e: &mut Emitter,
        body: &[Stmt<'_>],
        catches: &[crate::parse::Catch<'_>],
        finally: Option<&[Stmt<'_>]>,
    ) -> Result<(), Refusal> {
        let region = e.code.tries.len() as u32;
        let open = |k: LoopKind| e.loops.iter().filter(|l| l.kind == k).count() as u32;
        let (stack, walks) = (open(LoopKind::Switch), open(LoopKind::Foreach));
        e.code.tries.push(TryRegion {
            start: e.here(),
            stack,
            walks,
            ..TryRegion::default()
        });
        e.tries.push(TryCtx {
            region,
            loops: e.loops.len(),
            part: TryPart::Body,
            finally: finally.is_some(),
        });
        self.body(e, body)?;
        let mut ends = Vec::new();
        let mut fast = Vec::new();
        let run_finally = |e: &mut Emitter, fast: &mut Vec<usize>| {
            if finally.is_some() {
                fast.push(e.emit(Op::FastCall {
                    to: 0,
                    region,
                    value: false,
                }));
            }
        };
        run_finally(e, &mut fast);
        ends.push(e.emit(Op::Jump(0)));
        if !catches.is_empty() {
            e.code.tries[region as usize].catches = Some(e.here());
            e.tries.last_mut().expect("the try").part = TryPart::Catch;
            let mut next: Option<usize> = None;
            for c in catches {
                if let Some(j) = next {
                    let here = e.here();
                    e.patch(j, here);
                }
                e.at_line(c.line);
                let mut tests = Vec::new();
                for t in &c.types {
                    let key = t.strip_prefix(b"\\").unwrap_or(t).to_ascii_lowercase();
                    let class = self.name(&key);
                    tests.push(e.emit(Op::Catch { class, to: 0 }));
                }
                next = Some(e.emit(Op::Jump(0)));
                let here = e.here();
                for t in tests {
                    e.patch(t, here);
                }
                e.emit(Op::Caught);
                match c.var {
                    // A superglobal is the request's variable, written as `$GLOBALS[name]`
                    // writes it.
                    Some(v) if SUPERGLOBALS.contains(&v) => {
                        let place = crate::tree::superglobal(v, c.line);
                        self.put(e, &place, c.line)?;
                    }
                    Some(v) => {
                        let var = self.var(e, v)?;
                        e.emit(Op::Store(var));
                        e.emit(Op::Pop);
                    }
                    None => {
                        e.emit(Op::Pop);
                    }
                }
                self.body(e, &c.body)?;
                run_finally(e, &mut fast);
                ends.push(e.emit(Op::Jump(0)));
            }
            let here = e.here();
            e.patch(next.expect("a catch"), here);
            e.emit(Op::Rethrow);
        }
        e.code.tries[region as usize].end = e.here();
        if let Some(fin) = finally {
            e.tries.last_mut().expect("the try").part = TryPart::Finally;
            let start = e.here();
            self.body(e, fin)?;
            let ret = e.emit(Op::FastRet(region));
            e.code.tries[region as usize].finally = Some((start, ret as u32));
            let (mine, others): (Vec<_>, Vec<_>) = std::mem::take(&mut e.fast_calls)
                .into_iter()
                .partition(|&(r, _)| r == region);
            e.fast_calls = others;
            for at in fast.into_iter().chain(mine.into_iter().map(|(_, at)| at)) {
                e.patch(at, start);
            }
        }
        e.tries.pop();
        let here = e.here();
        for j in ends {
            e.patch(j, here);
        }
        Ok(())
    }

    /// Leaves the loops from the `floor`th on and the try statements inside them, innermost
    /// first: a foreach's walk popped, a switch's subject popped, each `finally` passed run, and
    /// a `finally` left while it runs given up. Where `value`, a return's value lies on top of the
    /// stack, under it each switch's subject is popped, and every loop is left before the return
    /// lets go of the call's variables.
    fn leave_tries(&mut self, e: &mut Emitter, floor: usize, value: bool) {
        let tries: Vec<TryCtx> = e
            .tries
            .iter()
            .copied()
            .filter(|t| t.loops >= floor)
            .collect();
        let loop_floor = floor;
        let (mut ti, mut l) = (tries.len(), e.loops.len());
        let mut left: Vec<u32> = Vec::new();
        loop {
            if ti > 0 && tries[ti - 1].loops >= l {
                ti -= 1;
                let t = tries[ti];
                if t.part == TryPart::Finally {
                    let at = e.emit(Op::FastDiscard(t.region));
                    e.code.left.extend(left.iter().map(|&r| (at as u32, r)));
                } else if t.finally {
                    let at = e.emit(Op::FastCall {
                        to: 0,
                        region: t.region,
                        value,
                    });
                    e.code.left.extend(left.iter().map(|&r| (at as u32, r)));
                    e.fast_calls.push((t.region, at));
                }
                left.push(t.region);
            } else if l > loop_floor {
                l -= 1;
                let from = e.here();
                match e.loops[l].kind {
                    LoopKind::Foreach => {
                        e.emit(Op::PopIter);
                    }
                    LoopKind::Switch if value => {
                        e.emit(Op::Raise(1));
                        e.emit(Op::Pop);
                    }
                    LoopKind::Switch => {
                        e.emit(Op::Pop);
                    }
                    LoopKind::Plain => {}
                }
                for at in from..e.here() {
                    e.code.left.extend(left.iter().map(|&r| (at, r)));
                }
            } else {
                break;
            }
        }
    }

    /// `break n` or `continue n`, its keyword at `at` (a place in the page's source): the loops
    /// and try statements left are left, then the jump.
    fn jump_out(
        &mut self,
        e: &mut Emitter,
        levels: u32,
        is_break: bool,
        at: usize,
    ) -> Result<(), Refusal> {
        let n = levels as usize;
        if n > e.loops.len() {
            return self.refuse(e, "break or continue outside as many loops");
        }
        let target = e.loops.len() - n;
        let mut is_break = is_break;
        if !is_break && e.loops[target].kind == LoopKind::Switch {
            // PHP warns that it breaks out of the switch, and names a level outside it.
            let level = |word: &str, n: usize| match n {
                1 => format!("\"{word}\""),
                n => format!("\"{word} {n}\""),
            };
            let mut text = format!(
                "{} targeting switch is equivalent to {}",
                level("continue", n),
                level("break", n)
            );
            if target > 0 {
                text = format!("{text}. Did you mean to use {}?", level("continue", n + 1));
            }
            crate::said::note(
                When::Compiling,
                at,
                E_COMPILE_WARNING,
                text.into_bytes(),
                e.line,
            );
            is_break = true;
        }
        if e.tries
            .iter()
            .any(|t| t.loops > target && t.part == TryPart::Finally)
        {
            return self.refuse(
                e,
                "a break or continue out of a finally block, which PHP rejects",
            );
        }
        self.leave_tries(e, target + 1, false);
        let j = e.emit(Op::Jump(0));
        let lp = &mut e.loops[target];
        if is_break {
            lp.breaks.push(j)
        } else {
            lp.continues.push(j)
        };
        Ok(())
    }

    /// The keys of a place, pushed in order, and the path naming it. A place ending in `[]`
    /// appends, which only an assignment may do. `$GLOBALS[k]…` starts from the request's
    /// variable its first key names; `$$name…` from the variable its name, pushed first, names.
    fn path(
        &mut self,
        e: &mut Emitter,
        place: &Expr<'_>,
        append_ok: bool,
    ) -> Result<Path, Refusal> {
        let append = matches!(place, Expr::Dim(_, None, _));
        let read_keys = std::mem::take(&mut self.read_keys);
        let mut keys: Vec<Step<'_, '_>> = Vec::new();
        // The line of each step, from the outermost.
        let mut lines: Vec<u32> = Vec::new();
        let mut at = place;
        loop {
            match at {
                Expr::Var(name, line) => {
                    e.at_line(*line);
                    let globals = *name == GLOBALS && !keys.is_empty();
                    match keys.last() {
                        Some(Step::Key(None)) if globals => {
                            return self.refuse(e, GLOBALS_APPEND);
                        }
                        Some(Step::Prop(_)) if globals => {
                            return self.refuse(e, "a property of $GLOBALS");
                        }
                        _ => {}
                    }
                    let var = if globals {
                        0
                    } else if *name == b"this" && !keys.is_empty() {
                        self.this(e)?
                    } else {
                        self.var(e, name)?
                    };
                    self.key_vars = read_keys && !globals && *name != b"this";
                    let props = self.keys(e, &keys, append_ok)?;
                    // PHP takes each step on its own line, which may be another than the
                    // instruction's.
                    lines.reverse();
                    let steps = match globals || lines.is_empty() {
                        true => 0,
                        false => {
                            e.code.steps.push(lines);
                            e.code.steps.len() as u32
                        }
                    };
                    return Ok(Path {
                        var,
                        depth: keys.len() as u32,
                        append,
                        root: if globals { Root::Globals } else { Root::Var },
                        props,
                        steps,
                    });
                }
                Expr::VarVar(name, line) => {
                    // A variable naming it PHP reads once the keys are computed, and once the
                    // value assigned is where the assignment asks: a null stands in till then.
                    let plain = match &**name {
                        Expr::Var(n, _) if *n != b"this" && *n != GLOBALS => Some(*n),
                        _ => None,
                    };
                    let asked = std::mem::take(&mut self.name_late);
                    match plain {
                        Some(_) => {
                            let l = self.lit(Lit::Null);
                            e.emit(Op::Lit(l));
                        }
                        None => self.expr(e, name)?,
                    }
                    e.at_line(*line);
                    let props = self.keys(e, &keys, append_ok)?;
                    if props >> 31 != 0 {
                        return self.refuse(e, LONG_PLACE);
                    }
                    if let Some(n) = plain {
                        let v = self.var(e, n)?;
                        if asked {
                            self.late_name = Some(v);
                        } else {
                            e.emit(Op::Load(v));
                            e.emit(Op::Put((keys.len() - usize::from(append)) as u32));
                        }
                    }
                    return Ok(Path {
                        var: 0,
                        depth: keys.len() as u32 + 1,
                        append,
                        root: Root::Named,
                        props: props << 1,
                        steps: 0,
                    });
                }
                // The class, where a value names it, then the name, where one is computed.
                Expr::StaticProp { class, name, line } => {
                    e.at_line(*line);
                    let spec = self.class_spec(e, class)?;
                    if let ClassRef::Dynamic(c) = class {
                        self.expr(e, c)?;
                    }
                    let (var, named) = match name {
                        MemberName::Named(n) => (self.name(n), false),
                        MemberName::Dynamic(n) => {
                            self.expr(e, n)?;
                            (0, true)
                        }
                    };
                    e.at_line(*line);
                    let root = Root::Static { class: spec, named };
                    let lead = root.leading();
                    let props = self.keys(e, &keys, append_ok)?;
                    if lead > 0 && props >> (32 - lead) != 0 {
                        return self.refuse(e, LONG_PLACE);
                    }
                    return Ok(Path {
                        var,
                        depth: keys.len() as u32 + lead,
                        append,
                        root,
                        props: props << lead,
                        steps: 0,
                    });
                }
                Expr::Dim(base, key, line) => {
                    e.at_line(*line);
                    keys.push(Step::Key(key.as_deref()));
                    lines.push(*line);
                    at = base;
                }
                Expr::Prop {
                    base,
                    name,
                    nullsafe: false,
                    line,
                } => {
                    e.at_line(*line);
                    keys.push(Step::Prop(name));
                    lines.push(*line);
                    at = base;
                }
                _ => return self.refuse(e, "writing to this expression"),
            }
        }
    }

    /// The keys a place gathered from its outermost `[…]` or `->` inward, pushed innermost first;
    /// `[]` may end them where `append_ok`. Gives back which of those pushed are properties' names,
    /// by bit.
    fn keys(
        &mut self,
        e: &mut Emitter,
        keys: &[Step<'_, '_>],
        append_ok: bool,
    ) -> Result<u32, Refusal> {
        let mut props = 0u32;
        let late = std::mem::take(&mut self.late);
        let key_vars = std::mem::take(&mut self.key_vars);
        for (n, k) in keys.iter().rev().enumerate() {
            // The outermost key put in later, and a null in its stead until then.
            let later = late && n + 1 == keys.len();
            match k {
                Step::Key(Some(_)) if later => {
                    let l = self.lit(Lit::Null);
                    e.emit(Op::Lit(l));
                }
                Step::Key(Some(Expr::Var(name, line)))
                    if key_vars && *name != b"this" && *name != GLOBALS =>
                {
                    e.at_line(*line);
                    let var = self.var(e, name)?;
                    e.emit(Op::KeyVar(var, n as u32));
                }
                Step::Key(Some(k)) => self.expr(e, k)?,
                Step::Key(None) if n + 1 == keys.len() && append_ok => {}
                Step::Key(None) => return self.refuse(e, "[] outside an assignment"),
                Step::Prop(name) => {
                    if n >= 32 {
                        return self.refuse(e, LONG_PLACE);
                    }
                    props |= 1 << n;
                    if later {
                        let l = self.lit(Lit::Null);
                        e.emit(Op::Lit(l));
                    } else {
                        self.member(e, name)?;
                    }
                }
            }
        }
        Ok(props)
    }

    /// A property's name, pushed: as the page writes it, or computed.
    fn member(&mut self, e: &mut Emitter, name: &MemberName<'_>) -> Result<(), Refusal> {
        match name {
            MemberName::Named(n) => {
                let l = self.lit(Lit::Str((*n).into()));
                e.emit(Op::Lit(l));
                Ok(())
            }
            MemberName::Dynamic(x) => self.expr(e, x),
        }
    }

    /// `C::$name`, read: its class, where a value names it, then its name, where one is computed,
    /// then the read; quietly as `quiet` says (as `isset` and `empty` read it where true).
    fn static_prop(
        &mut self,
        e: &mut Emitter,
        class: &ClassRef<'_>,
        name: &MemberName<'_>,
        line: u32,
        quiet: Option<bool>,
    ) -> Result<(), Refusal> {
        e.at_line(line);
        let spec = self.class_spec(e, class)?;
        if let ClassRef::Dynamic(c) = class {
            self.expr(e, c)?;
        }
        let name = match name {
            MemberName::Named(n) => Some(self.name(n)),
            MemberName::Dynamic(n) => {
                self.expr(e, n)?;
                None
            }
        };
        e.at_line(line);
        e.emit(Op::StaticProp {
            class: spec,
            name,
            quiet: quiet.is_some(),
        });
        Ok(())
    }

    /// A place's keys, pushed in order, and the path naming it; `[]` may end it.
    fn place(&mut self, e: &mut Emitter, x: &Expr<'_>) -> Result<Path, Refusal> {
        self.path(e, x, true)
    }

    /// `place op= value`, a variable's or an element's; its result pushed when `keep`.
    fn assign_op(
        &mut self,
        e: &mut Emitter,
        op: BinOp,
        place: &Expr<'_>,
        value: &Expr<'_>,
        line: u32,
        keep: bool,
    ) -> Result<(), Refusal> {
        e.at_line(line);
        if let Expr::Var(name, _) = place {
            let var = self.var(e, name)?;
            self.expr(e, value)?;
            e.emit(Op::Compound { var, op, keep });
            return Ok(());
        }
        let place_x = place;
        self.name_late = true;
        self.read_keys = true;
        let path = self.place(e, place);
        self.name_late = false;
        let late_name = self.late_name.take();
        let place = path?;
        // A variable as the value PHP reads once it has reached the element, where the place
        // ends in one; before a property.
        let late = match value {
            Expr::Var(n, l)
                if *n != b"this" && *n != GLOBALS && matches!(place_x, Expr::Dim(..)) =>
            {
                e.at_line(*l);
                let v = self.var(e, n)?;
                e.emit(Op::LoadQuiet(v));
                Some(v)
            }
            _ => {
                self.expr(e, value)?;
                None
            }
        };
        self.name_put(e, late_name, place);
        e.at_line(line);
        e.emit(Op::CompoundDim {
            place,
            op,
            keep,
            late,
        });
        Ok(())
    }

    /// The variable naming a place's `$$name` root, read once the value assigned is computed and
    /// put in the stead of the null left for it ([`PageCompiler::name_late`]).
    fn name_put(&mut self, e: &mut Emitter, late_name: Option<u32>, place: Path) {
        if let Some(v) = late_name {
            e.emit(Op::Load(v));
            e.emit(Op::Put(place.keys() as u32));
        }
    }

    /// `place ??= value`: the place is read quietly, and only where it reads null is the value
    /// computed and written. An element's keys are computed once.
    fn assign_coalesce(
        &mut self,
        e: &mut Emitter,
        place: &Expr<'_>,
        value: &Expr<'_>,
        line: u32,
    ) -> Result<(), Refusal> {
        e.at_line(line);
        if let Expr::Var(name, l) = place {
            e.at_line(*l);
            let var = self.var(e, name)?;
            e.emit(Op::LoadQuiet(var));
            let done = e.emit(Op::JumpIfNotNullKeep(0));
            self.expr(e, value)?;
            e.emit(Op::Store(var));
            let here = e.here();
            e.patch(done, here);
            return Ok(());
        }
        let mut at = place;
        loop {
            match at {
                Expr::Dim(_, None, l) => {
                    e.at_line(*l);
                    return self.refuse(e, "[] read by ??=, which PHP refuses");
                }
                Expr::Dim(base, _, _) | Expr::Prop { base, .. } => at = base,
                _ => break,
            }
        }
        // Rooted at a variable, the keys that are variables are warned of as the read reaches
        // them, and read again, as the write reaches them, once the value is computed; a variable
        // as the value is read last.
        let keyed = plain_root(place);
        let mut keys: Vec<Option<&Expr<'_>>> = Vec::new();
        let mut at = place;
        loop {
            match at {
                Expr::Dim(base, k, _) => {
                    keys.push(k.as_deref());
                    at = base;
                }
                Expr::Prop { base, .. } => {
                    keys.push(None);
                    at = base;
                }
                _ => break,
            }
        }
        keys.reverse();
        let place_x = place;
        self.read_keys = keyed;
        let place = self.place(e, place_x)?;
        e.at_line(line);
        let peek = e.emit(Op::CoalesceDim { place, end: 0 });
        match value {
            Expr::Var(n, l) if keyed && *n != b"this" && *n != GLOBALS => {
                e.at_line(*l);
                let v = self.var(e, n)?;
                e.emit(Op::KeyVar(v, place.depth));
            }
            _ => self.expr(e, value)?,
        }
        if keyed {
            let n = keys.len();
            for (i, k) in keys.iter().enumerate() {
                if let Some(Expr::Var(name, l)) = k
                    && *name != b"this"
                    && *name != GLOBALS
                {
                    e.at_line(*l);
                    let v = self.var(e, name)?;
                    e.emit(Op::KeyVar(v, i as u32));
                    e.emit(Op::Put((n - i) as u32));
                }
            }
        }
        e.at_line(line);
        e.emit(Op::StoreDim(Path {
            append: false,
            ..place
        }));
        let here = e.here();
        e.patch(peek, here);
        Ok(())
    }

    /// `list = value`: the value computed once, then each place written in turn, its key and its
    /// own keys computed when its turn comes; the value is left on the stack. A list with a place
    /// bound by reference takes a place as its source, made for a write.
    fn destructure(
        &mut self,
        e: &mut Emitter,
        pattern: &Pattern<'_>,
        value: &Expr<'_>,
        line: u32,
    ) -> Result<(), Refusal> {
        e.at_line(line);
        if !pattern.has_ref() {
            self.expr(e, value)?;
            return self.unpack(e, pattern);
        }
        match value {
            x if is_globals(x) => self.refuse(e, GLOBALS_REFERENCE),
            x if is_place(x) || (through_prop(x) && place_rooted(e, x)) => {
                let source = self.path(e, x, false)?;
                e.at_line(line);
                e.emit(Op::ListSource(source));
                self.unpack_ref(e, pattern)?;
                e.at_line(line);
                e.emit(Op::ListEnd { keep: true });
                Ok(())
            }
            // A call that returns by reference is the list's source; any other's value PHP
            // destructures, each place bound by reference given a reference of its own with a
            // notice.
            Expr::Call { .. } | Expr::CallValue { .. }
                if pattern
                    .places
                    .iter()
                    .flatten()
                    .all(|p| matches!(p.target, Target::Place(_))) =>
            {
                match value {
                    Expr::Call {
                        name,
                        form,
                        args,
                        line: at,
                        ends,
                        callable,
                    } => {
                        self.call(e, name, *form, args, (*at, *ends, *callable), true)?;
                    }
                    Expr::CallValue {
                        callee,
                        args,
                        line: at,
                    } => {
                        self.call_value(e, callee, args, *at, true)?;
                    }
                    _ => unreachable!("a call"),
                }
                e.at_line(line);
                let by_value = e.emit(Op::ListOfCall(0));
                self.unpack_ref(e, pattern)?;
                e.at_line(line);
                e.emit(Op::ListEnd { keep: true });
                let done = e.emit(Op::Jump(0));
                let here = e.here();
                e.patch(by_value, here);
                self.unpack_temp(e, pattern)?;
                let here = e.here();
                e.patch(done, here);
                Ok(())
            }
            Expr::Call { .. } | Expr::CallValue { .. } => {
                self.expr(e, value)?;
                e.at_line(line);
                e.emit(Op::Refuse(
                    "a list holding a list bound by reference to a call's value, which PHP gives notices for",
                ));
                Ok(())
            }
            Expr::Refused { .. } | Expr::ConstName { .. } => self.expr(e, value),
            _ => self.refuse(
                e,
                "a list bound by reference to a value that is not a place, which PHP refuses",
            ),
        }
    }

    /// The places of a list with no list inside it read from the value on the stack, which stays
    /// there: each bound by reference to a reference of its own holding its element, or read by
    /// value.
    fn unpack_temp(&mut self, e: &mut Emitter, pattern: &Pattern<'_>) -> Result<(), Refusal> {
        let mut index = 0;
        for place in &pattern.places {
            let Some(place) = place else {
                index += 1;
                continue;
            };
            let Target::Place(x) = &place.target else {
                unreachable!("a list with no list inside it")
            };
            self.list_key(e, place.key.as_ref(), &mut index)?;
            e.at_line(pattern.line);
            if place.by_ref.is_some() {
                e.emit(Op::ListTemp);
                let to = self.path(e, x, true)?;
                e.at_line(pattern.line);
                e.emit(Op::ListBind(to));
            } else {
                e.emit(Op::ListGet);
                self.put(e, x, pattern.line)?;
            }
        }
        Ok(())
    }

    /// The places of a list read by value from the value on the stack, which stays there.
    fn unpack(&mut self, e: &mut Emitter, pattern: &Pattern<'_>) -> Result<(), Refusal> {
        let mut index = 0;
        for place in &pattern.places {
            let Some(place) = place else {
                index += 1;
                continue;
            };
            self.list_key(e, place.key.as_ref(), &mut index)?;
            e.at_line(pattern.line);
            e.emit(Op::ListGet);
            match &place.target {
                Target::List(inner) => {
                    self.unpack(e, inner)?;
                    e.emit(Op::Pop);
                }
                Target::Place(x) => self.put(e, x, pattern.line)?,
            }
        }
        Ok(())
    }

    /// The places of a list whose source is the innermost one [`Op::ListSource`] or
    /// [`Op::ListCell`] made: each bound by reference to its element, or read by value.
    fn unpack_ref(&mut self, e: &mut Emitter, pattern: &Pattern<'_>) -> Result<(), Refusal> {
        let mut index = 0;
        for place in &pattern.places {
            let Some(place) = place else {
                index += 1;
                continue;
            };
            self.list_key(e, place.key.as_ref(), &mut index)?;
            e.at_line(pattern.line);
            match &place.target {
                Target::Place(x) if place.by_ref.is_some() => {
                    e.emit(Op::ListCell);
                    let to = self.path(e, x, true)?;
                    e.at_line(pattern.line);
                    e.emit(Op::ListBind(to));
                }
                Target::Place(x) => {
                    e.emit(Op::ListGetRef);
                    self.put(e, x, pattern.line)?;
                }
                Target::List(inner) if inner.has_ref() => {
                    e.emit(Op::ListCell);
                    self.unpack_ref(e, inner)?;
                    e.emit(Op::ListEnd { keep: false });
                }
                Target::List(inner) => {
                    e.emit(Op::ListGetRef);
                    self.unpack(e, inner)?;
                    e.emit(Op::Pop);
                }
            }
        }
        Ok(())
    }

    /// The key a place of a list reads, pushed: the one it names, or the next int.
    fn list_key(
        &mut self,
        e: &mut Emitter,
        key: Option<&Expr<'_>>,
        index: &mut i64,
    ) -> Result<(), Refusal> {
        match key {
            Some(k) => self.expr(e, k),
            None => {
                let l = self.lit(Lit::Int(*index));
                *index += 1;
                e.emit(Op::Lit(l));
                Ok(())
            }
        }
    }

    /// Writes a walk's key, on the stack, to the variable `key` or the place `named`, and pops it.
    fn foreach_key(
        &mut self,
        e: &mut Emitter,
        key: Option<u32>,
        named: Option<&Expr<'_>>,
        line: u32,
    ) -> Result<(), Refusal> {
        if let Some(k) = key {
            e.emit(Op::Store(k));
            e.emit(Op::Pop);
        }
        if let Some(x) = named {
            self.put(e, x, line)?;
        }
        Ok(())
    }

    /// Writes the value on the stack into a place of a list, and pops it.
    fn put(&mut self, e: &mut Emitter, place: &Expr<'_>, line: u32) -> Result<(), Refusal> {
        match place {
            Expr::Var(name, l) => {
                e.at_line(*l);
                if *name == GLOBALS {
                    return self.refuse(e, GLOBALS_WRITTEN);
                }
                let n = self.var(e, name)?;
                e.emit(Op::Store(n));
            }
            _ => {
                let to = self.path(e, place, true)?;
                e.at_line(line);
                e.emit(Op::Raise(to.keys() as u32));
                e.emit(Op::StoreDim(to));
            }
        }
        e.emit(Op::Pop);
        Ok(())
    }

    /// A call: its function found, then its arguments. Where `want_ref`, the cell the call
    /// returns by reference is kept for the next instruction. The function is named by its full
    /// name, `name` written in the current namespace as `form`; an unqualified name in a
    /// namespace names the namespace's function, or else the global one. `ends` is the line the
    /// last argument ends on where it is a value as written, and `callable` the line a
    /// `call_user_func()`'s callable leaves ([`Expr::Call`]).
    fn call(
        &mut self,
        e: &mut Emitter,
        name: &[u8],
        form: Form,
        args: &[Expr<'_>],
        (line, ends, callable): (u32, u32, u32),
        want_ref: bool,
    ) -> Result<(), Refusal> {
        if in_prelude()
            && let Some(step) = crate::throwables::Intrinsic::named(&name.to_ascii_lowercase())
            && args.len() == step.argc()
        {
            for a in args {
                self.expr(e, a)?;
            }
            e.at_line(line);
            e.emit(Op::Intrinsic(step));
            return Ok(());
        }
        if name == EXIT {
            if args.len() > 1 {
                e.at_line(line);
                return self.refuse(
                    e,
                    "exit() given more than one argument, an error PHP throws",
                );
            }
            for a in args {
                self.expr(e, a)?;
            }
            e.at_line(line);
            e.emit(Op::Exit(!args.is_empty()));
            return Ok(());
        }
        // `assert()`, unqualified anywhere or fully qualified, is PHP's own: skipped with its
        // arguments where `zend.assertions` runs no assertion, and refused where it runs one
        // whose description whp does not write back as PHP does.
        if matches!(form, Form::Fully | Form::Unqualified)
            && name.eq_ignore_ascii_case(b"assert")
            && !in_prelude()
            && !matches!(args, [Expr::Fcc(_)])
        {
            e.at_line(line);
            if let [Expr::Spread(..)] = args {
                return self.refuse(
                    e,
                    "assert() given its assertion unpacked, after which PHP cannot compile its \
                     description",
                );
            }
            let skip = e.emit(Op::AssertSkip(0));
            let refused = match args.last() {
                Some(Expr::Refused { what, .. }) => Some(*what),
                Some(Expr::Named { value, .. }) => match &**value {
                    Expr::Refused { what, .. } => Some(*what),
                    _ => None,
                },
                _ => None,
            };
            match refused {
                Some(what) => {
                    e.emit(Op::Refuse(what));
                }
                None => self.call_named(e, name, form, args, (line, ends, callable), want_ref)?,
            }
            let end = e.here();
            e.patch(skip, end);
            return Ok(());
        }
        self.call_named(e, name, form, args, (line, ends, callable), want_ref)
    }

    /// The line PHP's compiler is on once it has compiled the callable of a `call_user_func()`
    /// begun on `line`, which leaves it on `callable`: a function named by a string as written
    /// that PHP knows as it compiles the call (its own, or one the page declares at its top level
    /// before it) is found while compiling, and leaves it on the call's own line.
    fn user_call_line(&self, callback: &Expr<'_>, line: u32, callable: u32) -> u32 {
        if let Expr::Str(s) = callback
            && !s.starts_with(b"\\")
            && !s.windows(2).any(|w| w == b"::")
        {
            let key = s.to_ascii_lowercase();
            let declared = self.top_ends.get(&key[..]).is_some_and(|&end| end <= line);
            if builtins::php_has(&key) || declared {
                return line;
            }
        }
        match callable {
            0 => line,
            l => l,
        }
    }

    /// The function, lowercased, a `call_user_func()` begun on `line` names by a string as
    /// written, where PHP finds it while compiling only if another page declared it before PHP
    /// compiled this one, and the line PHP then finds it on is another than
    /// [`Self::user_call_line`] gives.
    fn user_call_unknown(
        &self,
        callback: &Expr<'_>,
        line: u32,
        callable: u32,
    ) -> Option<Box<[u8]>> {
        let Expr::Str(s) = callback else {
            return None;
        };
        (self.user_call_line(callback, line, callable) != line
            && !s.starts_with(b"\\")
            && !s.windows(2).any(|w| w == b"::"))
        .then(|| s.to_ascii_lowercase().into())
    }

    /// The line an instruction on `line` whose last operand is `x` stands on, as
    /// [`Self::const_line`] gives it, and whether whp cannot tell it.
    fn operand_line(&self, e: &Emitter, x: &Expr<'_>, line: u32) -> (u32, bool) {
        match self.const_line(e, x, line) {
            Some(l) => (l, false),
            None => (line, true),
        }
    }

    /// Emits `op`, an instruction on `line` whose last operand is `x`, on the line
    /// [`Self::operand_line`] gives.
    fn emit_after(&self, e: &mut Emitter, x: &Expr<'_>, line: u32, op: Op) -> usize {
        let (line, unsure) = self.operand_line(e, x, line);
        e.at_line(line);
        let at = e.emit(op);
        if unsure {
            e.code.unsure_lines.push(at as u32);
        }
        at
    }

    /// The line an instruction on `line` whose last operand is `x` stands on: where `x` is a
    /// class constant PHP works out as it compiles, written on another line than its name, its
    /// class's line (read off the oracle). None where whp cannot tell whether PHP works it out.
    fn const_line(&self, e: &Emitter, x: &Expr<'_>, line: u32) -> Option<u32> {
        let Expr::ClassConst {
            class,
            name: MemberName::Named(n),
            line: at,
            class_line,
        } = x
        else {
            return Some(line);
        };
        if *at != line || *class_line == line {
            return Some(line);
        }
        let known = match class {
            ClassRef::Named(c) => {
                let key = c.strip_prefix(b"\\").unwrap_or(c).to_ascii_lowercase();
                self.const_known(&key, n, line, 0)?
            }
            // `self` in its class's body: PHP works out a constant the class has declared above
            // as it compiles it, never one it inherits.
            ClassRef::SelfClass if e.trait_name.is_none() => {
                let c = self.top_classes.get(e.class.as_deref()?)?;
                if !c.own {
                    return None;
                }
                match c.consts.iter().find(|(k, ..)| &**k == *n) {
                    Some(&(_, at, _, worked)) if at < line => worked.then_some(true)?,
                    Some(_) => return None,
                    None => false,
                }
            }
            ClassRef::Static | ClassRef::Dynamic(_) => false,
            _ => return None,
        };
        Some(if known { *class_line } else { line })
    }

    /// Whether PHP, compiling the page on `line`, knows the class lowercased `key` names and works
    /// out its constant `name`: it knows a class the page declares at its top level before
    /// `line`, as [`TopClass`] says, and works out a public constant it or a class it extends
    /// holds as a constant. None where whp cannot tell.
    fn const_known(&self, key: &[u8], name: &[u8], line: u32, depth: u32) -> Option<bool> {
        if !self.class_known(key, line, depth)? {
            return Some(false);
        }
        let c = &self.top_classes[key];
        if let Some(&(_, _, public, worked)) = c.consts.iter().find(|(n, ..)| &**n == name) {
            return (public && worked).then_some(true);
        }
        match &c.parent {
            None => Some(false),
            Some(p) => self.const_known(p, name, line, depth + 1),
        }
    }

    /// Whether PHP, compiling the page on `line`, knows the class lowercased `key` names, as
    /// [`Self::const_known`] says. None where whp cannot tell.
    fn class_known(&self, key: &[u8], line: u32, depth: u32) -> Option<bool> {
        // A class another page declares, or one PHP has itself, whp does not follow.
        let c = self.top_classes.get(key)?;
        if (c.begins..=c.ends).contains(&line) || depth > 64 {
            return None;
        }
        if c.ends > line || !c.plain {
            return Some(false);
        }
        match &c.parent {
            None => Some(true),
            Some(p) => self.class_known(p, c.begins, depth + 1),
        }
    }

    /// A call of a function by its name, once the calls whp compiles otherwise are set aside.
    fn call_named(
        &mut self,
        e: &mut Emitter,
        name: &[u8],
        form: Form,
        args: &[Expr<'_>],
        (line, ends, callable): (u32, u32, u32),
        want_ref: bool,
    ) -> Result<(), Refusal> {
        // `call_user_func()` and `call_user_func_array()` call their callable as a call of a
        // value is made, its arguments passed by value. The callable is found on the line its
        // compiling leaves, and the call made on the line its arguments leave.
        let plain =
            |x: &Expr<'_>| !matches!(x, Expr::Spread(..) | Expr::Named { .. } | Expr::Fcc(_));
        let global = form == Form::Fully || (form == Form::Unqualified && self.ns.is_empty());
        if global && !in_prelude() {
            let key = name.to_ascii_lowercase();
            match (&key[..], args) {
                (b"call_user_func", [callback, rest @ ..]) if plain(callback) => {
                    let found = self.user_call_line(callback, line, callable);
                    let called = match (rest.is_empty(), ends) {
                        (true, _) | (false, 0) => found,
                        (false, l) => l,
                    };
                    e.at_line(line);
                    e.emit(Op::Undisabled(Via::CallUserFunc));
                    self.expr(e, callback)?;
                    e.at_line(found);
                    let at = e.emit(Op::FindValue(Via::CallUserFunc));
                    // Given a spread or a named argument, PHP makes the call of
                    // `call_user_func()` itself, which calls the callable.
                    if !rest.iter().all(plain) {
                        e.code.user_calls.push(at as u32);
                    }
                    // Called on the line it is found on, whose line hangs on whether PHP knew
                    // the function as it compiled the page.
                    if called == found
                        && let Some(key) = self.user_call_unknown(callback, line, callable)
                    {
                        e.code.user_found.push((at as u32, key));
                    }
                    if by_name(callback) {
                        e.emit(Op::ByName);
                    }
                    self.args(e, rest)?;
                    e.at_line(called);
                    e.emit(Op::CallValue {
                        argc: rest.len() as u32,
                        want_ref,
                    });
                    return Ok(());
                }
                (b"call_user_func_array", [callback, given]) if plain(callback) && plain(given) => {
                    let found = self.user_call_line(callback, line, callable);
                    let called = match ends {
                        0 => found,
                        l => l,
                    };
                    e.at_line(line);
                    e.emit(Op::Undisabled(Via::CallUserFuncArray));
                    self.expr(e, callback)?;
                    e.at_line(found);
                    e.emit(Op::FindValue(Via::CallUserFuncArray));
                    if by_name(callback) {
                        e.emit(Op::ByName);
                    }
                    self.expr(e, given)?;
                    e.at_line(called);
                    e.emit(Op::SpreadArgs);
                    e.emit(Op::Settle);
                    e.emit(Op::CallValue { argc: 0, want_ref });
                    return Ok(());
                }
                _ => {}
            }
        }
        e.at_line(line);
        let full = match form {
            Form::Fully => name.to_vec(),
            Form::Unqualified if self.ns.is_empty() => name.to_vec(),
            Form::Qualified | Form::Relative | Form::Unqualified => self.in_namespace(name),
        };
        let spelled = self.name(&full);
        let n = if form == Form::Unqualified && !self.ns.is_empty() {
            let key = self.name(&full.to_ascii_lowercase());
            let global = self.name(&name.to_ascii_lowercase());
            e.emit(Op::FindOrGlobal {
                key,
                global,
                spelled,
            });
            global
        } else {
            let key = self.name(&full.to_ascii_lowercase());
            e.emit(Op::Find { key, spelled });
            key
        };
        // `f(...)`: the closure of the function found.
        if let [Expr::Fcc(_)] = args {
            e.emit(Op::MakeFcc);
            return Ok(());
        }
        let in_array = global && name.eq_ignore_ascii_case(b"in_array");
        let mut line_unsure = false;
        // A `sprintf()` PHP compiles as an instruction of its own converts each argument where
        // it leaves the compiler: one after the format, on its line, whp tells; more, only where
        // they leave it on one line.
        let sprintf = match global
            && !in_prelude()
            && name.eq_ignore_ascii_case(b"sprintf")
            && args.iter().all(plain)
        {
            true => sprintf_inline(args).map(|sure| sure && (args.len() <= 2 || ends == line)),
            false => None,
        };
        match own_instruction(name, form, global, args) {
            // An `in_array` PHP compiles as an instruction of its own reads a constant `strict`
            // as a bool while compiling, saying nothing.
            None if in_array
                && in_array_inline(args) == Some(true)
                && let [value, array, strict] = args
                && !matches!(strict, Expr::Bool(_)) =>
            {
                let strict = matches!(konst(strict), Some(Konst::Lit(l)) if lit_truthy(&l));
                self.arg(e, 0, value)?;
                self.arg(e, 1, array)?;
                self.arg(e, 2, &Expr::Bool(strict))?;
                e.at_line(line);
            }
            None => {
                self.args(e, args)?;
                e.at_line(match (sprintf, ends) {
                    (Some(true), 1..) => ends,
                    _ => line,
                });
            }
            // A call PHP makes as an instruction of its own reads each variable passed to it as
            // the instruction runs, after the other arguments: on the line its last argument
            // leaves for one that answers alone, on the call's own for one that runs as a call.
            Some(alone) => {
                // An `in_array` whose array or `strict` whp cannot work out as PHP does while
                // compiling: a variable not set on another line than the call's is refused.
                let unsure = in_array && in_array_inline(args).is_none();
                let mut late = Vec::new();
                for (at, a) in args.iter().enumerate() {
                    match a {
                        Expr::Var(v, l)
                            if !is_this(a) && *v != GLOBALS && !SUPERGLOBALS.contains(v) =>
                        {
                            e.at_line(*l);
                            let null = self.lit(Lit::Null);
                            e.emit(Op::Lit(null));
                            late.push((at, a));
                        }
                        a => self.arg(e, at as u32, a)?,
                    }
                }
                // One that answers alone stands where its last argument leaves it.
                let ends = match args.last() {
                    Some(x) if alone => {
                        let (at, unsure) = self.operand_line(e, x, ends);
                        line_unsure = unsure;
                        at
                    }
                    _ => ends,
                };
                e.at_line(ends);
                let at_line = if alone { e.line } else { line };
                for (at, a) in late {
                    let place = self.place(e, a)?;
                    e.at_line(at_line);
                    e.emit(Op::LateArg {
                        n: at as u32,
                        place,
                        back: (args.len() - at) as u32,
                        unsure: unsure && matches!(a, Expr::Var(_, l) if *l != at_line),
                    });
                }
                e.at_line(at_line);
            }
        }
        let at = e.emit(Op::Call {
            name: n,
            argc: args.len() as u32,
            want_ref,
        });
        if line_unsure {
            e.code.unsure_lines.push(at as u32);
        }
        if !args.is_empty() && e.folds.contains(&(args.as_ptr() as usize)) {
            e.code.folds.push(at as u32);
        }
        if name.eq_ignore_ascii_case(b"min")
            && matches!(form, Form::Fully | Form::Unqualified)
            && args.len() == 2
            && args.iter().all(plain)
        {
            e.code.pairs.push(at as u32);
        }
        if let Some(inline) = sprintf {
            e.code.sprintfs.push((at as u32, inline));
        }
        Ok(())
    }

    /// A call of a value: the callable read, what it calls found before its arguments run, then
    /// its arguments, as [`Self::call`] makes a call. `$f(...)` makes the closure of what it
    /// calls.
    fn call_value(
        &mut self,
        e: &mut Emitter,
        callee: &Expr<'_>,
        args: &[Expr<'_>],
        line: u32,
        want_ref: bool,
    ) -> Result<(), Refusal> {
        // A function's name written as a string PHP calls as the function written by its name.
        if let Expr::Str(s) = callee {
            let name = s.strip_prefix(b"\\").unwrap_or(s);
            let plain =
                |c: &u8| c.is_ascii_alphanumeric() || *c == b'_' || *c == b'\\' || *c >= 0x80;
            if !name.is_empty()
                && !name[0].is_ascii_digit()
                && name[0] != b'\\'
                && name.iter().all(plain)
                && !name.ends_with(b"\\")
                && !name.windows(2).any(|w| w == b"\\\\")
            {
                return self.call(e, name, Form::Fully, args, (line, 0, 0), want_ref);
            }
        }
        self.expr(e, callee)?;
        e.at_line(line);
        e.emit(Op::FindValue(Via::Value));
        if let [Expr::Fcc(_)] = args {
            e.emit(Op::MakeFcc);
            return Ok(());
        }
        self.args(e, args)?;
        e.at_line(line);
        e.emit(Op::CallValue {
            argc: args.len() as u32,
            want_ref,
        });
        Ok(())
    }

    /// A closure or an arrow function: its code compiled as a function of the page, run in the
    /// class of the body it stands in, then made where it stands.
    fn closure(&mut self, e: &mut Emitter, c: &crate::parse::Closure<'_>) -> Result<(), Refusal> {
        e.at_line(c.line);
        if let Some((what, line)) = c.refused {
            e.at_line(line);
            return self.refuse(e, what);
        }
        if let (Some(_), Some(t)) = (c.by_ref, &c.returns) {
            e.at_line(t.line);
            return self.refuse(e, "a typed return by reference");
        }
        // PHP names a closure by where it is: the function or method it is made in, or the file,
        // and its line.
        let mut name = b"{closure:".to_vec();
        match (&e.func, &e.class_name) {
            (Some(f), _) if e.closure => name.extend_from_slice(f),
            (Some(f), Some(class)) => {
                name.extend_from_slice(e.trait_name.as_deref().unwrap_or(class));
                name.extend_from_slice(b"::");
                name.extend_from_slice(f);
                name.extend_from_slice(b"()");
            }
            (Some(f), None) => {
                name.extend_from_slice(f);
                name.extend_from_slice(b"()");
            }
            (None, _) => name.extend_from_slice(&self.path),
        }
        name.push(b':');
        name.extend_from_slice(c.line.to_string().as_bytes());
        name.push(b'}');
        let scope = crate::types::Scope {
            class: e.class_name.as_deref(),
            parent: e.parent_name.as_deref(),
            prop: false,
        };
        let mut ce = Emitter {
            line: c.line,
            returns_ref: c.by_ref.is_some(),
            in_function: true,
            class: e.class.clone(),
            class_name: e.class_name.clone(),
            parent_name: e.parent_name.clone(),
            trait_name: e.trait_name.clone(),
            is_static: c.is_static,
            func: Some(name.clone().into()),
            ret: c
                .returns
                .as_ref()
                .and_then(|t| crate::types::declared(t, false, scope).ok()),
            closure: true,
            ..Default::default()
        };
        let params: Vec<&Param<'_>> = c.params.iter().collect();
        let captures: Vec<(u32, bool)> = captured(c)
            .into_iter()
            .map(|(n, by_ref)| (self.name(n), by_ref))
            .collect();
        let mut func = self.routine(&mut ce, &name, &params, &[], &c.body, c.end)?;
        // A closure's variables are its parameters, then what it takes, then the rest.
        if !c.arrow {
            let fixed = func.params.len();
            let mut vars: Vec<u32> = func.code.vars[..fixed.min(func.code.vars.len())].to_vec();
            for &(n, _) in &captures {
                if !vars.contains(&n) {
                    vars.push(n);
                }
            }
            for &v in &func.code.vars {
                if !vars.contains(&v) {
                    vars.push(v);
                }
            }
            func.code.vars = vars;
        }
        func.line = c.line;
        func.closure = Some(ClosureDef {
            captures,
            use_lines: c.uses.iter().map(|u| u.line).collect(),
            arrow: c.arrow,
            is_static: c.is_static,
            statics: std::mem::take(&mut ce.static_ids),
        });
        let n = self.functions.len() as u32;
        self.functions.push(func);
        e.at_line(c.line);
        e.emit(Op::MakeClosure(n));
        Ok(())
    }

    /// The arguments of the call found last, each in turn: a place as its slot or its value and a
    /// call as the cell it returns or its value, as the function takes that position.
    /// A spread, `...value`, passes what it holds by position and by name; a named argument,
    /// `name: value`, goes to the parameter of its name. Where the call has either, its arguments
    /// are laid out by position before it is made.
    fn args(&mut self, e: &mut Emitter, args: &[Expr<'_>]) -> Result<(), Refusal> {
        let plain = args
            .iter()
            .take_while(|a| !matches!(a, Expr::Spread(..) | Expr::Named { .. }))
            .count();
        let (mut named, mut spread) = (false, false);
        for a in &args[plain..] {
            match a {
                Expr::Spread(..) if named => return self.refuse(e, SPREAD_AFTER_NAMED),
                Expr::Spread(..) => spread = true,
                Expr::Named { .. } => named = true,
                _ if named => return self.refuse(e, POSITIONAL_AFTER_NAMED),
                _ => return self.refuse(e, POSITIONAL_AFTER_SPREAD),
            }
        }
        for (at, a) in args.iter().enumerate() {
            match a {
                Expr::Spread(value, line) => {
                    self.expr(e, value)?;
                    e.at_line(*line);
                    e.emit(Op::Spread(plain as u32));
                }
                Expr::Named { name, value, line } => {
                    e.at_line(*line);
                    let name = self.name(name);
                    e.emit(Op::NameArg {
                        name,
                        plain: plain as u32,
                    });
                    self.arg(e, NAMED, value)?;
                    e.at_line(*line);
                    e.emit(Op::PassNamed);
                }
                a => self.arg(e, at as u32, a)?,
            }
        }
        if named || spread {
            e.emit(Op::Settle);
        }
        Ok(())
    }

    /// The argument `a` at position `at`, [`NAMED`] for the named argument being passed.
    fn arg(&mut self, e: &mut Emitter, at: u32, a: &Expr<'_>) -> Result<(), Refusal> {
        match a {
            // A pipe's value, passed to the call on its right.
            Expr::Piped { raise, line } => {
                e.at_line(*line);
                if *raise > 0 {
                    e.emit(Op::Raise(*raise));
                }
                e.emit(Op::PipeArg);
            }
            // `$GLOBALS` whole is a copy, which PHP passes by value and throws for by
            // reference.
            a if is_globals(a) => {
                self.expr(e, a)?;
                e.emit(Op::ArgValue {
                    n: at,
                    thrown: true,
                });
            }
            Expr::Var(_, l) | Expr::VarVar(_, l) | Expr::Dim(_, _, l)
                if is_place(a) && !is_this(a) =>
            {
                self.read_keys = true;
                let place = self.place(e, a)?;
                e.at_line(*l);
                e.emit(Op::Arg { n: at, place });
            }
            // One of PHP's built-ins it compiles as no call is passed as any expression.
            Expr::Call {
                name, form, args, ..
            } if crate::stops::uncalled_builtin(name, *form, args, &self.ns) => {
                self.expr(e, a)?;
                e.emit(Op::ArgValue {
                    n: at,
                    thrown: true,
                });
            }
            Expr::Call {
                name,
                form,
                args,
                line,
                ends,
                callable,
            } => {
                self.call(e, name, *form, args, (*line, *ends, *callable), true)?;
                e.emit(Op::ArgCall(at));
            }
            Expr::CallValue { callee, args, line } => {
                self.call_value(e, callee, args, *line, true)?;
                e.emit(Op::ArgCall(at));
            }
            // A method's call keeps the cell it returns by reference for the argument after it.
            Expr::MethodCall { args, .. } | Expr::StaticCall { args, .. }
                if !a.nullsafe_chain() && !matches!(args.as_slice(), [Expr::Fcc(_)]) =>
            {
                self.expr(e, a)?;
                e.emit(Op::ArgCall(at));
            }
            // A property, or an element of one, is read where the function takes it by
            // value, and passed as its place where it takes it by reference.
            a if through_prop(a) && place_rooted(e, a) => {
                let by_ref = e.emit(Op::JumpIfByRef { n: at, to: 0 });
                self.expr(e, a)?;
                let done = e.emit(Op::Jump(0));
                let here = e.here();
                e.patch(by_ref, here);
                let line = e.line;
                let place = self.place(e, a)?;
                e.at_line(line);
                e.emit(Op::Arg { n: at, place });
                let here = e.here();
                e.patch(done, here);
            }
            a if through_prop(a) => {
                self.expr(e, a)?;
                e.emit(Op::ArgProp(at));
            }
            a => {
                self.expr(e, a)?;
                e.emit(Op::ArgValue {
                    n: at,
                    thrown: no_variable(a),
                });
            }
        }
        Ok(())
    }

    /// What `isset` or `empty` asks of: `$this` itself outside an object is asked of as null, as
    /// PHP asks of it there; anything else is read as [`Self::quiet`] reads it.
    fn ask(&mut self, e: &mut Emitter, x: &Expr<'_>) -> Result<(), Refusal> {
        if let Expr::Var(b"this", line) = x
            && e.closure
        {
            e.at_line(*line);
            let n = self.name(b"this");
            e.emit(Op::LoadQuiet(n));
            return Ok(());
        }
        if let Expr::Var(b"this", line) = x
            && (e.class.is_none() || e.is_static)
        {
            e.at_line(*line);
            let null = self.lit(Lit::Null);
            e.emit(Op::Lit(null));
            return Ok(());
        }
        // A variable's element at a variable's key: the variable as the key's read leaves it.
        if let Expr::Dim(base, Some(key), line) = x
            && let Expr::Var(name, at) = &**base
            && *name != b"this"
            && *name != GLOBALS
            && matches!(&**key, Expr::Var(k, _) if *k != b"this")
        {
            e.at_line(*at);
            let n = self.var(e, name)?;
            e.emit(Op::LoadAsked(n));
            self.expr(e, key)?;
            e.at_line(*line);
            e.emit(Op::Reread(n));
            e.emit(Op::DimAsk);
            return Ok(());
        }
        self.quiet(e, x, true)
    }

    /// An expression read where an unset variable or a missing key is no error: it reads null.
    /// Where `ask`, as `isset` and `empty` read it.
    fn quiet(&mut self, e: &mut Emitter, x: &Expr<'_>, ask: bool) -> Result<(), Refusal> {
        if self.fetch_chain(e, x, Some(ask))? {
            return Ok(());
        }
        self.chain(e, x, Some(ask))
    }

    fn expr(&mut self, e: &mut Emitter, x: &Expr<'_>) -> Result<(), Refusal> {
        if self.fetch_chain(e, x, None)? {
            return Ok(());
        }
        self.chain(e, x, None)
    }

    /// A chain of elements and members read from a variable, one of whose keys or names is
    /// computed: as PHP reads it, every computed key first, in order, then each step with the
    /// variables among its operands read at the step, quietly where `quiet` says how as
    /// [`Self::chain`] reads. Gives back whether `x` was one.
    fn fetch_chain(
        &mut self,
        e: &mut Emitter,
        x: &Expr<'_>,
        quiet: Option<bool>,
    ) -> Result<bool, Refusal> {
        enum Key<'a, 's> {
            Dim(&'a Expr<'s>),
            Prop(&'a MemberName<'s>),
        }
        let computed = |k: &Key<'_, '_>| match k {
            Key::Dim(x) => !matches!(
                x,
                Expr::Var(..)
                    | Expr::Null
                    | Expr::Bool(_)
                    | Expr::Int(_)
                    | Expr::Float(_)
                    | Expr::Str(_)
            ),
            Key::Prop(MemberName::Named(_)) => false,
            Key::Prop(MemberName::Dynamic(x)) => !matches!(&**x, Expr::Var(..)),
        };
        let mut steps: Vec<(Key<'_, '_>, u32)> = Vec::new();
        let mut at = x;
        let root = loop {
            match at {
                Expr::Dim(base, Some(key), line) => {
                    steps.push((Key::Dim(key), *line));
                    at = base;
                }
                Expr::Prop {
                    base,
                    name,
                    nullsafe: false,
                    line,
                } => {
                    steps.push((Key::Prop(name), *line));
                    at = base;
                }
                Expr::Var(name, line)
                    if *name != b"this" && *name != GLOBALS && !steps.is_empty() =>
                {
                    break (*name, *line);
                }
                _ => return Ok(false),
            }
        };
        steps.reverse();
        let late = steps.iter().filter(|(k, _)| computed(k)).count();
        if late == 0 {
            return Ok(false);
        }
        // `$this` as a key, or a variable variable, reads as an expression reads it.
        if steps
            .iter()
            .any(|(k, _)| matches!(k, Key::Dim(Expr::Var(b"this", _))))
        {
            return Ok(false);
        }
        for (k, line) in &steps {
            if computed(k) {
                e.at_line(*line);
                match k {
                    Key::Dim(x) => self.expr(e, x)?,
                    Key::Prop(name) => self.member(e, name)?,
                }
            }
        }
        // The variable is read on its first step's line, where PHP reads it.
        e.at_line(steps.first().map_or(root.1, |s| s.1));
        let var = self.var(e, root.0)?;
        e.emit(match quiet {
            None => Op::Load(var),
            Some(_) => Op::LoadQuiet(var),
        });
        let mut taken = 0u32;
        for (k, line) in &steps {
            if computed(k) {
                e.emit(Op::Pick(late as u32 - taken));
                taken += 1;
            } else {
                match k {
                    Key::Dim(x) => self.expr(e, x)?,
                    Key::Prop(name) => self.member(e, name)?,
                }
            }
            let op = match (k, quiet) {
                (Key::Dim(_), None) => Op::Dim,
                (Key::Dim(_), Some(false)) => Op::DimQuiet,
                (Key::Dim(_), Some(true)) => Op::DimAsk,
                (Key::Prop(_), None) => Op::Prop,
                (Key::Prop(_), Some(false)) => Op::PropQuiet,
                (Key::Prop(_), Some(true)) => Op::PropAsk,
            };
            match k {
                Key::Dim(x) => {
                    self.emit_after(e, x, *line, op);
                }
                Key::Prop(_) => {
                    e.at_line(*line);
                    e.emit(op);
                }
            }
        }
        e.emit(Op::DropUnder(late as u32));
        Ok(true)
    }

    /// An expression, read as [`Self::expr`] reads it, or quietly as [`Self::quiet`] where
    /// `quiet` says how. The steps along its first operands (an operator's left, a ternary's
    /// condition, the base of an element, a member or a method) are kept on a stack of their own,
    /// not the thread's, however long the chain: each step's first operand is compiled before
    /// anything of the step, and the rest of each step after it, innermost first. A step of a
    /// chain of members and elements reads its base quietly where the step is read quietly, and
    /// where the step is `?->`, a null base ends the whole chain there with null.
    fn chain<'a, 's>(
        &mut self,
        e: &mut Emitter,
        x: &'a Expr<'s>,
        quiet: Option<bool>,
    ) -> Result<(), Refusal> {
        let mut steps: Vec<Then<'a, 's>> = Vec::new();
        let mut at = x;
        let mut quiet = quiet;
        // Whether `at` is the base of a step of a chain of members and elements.
        let mut in_chain = false;
        loop {
            let mark = e.null_jumps.len();
            match at {
                Expr::Dim(base, Some(key), line) if !is_globals(base) => {
                    steps.push(Then::Dim {
                        key,
                        line: *line,
                        quiet,
                        in_chain,
                        mark,
                    });
                    at = base;
                    in_chain = true;
                    continue;
                }
                Expr::Prop {
                    base,
                    name,
                    nullsafe,
                    line,
                } => {
                    steps.push(Then::Prop {
                        name,
                        nullsafe: *nullsafe,
                        line: *line,
                        quiet,
                        in_chain,
                        mark,
                    });
                    at = base;
                    in_chain = true;
                    continue;
                }
                _ => {}
            }
            if let Some(ask) = quiet {
                match at {
                    Expr::Var(b"this", line) => {
                        e.at_line(*line);
                        let n = self.this(e)?;
                        e.emit(Op::LoadQuiet(n));
                    }
                    Expr::Var(name, line) => {
                        e.at_line(*line);
                        if *name == GLOBALS {
                            e.emit(Op::GlobalsWhole);
                        } else {
                            let n = self.var(e, name)?;
                            e.emit(Op::LoadQuiet(n));
                        }
                    }
                    // `isset` and `empty` read the name quietly too; `??` reads it as any value.
                    // A name nests no deeper than the page's code.
                    Expr::VarVar(name, line) => {
                        match ask {
                            true => self.quiet(e, name, true)?,
                            false => self.expr(e, name)?,
                        }
                        e.at_line(*line);
                        e.emit(Op::Named { quiet: true });
                    }
                    // `$GLOBALS[key]`, the only element left here.
                    Expr::Dim(_, Some(key), line) => {
                        self.expr(e, key)?;
                        e.at_line(*line);
                        e.emit(Op::Global { quiet: true });
                    }
                    Expr::StaticProp { class, name, line } => {
                        self.static_prop(e, class, name, *line, Some(ask))?;
                    }
                    // Anything else is read as an expression reads it.
                    _ => {
                        quiet = None;
                        continue;
                    }
                }
                break;
            }
            match at {
                Expr::MethodCall {
                    base,
                    name,
                    args,
                    nullsafe,
                    line,
                } => {
                    steps.push(Then::MethodCall {
                        name,
                        args,
                        nullsafe: *nullsafe,
                        line: *line,
                        in_chain,
                        mark,
                    });
                    at = base;
                    in_chain = true;
                }
                Expr::Bin(BinOp::And, a, b, _) => {
                    steps.push(Then::And(b));
                    at = a;
                    in_chain = false;
                }
                Expr::Bin(BinOp::Or, a, b, _) => {
                    steps.push(Then::Or(b));
                    at = a;
                    in_chain = false;
                }
                Expr::Bin(op, a, b, line) => {
                    steps.push(Then::Bin(*op, a, b, *line));
                    at = a;
                    in_chain = false;
                }
                Expr::Ternary(c, then, otherwise) => {
                    steps.push(Then::Ternary(then.as_deref(), otherwise));
                    at = c;
                    in_chain = false;
                }
                Expr::InstanceOf(a, class, line) => {
                    steps.push(Then::InstanceOf(class, *line));
                    at = a;
                    in_chain = false;
                }
                _ => {
                    self.expr_node(e, at)?;
                    // A variable an element or a property is read from is read on that step's
                    // line, where PHP reads it.
                    if let Expr::Var(n, _) = at
                        && *n != GLOBALS
                        && *n != b"this"
                        && let Some(Then::Dim { line, .. } | Then::Prop { line, .. }) = steps.last()
                        && *line > 0
                        && let Some(i) = e.code.ops.len().checked_sub(1)
                        && matches!(e.code.ops[i], Op::Load(_))
                    {
                        e.code.lines[i] = *line;
                    }
                    break;
                }
            }
        }
        // Each step's later operands nest no deeper than the page's code.
        while let Some(step) = steps.pop() {
            match step {
                Then::Dim {
                    key,
                    line,
                    quiet,
                    in_chain,
                    mark,
                } => {
                    self.expr(e, key)?;
                    let op = match quiet {
                        Some(true) => Op::DimAsk,
                        Some(false) => Op::DimQuiet,
                        None => Op::Dim,
                    };
                    self.emit_after(e, key, line, op);
                    self.chain_end(e, in_chain, mark);
                }
                Then::Prop {
                    name,
                    nullsafe,
                    line,
                    quiet,
                    in_chain,
                    mark,
                } => {
                    self.null_safe(e, nullsafe);
                    self.member(e, name)?;
                    e.at_line(line);
                    e.emit(match quiet {
                        Some(true) => Op::PropAsk,
                        Some(false) => Op::PropQuiet,
                        None => Op::Prop,
                    });
                    self.chain_end(e, in_chain, mark);
                }
                // The method is found before its arguments run.
                Then::MethodCall {
                    name,
                    args,
                    nullsafe,
                    line,
                    in_chain,
                    mark,
                } => {
                    self.null_safe(e, nullsafe);
                    e.at_line(line);
                    match name {
                        MemberName::Named(n) => {
                            let k = self.name(&n.to_ascii_lowercase());
                            let spelled = self.name(n);
                            e.emit(Op::FindMethod {
                                key: Some(k),
                                spelled,
                            });
                        }
                        MemberName::Dynamic(n) => {
                            self.expr(e, n)?;
                            e.at_line(line);
                            e.emit(Op::FindMethod {
                                key: None,
                                spelled: 0,
                            });
                        }
                    }
                    // `$o->m(...)`: the closure of the method found, bound to the object.
                    if let [Expr::Fcc(_)] = args {
                        if nullsafe {
                            return self.refuse(
                                e,
                                "a first-class callable through ?->, which PHP rejects",
                            );
                        }
                        e.emit(Op::MakeFcc);
                        self.chain_end(e, in_chain, mark);
                        continue;
                    }
                    self.args(e, args)?;
                    e.at_line(line);
                    e.emit(Op::CallMethod {
                        argc: args.len() as u32,
                        keep: false,
                    });
                    self.chain_end(e, in_chain, mark);
                }
                Then::And(b) => {
                    let short = e.emit(Op::JumpIfFalse(0));
                    self.expr(e, b)?;
                    e.emit(Op::ToBool);
                    let done = e.emit(Op::Jump(0));
                    let here = e.here();
                    e.patch(short, here);
                    let f = self.lit(Lit::Bool(false));
                    e.emit(Op::Lit(f));
                    let here = e.here();
                    e.patch(done, here);
                }
                Then::Or(b) => {
                    let short = e.emit(Op::JumpIfTrue(0));
                    self.expr(e, b)?;
                    e.emit(Op::ToBool);
                    let done = e.emit(Op::Jump(0));
                    let here = e.here();
                    e.patch(short, here);
                    let t = self.lit(Lit::Bool(true));
                    e.emit(Op::Lit(t));
                    let here = e.here();
                    e.patch(done, here);
                }
                Then::Bin(op, a, b, line) => {
                    // A variable as the first operand PHP reads as the operator runs, after the
                    // second is computed: a null stands in for it till then.
                    let late = match a {
                        Expr::Var(n, _)
                            if *n != b"this"
                                && *n != GLOBALS
                                && !matches!(b, Expr::Var(..))
                                && konst(b).is_none() =>
                        {
                            let v = self.var(e, n)?;
                            let last = e.code.ops.len().checked_sub(1);
                            match last.filter(|&i| e.code.ops[i] == Op::Load(v)) {
                                Some(i) => {
                                    let l = self.lit(Lit::Null);
                                    e.code.ops[i] = Op::Lit(l);
                                    Some(v)
                                }
                                None => None,
                            }
                        }
                        _ => None,
                    };
                    // A variable as the first operand is read on the operator's line, where PHP
                    // reads it.
                    if late.is_none()
                        && line > 0
                        && let Expr::Var(n, _) = a
                        && *n != GLOBALS
                        && *n != b"this"
                        && let Some(at) = e.code.ops.len().checked_sub(1)
                        && let Op::Load(v) = e.code.ops[at]
                        && self.var(e, n)? == v
                    {
                        e.code.lines[at] = line;
                    }
                    self.expr(e, b)?;
                    // A class constant PHP works out as it compiles leaves it on its class's
                    // line.
                    let (line, unsure) = self.operand_line(e, b, line);
                    e.at_line(line);
                    if let Some(v) = late {
                        e.emit(Op::Load(v));
                        e.emit(Op::Put(1));
                    }
                    if op == BinOp::Concat && nan_folded(a, b) {
                        return self.refuse(e, NAN_FOLDED);
                    }
                    let bin = match operand_order(op, a, b) {
                        Order::AsWritten => e.emit(Op::Bin(op)),
                        Order::Swapped => {
                            e.emit(Op::Raise(1));
                            e.emit(Op::Bin(op))
                        }
                        Order::Unknown => e.emit(Op::BinUnsure(op)),
                    };
                    if unsure {
                        e.code.unsure_lines.push(bin as u32);
                    }
                }
                Then::Ternary(Some(then), otherwise) => {
                    let skip = e.emit(Op::JumpIfFalse(0));
                    self.expr(e, then)?;
                    let done = e.emit(Op::Jump(0));
                    let here = e.here();
                    e.patch(skip, here);
                    self.expr(e, otherwise)?;
                    let here = e.here();
                    e.patch(done, here);
                }
                Then::Ternary(None, otherwise) => {
                    let done = e.emit(Op::JumpIfTruthyKeep(0));
                    self.expr(e, otherwise)?;
                    let here = e.here();
                    e.patch(done, here);
                }
                Then::InstanceOf(class, line) => {
                    if let ClassRef::Dynamic(c) = class {
                        self.expr(e, c)?;
                    }
                    e.at_line(line);
                    let spec = self.class_spec(e, class)?;
                    e.emit(Op::InstanceOf(spec));
                }
            }
        }
        Ok(())
    }

    /// After the base of a `?->` step: a null base jumps to the chain's end.
    fn null_safe(&mut self, e: &mut Emitter, nullsafe: bool) {
        if nullsafe {
            let j = e.emit(Op::JumpIfNull(0));
            e.null_jumps.push(j);
        }
    }

    /// After a step of a chain: where it is the chain's last (`in_chain` false), the jumps its
    /// `?->` made since `mark` land here.
    fn chain_end(&mut self, e: &mut Emitter, in_chain: bool, mark: usize) {
        if !in_chain {
            let here = e.here();
            for j in e.null_jumps.split_off(mark) {
                e.patch(j, here);
            }
        }
    }

    /// An expression that is no step of a chain [`Self::chain`] walks. Its parts nest no deeper
    /// than the page's code.
    fn expr_node(&mut self, e: &mut Emitter, x: &Expr<'_>) -> Result<(), Refusal> {
        match x {
            // The value first, then the callable, then the call: a first-class callable on the
            // right is called directly, given the value, making no closure.
            Expr::Pipe {
                value,
                call,
                direct,
                line,
            } => {
                self.expr(e, value)?;
                self.expr(e, call)?;
                if !direct {
                    e.at_line(*line);
                    e.emit(Op::PipeValue);
                    e.emit(Op::CallValue {
                        argc: 1,
                        want_ref: false,
                    });
                }
            }
            Expr::Piped { raise, line } => {
                e.at_line(*line);
                if *raise > 0 {
                    e.emit(Op::Raise(*raise));
                }
            }
            Expr::ObjectCast(a, line) => {
                self.expr(e, a)?;
                e.at_line(*line);
                e.emit(Op::ObjectCast);
            }
            // The object is made before its arguments run; its constructor's value is let go.
            Expr::New { class, args, line } => {
                e.at_line(*line);
                let spec = self.class_spec(e, class)?;
                if let ClassRef::Dynamic(c) = class {
                    self.expr(e, c)?;
                    e.at_line(*line);
                }
                let at = e.emit(Op::New(spec));
                if let Some(&d) = e.news.get(&(std::ptr::from_ref(x) as usize)) {
                    e.code.dropped.push((at as u32, d));
                }
                self.args(e, args)?;
                e.at_line(*line);
                e.emit(Op::CallMethod {
                    argc: args.len() as u32,
                    keep: true,
                });
                e.emit(Op::Pop);
            }
            Expr::Var(b"this", line) => {
                e.at_line(*line);
                let n = self.this(e)?;
                e.emit(Op::Load(n));
            }
            // The steps of a chain, which `chain` compiles along its spine.
            Expr::Prop { .. }
            | Expr::MethodCall { .. }
            | Expr::Bin(..)
            | Expr::Ternary(..)
            | Expr::InstanceOf(..) => return self.chain(e, x, None),
            Expr::StaticProp { class, name, line } => {
                self.static_prop(e, class, name, *line, None)?;
            }
            // The class and the method are found before the arguments run.
            Expr::StaticCall {
                class,
                name,
                args,
                line,
            } => {
                e.at_line(*line);
                let spec = self.class_spec(e, class)?;
                if let ClassRef::Dynamic(c) = class {
                    self.expr(e, c)?;
                    // PHP finds the class before it reads a variable naming the method.
                    if let MemberName::Dynamic(n) = name
                        && matches!(**n, Expr::Var(..))
                    {
                        e.at_line(*line);
                        e.emit(Op::CheckClass);
                    }
                }
                let (name, spelled) = match name {
                    MemberName::Named(n) => {
                        (Some(self.name(&n.to_ascii_lowercase())), self.name(n))
                    }
                    MemberName::Dynamic(n) => {
                        self.expr(e, n)?;
                        (None, 0)
                    }
                };
                e.at_line(*line);
                e.emit(Op::FindStatic {
                    class: spec,
                    name,
                    spelled,
                });
                // `C::m(...)`: the closure of the method found.
                if let [Expr::Fcc(_)] = args.as_slice() {
                    e.emit(Op::MakeFcc);
                    return Ok(());
                }
                self.args(e, args)?;
                e.at_line(*line);
                e.emit(Op::CallStatic(args.len() as u32));
            }
            Expr::Closure(c) => self.closure(e, c)?,
            Expr::CallValue { callee, args, line } => {
                self.call_value(e, callee, args, *line, false)?
            }
            Expr::Yield { key, value, line } => {
                e.at_line(*line);
                if !e.generator {
                    return self.refuse(e, YIELD_OUTSIDE);
                }
                if let Some(k) = key {
                    self.expr(e, k)?;
                }
                match value {
                    Some(v) if e.yields_ref && is_place(v) => {
                        let place = self.path(e, v, false)?;
                        e.at_line(*line);
                        e.emit(Op::YieldRef {
                            key: key.is_some(),
                            place,
                        });
                    }
                    _ if e.yields_ref => {
                        if let Some(v) = value {
                            self.expr(e, v)?;
                        }
                        e.at_line(*line);
                        return self.refuse(e, YIELD_NOT_A_VARIABLE);
                    }
                    Some(v) => {
                        self.expr(e, v)?;
                        e.at_line(*line);
                        e.emit(Op::Yield { key: key.is_some() });
                    }
                    None => {
                        let null = self.lit(Lit::Null);
                        e.emit(Op::Lit(null));
                        e.emit(Op::Yield { key: key.is_some() });
                    }
                }
            }
            Expr::YieldFrom(v, line) => {
                e.at_line(*line);
                if !e.generator {
                    return self.refuse(e, YIELD_OUTSIDE);
                }
                if e.yields_ref {
                    return self.refuse(e, "yield from in a generator that yields by reference");
                }
                self.expr(e, v)?;
                e.at_line(*line);
                // A generator is delegated to; an array or a Traversable is walked, each of its
                // keys and values yielded in turn, what is sent let go.
                let start = e.emit(Op::YieldFrom(0));
                let step = e.here();
                let next = e.emit(Op::IterList { key: true, end: 0 });
                e.emit(Op::YieldThrough);
                e.emit(Op::Pop);
                e.emit(Op::Jump(step));
                let done = e.here();
                e.patch(next, done);
                e.emit(Op::PopIter);
                let null = self.lit(Lit::Null);
                e.emit(Op::Lit(null));
                let end = e.here();
                e.patch(start, end);
            }
            // A `...` among other arguments, or of `new`.
            Expr::Fcc(line) => {
                e.at_line(*line);
                return self.refuse(
                    e,
                    "a first-class callable's ... beside other arguments, or of new, which PHP rejects",
                );
            }
            Expr::ClassConst {
                class, name, line, ..
            } => {
                e.at_line(*line);
                let spec = self.class_spec(e, class)?;
                if let ClassRef::Dynamic(c) = class {
                    self.expr(e, c)?;
                }
                let name = match name {
                    MemberName::Named(n) => Some(self.name(n)),
                    MemberName::Dynamic(n) => {
                        self.expr(e, n)?;
                        None
                    }
                };
                // One PHP works out as it compiles is a value on its class's line.
                let (line, _) = self.operand_line(e, x, *line);
                e.at_line(line);
                e.emit(Op::ClassConst { class: spec, name });
            }
            // A class named as written, `self` and `parent` give their names as the page is
            // compiled; `static` and a value give theirs as they run.
            Expr::ClassName(class, line) => {
                e.at_line(*line);
                let spec = self.class_spec(e, class)?;
                let written = match class {
                    ClassRef::Named(n) => Some(n.to_vec()),
                    ClassRef::SelfClass => e.class_name.as_deref().map(<[u8]>::to_vec),
                    ClassRef::Parent => e.parent_name.as_deref().map(<[u8]>::to_vec),
                    ClassRef::Static | ClassRef::Dynamic(_) => None,
                };
                match written {
                    Some(n) => {
                        let l = self.lit(Lit::Str(n.into()));
                        e.emit(Op::Lit(l));
                    }
                    None => {
                        if let ClassRef::Dynamic(c) = class {
                            self.expr(e, c)?;
                            e.at_line(*line);
                        }
                        e.emit(Op::ClassName(spec));
                    }
                }
            }
            Expr::Magic(m, line) => {
                e.at_line(*line);
                let l = self.lit(Lit::Str(self.magic(e, *m).into()));
                e.emit(Op::Lit(l));
            }
            Expr::Clone {
                subject,
                with,
                line,
            } => {
                self.expr(e, subject)?;
                if let Some(w) = with {
                    self.expr(e, w)?;
                }
                e.at_line(*line);
                e.emit(Op::Clone {
                    with: with.is_some(),
                });
            }
            Expr::Throw(a, line) => {
                self.expr(e, a)?;
                e.at_line(*line);
                e.emit(Op::Throw);
            }
            Expr::Null => {
                let l = self.lit(Lit::Null);
                e.emit(Op::Lit(l));
            }
            Expr::Bool(b) => {
                let l = self.lit(Lit::Bool(*b));
                e.emit(Op::Lit(l));
            }
            Expr::Int(i) => {
                let l = self.lit(Lit::Int(*i));
                e.emit(Op::Lit(l));
            }
            Expr::Float(x) => {
                let l = self.lit(Lit::Float(x.to_bits()));
                e.emit(Op::Lit(l));
            }
            Expr::Str(s) => {
                let l = self.lit(Lit::Str(s.as_slice().into()));
                e.emit(Op::Lit(l));
            }
            Expr::Interp(parts, line) => {
                e.at_line(*line);
                for p in parts {
                    match p {
                        Part::Text(t) => {
                            let l = self.lit(Lit::Str(t.as_slice().into()));
                            e.emit(Op::Lit(l));
                        }
                        Part::Expr(x) => self.expr(e, x)?,
                    }
                }
                e.emit(Op::Concat(parts.len() as u32));
            }
            Expr::Var(name, line) => {
                e.at_line(*line);
                if *name == GLOBALS {
                    e.emit(Op::GlobalsWhole);
                } else {
                    let n = self.var(e, name)?;
                    e.emit(Op::Load(n));
                }
            }
            Expr::VarVar(name, line) => {
                self.expr(e, name)?;
                e.at_line(*line);
                e.emit(Op::Named { quiet: false });
            }
            Expr::Dim(_, None, line) => {
                e.at_line(*line);
                return self.refuse(e, "[] outside an assignment");
            }
            Expr::Dim(base, Some(key), line) if is_globals(base) => {
                self.expr(e, key)?;
                e.at_line(*line);
                e.emit(Op::Global { quiet: false });
            }
            Expr::Dim(..) => return self.chain(e, x, None),
            Expr::Call {
                name,
                form,
                args,
                line,
                ends,
                callable,
            } => self.call(e, name, *form, args, (*line, *ends, *callable), false)?,
            Expr::Unary(UnOp::Silence, a, line) => {
                e.at_line(*line);
                e.emit(Op::Silence);
                self.expr(e, a)?;
                e.at_line(*line);
                e.emit(Op::Unsilence);
            }
            Expr::Unary(op, a, line) => {
                self.expr(e, a)?;
                self.emit_after(e, a, *line, Op::Unary(*op));
            }
            Expr::Cast(to, a, line) => {
                self.expr(e, a)?;
                self.emit_after(e, a, *line, Op::Cast(*to));
            }
            Expr::Coalesce(a, b) => {
                self.quiet(e, a, false)?;
                let done = e.emit(Op::JumpIfNotNullKeep(0));
                self.expr(e, b)?;
                let here = e.here();
                e.patch(done, here);
            }
            Expr::Assign(place, value, line) => {
                e.at_line(*line);
                match &**place {
                    Expr::Var(name, l) => {
                        e.at_line(*l);
                        if *name == GLOBALS {
                            return self.refuse(e, GLOBALS_WRITTEN);
                        }
                        let n = self.var(e, name)?;
                        self.expr(e, value)?;
                        // `$s = $s . $t`: the string grows where `.=` would grow it.
                        if let Expr::Bin(BinOp::Concat, left, _, _) = &**value
                            && matches!(&**left, Expr::Var(read, _) if read == name)
                            && matches!(e.code.ops.last(), Some(Op::Bin(BinOp::Concat)))
                        {
                            e.code.onto.push((e.code.ops.len() - 1) as u32);
                        }
                        e.emit(Op::Store(n));
                    }
                    _ => {
                        let late = late_key(place, value);
                        // Rooted at a variable, the keys that are variables, and a variable as
                        // the value, are warned of as the instruction reaches them.
                        let keyed = plain_root(place);
                        self.late = late.is_some();
                        self.name_late = true;
                        self.read_keys = keyed;
                        let path = self.path(e, place, true);
                        self.late = false;
                        self.name_late = false;
                        let late_name = self.late_name.take();
                        let place_at = place;
                        let place = path?;
                        // The write is made on the line of the place's last key or property,
                        // where PHP reads a variable assigned too.
                        let stored = match &**place_at {
                            Expr::Dim(_, _, l) | Expr::Prop { line: l, .. } => *l,
                            _ => 0,
                        };
                        match &**value {
                            Expr::Var(n, l) if keyed && *n != b"this" && *n != GLOBALS => {
                                e.at_line(if stored > 0 { stored } else { *l });
                                let v = self.var(e, n)?;
                                e.emit(Op::KeyVar(v, place.depth));
                            }
                            _ => {
                                self.expr(e, value)?;
                                if stored > 0
                                    && let Expr::Var(n, _) = &**value
                                    && *n != GLOBALS
                                    && *n != b"this"
                                    && let Some(at) = e.code.ops.len().checked_sub(1)
                                    && let Op::Load(v) = e.code.ops[at]
                                    && self.var(e, n)? == v
                                {
                                    e.code.lines[at] = stored;
                                }
                            }
                        }
                        e.at_line(stored);
                        self.name_put(e, late_name, place);
                        if let Some((name, l)) = late {
                            let was = e.line;
                            e.at_line(l);
                            let n = self.var(e, name)?;
                            e.emit(match keyed {
                                true => Op::KeyVar(n, place.depth - 1),
                                false => Op::Load(n),
                            });
                            e.emit(Op::Put(1));
                            e.at_line(was);
                        }
                        e.emit(Op::StoreDim(place));
                    }
                }
            }
            Expr::AssignRef(place, source, line) => {
                if is_globals(place) || is_globals(source) {
                    e.at_line(*line);
                    return self.refuse(e, GLOBALS_REFERENCE);
                }
                if let Expr::Call {
                    name,
                    form,
                    args,
                    line: at,
                    ends,
                    callable,
                } = &**source
                {
                    let place = self.place(e, place)?;
                    self.call(e, name, *form, args, (*at, *ends, *callable), true)?;
                    e.at_line(*line);
                    e.emit(Op::BindReturned(place));
                    return Ok(());
                }
                if let Expr::CallValue {
                    callee,
                    args,
                    line: at,
                } = &**source
                {
                    let place = self.place(e, place)?;
                    self.call_value(e, callee, args, *at, true)?;
                    e.at_line(*line);
                    e.emit(Op::BindReturned(place));
                    return Ok(());
                }
                let place = self.place(e, place)?;
                let source = self.place(e, source)?;
                e.at_line(*line);
                e.emit(Op::AssignRef { place, source });
            }
            Expr::Destructure(pattern, value, line) => {
                self.destructure(e, pattern, value, *line)?
            }
            Expr::List(_, short, line) => {
                e.at_line(*line);
                return self.refuse(
                    e,
                    match short {
                        true => "an array element left out, which PHP refuses",
                        false => "list() outside an assignment, which PHP refuses",
                    },
                );
            }
            Expr::AssignOp(op, place, value, line) => {
                self.assign_op(e, *op, place, value, *line, true)?;
            }
            Expr::AssignCoalesce(place, value, line) => {
                self.assign_coalesce(e, place, value, *line)?
            }
            Expr::IncDec {
                pre,
                inc,
                place,
                line,
            } => {
                e.at_line(*line);
                let Expr::Var(name, _) = &**place else {
                    self.read_keys = true;
                    let place = self.place(e, place)?;
                    e.at_line(*line);
                    e.emit(Op::IncDecDim {
                        place,
                        pre: *pre,
                        inc: *inc,
                    });
                    return Ok(());
                };
                let var = self.var(e, name)?;
                e.emit(Op::IncDec {
                    var,
                    pre: *pre,
                    inc: *inc,
                });
            }
            Expr::Array(items, line, _) => {
                e.at_line(*line);
                let at = e.emit(Op::NewArray);
                if let Some(&d) = e.news.get(&(std::ptr::from_ref(x) as usize)) {
                    e.code.dropped.push((at as u32, d));
                }
                for item in items {
                    if let Some(line) = item.by_ref {
                        if matches!(item.value, Expr::Call { .. }) {
                            e.at_line(line);
                            return self.refuse(e, REFERENCES);
                        }
                        if let Some(k) = &item.key {
                            self.expr(e, k)?;
                        }
                        let source = self.place(e, &item.value)?;
                        e.at_line(line);
                        e.emit(match item.key {
                            Some(_) => Op::ArraySetRef(source),
                            None => Op::ArrayPushRef(source),
                        });
                        continue;
                    }
                    match &item.key {
                        Some(k) => {
                            self.expr(e, k)?;
                            self.expr(e, &item.value)?;
                            e.emit(Op::ArraySet);
                        }
                        None => {
                            self.expr(e, &item.value)?;
                            e.emit(Op::ArrayPush);
                        }
                    }
                }
                if items.is_empty() {
                    e.emit(Op::MarkArray(ArrayLit::Empty));
                } else if konst(x).is_some() {
                    e.emit(Op::MarkArray(ArrayLit::Whole));
                } else if constant(x) {
                    e.emit(Op::MarkArray(ArrayLit::Unsure));
                }
            }
            Expr::Match {
                subject,
                arms,
                line,
                subject_end,
                end,
            } => {
                e.at_line(*line);
                self.expr(e, subject)?;
                let mut to_arm = Vec::new();
                let mut default = None;
                for (n, (conds, _)) in arms.iter().enumerate() {
                    match conds {
                        Some(conds) => {
                            for c in conds {
                                e.emit(Op::Dup);
                                self.expr(e, c)?;
                                e.emit(Op::Bin(BinOp::Identical));
                                to_arm.push((n, e.emit(Op::JumpIfTrue(0))));
                            }
                        }
                        None => default = Some(n),
                    }
                }
                let to_default = match default {
                    Some(_) => Some(e.emit(Op::Jump(0))),
                    None => {
                        // PHP throws on the match's line where the whole match is on it, or
                        // where its subject is and its conditions are two or more int and
                        // string literals; elsewhere on a line whp does not place.
                        let conds: Vec<&Expr> =
                            arms.iter().flat_map(|(c, _)| c.iter().flatten()).collect();
                        let literal = |c: &&Expr| match c {
                            Expr::Int(_) | Expr::Str(_) => true,
                            Expr::Unary(UnOp::Neg, x, _) => matches!(**x, Expr::Int(_)),
                            _ => false,
                        };
                        let placed = *end == *line
                            || (*subject_end == *line
                                && conds.len() >= 2
                                && conds.iter().all(literal));
                        if placed {
                            let was = e.line;
                            e.at_line(*line);
                            e.emit(Op::Unmatched);
                            e.line = was;
                        } else {
                            e.emit(Op::Refuse(UNMATCHED_UNPLACED));
                        }
                        None
                    }
                };
                let mut ends = Vec::new();
                for (n, (_, value)) in arms.iter().enumerate() {
                    let start = e.here();
                    for (arm, j) in &to_arm {
                        if *arm == n {
                            e.patch(*j, start);
                        }
                    }
                    if default == Some(n)
                        && let Some(j) = to_default
                    {
                        e.patch(j, start);
                    }
                    e.emit(Op::Pop);
                    self.expr(e, value)?;
                    ends.push(e.emit(Op::Jump(0)));
                }
                let here = e.here();
                for j in ends {
                    e.patch(j, here);
                }
            }
            Expr::Isset(places) => {
                let mut shorts = Vec::new();
                for (n, p) in places.iter().enumerate() {
                    if !matches!(
                        p,
                        Expr::Var(..)
                            | Expr::VarVar(..)
                            | Expr::Dim(_, Some(_), _)
                            | Expr::Prop { .. }
                            | Expr::StaticProp { .. }
                    ) {
                        return self.refuse(
                            e,
                            "isset() on something other than a variable or an element",
                        );
                    }
                    self.ask(e, p)?;
                    // The last element asked after asks only whether it exists.
                    if let Some(last) = last_asked(e)
                        && matches!(p, Expr::Dim(..))
                        && *last == Op::DimAsk
                    {
                        *last = Op::DimIsset;
                    }
                    if let Some(last) = last_asked(e)
                        && matches!(p, Expr::Prop { .. })
                        && *last == Op::PropAsk
                    {
                        *last = Op::PropIsset;
                    }
                    e.emit(Op::NotNull);
                    if n + 1 < places.len() {
                        shorts.push(e.emit(Op::JumpIfFalse(0)));
                    }
                }
                if !shorts.is_empty() {
                    let done = e.emit(Op::Jump(0));
                    let here = e.here();
                    for s in shorts {
                        e.patch(s, here);
                    }
                    let f = self.lit(Lit::Bool(false));
                    e.emit(Op::Lit(f));
                    let here = e.here();
                    e.patch(done, here);
                }
            }
            Expr::Empty(x) => {
                self.ask(e, x)?;
                // The last property `empty` asks after is asked as `isset` asks, then read.
                if let Some(last) = last_asked(e)
                    && matches!(**x, Expr::Prop { .. })
                    && *last == Op::PropAsk
                {
                    *last = Op::PropEmpty;
                }
                if let Some(last) = last_asked(e)
                    && matches!(**x, Expr::Dim(..))
                    && *last == Op::DimAsk
                {
                    *last = Op::DimEmpty;
                }
                e.emit(Op::Unary(UnOp::Not));
            }
            Expr::Include(kind, path, line) => {
                self.expr(e, path)?;
                e.at_line(*line);
                e.emit(Op::Include(*kind));
            }
            Expr::Print(x, line) => {
                self.expr(e, x)?;
                e.at_line(*line);
                e.emit(Op::Print);
            }
            Expr::Dir => {
                let l = self.lit(Lit::Str(self.dir.as_slice().into()));
                e.emit(Op::Lit(l));
            }
            Expr::File => {
                let l = self.lit(Lit::Str(self.path.as_slice().into()));
                e.emit(Op::Lit(l));
            }
            Expr::Line(n) => {
                let l = self.lit(Lit::Int(*n as i64));
                e.emit(Op::Lit(l));
            }
            Expr::Spread(_, line) | Expr::Named { line, .. } => {
                e.at_line(*line);
                return self.refuse(e, "a spread or a named argument where PHP takes neither");
            }
            Expr::Refused { what, line } => {
                e.at_line(*line);
                return self.refuse(e, *what);
            }
            Expr::ConstName { name, form, line } => {
                e.at_line(*line);
                match self.constant_op(name, *form) {
                    Ok(op) => {
                        e.emit(op);
                    }
                    Err(what) => return self.refuse(e, what),
                }
            }
        }
        Ok(())
    }
}

/// Whether an expression is one PHP takes as a constant expression, as a parameter's default
/// must be: literals, and operators, arrays and their elements made of them.
pub(crate) fn constant(x: &Expr<'_>) -> bool {
    let mut parts = vec![x];
    while let Some(x) = parts.pop() {
        match x {
            Expr::Null
            | Expr::Bool(_)
            | Expr::Int(_)
            | Expr::Float(_)
            | Expr::Str(_)
            | Expr::Dir
            | Expr::File
            | Expr::Line(_)
            | Expr::Refused { .. }
            | Expr::ConstName { .. }
            | Expr::InstanceOf(..)
            | Expr::ObjectCast(..) => {}
            Expr::Interp(text, _) if text.iter().all(|p| matches!(p, Part::Text(_))) => {}
            Expr::Array(items, _, _) => {
                for item in items {
                    if item.by_ref.is_some() {
                        return false;
                    }
                    parts.extend(&item.key);
                    parts.push(&item.value);
                }
            }
            Expr::Unary(_, a, _) => parts.push(a),
            Expr::Bin(_, a, b, _) | Expr::Coalesce(a, b) | Expr::Dim(a, Some(b), _) => {
                parts.push(a);
                parts.push(b);
            }
            Expr::Ternary(c, t, o) => {
                parts.push(c);
                parts.extend(t.as_deref());
                parts.push(o);
            }
            _ => return false,
        }
    }
    true
}

/// Whether an expression names a slot: a variable, or an element of one.
fn is_place(x: &Expr<'_>) -> bool {
    let mut at = x;
    loop {
        match at {
            Expr::Var(..) | Expr::VarVar(..) => return true,
            Expr::Dim(base, _, _) => at = base,
            _ => return false,
        }
    }
}

/// Whether an expression is `$GLOBALS` itself, unindexed.
fn is_globals(x: &Expr<'_>) -> bool {
    matches!(x, Expr::Var(name, _) if *name == GLOBALS)
}

/// The step `isset` or `empty` compiled last: the last instruction, or the one before the
/// letting go of a chain's computed keys.
fn last_asked(e: &mut Emitter) -> Option<&mut Op> {
    let ops = &mut e.code.ops;
    let at = match ops.last() {
        Some(Op::DropUnder(_)) => ops.len().checked_sub(2)?,
        _ => ops.len().checked_sub(1)?,
    };
    ops.get_mut(at)
}

/// Whether an expression is `$this` itself.
/// Whether an argument is an expression PHP cannot pass by reference and throws for there: a
/// value, an operator's result, an assignment's, a constant; not a variable, `$this`, a call's
/// result, `new`, nor an assignment by reference.
fn no_variable(x: &Expr<'_>) -> bool {
    matches!(
        x,
        Expr::Null
            | Expr::Bool(_)
            | Expr::Int(_)
            | Expr::Float(_)
            | Expr::Str(_)
            | Expr::Interp(..)
            | Expr::Unary(..)
            | Expr::Cast(..)
            | Expr::Bin(..)
            | Expr::Coalesce(..)
            | Expr::Ternary(..)
            | Expr::Assign(..)
            | Expr::AssignOp(..)
            | Expr::AssignCoalesce(..)
            | Expr::IncDec { .. }
            | Expr::Array(..)
            | Expr::Match { .. }
            | Expr::Isset(_)
            | Expr::Empty(_)
            | Expr::Print(..)
            | Expr::Dir
            | Expr::File
            | Expr::Line(_)
            | Expr::ConstName { .. }
            | Expr::ClassConst { .. }
            | Expr::ClassName(..)
            | Expr::InstanceOf(..)
            | Expr::Clone { .. }
            | Expr::ObjectCast(..)
            | Expr::Magic(..)
    )
}

fn is_this(x: &Expr<'_>) -> bool {
    matches!(x, Expr::Var(b"this", _))
}

/// Whether PHP compiles `sprintf(format, ...)`, neither spread nor named, as an instruction of its
/// own: where its format is a string it holds as it compiles whose every conversion is `%s` or
/// `%d`, `%%` aside, one for each argument after it (read off the oracle). Some(false) where whp
/// cannot tell: a format PHP may work out while compiling and whp does not.
fn sprintf_inline(args: &[Expr<'_>]) -> Option<bool> {
    let format = match format_folded(args.first()?, FIXED_DEPTH) {
        Ok(f) => f?,
        Err(()) => return Some(false),
    };
    let mut conversions = 0;
    let mut bytes = format.iter();
    while let Some(&b) = bytes.next() {
        if b == b'%' {
            match bytes.next() {
                Some(b's' | b'd') => conversions += 1,
                Some(b'%') => {}
                _ => return None,
            }
        }
    }
    (conversions + 1 == args.len()).then_some(true)
}

/// The string `x` is once PHP has compiled it: its bytes where whp works them out, none where it
/// is computed as the page runs, an error where whp cannot tell, as past `depth` levels down.
fn format_folded(x: &Expr<'_>, depth: u32) -> Result<Option<Vec<u8>>, ()> {
    if depth == 0 {
        return Err(());
    }
    let format_folded = |x| format_folded(x, depth - 1);
    match x {
        Expr::Str(s) => Ok(Some(s.to_vec())),
        Expr::Int(i) => Ok(Some(i.to_string().into_bytes())),
        Expr::Interp(parts, _) => {
            let mut s = Vec::new();
            for p in parts {
                match p {
                    Part::Text(t) => s.extend_from_slice(t),
                    Part::Expr(_) => return Ok(None),
                }
            }
            Ok(Some(s))
        }
        Expr::Bin(BinOp::Concat, a, b, _) => match (format_folded(a), format_folded(b)) {
            (Ok(Some(mut a)), Ok(Some(b))) => {
                a.extend_from_slice(&b);
                Ok(Some(a))
            }
            (Ok(None), _) | (_, Ok(None)) => Ok(None),
            _ => Err(()),
        },
        x if fixed(x, FIXED_DEPTH) == Fixed::Computed => Ok(None),
        _ => Err(()),
    }
}

/// Whether PHP compiles `in_array(value, array, strict)` as an instruction that takes its
/// arguments as a call takes them, which it does for an array of constants and a `strict` absent
/// or a constant, where the array is empty, or with `strict` true every value is an int or a
/// string, or without it every value is a string not numeric (read off the oracle). None where
/// whp cannot tell: an array or a `strict` PHP may work out while compiling and whp does not.
fn in_array_inline(args: &[Expr<'_>]) -> Option<bool> {
    let (Some(array), 2..=3) = (args.get(1), args.len()) else {
        return Some(false);
    };
    let unworked = |x: &Expr<'_>| match fixed(x, FIXED_DEPTH) {
        Fixed::Computed => Some(false),
        _ => None,
    };
    // A constant the page defines PHP reads as the page runs, so the array is no constant.
    let defined = |x: &Expr<'_>| {
        matches!(x, Expr::ConstName { name, .. }
            if crate::builtins::php_defines(name, false) == Ok(false))
    };
    let Some(Konst::Array(items)) = konst(array) else {
        return match array {
            Expr::Array(items, ..) if items.iter().any(|it| defined(&it.value)) => Some(false),
            _ => unworked(array),
        };
    };
    let strict = match args.get(2) {
        None => false,
        Some(s) => match konst(s) {
            Some(Konst::Lit(l)) => lit_truthy(&l),
            Some(_) => return Some(false),
            None => return unworked(s),
        },
    };
    Some(items.iter().all(|(_, v)| match v {
        Konst::Lit(Lit::Int(_)) => strict,
        Konst::Lit(Lit::Str(s)) => {
            use crate::value::{Numeric, numeric};
            strict || matches!(numeric(s), Numeric::Leading | Numeric::No)
        }
        _ => false,
    }))
}

/// Whether a literal is true where PHP reads it as a bool.
fn lit_truthy(l: &Lit) -> bool {
    match l {
        Lit::Null => false,
        Lit::Bool(b) => *b,
        Lit::Int(i) => *i != 0,
        Lit::Float(bits) => f64::from_bits(*bits) != 0.0,
        Lit::Str(s) => !(s.is_empty() || &**s == b"0"),
    }
}

/// Whether PHP makes the call of `name`, written as `form` (`global` where it names the global
/// function as written), with `args`, an instruction that reads its variables itself, as
/// [`crate::builtins::own_instruction`] says. One that answers alone is made only where the name
/// is known as the page compiles, one that runs as a call also by an unqualified name in a
/// namespace; neither for a spread, a named argument, or an `in_array` PHP compiles as an
/// instruction that takes its arguments as a call does ([`in_array_inline`]).
fn own_instruction(name: &[u8], form: Form, global: bool, args: &[Expr<'_>]) -> Option<bool> {
    if in_prelude()
        || args
            .iter()
            .any(|a| matches!(a, Expr::Spread(..) | Expr::Named { .. } | Expr::Fcc(_)))
    {
        return None;
    }
    let key = name.to_ascii_lowercase();
    // By an unqualified name in a namespace PHP cannot tell it is PHP's own, and makes the call.
    if key == b"in_array" && global && in_array_inline(args) == Some(true) {
        return None;
    }
    match crate::builtins::own_instruction(&key, args.len())? {
        true if global => Some(true),
        false if global || form == Form::Unqualified => Some(false),
        _ => None,
    }
}

/// Whether a place through a property starts where the body `e` compiles can name it as a
/// place: at a variable, `$this` in a method that is not static, `$$name`, a static property, or
/// `$GLOBALS[k]`.
fn place_rooted(e: &Emitter, x: &Expr<'_>) -> bool {
    let mut at = x;
    let mut first_key = false;
    loop {
        match at {
            Expr::Dim(base, key, _) => {
                first_key = key.is_some();
                at = base;
            }
            Expr::Prop {
                base,
                nullsafe: false,
                ..
            } => {
                first_key = false;
                at = base;
            }
            _ => break,
        }
    }
    match at {
        Expr::Var(name, _) if *name == GLOBALS => first_key,
        Expr::Var(b"this", _) => e.closure || (e.class.is_some() && !e.is_static),
        Expr::Var(name, _) => !PREDEFINED.contains(name),
        Expr::VarVar(..) | Expr::StaticProp { .. } => true,
        _ => false,
    }
}

/// Whether an expression is a property, or an element of one at any depth.
fn through_prop(x: &Expr<'_>) -> bool {
    let mut at = x;
    loop {
        match at {
            Expr::Prop {
                nullsafe: false, ..
            } => return true,
            Expr::Dim(base, _, _) => at = base,
            _ => return false,
        }
    }
}

/// The line of an `(object)` cast or an `instanceof` inside a parameter's default, which PHP does
/// not take as a constant expression.
fn object_cast_in(x: &Expr<'_>) -> Option<u32> {
    // The parts still to look in, the next one last.
    let mut parts = vec![x];
    while let Some(x) = parts.pop() {
        match x {
            Expr::ObjectCast(_, line) | Expr::InstanceOf(_, _, line) => return Some(*line),
            Expr::Array(items, _, _) => {
                for item in items.iter().rev() {
                    parts.push(&item.value);
                    parts.extend(&item.key);
                }
            }
            Expr::Unary(_, a, _) => parts.push(a),
            Expr::Bin(_, a, b, _) | Expr::Coalesce(a, b) => {
                parts.push(b);
                parts.push(a);
            }
            Expr::Dim(a, b, _) => {
                parts.extend(b.as_deref());
                parts.push(a);
            }
            Expr::Ternary(c, t, o) => {
                parts.push(o);
                parts.extend(t.as_deref());
                parts.push(c);
            }
            _ => {}
        }
    }
    None
}

/// A property's default as whp computes it: a literal, a number with its sign, or an array of
/// them. None for any other expression. It goes as deep as the arrays and signs nest, which the
/// parser bounds.
pub(crate) fn konst(x: &Expr<'_>) -> Option<Konst> {
    let number = |x: &Expr<'_>| match konst(x)? {
        Konst::Lit(Lit::Int(i)) => Some(Num::Int(i)),
        Konst::Lit(Lit::Float(bits)) => Some(Num::Float(f64::from_bits(bits))),
        _ => None,
    };
    Some(Konst::Lit(match x {
        Expr::Null => Lit::Null,
        Expr::Bool(b) => Lit::Bool(*b),
        Expr::Int(i) => Lit::Int(*i),
        Expr::Float(f) => Lit::Float(f.to_bits()),
        Expr::Str(s) => Lit::Str(s.as_slice().into()),
        Expr::Interp(parts, _) => {
            let mut s = Vec::new();
            for p in parts {
                match p {
                    Part::Text(t) => s.extend_from_slice(t),
                    Part::Expr(_) => return None,
                }
            }
            Lit::Str(s.into())
        }
        Expr::Unary(UnOp::Plus, a, _) => match number(a)? {
            Num::Int(i) => Lit::Int(i),
            Num::Float(f) => Lit::Float(f.to_bits()),
        },
        Expr::Unary(UnOp::Neg, a, _) => match number(a)? {
            Num::Int(i) => match i.checked_neg() {
                Some(n) => Lit::Int(n),
                None => Lit::Float((-(i as f64)).to_bits()),
            },
            Num::Float(f) => Lit::Float((-f).to_bits()),
        },
        Expr::Array(items, _, _) => {
            let mut out = Vec::new();
            for item in items {
                if item.by_ref.is_some() {
                    return None;
                }
                let key = match &item.key {
                    None => None,
                    Some(k) => match konst(k)? {
                        Konst::Lit(l) => Some(l),
                        _ => return None,
                    },
                };
                out.push((key, konst(&item.value)?));
            }
            return Some(Konst::Array(out));
        }
        _ => return None,
    }))
}

/// A number, as a default computes it.
enum Num {
    Int(i64),
    Float(f64),
}

/// The line of a `new` in a default, which PHP rejects in a property's default and whp does not
/// run in a parameter's.
fn new_line(x: &Expr<'_>) -> Option<u32> {
    // The parts still to look in, the next one last.
    let mut parts = vec![x];
    while let Some(x) = parts.pop() {
        match x {
            Expr::New { line, .. } => return Some(*line),
            Expr::Array(items, _, _) => {
                for item in items.iter().rev() {
                    parts.push(&item.value);
                    parts.extend(&item.key);
                }
            }
            Expr::Unary(_, a, _) | Expr::Cast(_, a, _) => parts.push(a),
            Expr::Bin(_, a, b, _) | Expr::Coalesce(a, b) => {
                parts.push(b);
                parts.push(a);
            }
            Expr::Ternary(c, t, o) => {
                parts.push(o);
                parts.extend(t.as_deref());
                parts.push(c);
            }
            _ => {}
        }
    }
    None
}

/// Where a statement stands: inside a function that returns by reference, or not.
#[derive(Clone, Copy)]
struct Ctx {
    ret_ref: bool,
}

impl Ctx {
    const TOP: Ctx = Ctx { ret_ref: false };
}

thread_local! {
    /// Whether the walk of [`first_unrun`] is in a method's body, where `$this` is read.
    static IN_METHOD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the walk of [`first_unrun`] is in a method's body.
fn in_method() -> bool {
    IN_METHOD.with(|m| m.get())
}

/// Runs `walk` in a method's body where `method`, or in a function's, then goes back to where
/// the walk was.
fn walking<T>(method: bool, walk: impl FnOnce() -> T) -> T {
    let was = IN_METHOD.with(|m| m.replace(method));
    let found = walk();
    IN_METHOD.with(|m| m.set(was));
    found
}

/// Whether method `f` may stand where `g` stands, their parameters untyped: as many parameters
/// or more, no more of them required, each of `g`'s taken by reference where `g` takes it, a
/// reference returned where `g` returns one, and `g`'s return type declared where it declares
/// one, `mixed` taking any but `void`.
fn fits(f: &Function, g: &Function, this: &[u8], is_a: crate::types::IsA<'_>) -> bool {
    fits_params(f, g, this, is_a) && fits_return(f, g, this, is_a)
}

/// Whether method `f`'s return type may stand where `g`'s stands, as [`fits`] reads it.
fn fits_return(f: &Function, g: &Function, this: &[u8], is_a: crate::types::IsA<'_>) -> bool {
    use crate::types::within;
    let untyped = |r: Returns| matches!(r, Returns::Untyped | Returns::WillChange);
    match &g.ret {
        // A return type declared narrows or stays, and is never left out, even where it is
        // `mixed`; one left out is `mixed`, which only `#[\ReturnTypeWillChange]` lets a type
        // narrow without.
        Some(_) if f.ret.is_none() && untyped(f.returns) => false,
        Some(theirs) => within(f.ret.as_ref(), Some(theirs), this, is_a) == Some(true),
        None => {
            untyped(g.returns)
                || f.returns == g.returns
                || (g.returns == Returns::Mixed
                    && !untyped(f.returns)
                    && f.returns != Returns::Void)
                || (g.returns == Returns::Iface(b"traversable")
                    && matches!(f.returns, Returns::Iface(_)))
        }
    }
}

/// Whether method `f`'s parameters may stand where `g`'s stand, as [`fits`] reads them, and its
/// reference returned where `g` returns one.
fn fits_params(f: &Function, g: &Function, this: &[u8], is_a: crate::types::IsA<'_>) -> bool {
    use crate::types::within;
    // Each parameter takes what it took, or more.
    let params = (0..g.params.len().min(f.params.len())).all(|n| {
        let none = None;
        let (theirs, mine) = (
            g.types.get(n).unwrap_or(&none),
            f.types.get(n).unwrap_or(&none),
        );
        within(theirs.as_ref(), mine.as_ref(), this, is_a) == Some(true)
    });
    params
        && f.params.len() >= g.params.len()
        && f.required <= g.required
        && g.by_ref.iter().zip(&f.by_ref).all(|(a, b)| a == b)
        && (!g.returns_ref || f.returns_ref)
}

/// What a class's traits give it: their methods, each with the name and visibility the class
/// takes it by, and their properties and constants, each with the trait that declares it.
#[derive(Default)]
struct Taken<'d, 'w> {
    methods: Vec<Took<'d, 'w>>,
    members: Vec<(&'w [u8], &'d Member<'w>)>,
}

/// One method a trait gives a class: the trait that declares it, as declared, the method, and
/// the name and visibility the class takes it by.
#[derive(Clone)]
struct Took<'d, 'w> {
    from: &'w [u8],
    method: &'d crate::parse::Method<'w>,
    name: Box<[u8]>,
    vis: Visibility,
    /// Whether the class takes it final: declared so, or taken `as final`.
    fin: bool,
}

/// Why a class's traits give it nothing.
enum Composing<'d, 'w> {
    /// A trait the page does not declare: PHP looks for it when the statement runs.
    Missing,
    /// One PHP rejects or throws for as it links the class.
    Rejected(&'static str),
    /// A trait's method that does not fit the abstract one of another trait it stands for: the
    /// abstract one, then the one with a body, each with the trait that declares it.
    #[allow(clippy::type_complexity)]
    Unfit(
        (&'w [u8], &'d crate::parse::Method<'w>),
        (&'w [u8], &'d crate::parse::Method<'w>),
    ),
}

/// Whether method `m`, with a body, may stand for abstract method `a`, as written: yes where the
/// two declare the same; no where `m` takes fewer parameters than `a`, needs more than `a`
/// gives, or differs in being static; none where whp cannot tell.
fn stands_for(m: &crate::parse::Method<'_>, a: &crate::parse::Method<'_>) -> Option<bool> {
    if m.modifiers.is_static != a.modifiers.is_static {
        return Some(false);
    }
    if same_signature(m, a) {
        return Some(true);
    }
    let required = m
        .params
        .iter()
        .filter(|p| p.param.default.is_none() && !p.param.variadic)
        .count();
    if m.params.len() < a.params.len() || required > a.params.len() {
        return Some(false);
    }
    None
}

/// The signature of method `m` as written in a class or a trait, named in class `owner`, as
/// PHP's messages print it, its types read in class `class`: none where whp does not know how
/// PHP prints a part of it.
fn written_signature(owner: &[u8], m: &crate::parse::Method<'_>, class: &[u8]) -> Option<Vec<u8>> {
    let scope = crate::types::Scope {
        class: Some(class),
        parent: None,
        prop: false,
    };
    let mut out = Vec::new();
    if m.by_ref.is_some() {
        out.extend_from_slice(b"& ");
    }
    out.extend_from_slice(owner);
    out.extend_from_slice(b"::");
    out.extend_from_slice(m.name);
    out.push(b'(');
    // A default before a parameter the call must give PHP does not print.
    let required = m
        .params
        .iter()
        .rposition(|p| p.param.default.is_none() && !p.param.variadic)
        .map_or(0, |n| n + 1);
    for (k, p) in m.params.iter().enumerate() {
        let p = &p.param;
        let p_default = p.default.as_ref().filter(|_| k >= required);
        if k > 0 {
            out.extend_from_slice(b", ");
        }
        if let Some(t) = &p.ty {
            out.extend_from_slice(&crate::types::declared(t, true, scope).ok()?.shown());
            out.push(b' ');
        }
        if p.by_ref.is_some() {
            out.push(b'&');
        }
        if p.variadic {
            out.extend_from_slice(b"...");
        }
        if !p.name.starts_with(b"$") {
            out.push(b'$');
        }
        out.extend_from_slice(p.name);
        if let Some(d) = p_default {
            out.extend_from_slice(b" = ");
            out.extend_from_slice(&default_shown(d, p.default_names)?);
        }
    }
    out.push(b')');
    if let Some(t) = &m.returns {
        out.extend_from_slice(b": ");
        out.extend_from_slice(&crate::types::declared(t, false, scope).ok()?.shown());
    }
    Some(out)
}

/// What a class is refused as when it uses a class or an interface as a trait.
const NOT_A_TRAIT: &str = "a class or interface used as a trait, an error PHP throws";

/// The methods, properties and constants the traits of `uses` give the class or trait that
/// writes them, where it declares the methods named `own` itself: each trait's in the order
/// used, its own before those its traits give it; an alias before the method it names; a method
/// `insteadof` sets aside left out.
fn compose<'d, 'w>(
    asts: &HashMap<Box<[u8]>, Vec<&'d crate::parse::Class<'w>>>,
    uses: &[&crate::parse::TraitUse<'_>],
    own: &[&[u8]],
    depth: u32,
) -> Result<Taken<'d, 'w>, Composing<'d, 'w>> {
    use crate::parse::TraitRule;
    if depth > CONST_DEPTH {
        return Err(Composing::Rejected(
            "traits that use one another more deeply than whp composes",
        ));
    }
    let mut traits: Vec<&'d crate::parse::Class<'w>> = Vec::new();
    for u in uses {
        for t in &u.traits {
            match asts.get(t.to_ascii_lowercase().as_slice()).map(|v| &v[..]) {
                Some([one]) if one.kind == ClassKind::Trait => traits.push(one),
                Some([_]) => return Err(Composing::Rejected(NOT_A_TRAIT)),
                Some(_) => {
                    return Err(Composing::Rejected(
                        "a trait the page declares more than once",
                    ));
                }
                None => return Err(Composing::Missing),
            }
        }
    }
    let mut per: Vec<(&'d crate::parse::Class<'w>, Taken<'d, 'w>)> = Vec::new();
    for t in traits {
        let mut given = Taken::default();
        let mut names: Vec<&[u8]> = Vec::new();
        for m in &t.members {
            match m {
                Member::Method(x) => {
                    names.push(x.name);
                    given.methods.push(Took {
                        from: t.name,
                        method: x,
                        name: x.name.into(),
                        vis: x.modifiers.visibility.unwrap_or(Visibility::Public),
                        fin: x.modifiers.is_final,
                    });
                }
                Member::Property(_) | Member::Const(_) => given.members.push((t.name, m)),
                _ => {}
            }
        }
        let inner: Vec<&crate::parse::TraitUse<'_>> = t
            .members
            .iter()
            .filter_map(|m| match m {
                Member::Use(u) => Some(u),
                _ => None,
            })
            .collect();
        if !inner.is_empty() {
            let sub = compose(asts, &inner, &names, depth + 1)?;
            for x in sub.methods {
                if !names.iter().any(|n| n.eq_ignore_ascii_case(&x.name)) {
                    given.methods.push(x);
                }
            }
            given.members.extend(sub.members);
        }
        per.push((t, given));
    }
    let rules: Vec<&TraitRule<'_>> = uses.iter().flat_map(|u| &u.rules).collect();
    let used = |name: &[u8]| {
        per.iter()
            .position(|(t, _)| t.name.eq_ignore_ascii_case(name))
    };
    let has = |p: usize, m: &[u8]| {
        per[p]
            .1
            .methods
            .iter()
            .any(|x| x.name.eq_ignore_ascii_case(m))
    };
    let rejected = || Composing::Rejected(REJECTED);
    let mut excluded: Vec<(usize, Vec<u8>)> = Vec::new();
    for r in &rules {
        if let TraitRule::InsteadOf {
            trait_name,
            method,
            instead_of,
        } = r
        {
            let p = used(trait_name).ok_or_else(rejected)?;
            if !has(p, method) {
                return Err(rejected());
            }
            for o in instead_of {
                let q = used(o).ok_or_else(rejected)?;
                if q == p {
                    return Err(rejected());
                }
                excluded.push((q, method.to_ascii_lowercase()));
            }
        }
    }
    for r in &rules {
        if let TraitRule::Alias {
            trait_name, method, ..
        } = r
        {
            match trait_name {
                Some(t) => {
                    let p = used(t).ok_or_else(rejected)?;
                    if !has(p, method) {
                        return Err(rejected());
                    }
                }
                None => {
                    if (0..per.len()).filter(|&p| has(p, method)).count() != 1 {
                        return Err(rejected());
                    }
                }
            }
        }
    }
    let mut out = Taken::default();
    for (p, (t, given)) in per.iter().enumerate() {
        for x in &given.methods {
            let mut vis = x.vis;
            let mut fin = x.fin;
            for r in &rules {
                let TraitRule::Alias {
                    trait_name,
                    method,
                    visibility,
                    alias,
                    modifier,
                } = r
                else {
                    continue;
                };
                if !method.eq_ignore_ascii_case(&x.name)
                    || trait_name.is_some_and(|n| !n.eq_ignore_ascii_case(t.name))
                {
                    continue;
                }
                // `as final` makes the method the class takes final.
                let made_final = matches!(modifier, Some((crate::lex::Kw::Final, _)));
                match alias {
                    Some(a) => out.methods.push(Took {
                        name: (*a).into(),
                        vis: visibility.unwrap_or(x.vis),
                        fin: x.fin || made_final,
                        ..x.clone()
                    }),
                    None => {
                        vis = visibility.unwrap_or(vis);
                        fin |= made_final;
                    }
                }
            }
            let lower = x.name.to_ascii_lowercase();
            if !excluded.iter().any(|(q, m)| *q == p && *m == lower) {
                out.methods.push(Took {
                    vis,
                    fin,
                    ..x.clone()
                });
            }
        }
        out.members.extend(given.members.iter().copied());
    }
    // Two traits' methods of one name the class does not declare itself collide, unless all but
    // one are abstract: the first with a body is taken.
    let mut kept: Vec<Took<'d, 'w>> = Vec::new();
    for x in out.methods {
        if own.iter().any(|n| n.eq_ignore_ascii_case(&x.name)) {
            continue;
        }
        match kept
            .iter()
            .position(|k| k.name.eq_ignore_ascii_case(&x.name))
        {
            None => kept.push(x),
            Some(n) => {
                // The one with a body must fit the abstract one it stands for.
                let pair = match (kept[n].method.body.is_some(), x.method.body.is_some()) {
                    (true, true) => return Err(rejected()),
                    (false, true) => Some((&x, &kept[n])),
                    (true, false) => Some((&kept[n], &x)),
                    (false, false) => None,
                };
                if let Some((concrete, abstract_one)) = pair {
                    match stands_for(concrete.method, abstract_one.method) {
                        Some(true) => {}
                        Some(false) => {
                            return Err(Composing::Unfit(
                                (abstract_one.from, abstract_one.method),
                                (concrete.from, concrete.method),
                            ));
                        }
                        None => return Err(Composing::Rejected(TRAIT_ABSTRACT)),
                    }
                }
                if !kept[n].method.body.is_some() && x.method.body.is_some() {
                    kept[n] = x;
                }
            }
        }
    }
    out.methods = kept;
    Ok(out)
}

/// The visibility a modifier gives, public where it gives none.
fn vis_of(m: &Modifiers) -> Visibility {
    m.visibility.unwrap_or(Visibility::Public)
}

/// Who may write a property its modifiers declare, where narrower than who may read it: its
/// `private(set)` or `protected(set)`, or, for a `readonly` one without, `protected(set)` where
/// it is public.
fn set_vis_of(m: &Modifiers, readonly: bool) -> Option<Visibility> {
    m.set_visibility.or_else(|| {
        readonly.then(|| match vis_of(m) {
            Visibility::Public => Visibility::Protected,
            v => v,
        })
    })
}

/// Whether PHP rejects a property's modifiers and type as it compiles its class, `readonly`
/// where the class is: a type no property takes; `readonly`, `private(set)` or
/// `protected(set)` without a type, or on a static property; a set visibility wider than the
/// property's own; `final` with `private`.
fn prop_rejected(m: &Modifiers, ty: Option<&TypeDecl<'_>>, class_readonly: bool) -> bool {
    let readonly = m.is_readonly || class_readonly;
    let narrowed = readonly || m.set_visibility.is_some();
    ty.is_some_and(|t| t.single().is_some_and(|t| rejected_prop_type(&t)))
        || (narrowed && (ty.is_none() || m.is_static))
        || (m.is_final && vis_of(m) == Visibility::Private)
        || m.set_visibility.is_some_and(|s| rank(s) < rank(vis_of(m)))
}

/// What a method meets that takes the place of a trait's abstract method declaring other types.
const TRAIT_ABSTRACT: &str =
    "a method in place of a trait's abstract method that declares other types or parameters";

/// Whether a value of type `sub` may not stand where `sup` is declared whatever classes they
/// name: `sup` is not `mixed`, and `sub` takes one of PHP's own kinds `sup` takes no part of, or
/// names a class where `sup` takes none, nor `object` nor `callable`.
fn apart(sub: &Declared, sup: &Declared) -> bool {
    use crate::types::{ARRAY, BOOL, FALSE, FLOAT, INT, MIXED, NULL, OBJECT, STATIC, STRING, TRUE};
    if sup.has(MIXED) {
        return false;
    }
    let covers = |k: u16| match k {
        TRUE | FALSE => sup.has(k | BOOL),
        INT => sup.has(INT | FLOAT),
        _ => sup.has(k),
    };
    let kinds = [INT, FLOAT, STRING, BOOL, TRUE, FALSE, NULL, ARRAY];
    let classes = |d: &Declared| !d.classes.is_empty() || !d.groups.is_empty() || d.has(STATIC);
    kinds.iter().any(|&k| sub.has(k) && !covers(k))
        || (classes(sub) && !classes(sup) && !sup.has(OBJECT | crate::types::CALLABLE))
}

/// A parameter's default `d` as PHP's messages print it in a signature, `names` where it names a
/// constant: none where whp does not know how PHP prints it.
fn default_shown(d: &Expr<'_>, names: bool) -> Option<Vec<u8>> {
    let number = |d: &Expr<'_>| -> Option<Vec<u8>> {
        match d {
            Expr::Int(n) => Some(n.to_string().into_bytes()),
            Expr::Float(x) => {
                let mut out = Vec::new();
                crate::print::echo(*x, &mut out);
                Some(out)
            }
            _ => None,
        }
    };
    if names {
        return match d {
            Expr::ConstName { name, .. } => Some(name.strip_prefix(b"\\").unwrap_or(name).to_vec()),
            Expr::ClassConst {
                class,
                name: MemberName::Named(n),
                ..
            } => {
                let class: &[u8] = match class {
                    ClassRef::SelfClass => b"self",
                    ClassRef::Parent => b"parent",
                    ClassRef::Static => b"static",
                    _ => return None,
                };
                Some([class, b"::", n].concat())
            }
            _ => None,
        };
    }
    match d {
        Expr::Null => Some(b"null".to_vec()),
        Expr::Bool(b) => Some(if *b {
            b"true".to_vec()
        } else {
            b"false".to_vec()
        }),
        Expr::Int(_) | Expr::Float(_) => number(d),
        Expr::Unary(UnOp::Neg, a, _) => number(a).map(|n| [&b"-"[..], &n].concat()),
        Expr::Line(n) => Some(n.to_string().into_bytes()),
        Expr::Str(s) if !s.iter().any(|&b| b == b'\'' || b == b'\\') => {
            let cut = s.len() > 10;
            let shown = &s[..s.len().min(10)];
            Some([&b"'"[..], shown, if cut { b"..." } else { b"" }, b"'"].concat())
        }
        Expr::Array(items, _, _) if items.is_empty() => Some(b"[]".to_vec()),
        Expr::Array(..) => Some(b"[...]".to_vec()),
        _ => None,
    }
}

/// Whether two methods declare the same parameters, by reference or not, with the same types and
/// defaults or none, and the same return type, as written.
fn same_signature(a: &crate::parse::Method<'_>, b: &crate::parse::Method<'_>) -> bool {
    let ty = |t: &Option<TypeDecl<'_>>| t.as_ref().map(|t| (t.spelled(), t.nullable));
    a.params.len() == b.params.len()
        && a.params.iter().zip(&b.params).all(|(p, q)| {
            ty(&p.param.ty) == ty(&q.param.ty)
                && p.param.by_ref.is_some() == q.param.by_ref.is_some()
                && p.param.default.is_some() == q.param.default.is_some()
                && p.param.variadic == q.param.variadic
        })
        && ty(&a.returns) == ty(&b.returns)
        && a.by_ref.is_some() == b.by_ref.is_some()
}

/// Whether two properties' declared types are the one type.
fn same_type(a: Option<&PropType>, b: Option<&PropType>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.set.same(&b.set),
        _ => false,
    }
}

/// Whether an enum may not declare the method lowercased `key`: a magic method but `__call`,
/// `__callStatic` and `__invoke`, or one PHP gives the enum, `cases`, and for a backed one
/// `from` and `tryFrom`.
fn enum_forbids(key: &[u8], backed: bool) -> bool {
    let magic =
        key == b"__construct" || key == b"__destruct" || MAGIC_SHAPES.iter().any(|s| *s.0 == *key);
    let allowed = matches!(key, b"__call" | b"__callstatic" | b"__invoke");
    (magic && !allowed) || key == b"cases" || (backed && matches!(key, b"from" | b"tryfrom"))
}

/// A type PHP rejects on a property as it compiles the class.
fn rejected_prop_type(t: &Type<'_>) -> bool {
    let lower = t.name.to_ascii_lowercase();
    matches!(
        lower.as_slice(),
        b"static" | b"callable" | b"void" | b"never"
    ) || (t.nullable && lower == b"mixed")
}

/// What a property typed `self` or `parent` in a trait meets: PHP prints the type as written.
const TRAIT_SELF: &str = "a trait's property typed self or parent";

/// A property's type as whp runs it, declared in class `class` (by its name as declared) whose
/// parent its declaration writes `parent`, or in a trait where `class` is none: `self` and
/// `parent` naming those classes. What PHP rejects in it, or whp does not run, is named.
pub(crate) fn prop_type(
    t: &TypeDecl<'_>,
    class: Option<&[u8]>,
    parent: Option<&[u8]>,
) -> Result<PropType, &'static str> {
    let names_own = t.names.iter().any(|n| {
        n.plain && (n.text.eq_ignore_ascii_case(b"self") || n.text.eq_ignore_ascii_case(b"parent"))
    });
    if class.is_none() && names_own {
        return Err(TRAIT_SELF);
    }
    let scope = crate::types::Scope {
        class: class.or(Some(b"")),
        parent,
        prop: true,
    };
    let set = crate::types::declared(t, false, scope).map_err(|(what, _)| what)?;
    Ok(PropType {
        shown: set.shown().into(),
        set,
    })
}

/// A constant's type, as [`prop_type`] reads a property's.
fn const_type(t: &Type<'_>, class: &[u8], parent: Option<&[u8]>) -> Result<PropType, &'static str> {
    let decl = TypeDecl {
        names: vec![crate::parse::TypeName {
            text: t.name,
            plain: !t.name.contains(&b'\\'),
            group: 0,
        }],
        nullable: t.nullable,
        unrun: None,
        line: t.line,
    };
    prop_type(&decl, Some(class), parent)
}

/// A typed property's literal default as PHP keeps it: an int for a float property becomes the
/// float.
fn typed_lit(l: Lit, ty: Option<&PropType>) -> Lit {
    match (l, ty) {
        (Lit::Int(i), Some(t))
            if t.has(crate::types::FLOAT) && !t.has(crate::types::INT | crate::types::MIXED) =>
        {
            Lit::Float((i as f64).to_bits())
        }
        (l, _) => l,
    }
}

/// Whether a literal default fits a property's type as PHP checks it as it compiles the class:
/// a value of the type, null for a nullable one, an int for a float one, anything for `mixed`.
fn default_fits(t: &PropType, x: &Expr<'_>) -> Option<bool> {
    use crate::types::{ARRAY, BOOL, FALSE, FLOAT, INT, MIXED, NULL, STRING, TRUE};
    let k = konst(x)?;
    let has = |kinds: u16| t.has(kinds | MIXED);
    Some(match k {
        Konst::Lit(Lit::Null) => has(NULL),
        Konst::Lit(Lit::Int(_)) => has(INT | FLOAT),
        Konst::Lit(Lit::Float(_)) => has(FLOAT),
        Konst::Lit(Lit::Str(_)) => has(STRING),
        Konst::Lit(Lit::Bool(b)) => has(BOOL | if b { TRUE } else { FALSE }),
        Konst::Array(_) => has(ARRAY),
        _ => return None,
    })
}

/// The line of the first modifier PHP rejects as it reads the page, before it compiles any of
/// it: one written twice or a second visibility, `static` or `abstract` on a constant, and
/// `final` with `abstract` on a class or a method.
fn modifier_error(stmts: &[Stmt<'_>]) -> Option<u32> {
    crate::tree::classes(stmts).into_iter().find_map(|c| {
        if let Some(line) = c.modifiers.repeated {
            return Some(line);
        }
        if c.modifiers.is_final && c.modifiers.is_abstract {
            return Some(c.keyword);
        }
        c.members.iter().find_map(|m| match m {
            Member::Property(p) => p.modifiers.repeated,
            Member::Const(k) => k
                .modifiers
                .repeated
                .or((k.modifiers.is_static || k.modifiers.is_abstract).then_some(k.line)),
            Member::Method(m) => m.modifiers.repeated.or_else(|| {
                if m.modifiers.is_final && m.modifiers.is_abstract {
                    return Some(m.keyword);
                }
                m.params.iter().find_map(|p| p.modifiers.repeated)
            }),
            _ => None,
        })
    })
}

/// A magic method as PHP checks it as it compiles a class: by lowercased name, the number of
/// parameters it takes, whether it must be static (`Some(true)`) or must not be (`Some(false)`),
/// and the return type it may declare.
type MagicShape = (
    &'static [u8],
    Option<usize>,
    Option<bool>,
    Option<&'static [u8]>,
);

/// The magic methods PHP checks as it compiles a class.
const MAGIC_SHAPES: &[MagicShape] = &[
    (b"__get", Some(1), Some(false), None),
    (b"__set", Some(2), Some(false), Some(b"void")),
    (b"__isset", Some(1), Some(false), Some(b"bool")),
    (b"__unset", Some(1), Some(false), Some(b"void")),
    (b"__call", Some(2), Some(false), None),
    (b"__callstatic", Some(2), Some(true), None),
    (b"__tostring", Some(0), Some(false), Some(b"string")),
    (b"__debuginfo", Some(0), Some(false), None),
    (b"__serialize", Some(0), Some(false), Some(b"array")),
    (b"__unserialize", Some(1), Some(false), Some(b"void")),
    (b"__set_state", Some(1), Some(true), None),
    (b"__sleep", Some(0), Some(false), Some(b"array")),
    (b"__wakeup", Some(0), Some(false), Some(b"void")),
    (b"__clone", Some(0), Some(false), Some(b"void")),
    (b"__invoke", None, Some(false), None),
];

/// The last part of a full name: a class's name as its declaration writes it.
fn short_name(full: &[u8]) -> &[u8] {
    let at = full.iter().rposition(|&b| b == b'\\').map_or(0, |p| p + 1);
    &full[at..]
}

/// What PHP rejects first as it compiles class `c` by itself, needing no other class, and its
/// line. The warnings it prints on the way are noted.
fn own_error(c: &crate::parse::Class<'_>) -> Option<(&'static str, u32)> {
    let rejected = |line: u32| Some((REJECTED, line));
    let kind = c.kind;
    if RESERVED.contains(&short_name(c.name).to_ascii_lowercase().as_slice()) {
        return rejected(c.keyword);
    }
    if let Some(b) = c.backing
        && !matches!(b.name.to_ascii_lowercase().as_slice(), b"int" | b"string")
    {
        return rejected(b.line);
    }
    let mut props: Vec<&[u8]> = Vec::new();
    let mut consts: Vec<&[u8]> = Vec::new();
    let mut methods: Vec<Vec<u8>> = Vec::new();
    for m in &c.members {
        match m {
            Member::Property(p) => {
                if matches!(kind, ClassKind::Interface | ClassKind::Enum) || p.modifiers.is_abstract
                {
                    return rejected(p.line);
                }
                if prop_rejected(&p.modifiers, p.ty.as_ref(), c.modifiers.is_readonly) {
                    return rejected(p.line);
                }
                let readonly = p.modifiers.is_readonly || c.modifiers.is_readonly;
                for (name, default) in &p.items {
                    if props.contains(name) {
                        return rejected(p.line);
                    }
                    props.push(name);
                    if default.as_ref().and_then(new_line).is_some() {
                        return rejected(p.line);
                    }
                    if readonly && default.is_some() {
                        return rejected(p.line);
                    }
                    let class = (kind != ClassKind::Trait).then_some(c.name);
                    if let (Some(t), Some(d)) = (p.ty.as_ref(), default.as_ref())
                        && let Ok(t) = prop_type(t, class, c.extends.first().copied())
                        && default_fits(&t, d) == Some(false)
                    {
                        return rejected(p.line);
                    }
                }
            }
            Member::Const(k) => {
                let vis = vis_of(&k.modifiers);
                if (kind == ClassKind::Interface && vis != Visibility::Public)
                    || (k.modifiers.is_final && vis == Visibility::Private)
                {
                    return rejected(k.line);
                }
                for (name, value) in &k.items {
                    if name.eq_ignore_ascii_case(b"class")
                        || consts.contains(name)
                        || new_line(value).is_some()
                    {
                        return rejected(k.line);
                    }
                    if let Some(t) = &k.ty
                        && (rejected_prop_type(t)
                            || const_type(t, c.name, c.extends.first().copied())
                                .is_ok_and(|t| default_fits(&t, value) == Some(false)))
                    {
                        return rejected(k.line);
                    }
                    consts.push(name);
                }
            }
            Member::Case { name, value, line } => {
                if kind != ClassKind::Enum
                    || c.backing.is_some() != value.is_some()
                    || consts.contains(name)
                {
                    return rejected(*line);
                }
                consts.push(name);
            }
            Member::Use(u) => {
                if kind == ClassKind::Interface {
                    return rejected(u.line);
                }
            }
            Member::Method(m) => {
                let line = m.keyword;
                let md = &m.modifiers;
                let vis = vis_of(md);
                let key = m.name.to_ascii_lowercase();
                if kind == ClassKind::Interface {
                    if md.is_abstract
                        || md.is_final
                        || vis != Visibility::Public
                        || m.body.is_some()
                    {
                        return rejected(line);
                    }
                } else if md.is_abstract {
                    if m.body.is_some()
                        || kind == ClassKind::Enum
                        || (vis == Visibility::Private && kind != ClassKind::Trait)
                        || (kind == ClassKind::Class && !c.modifiers.is_abstract)
                    {
                        return rejected(line);
                    }
                } else if m.body.is_none() {
                    return rejected(line);
                }
                if methods.contains(&key) {
                    return rejected(line);
                }
                let special = key == b"__construct" || key == b"__destruct";
                if special
                    && (md.is_static
                        || m.returns.is_some()
                        || (key == b"__destruct" && !m.params.is_empty()))
                {
                    return rejected(line);
                }
                if let Some(&(_, count, must_static, returns)) =
                    MAGIC_SHAPES.iter().find(|s| *s.0 == *key)
                {
                    let bad_return = m.returns.as_ref().is_some_and(|t| {
                        returns.is_some_and(|r| {
                            t.single()
                                .is_none_or(|t| t.nullable || !t.name.eq_ignore_ascii_case(r))
                        })
                    });
                    if count.is_some_and(|n| n != m.params.len())
                        || must_static.is_some_and(|s| s != md.is_static)
                        || (count.is_some() && m.params.iter().any(|p| p.param.by_ref.is_some()))
                        || bad_return
                    {
                        return rejected(line);
                    }
                }
                // Promoted parameters belong to a constructor with a body.
                let promoted = m.params.iter().find(|p| p.modifiers.any());
                if let Some(p) = promoted
                    && (key != b"__construct" || m.body.is_none())
                {
                    return rejected(p.param.line);
                }
                for p in m.params.iter().filter(|p| p.modifiers.any()) {
                    if p.param.variadic {
                        return Some((VARIADIC_PROMOTED, p.param.line));
                    }
                    if prop_rejected(&p.modifiers, p.param.ty.as_ref(), c.modifiers.is_readonly) {
                        return rejected(p.param.line);
                    }
                }
                let at = crate::said::place(m.name);
                let warns = |text: Vec<u8>| {
                    crate::said::note(When::Compiling, at, E_COMPILE_WARNING, text, line);
                };
                if md.is_final && vis == Visibility::Private && key != b"__construct" {
                    warns(
                        b"Private methods cannot be final as they are never overridden by other \
                          classes"
                            .to_vec(),
                    );
                }
                if vis != Visibility::Public
                    && key != b"__clone"
                    && MAGIC_SHAPES.iter().any(|s| *s.0 == *key)
                {
                    warns(
                        [
                            &b"The magic method "[..],
                            c.name,
                            b"::",
                            m.name,
                            b"() must have public visibility",
                        ]
                        .concat(),
                    );
                }
                methods.push(key);
            }
        }
    }
    None
}

/// The type each parameter declares, in `scope`, where it declares one whp reads.
fn param_types(given: &[&Param<'_>], scope: crate::types::Scope<'_>) -> Vec<Option<Declared>> {
    given
        .iter()
        .map(|p| {
            p.ty.as_ref()
                .and_then(|t| crate::types::declared(t, true, scope).ok())
        })
        .collect()
}

/// The last parameter a call must pass: the last with no default that is not variadic.
fn last_required(given: &[&Param<'_>]) -> Option<usize> {
    given
        .iter()
        .rposition(|p| p.default.is_none() && !p.variadic)
}

/// Whether PHP marks parameter `p`, of type `t`, nullable as it compiles it: its default is null
/// and its type holds no null.
fn implicitly_nullable(p: &Param<'_>, t: Option<&Declared>) -> bool {
    match (t, &p.default) {
        (Some(t), Some(d)) => crate::types::implicitly_nullable(t, d, p.default_names),
        _ => false,
    }
}

/// Notes what PHP deprecates in the signature of the function or method it shows as `shown`,
/// each parameter's in order, its declared types `types`: a parameter it marks nullable, and an
/// optional one before the last required one, which it takes as required.
fn signature_says(shown: &[u8], given: &[&Param<'_>], types: &[Option<Declared>]) {
    let last = last_required(given);
    for (n, p) in given.iter().enumerate() {
        if p.variadic || p.default.is_none() {
            continue;
        }
        let text = if implicitly_nullable(p, types[n].as_ref()) {
            [
                shown,
                b"(): Implicitly marking parameter $",
                p.name,
                b" as nullable is deprecated, the explicit nullable type must be used instead",
            ]
            .concat()
        } else if let Some(r) = last.filter(|&r| r > n) {
            [
                shown,
                b"(): Optional parameter $",
                p.name,
                b" declared before required parameter $",
                given[r].name,
                b" is implicitly treated as a required parameter",
            ]
            .concat()
        } else {
            continue;
        };
        crate::said::note(
            When::Compiling,
            crate::said::place(p.name),
            E_DEPRECATED,
            text,
            p.line,
        );
    }
}

/// Notes PHP's deprecation of `_` as the name of class, interface, trait or enum `c`, in any
/// namespace, at its keyword's line.
fn underscore_says(c: &crate::parse::Class<'_>) {
    if c.name.rsplit(|&b| b == b'\\').next() != Some(b"_") {
        return;
    }
    let kind: &[u8] = match c.kind {
        ClassKind::Class => b"a class",
        ClassKind::Interface => b"an interface",
        ClassKind::Trait => b"a trait",
        ClassKind::Enum => b"an enum",
    };
    let text = [b"Using \"_\" as ", kind, b" name is deprecated since 8.4"].concat();
    crate::said::note(
        When::Compiling,
        crate::said::place(c.name),
        E_DEPRECATED,
        text,
        c.keyword,
    );
}

/// Notes what PHP deprecates in the signatures of trait `c`'s methods as it compiles the trait,
/// whether or not a class takes them.
fn trait_says(c: &crate::parse::Class<'_>) {
    let scope = crate::types::Scope {
        class: Some(c.name),
        parent: None,
        prop: false,
    };
    for m in &c.members {
        if let Member::Method(m) = m {
            let given: Vec<&Param<'_>> = m.params.iter().map(|p| &p.param).collect();
            let shown = [c.name, b"::", m.name].concat();
            signature_says(&shown, &given, &param_types(&given, scope));
            // And of the closures in its body, each named by where it is.
            let within = [&shown[..], b"()"].concat();
            let mut left: Vec<(Vec<u8>, &crate::parse::Closure<'_>)> = m
                .body
                .iter()
                .flat_map(|b| crate::tree::closures(b))
                .map(|k| (within.clone(), k))
                .collect();
            while let Some((within, k)) = left.pop() {
                let name = [
                    &b"{closure:"[..],
                    &within,
                    b":",
                    k.line.to_string().as_bytes(),
                    b"}",
                ]
                .concat();
                let given: Vec<&Param<'_>> = k.params.iter().collect();
                signature_says(&name, &given, &param_types(&given, scope));
                left.extend(
                    crate::tree::closures(&k.body)
                        .into_iter()
                        .map(|j| (name.clone(), j)),
                );
            }
        }
    }
}

/// What PHP says first as it compiles the page's classes by themselves, wherever they stand, in
/// the order the page writes them, and its line.
fn declared_error(stmts: &[Stmt<'_>]) -> Option<(&'static str, u32)> {
    crate::tree::classes(stmts).into_iter().find_map(own_error)
}

/// The function statements of a page's top level, its bare blocks' and its namespaces' among
/// them, in the order it writes them, each with the namespace it is declared in: the functions
/// declared with the page. `ns` is the namespace the statements are in.
fn top_functions<'a, 's>(
    stmts: &'a [Stmt<'s>],
    ns: &mut Option<&'s [u8]>,
    out: &mut Vec<(&'a crate::parse::Function<'s>, Option<&'s [u8]>)>,
) {
    for s in stmts {
        match &s.kind {
            StmtKind::Namespace { name, .. } => *ns = *name,
            StmtKind::NamespaceEnd => *ns = None,
            StmtKind::Function(f) => out.push((f, *ns)),
            StmtKind::Block(b) => top_functions(b, ns, out),
            _ => {}
        }
    }
}

/// What PHP rejects about where a page declares its namespaces, and the line: a namespace after
/// other code, braced and unbraced namespaces mixed, one inside another, code outside braced
/// ones, and `namespace` as a namespace's name.
fn namespace_error(stmts: &[Stmt<'_>]) -> Option<(&'static str, u32)> {
    // Whether the page's namespaces are braced, once one is declared.
    let mut braced_page: Option<bool> = None;
    let mut inside = false;
    let mut code = false;
    for s in stmts {
        match &s.kind {
            StmtKind::Namespace { name, braced } => {
                if inside {
                    return Some(("a namespace declared inside another", s.line));
                }
                if name.is_some_and(|n| n.eq_ignore_ascii_case(b"namespace")) {
                    return Some((
                        "'namespace' as a namespace's name, which PHP rejects",
                        s.line,
                    ));
                }
                match braced_page {
                    Some(b) if b != *braced => {
                        return Some(("braced and unbraced namespaces mixed", s.line));
                    }
                    None if code => return Some(("a namespace after other code", s.line)),
                    _ => {}
                }
                braced_page = Some(*braced);
                inside = *braced;
            }
            StmtKind::NamespaceEnd => inside = false,
            // An empty statement, a `?>` among them, is no code, nor is a `declare`.
            StmtKind::Block(b) if b.is_empty() => {}
            StmtKind::Declare { block: None, .. } => {}
            _ => {
                if braced_page == Some(true) && !inside {
                    return Some(("code outside a braced namespace", s.line));
                }
                code = true;
            }
        }
    }
    None
}

/// The class statements of a page's top level, its bare blocks' and its namespaces' among them,
/// in the order it writes them, each with the namespace it is declared in: the classes declared
/// with the page. `ns` is the namespace the statements are in.
#[allow(clippy::type_complexity)]
fn top_classes<'a, 's>(
    stmts: &'a [Stmt<'s>],
    ns: &mut Option<&'s [u8]>,
    out: &mut Vec<(&'a crate::parse::Class<'s>, Option<&'s [u8]>)>,
) {
    for s in stmts {
        match &s.kind {
            StmtKind::Namespace { name, .. } => *ns = *name,
            StmtKind::NamespaceEnd => *ns = None,
            StmtKind::Class(c) => out.push((c, *ns)),
            StmtKind::Block(b) => top_classes(b, ns, out),
            _ => {}
        }
    }
}

/// The first construct a page writes, in the order it writes them, which whp does not run yet:
/// a class, an object's syntax, an exception's, or a reference to a call in an array literal.
/// What it is, and its line.
fn first_unrun(stmts: &[Stmt<'_>]) -> Option<(&'static str, u32)> {
    walking(false, || unrun_body(stmts, Ctx::TOP))
}

fn unrun_body(stmts: &[Stmt<'_>], ctx: Ctx) -> Option<(&'static str, u32)> {
    stmts.iter().find_map(|s| unrun_stmt(s, ctx))
}

fn unrun_stmt(s: &Stmt<'_>, ctx: Ctx) -> Option<(&'static str, u32)> {
    let exprs = |xs: &[Expr<'_>]| xs.iter().find_map(unrun_expr);
    let body = |b: &[Stmt<'_>]| unrun_body(b, ctx);
    match &s.kind {
        StmtKind::Html(_)
        | StmtKind::Break(_)
        | StmtKind::Continue(..)
        | StmtKind::Namespace { .. }
        | StmtKind::NamespaceEnd
        | StmtKind::Use(_) => None,
        StmtKind::Echo(xs) | StmtKind::Global(xs) => exprs(xs),
        StmtKind::Unset(xs) => xs.iter().find_map(unrun_write),
        StmtKind::Expr(x) => unrun_expr(x),
        StmtKind::Return(x, _) if ctx.ret_ref => x.as_ref().and_then(unrun_ref),
        StmtKind::Return(x, _) => x.as_ref().and_then(unrun_expr),
        StmtKind::If { arms, otherwise } => arms
            .iter()
            .find_map(|(c, b)| unrun_expr(c).or_else(|| body(b)))
            .or_else(|| otherwise.as_deref().and_then(body)),
        StmtKind::While { cond, body: b } => unrun_expr(cond).or_else(|| body(b)),
        StmtKind::DoWhile { body: b, cond } => body(b).or_else(|| unrun_expr(cond)),
        StmtKind::For {
            init,
            cond,
            step,
            body: b,
        } => exprs(init)
            .or_else(|| exprs(cond))
            .or_else(|| exprs(step))
            .or_else(|| body(b)),
        StmtKind::Foreach {
            subject,
            key,
            value,
            by_ref,
            body: b,
        } => {
            let by_ref =
                by_ref.is_some() || matches!(value, AsValue::List(pattern) if pattern.has_ref());
            let subject = if by_ref {
                unrun_ref(subject)
            } else {
                unrun_expr(subject)
            };
            subject
                .or_else(|| key.as_ref().and_then(unrun_target))
                .or_else(|| unrun_target(value))
                .or_else(|| body(b))
        }
        StmtKind::Function(f) => walking(false, || {
            f.params
                .iter()
                .find_map(|p| {
                    let d = p.default.as_ref()?;
                    unrun_expr(d).or_else(|| {
                        new_line(d)
                            .filter(|_| !new_default(d))
                            .map(|line| (NEW_IN_DEFAULT, line))
                    })
                })
                .or_else(|| {
                    unrun_body(
                        &f.body,
                        Ctx {
                            ret_ref: f.by_ref.is_some(),
                        },
                    )
                })
        }),
        StmtKind::Block(b) => body(b),
        StmtKind::Declare { block, .. } => block.as_deref().and_then(body),
        StmtKind::Switch { subject, cases } => unrun_expr(subject).or_else(|| {
            cases
                .iter()
                .find_map(|(c, b)| c.as_ref().and_then(unrun_expr).or_else(|| body(b)))
        }),
        StmtKind::Static(decls) => decls
            .iter()
            .find_map(|(_, x)| x.as_ref().and_then(unrun_expr)),
        StmtKind::Const(items) => items.iter().find_map(|(_, x, _)| unrun_expr(x)),
        // PHP rejects a class declared in a method.
        StmtKind::Class(c) if in_method() => Some((REJECTED, c.line)),
        StmtKind::Class(c) => unrun_decl(c),
        StmtKind::Try {
            body: b,
            catches,
            finally,
        } => body(b)
            .or_else(|| catches.iter().find_map(|c| body(&c.body)))
            .or_else(|| finally.as_deref().and_then(body)),
    }
}

/// Whether an attribute is `#[\ReturnTypeWillChange]`.
fn will_change(a: &Attribute<'_>) -> bool {
    let name = a.name.strip_prefix(b"\\").unwrap_or(a.name);
    name.eq_ignore_ascii_case(b"ReturnTypeWillChange") && a.args.is_empty()
}

/// A method's return type as whp runs it: the one it declares, which [`unrun_decl`] has let
/// through; none, under `#[\ReturnTypeWillChange]` or not; and `string` for `__toString`, which
/// PHP gives it where it declares none.
fn method_returns(m: &crate::parse::Method<'_>) -> Returns {
    match m.returns.as_ref().map(|t| t.single()) {
        Some(Some(t)) if !t.nullable => crate::interfaces::returns_of(t.name).unwrap_or_default(),
        Some(_) => Returns::Untyped,
        None if m.name.eq_ignore_ascii_case(b"__toString") => Returns::Str,
        None if m.attributes.iter().any(will_change) => Returns::WillChange,
        None => Returns::Untyped,
    }
}

/// Whether an attribute is `#[AllowDynamicProperties]`.
fn allows_dynamic(a: &Attribute<'_>) -> bool {
    a.name.eq_ignore_ascii_case(b"AllowDynamicProperties") && a.args.is_empty()
}

/// The first of PHP's own classes a class declaration extends or implements that whp does not
/// run with it: a parent but `stdClass` and PHP's throwables, an interface but those
/// [`crate::interfaces`] has. Whether it extends it, and its name as written.
fn php_kin<'s>(c: &crate::parse::Class<'s>) -> Option<(bool, &'s [u8])> {
    let (parents, interfaces) = match c.kind {
        ClassKind::Interface => (&[][..], &c.extends[..]),
        _ => (&c.extends[..], &c.implements[..]),
    };
    let parent = parents.iter().find(|p| {
        let key = p.to_ascii_lowercase();
        key != b"stdclass" && php_has(&key) && outer_at(&key).is_none()
    });
    if let Some(p) = parent {
        return Some((true, p));
    }
    interfaces
        .iter()
        .find(|p| {
            let key = p.to_ascii_lowercase();
            // A class naming `UnitEnum` or `BackedEnum` is rejected as it is linked.
            let enum_iface =
                c.kind == ClassKind::Class && matches!(key.as_slice(), b"unitenum" | b"backedenum");
            php_has(&key) && crate::interfaces::own(&key).is_none() && !enum_iface
        })
        .map(|p| (false, *p))
}

/// A declaration of `kind` extending (`extends`) or implementing one of PHP's classes, `name`,
/// as a refusal names it.
fn kin_named(kind: ClassKind, extends: bool, name: &[u8]) -> String {
    let name = String::from_utf8_lossy(name.strip_prefix(b"\\").unwrap_or(name));
    match (kind, extends) {
        (ClassKind::Interface, _) => format!("an interface extending {name}"),
        (ClassKind::Enum, _) => format!("an enum implementing {name}"),
        (ClassKind::Trait, _) => format!("a trait naming {name}"),
        (ClassKind::Class, true) => format!("a class extending {name}"),
        (ClassKind::Class, false) => format!("a class implementing {name}"),
    }
}

/// What a construct [`first_unrun`] found at `line` is, in the page's words: which attribute,
/// on what, and which of PHP's classes a class extends or implements.
fn spelled(stmts: &[Stmt<'_>], what: &str, line: u32) -> String {
    let classes = crate::tree::classes(stmts);
    if what == PHP_KIN {
        return classes
            .iter()
            .filter(|c| c.line == line)
            .find_map(|c| php_kin(c).map(|(extends, name)| kin_named(c.kind, extends, name)))
            .unwrap_or_else(|| what.to_string());
    }
    if what != ATTRIBUTE {
        return what.to_string();
    }
    let named = |attributes: &[Attribute<'_>], on: &str| {
        attributes.iter().find(|a| a.line == line).map(|a| {
            format!(
                "the attribute #[{}] on {on}",
                String::from_utf8_lossy(a.name)
            )
        })
    };
    classes
        .iter()
        .find_map(|c| {
            let declared = match c.kind {
                ClassKind::Class => "a class",
                ClassKind::Interface => "an interface",
                ClassKind::Trait => "a trait",
                ClassKind::Enum => "an enum",
            };
            let own: Vec<Attribute<'_>> = c
                .attributes
                .iter()
                .filter(|a| !allows_dynamic(a))
                .cloned()
                .collect();
            named(&own, declared).or_else(|| {
                c.members.iter().find_map(|m| match m {
                    Member::Property(p) => named(&p.attributes, "a property"),
                    Member::Const(k) => named(&k.attributes, "a class constant"),
                    Member::Method(m) => {
                        let own: Vec<Attribute<'_>> = m
                            .attributes
                            .iter()
                            .filter(|a| !will_change(a))
                            .cloned()
                            .collect();
                        named(&own, "a method").or_else(|| {
                            m.params
                                .iter()
                                .find_map(|p| named(&p.attributes, "a parameter"))
                        })
                    }
                    _ => None,
                })
            })
        })
        .unwrap_or_else(|| what.to_string())
}

/// A class declaration whp does not run: what it is, and its line. whp runs a class, abstract,
/// final or readonly or none of them, an interface, a trait and an enum, pure or backed, marked
/// by no attribute but `#[AllowDynamicProperties]`, extending none of PHP's own but `stdClass`
/// and implementing none of PHP's own but those [`crate::interfaces`] has, whose members are
/// traits used, an enum's cases, properties and constants of one type or its nullable form or
/// none, static or not, properties `readonly`, `final`, `private(set)` or `protected(set)` or
/// not, and methods with untyped parameters, static, abstract or final or not, of any
/// visibility, the constructor's promoted parameters, typed or not, among them; a method
/// declares no return type but the one a method of PHP's interfaces of its name returns, and no
/// attribute but `#[\ReturnTypeWillChange]`; the magic methods of [`MAGIC`] left out. A method
/// PHP rejects as it links the class is let through to that check. Then its methods' bodies, in
/// order.
fn unrun_decl(c: &crate::parse::Class<'_>) -> Option<(&'static str, u32)> {
    if let Some(a) = c.attributes.iter().find(|a| !allows_dynamic(a)) {
        return Some((ATTRIBUTE, a.line));
    }
    if RESERVED.contains(&short_name(c.name).to_ascii_lowercase().as_slice()) {
        return Some((REJECTED, c.line));
    }
    let plain = Modifiers {
        is_final: c.modifiers.is_final,
        is_abstract: c.modifiers.is_abstract,
        is_readonly: c.modifiers.is_readonly,
        ..Modifiers::default()
    };
    if c.kind != ClassKind::Class && c.modifiers.any() {
        return Some((REJECTED, c.keyword));
    }
    // A parent of PHP's own whp runs only where it is `stdClass`, and an interface of PHP's own
    // only where it is one of those [`crate::interfaces`] has.
    let interfaces = match c.kind {
        ClassKind::Interface => &c.extends,
        _ => &c.implements,
    };
    let parents = match c.kind {
        ClassKind::Interface => &[][..],
        _ => &c.extends[..],
    };
    if let Some(why) = parents.iter().chain(interfaces.iter()).find_map(|p| {
        let key = p.to_ascii_lowercase();
        php_has(&key)
            .then(|| crate::extensions::lacking_class(&key))
            .flatten()
    }) {
        return Some((why, c.line));
    }
    if c.kind == ClassKind::Class && c.extends.len() > 1 {
        return Some((
            "a class extending more than one class, which PHP cannot parse",
            c.line,
        ));
    }
    if php_kin(c).is_some() {
        return Some((PHP_KIN, c.line));
    }
    if c.backing.is_some() && c.kind != ClassKind::Enum {
        return Some(("a backing type on a class, an interface or a trait", c.line));
    }
    if c.modifiers != plain {
        return Some((
            "a class marked other than abstract, final or readonly",
            c.line,
        ));
    }
    // What a member may carry beyond its visibility and `static`.
    let bare = |m: &Modifiers| {
        Modifiers {
            visibility: None,
            is_static: false,
            ..*m
        } == Modifiers::default()
    };
    // What a method may carry beyond those.
    let method_bare = |m: &Modifiers| {
        bare(&Modifiers {
            is_abstract: false,
            is_final: false,
            ..*m
        })
    };
    let mut names: Vec<&[u8]> = Vec::new();
    let mut statics: Vec<&[u8]> = Vec::new();
    let mut methods: Vec<Vec<u8>> = Vec::new();
    for m in &c.members {
        match m {
            Member::Property(p) => {
                // A property may be typed, `readonly`, `final`, and `private(set)` or
                // `protected(set)`.
                let typed = Modifiers {
                    is_readonly: false,
                    set_visibility: None,
                    is_final: false,
                    ..p.modifiers
                };
                if let Some(a) = p.attributes.first() {
                    return Some((ATTRIBUTE, a.line));
                }
                if !bare(&typed) {
                    return Some(("an abstract property", p.line));
                }
                let class = (c.kind != ClassKind::Trait).then_some(c.name);
                if let Some(t) = &p.ty
                    && let Err(what) = prop_type(t, class, c.extends.first().copied())
                {
                    return Some((what, t.line));
                }
                for (name, default) in &p.items {
                    let seen = match p.modifiers.is_static {
                        true => &mut statics,
                        false => &mut names,
                    };
                    if seen.contains(name) {
                        return Some((REJECTED, p.line));
                    }
                    seen.push(name);
                    if let Some(d) = default
                        && new_line(d).is_some()
                    {
                        return Some((REJECTED, p.line));
                    }
                }
            }
            Member::Const(k) => {
                let plain = Modifiers {
                    visibility: None,
                    is_final: false,
                    ..k.modifiers
                };
                if let Some(a) = k.attributes.first() {
                    return Some((ATTRIBUTE, a.line));
                }
                if plain != Modifiers::default() {
                    return Some(("a class constant marked readonly", k.line));
                }
                if let Some(t) = &k.ty
                    && let Err(what) = const_type(t, c.name, c.extends.first().copied())
                {
                    return Some((what, t.line));
                }
                for (_, value) in &k.items {
                    if new_line(value).is_some() {
                        return Some((REJECTED, k.line));
                    }
                }
            }
            Member::Method(m) => {
                let key = m.name.to_ascii_lowercase();
                // A method PHP rejects as it links the class, whatever it declares: an enum's of
                // a name PHP gives every enum or forbids it, or any of a class naming `UnitEnum`.
                let unit = c.kind == ClassKind::Class
                    && c.implements.iter().any(|i| {
                        matches!(
                            i.to_ascii_lowercase().as_slice(),
                            b"unitenum" | b"backedenum"
                        )
                    });
                if unit || (c.kind == ClassKind::Enum && enum_forbids(&key, c.backing.is_some())) {
                    methods.push(key);
                    continue;
                }
                if let Some(a) = m.attributes.iter().find(|a| !will_change(a)) {
                    return Some((ATTRIBUTE, a.line));
                }
                if let Some(refused) = m.refused {
                    return Some(refused);
                }
                if !method_bare(&m.modifiers) {
                    return Some(("a method marked readonly or with a set visibility", m.line));
                }
                if let Some(magic) = MAGIC.iter().position(|&n| n == key.as_slice())
                    && !in_prelude()
                    && !in_host_page()
                    && !(c.kind == ClassKind::Enum && enum_forbids(&key, c.backing.is_some()))
                {
                    return Some((MAGIC_NAMED[magic], m.line));
                }
                if m.body.is_none() && !m.modifiers.is_abstract && c.kind != ClassKind::Interface {
                    return Some((REJECTED, m.keyword));
                }
                if methods.contains(&key) {
                    return Some((REJECTED, m.line));
                }
                // PHP rejects a destructor that takes arguments, and a static constructor or
                // destructor.
                let special = key == b"__construct" || key == b"__destruct";
                if (key == b"__destruct" && !m.params.is_empty())
                    || (special && m.modifiers.is_static)
                {
                    return Some((REJECTED, m.line));
                }
                for p in &m.params {
                    if !p.modifiers.any() {
                        if let Some(a) = p.attributes.first() {
                            return Some((ATTRIBUTE, a.line));
                        }
                        continue;
                    }
                    if key != b"__construct" {
                        return Some((REJECTED, p.param.line));
                    }
                    let vis = Modifiers {
                        visibility: p.modifiers.visibility,
                        set_visibility: p.modifiers.set_visibility,
                        is_readonly: p.modifiers.is_readonly,
                        ..Modifiers::default()
                    };
                    let class = (c.kind != ClassKind::Trait).then_some(c.name);
                    if let Some(t) = &p.param.ty
                        && let Err(what) = prop_type(t, class, c.extends.first().copied())
                    {
                        return Some((what, t.line));
                    }
                    if let Some(a) = p.attributes.first() {
                        return Some((ATTRIBUTE, a.line));
                    }
                    if p.modifiers != vis {
                        return Some(("a promoted parameter marked static or final", p.param.line));
                    }
                    if let Some(line) = p.param.by_ref {
                        return Some(("a promoted parameter taken by reference", line));
                    }
                    if names.contains(&p.param.name) {
                        return Some((REJECTED, p.param.line));
                    }
                    names.push(p.param.name);
                }
                methods.push(key);
            }
            Member::Use(_)
                if matches!(
                    c.kind,
                    ClassKind::Class | ClassKind::Trait | ClassKind::Enum
                ) => {}
            Member::Case { .. } if c.kind == ClassKind::Enum => {}
            Member::Use(u) => return Some(("a trait used by an interface", u.line)),
            Member::Case { line, .. } => return Some(("an enum case outside an enum", *line)),
        }
    }
    walking(true, || {
        c.members.iter().find_map(|m| {
            let Member::Method(m) = m else {
                return None;
            };
            m.params
                .iter()
                .find_map(|p| {
                    let d = p.param.default.as_ref()?;
                    unrun_expr(d).or_else(|| {
                        new_line(d)
                            .filter(|_| !new_default(d))
                            .map(|line| (NEW_IN_DEFAULT, line))
                    })
                })
                .or_else(|| {
                    let ctx = Ctx {
                        ret_ref: m.by_ref.is_some(),
                    };
                    unrun_body(m.body.as_deref()?, ctx)
                })
        })
    })
}

/// A part of a page [`first_unrun`]'s walk still has to look in.
enum Look<'a, 's> {
    /// An expression read.
    Expr(&'a Expr<'s>),
    /// A place a value is written to, `unset` or stepped: one through a property runs where it
    /// starts at a variable (not `$this`) or at `$GLOBALS[k]`; any other is as a reference
    /// takes it.
    Write(&'a Expr<'s>),
    /// A place a reference is taken to or bound: one through a property is not run yet.
    Ref(&'a Expr<'s>),
    /// A place a value is written to through a property, as a reference takes it, where it
    /// starts at none of those [`Look::Write`] runs.
    Through(&'a Expr<'s>),
    /// An item's key, its `&` to a call, then its value, as the page writes them.
    Item(&'a Item<'s>),
    /// Each place of a list: its key, then what it writes, as the page writes them.
    Pattern(&'a Pattern<'s>),
    /// What is found where nothing looked in before it is.
    Found(&'static str, u32),
}

fn unrun_expr(x: &Expr<'_>) -> Option<(&'static str, u32)> {
    unrun(Look::Expr(x))
}

fn unrun_write(x: &Expr<'_>) -> Option<(&'static str, u32)> {
    unrun(Look::Write(x))
}

fn unrun_ref(x: &Expr<'_>) -> Option<(&'static str, u32)> {
    unrun(Look::Ref(x))
}

/// The first construct not run yet in `first`, in the order the page writes them. The parts
/// left to look in are kept on a stack of their own, the next one last, so that no chain of
/// operators, members or elements nests the walk on the thread's.
fn unrun(first: Look<'_, '_>) -> Option<(&'static str, u32)> {
    let mut left = vec![first];
    // Each of `xs`, the first looked in first.
    fn exprs<'a, 's>(left: &mut Vec<Look<'a, 's>>, xs: &'a [Expr<'s>]) {
        left.extend(xs.iter().rev().map(Look::Expr));
    }
    fn member<'a, 's>(left: &mut Vec<Look<'a, 's>>, name: &'a MemberName<'s>) {
        if let MemberName::Dynamic(x) = name {
            left.push(Look::Expr(x));
        }
    }
    fn class<'a, 's>(left: &mut Vec<Look<'a, 's>>, class: &'a ClassRef<'s>) {
        if let ClassRef::Dynamic(x) = class {
            left.push(Look::Expr(x));
        }
    }
    // A class a `::` or an `instanceof` names: `self`, `parent` and `static` are run only in a
    // method.
    fn outside_method<'a, 's>(left: &mut Vec<Look<'a, 's>>, c: &'a ClassRef<'s>, line: u32) {
        match c {
            ClassRef::Static | ClassRef::Parent | ClassRef::SelfClass if !in_method() => {
                left.push(Look::Found(OUTSIDE_METHOD, line));
            }
            _ => class(left, c),
        }
    }
    while let Some(look) = left.pop() {
        let writing = matches!(look, Look::Through(_));
        let x = match look {
            Look::Found(what, line) => return Some((what, line)),
            Look::Expr(x) => x,
            Look::Write(x) => {
                write(&mut left, x);
                continue;
            }
            Look::Ref(x @ Expr::Prop { base, line, .. })
            | Look::Through(x @ Expr::Prop { base, line, .. }) => {
                if rooted(x) {
                    write(&mut left, x);
                } else {
                    left.push(Look::Found(through(x, writing), *line));
                    left.push(match writing {
                        true => Look::Through(base),
                        false => Look::Ref(base),
                    });
                }
                continue;
            }
            Look::Ref(Expr::Dim(base, key, _)) | Look::Through(Expr::Dim(base, key, _)) => {
                left.extend(key.as_deref().map(Look::Expr));
                left.push(match writing {
                    true => Look::Through(base),
                    false => Look::Ref(base),
                });
                continue;
            }
            Look::Ref(x) | Look::Through(x) => x,
            Look::Item(item) => {
                let to_call = matches!(item.value, Expr::Call { .. });
                left.push(match item.by_ref {
                    Some(_) => Look::Ref(&item.value),
                    None => Look::Expr(&item.value),
                });
                if let Some(line) = item.by_ref.filter(|_| to_call) {
                    left.push(Look::Found(REFERENCES, line));
                }
                left.extend(item.key.as_ref().map(Look::Expr));
                continue;
            }
            Look::Pattern(pattern) => {
                for p in pattern.places.iter().flatten().rev() {
                    left.push(match &p.target {
                        Target::Place(x) => Look::Ref(x),
                        Target::List(inner) => Look::Pattern(inner),
                    });
                    left.extend(p.key.as_ref().map(Look::Expr));
                }
                continue;
            }
        };
        match x {
            Expr::Null
            | Expr::Bool(_)
            | Expr::Int(_)
            | Expr::Float(_)
            | Expr::Str(_)
            | Expr::Var(..)
            | Expr::Dir
            | Expr::File
            | Expr::Line(_)
            | Expr::Refused { .. }
            | Expr::ConstName { .. } => {}
            Expr::VarVar(name, _) => left.push(Look::Expr(name)),
            Expr::Interp(parts, _) => {
                for p in parts.iter().rev() {
                    if let Part::Expr(x) = p {
                        left.push(Look::Expr(x));
                    }
                }
            }
            Expr::Dim(base, key, _) => {
                left.extend(key.as_deref().map(Look::Expr));
                left.push(Look::Expr(base));
            }
            Expr::Call { args, .. } => exprs(&mut left, args),
            // `$this` itself is asked of outside an object without a word.
            Expr::Isset(xs) => {
                left.extend(xs.iter().rev().filter(|x| !is_this(x)).map(Look::Expr));
            }
            Expr::Empty(a) if is_this(a) => {}
            Expr::Unary(_, a, _)
            | Expr::Cast(_, a, _)
            | Expr::Empty(a)
            | Expr::Include(_, a, _)
            | Expr::Spread(a, _)
            | Expr::Named { value: a, .. }
            | Expr::Print(a, _)
            | Expr::ObjectCast(a, _) => left.push(Look::Expr(a)),
            Expr::IncDec { place: a, .. } => left.push(Look::Write(a)),
            Expr::Bin(_, a, b, _) | Expr::Coalesce(a, b) => {
                left.push(Look::Expr(b));
                left.push(Look::Expr(a));
            }
            Expr::Assign(a, b, _) | Expr::AssignOp(_, a, b, _) | Expr::AssignCoalesce(a, b, _) => {
                left.push(Look::Expr(b));
                left.push(Look::Write(a));
            }
            Expr::AssignRef(place, source, _) => {
                left.push(Look::Ref(source));
                left.push(Look::Ref(place));
            }
            Expr::Ternary(c, then, otherwise) => {
                left.push(Look::Expr(otherwise));
                left.extend(then.as_deref().map(Look::Expr));
                left.push(Look::Expr(c));
            }
            Expr::Array(items, _, _) => left.extend(items.iter().rev().map(Look::Item)),
            Expr::List(items, _, _) => left.extend(items.iter().rev().flatten().map(Look::Item)),
            Expr::Destructure(pattern, value, _) => {
                left.push(match pattern.has_ref() {
                    true => Look::Ref(value),
                    false => Look::Expr(value),
                });
                left.push(Look::Pattern(pattern));
            }
            Expr::Match { subject, arms, .. } => {
                for (conds, value) in arms.iter().rev() {
                    left.push(Look::Expr(value));
                    if let Some(conds) = conds {
                        exprs(&mut left, conds);
                    }
                }
                left.push(Look::Expr(subject));
            }
            // `self`, `parent` and `static` are run only in a method.
            Expr::New {
                class: c,
                args,
                line,
            } => match c {
                ClassRef::Static | ClassRef::Parent | ClassRef::SelfClass if !in_method() => {
                    return Some(("new self, parent or static outside a method", *line));
                }
                _ => {
                    exprs(&mut left, args);
                    class(&mut left, c);
                }
            },
            Expr::Clone { subject, with, .. } => {
                left.extend(with.as_deref().map(Look::Expr));
                left.push(Look::Expr(subject));
            }
            Expr::Throw(a, _) => left.push(Look::Expr(a)),
            Expr::Magic(..) => {}
            Expr::Prop { base, name, .. } => {
                member(&mut left, name);
                left.push(Look::Expr(base));
            }
            Expr::MethodCall {
                base, name, args, ..
            } => {
                exprs(&mut left, args);
                member(&mut left, name);
                left.push(Look::Expr(base));
            }
            Expr::StaticCall {
                class: c,
                name,
                args,
                line,
            } => {
                exprs(&mut left, args);
                member(&mut left, name);
                outside_method(&mut left, c, *line);
            }
            Expr::StaticProp {
                class: c,
                name,
                line,
            }
            | Expr::ClassConst {
                class: c,
                name,
                line,
                ..
            } => {
                member(&mut left, name);
                outside_method(&mut left, c, *line);
            }
            Expr::ClassName(c, line) => outside_method(&mut left, c, *line),
            Expr::InstanceOf(a, c, line) => {
                outside_method(&mut left, c, *line);
                left.push(Look::Expr(a));
            }
            Expr::Closure(c) => {
                if let Some(found) = closure_unrun(c) {
                    return Some(found);
                }
            }
            Expr::CallValue { callee, args, .. } => {
                exprs(&mut left, args);
                left.push(Look::Expr(callee));
            }
            Expr::Fcc(_) => {}
            Expr::Yield { key, value, .. } => {
                left.extend(value.as_deref().map(Look::Expr));
                left.extend(key.as_deref().map(Look::Expr));
            }
            Expr::YieldFrom(a, _) => left.push(Look::Expr(a)),
            Expr::Pipe { value, call, .. } => {
                left.push(Look::Expr(call));
                left.push(Look::Expr(value));
            }
            Expr::Piped { .. } => {}
        }
    }
    None
}

/// What whp does not run in a closure, or PHP rejects as it compiles it: its declaration, its
/// parameters' defaults, then its body, where `$this`, `self`, `parent` and `static` are read as
/// they are bound when it is called.
fn closure_unrun(c: &crate::parse::Closure<'_>) -> Option<(&'static str, u32)> {
    if let Some(found) = c.refused {
        return Some(found);
    }
    if let Some(k) = crate::tree::classes(&c.body).first() {
        return Some(("a class declared inside a closure", k.line));
    }
    walking(true, || {
        c.params
            .iter()
            .find_map(|p| {
                let d = p.default.as_ref()?;
                unrun_expr(d).or_else(|| {
                    new_line(d)
                        .filter(|_| !new_default(d))
                        .map(|line| (NEW_IN_DEFAULT, line))
                })
            })
            .or_else(|| {
                unrun_body(
                    &c.body,
                    Ctx {
                        ret_ref: c.by_ref.is_some(),
                    },
                )
            })
    })
}

/// What a place a value is written to leaves to look in, as [`Look::Write`] says: where it
/// starts, then each step's computed key or name, innermost first.
fn write<'a, 's>(left: &mut Vec<Look<'a, 's>>, x: &'a Expr<'s>) {
    if !through_prop_chain(x) {
        left.push(Look::Expr(x));
        return;
    }
    let mut steps = Vec::new();
    let mut at = x;
    loop {
        match at {
            Expr::Dim(base, key, _) => {
                steps.push((None, key.as_deref()));
                at = base;
            }
            Expr::Prop {
                base,
                name,
                nullsafe: false,
                ..
            } => {
                steps.push((Some(name), None));
                at = base;
            }
            _ => break,
        }
    }
    // A write through a property of an object `new` makes is PHP's compile error.
    if let Expr::New { line, .. } = at {
        left.push(Look::Found(TEMP_WRITE, *line));
        return;
    }
    let rooted = match at {
        Expr::Var(name, _) => (*name != b"this" || in_method()) && *name != GLOBALS,
        Expr::VarVar(..) | Expr::StaticProp { .. } => true,
        _ => false,
    };
    // `$GLOBALS[k]` starts the place where its first step is a key.
    let globals = matches!(at, Expr::Var(name, _) if *name == GLOBALS)
        && matches!(steps.last(), Some((None, Some(_))));
    if !rooted && !globals {
        left.push(Look::Through(x));
        return;
    }
    for (name, key) in steps {
        match (name, key) {
            (Some(MemberName::Dynamic(name)), _) => left.push(Look::Expr(name)),
            (None, Some(k)) => left.push(Look::Expr(k)),
            _ => {}
        }
    }
    if let Expr::VarVar(..) | Expr::StaticProp { .. } = at {
        left.push(Look::Expr(at));
    }
}

/// Whether a place through a property starts where [`write()`] runs one: at a variable (not
/// `$this` outside a method), `$$name`, a static property, or `$GLOBALS[k]`.
fn rooted(x: &Expr<'_>) -> bool {
    let mut at = x;
    let mut first_key = false;
    loop {
        match at {
            Expr::Dim(base, key, _) => {
                first_key = key.is_some();
                at = base;
            }
            Expr::Prop {
                base,
                nullsafe: false,
                ..
            } => {
                first_key = false;
                at = base;
            }
            _ => break,
        }
    }
    match at {
        Expr::Var(name, _) if *name == GLOBALS => first_key,
        Expr::Var(name, _) => *name != b"this" || in_method(),
        Expr::VarVar(..) | Expr::StaticProp { .. } => true,
        _ => false,
    }
}

/// Whether a place goes through a property, at any depth.
fn through_prop_chain(x: &Expr<'_>) -> bool {
    let mut at = x;
    loop {
        match at {
            Expr::Prop { .. } => return true,
            Expr::Dim(base, _, _) => at = base,
            _ => return false,
        }
    }
}

/// What a `foreach` writes its key or value to, as the page writes it.
fn unrun_target(target: &AsValue<'_>) -> Option<(&'static str, u32)> {
    match target {
        AsValue::Var(_) => None,
        AsValue::Named(x) | AsValue::Place(x) => unrun_ref(x),
        AsValue::List(pattern) => unrun(Look::Pattern(pattern)),
    }
}

/// The variables a function's body names, in the order PHP numbers them, which is the order a
/// returning call lets them go: as the code is written, but a `while`'s and a `for`'s condition
/// after its body (a `for`'s step before its condition), a `foreach`'s value before its key, and
/// the value of a list assignment before its places. `$this` is not among them, nor what a nested
/// function or class declares.
pub(crate) fn named_vars<'s>(stmts: &[Stmt<'s>], out: &mut Vec<&'s [u8]>) {
    walk_vars(
        stmts,
        &mut Naming {
            names: out,
            deep: false,
        },
    );
}

/// The superglobals a page names, in the order PHP's compiler meets them: as [`named_vars`]
/// names a body's variables, but going into every function and class the page declares, where
/// it declares it, and not counting a `static` of a superglobal's name, which names a local.
pub(crate) fn superglobals_named(stmts: &[Stmt<'_>]) -> Vec<&'static [u8]> {
    let mut names = Vec::new();
    walk_vars(
        stmts,
        &mut Naming {
            names: &mut names,
            deep: true,
        },
    );
    // What the walk met in a condition PHP works out, each body's own walk meets again.
    take_unworked();
    let mut out: Vec<&'static [u8]> = Vec::new();
    for n in names {
        if let Some(&s) = SUPERGLOBALS.iter().find(|&&s| s == n)
            && !out.contains(&s)
        {
            out.push(s);
        }
    }
    out
}

/// What a walk over the variables a body names keeps: the names, the first named first, and
/// whether it goes into the functions and classes the body declares.
struct Naming<'v, 's> {
    names: &'v mut Vec<&'s [u8]>,
    deep: bool,
}

impl<'s> Naming<'_, 's> {
    /// Names `name`: going into declarations, only a superglobal.
    fn name(&mut self, name: &'s [u8]) {
        if !self.deep || SUPERGLOBALS.contains(&name) {
            name_var(name, self.names);
        }
    }
}

fn walk_vars<'s>(stmts: &[Stmt<'s>], out: &mut Naming<'_, 's>) {
    for s in stmts {
        stmt_vars(s, out);
    }
}

fn name_var<'s>(name: &'s [u8], out: &mut Vec<&'s [u8]>) {
    if name != b"this" && !out.contains(&name) {
        out.push(name);
    }
}

fn stmt_vars<'s>(s: &Stmt<'s>, out: &mut Naming<'_, 's>) {
    let exprs =
        |xs: &[Expr<'s>], out: &mut Naming<'_, 's>| xs.iter().for_each(|x| expr_vars(x, out));
    match &s.kind {
        StmtKind::Html(_)
        | StmtKind::Break(_)
        | StmtKind::Continue(..)
        | StmtKind::Namespace { .. }
        | StmtKind::NamespaceEnd
        | StmtKind::Use(_) => {}
        StmtKind::Declare { block, .. } => {
            if let Some(b) = block {
                walk_vars(b, out);
            }
        }
        StmtKind::Function(f) => {
            if out.deep {
                walk_vars(&f.body, out);
            }
        }
        StmtKind::Class(c) => {
            if out.deep {
                for m in &c.members {
                    if let Member::Method(m) = m
                        && let Some(b) = &m.body
                    {
                        walk_vars(b, out);
                    }
                }
            }
        }
        StmtKind::Try {
            body,
            catches,
            finally,
        } => {
            walk_vars(body, out);
            for c in catches {
                if let Some(v) = c.var {
                    out.name(v);
                }
                walk_vars(&c.body, out);
            }
            if let Some(b) = finally {
                walk_vars(b, out);
            }
        }
        StmtKind::Echo(xs) | StmtKind::Global(xs) | StmtKind::Unset(xs) => exprs(xs, out),
        StmtKind::Expr(x) => expr_vars(x, out),
        StmtKind::Return(x, _) => x.iter().for_each(|x| expr_vars(x, out)),
        StmtKind::If { arms, otherwise } => {
            for (c, b) in arms {
                expr_vars(c, out);
                walk_vars(b, out);
            }
            if let Some(b) = otherwise {
                walk_vars(b, out);
            }
        }
        StmtKind::While { cond, body } => {
            walk_vars(body, out);
            expr_vars(cond, out);
        }
        StmtKind::DoWhile { body, cond } => {
            walk_vars(body, out);
            expr_vars(cond, out);
        }
        StmtKind::For {
            init,
            cond,
            step,
            body,
        } => {
            exprs(init, out);
            walk_vars(body, out);
            exprs(step, out);
            exprs(cond, out);
        }
        StmtKind::Foreach {
            subject,
            key,
            value,
            body,
            ..
        } => {
            expr_vars(subject, out);
            target_vars(value, out);
            if let Some(k) = key {
                target_vars(k, out);
            }
            walk_vars(body, out);
        }
        StmtKind::Block(b) => walk_vars(b, out),
        StmtKind::Switch { subject, cases } => {
            expr_vars(subject, out);
            for (c, _) in cases {
                c.iter().for_each(|c| expr_vars(c, out));
            }
            for (_, b) in cases {
                walk_vars(b, out);
            }
        }
        StmtKind::Static(decls) => {
            for (name, init) in decls {
                if !out.deep {
                    out.name(name);
                }
                init.iter().for_each(|x| expr_vars(x, out));
            }
        }
        StmtKind::Const(items) => items.iter().for_each(|(_, x, _)| expr_vars(x, out)),
    }
}

fn target_vars<'s>(t: &AsValue<'s>, out: &mut Naming<'_, 's>) {
    match t {
        AsValue::Var(n) => out.name(n),
        AsValue::Named(x) | AsValue::Place(x) => expr_vars(x, out),
        AsValue::List(p) => vars(Names::Pattern(p), out),
    }
}

/// A part of a function's body [`named_vars`] still has to name the variables of.
enum Names<'a, 's> {
    Expr(&'a Expr<'s>),
    /// Each place of a list: its key, then what it writes.
    Pattern(&'a Pattern<'s>),
}

fn expr_vars<'s>(x: &Expr<'s>, out: &mut Naming<'_, 's>) {
    vars(Names::Expr(x), out)
}

/// The variables `first` names, in order. The parts left are kept on a stack of their own, the
/// next one last, so that no chain of operators, members or elements nests the walk on the
/// thread's.
fn vars<'a, 's>(first: Names<'a, 's>, out: &mut Naming<'_, 's>) {
    let mut left = vec![first];
    // Each of `xs`, the first named first.
    fn exprs<'a, 's>(left: &mut Vec<Names<'a, 's>>, xs: &'a [Expr<'s>]) {
        left.extend(xs.iter().rev().map(Names::Expr));
    }
    fn member<'a, 's>(left: &mut Vec<Names<'a, 's>>, m: &'a MemberName<'s>) {
        if let MemberName::Dynamic(x) = m {
            left.push(Names::Expr(x));
        }
    }
    fn class<'a, 's>(left: &mut Vec<Names<'a, 's>>, c: &'a ClassRef<'s>) {
        if let ClassRef::Dynamic(x) = c {
            left.push(Names::Expr(x));
        }
    }
    fn items<'a, 's: 'a>(
        left: &mut Vec<Names<'a, 's>>,
        items: impl DoubleEndedIterator<Item = &'a Item<'s>>,
    ) {
        for i in items.rev() {
            left.push(Names::Expr(&i.value));
            left.extend(i.key.as_ref().map(Names::Expr));
        }
    }
    while let Some(next) = left.pop() {
        let x = match next {
            Names::Expr(x) => x,
            Names::Pattern(p) => {
                for place in p.places.iter().flatten().rev() {
                    left.push(match &place.target {
                        Target::Place(x) => Names::Expr(x),
                        Target::List(inner) => Names::Pattern(inner),
                    });
                    left.extend(place.key.as_ref().map(Names::Expr));
                }
                continue;
            }
        };
        match x {
            Expr::Null
            | Expr::Bool(_)
            | Expr::Int(_)
            | Expr::Float(_)
            | Expr::Str(_)
            | Expr::Dir
            | Expr::File
            | Expr::Line(_)
            | Expr::Magic(..)
            | Expr::Refused { .. }
            | Expr::ConstName { .. } => {}
            Expr::Var(n, _) => out.name(n),
            Expr::VarVar(a, _)
            | Expr::Unary(_, a, _)
            | Expr::Cast(_, a, _)
            | Expr::Empty(a)
            | Expr::Include(_, a, _)
            | Expr::Print(a, _)
            | Expr::Spread(a, _)
            | Expr::Named { value: a, .. }
            | Expr::Throw(a, _)
            | Expr::ObjectCast(a, _)
            | Expr::IncDec { place: a, .. } => left.push(Names::Expr(a)),
            Expr::Interp(parts, _) => {
                for p in parts.iter().rev() {
                    if let Part::Expr(x) = p {
                        left.push(Names::Expr(x));
                    }
                }
            }
            Expr::Dim(a, b, _) => {
                left.extend(b.as_deref().map(Names::Expr));
                left.push(Names::Expr(a));
            }
            // PHP's compiler leaves out the right of an `&&` or an `||` whose left it works out
            // as deciding it, and names nothing there.
            Expr::Bin(BinOp::And | BinOp::Or, ..) => {
                let (leaf, rights) = spine(x);
                left.extend(rights.into_iter().rev().map(Names::Expr));
                left.push(Names::Expr(leaf));
            }
            Expr::Call { args, .. } | Expr::Isset(args) => exprs(&mut left, args),
            Expr::Bin(_, a, b, _)
            | Expr::Coalesce(a, b)
            | Expr::Assign(a, b, _)
            | Expr::AssignRef(a, b, _)
            | Expr::AssignOp(_, a, b, _)
            | Expr::AssignCoalesce(a, b, _) => {
                left.push(Names::Expr(b));
                left.push(Names::Expr(a));
            }
            Expr::Ternary(c, t, o) => {
                left.push(Names::Expr(o));
                left.extend(t.as_deref().map(Names::Expr));
                left.push(Names::Expr(c));
            }
            Expr::Array(list, _, _) => items(&mut left, list.iter()),
            Expr::List(list, _, _) => items(&mut left, list.iter().flatten()),
            // The value before its places.
            Expr::Destructure(pattern, value, _) => {
                left.push(Names::Pattern(pattern));
                left.push(Names::Expr(value));
            }
            // Every arm's conditions, then every arm's value.
            Expr::Match { subject, arms, .. } => {
                left.extend(arms.iter().rev().map(|(_, value)| Names::Expr(value)));
                for (conds, _) in arms.iter().rev() {
                    if let Some(conds) = conds {
                        exprs(&mut left, conds);
                    }
                }
                left.push(Names::Expr(subject));
            }
            Expr::New { class: c, args, .. } => {
                exprs(&mut left, args);
                class(&mut left, c);
            }
            Expr::Prop { base, name, .. } => {
                member(&mut left, name);
                left.push(Names::Expr(base));
            }
            Expr::MethodCall {
                base, name, args, ..
            } => {
                exprs(&mut left, args);
                member(&mut left, name);
                left.push(Names::Expr(base));
            }
            Expr::StaticProp { class: c, name, .. } | Expr::ClassConst { class: c, name, .. } => {
                member(&mut left, name);
                class(&mut left, c);
            }
            Expr::StaticCall {
                class: c,
                name,
                args,
                ..
            } => {
                exprs(&mut left, args);
                member(&mut left, name);
                class(&mut left, c);
            }
            Expr::ClassName(c, _) => class(&mut left, c),
            Expr::InstanceOf(a, c, _) => {
                class(&mut left, c);
                left.push(Names::Expr(a));
            }
            Expr::Clone { subject, with, .. } => {
                left.extend(with.as_deref().map(Names::Expr));
                left.push(Names::Expr(subject));
            }
            // A closure names, where it is made, the variables it takes; going into
            // declarations, its body too.
            Expr::Closure(c) => {
                if out.deep {
                    walk_vars(&c.body, out);
                } else {
                    for n in captured(c) {
                        out.name(n.0);
                    }
                }
            }
            Expr::CallValue { callee, args, .. } => {
                exprs(&mut left, args);
                left.push(Names::Expr(callee));
            }
            Expr::Fcc(_) => {}
            // The key before the value.
            Expr::Yield { key, value, .. } => {
                left.extend(value.as_deref().map(Names::Expr));
                left.extend(key.as_deref().map(Names::Expr));
            }
            Expr::YieldFrom(a, _) => left.push(Names::Expr(a)),
            // The value before the callable.
            Expr::Pipe { value, call, .. } => {
                left.push(Names::Expr(call));
                left.push(Names::Expr(value));
            }
            Expr::Piped { .. } => {}
        }
    }
}

/// The variables a closure takes from the scope it is made in, in order, each with whether by
/// reference: its `use`'s, or the names an arrow function's body reads that are not its
/// parameters, `$this` or `$GLOBALS`, nested arrow functions' among them.
pub(crate) fn captured<'s>(c: &crate::parse::Closure<'s>) -> Vec<(&'s [u8], bool)> {
    if !c.arrow {
        return c.uses.iter().map(|u| (u.name, u.by_ref)).collect();
    }
    let mut names = Vec::new();
    walk_vars(
        &c.body,
        &mut Naming {
            names: &mut names,
            deep: false,
        },
    );
    names
        .into_iter()
        .filter(|n| *n != GLOBALS && !c.params.iter().any(|p| p.name == *n))
        .map(|n| (n, false))
        .collect()
}

/// Whether a parameter's default is a `new` of a class named as written, with constant
/// arguments, which PHP makes each time the default is taken.
fn new_default(x: &Expr<'_>) -> bool {
    matches!(x, Expr::New { class: ClassRef::Named(_), args, .. } if args.iter().all(constant))
}

/// What PHP's compiler works a condition out to as it compiles the page.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Worked {
    /// Known only as the page runs.
    Runtime,
    Known(bool),
    /// Made of constants whp does not work out.
    Unknown,
}

thread_local! {
    /// The line of the first `&&` or `||` whose left PHP's compiler works out and whp does not,
    /// with a variable on its right, met since it was last taken.
    static UNWORKED: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

/// What a page is refused as where PHP's compiler works out a condition that whp does not, and
/// so names the variables after it otherwise.
const UNWORKED_CONDITION: &str =
    "a condition PHP works out as it compiles the page, which whp does not";

/// The line of the first `&&` or `||` [`vars`] met whose left whp does not work out.
fn take_unworked() -> Option<u32> {
    UNWORKED.with(|u| u.take())
}

/// A chain of `&&` and `||` down its left operands: the first left operand, and the right
/// operands PHP's compiler keeps, in order. One a left that is a constant decides is left out.
fn spine<'a, 's>(top: &'a Expr<'s>) -> (&'a Expr<'s>, Vec<&'a Expr<'s>>) {
    let mut nodes = Vec::new();
    let mut at = top;
    while let Expr::Bin(BinOp::And | BinOp::Or, a, _, _) = at {
        nodes.push(at);
        at = a;
    }
    let leaf = at;
    let mut value = worked(leaf, 0);
    let mut rights = Vec::new();
    for node in nodes.into_iter().rev() {
        let Expr::Bin(op, _, b, line) = node else {
            unreachable!("a chain of && and ||")
        };
        let or = *op == BinOp::Or;
        if value == Worked::Known(or) {
            continue;
        }
        if value == Worked::Unknown && names_any(b) && UNWORKED.with(|u| u.get()).is_none() {
            UNWORKED.with(|u| u.set(Some(*line)));
        }
        rights.push(&**b);
        value = both(or, value, worked(b, 0));
    }
    (leaf, rights)
}

/// `&&` (or `||` where `or`) of two conditions worked out.
fn both(or: bool, a: Worked, b: Worked) -> Worked {
    match (a, b) {
        (Worked::Known(x), _) if x == or => Worked::Known(or),
        (Worked::Known(_), b) => b,
        (Worked::Runtime, _) | (_, Worked::Runtime) => Worked::Runtime,
        _ => Worked::Unknown,
    }
}

/// What PHP's compiler works `x` out to as a condition: a literal; `!`, `&&`, `||` and `xor` of
/// those; any other constant expression, a class's constant among them, it works out too, and
/// whp does not.
fn worked(x: &Expr<'_>, depth: u32) -> Worked {
    if let Some(k) = konst(x) {
        return Worked::Known(match k {
            Konst::Lit(Lit::Null) => false,
            Konst::Lit(Lit::Bool(b)) => b,
            Konst::Lit(Lit::Int(i)) => i != 0,
            Konst::Lit(Lit::Float(bits)) => f64::from_bits(bits) != 0.0,
            Konst::Lit(Lit::Str(s)) => !(s.is_empty() || &*s == b"0"),
            Konst::Array(items) => !items.is_empty(),
            _ => return Worked::Unknown,
        });
    }
    let deeper = |y: &Expr<'_>| match depth < 64 {
        true => worked(y, depth + 1),
        false if names_any(y) => Worked::Runtime,
        false => Worked::Unknown,
    };
    match x {
        Expr::Line(l) => Worked::Known(*l != 0),
        Expr::Unary(UnOp::Not, a, _) => match deeper(a) {
            Worked::Known(b) => Worked::Known(!b),
            w => w,
        },
        Expr::Bin(op @ (BinOp::And | BinOp::Or), a, b, _) => {
            let or = *op == BinOp::Or;
            match deeper(a) {
                Worked::Known(v) if v == or => Worked::Known(or),
                a => both(or, a, deeper(b)),
            }
        }
        Expr::Bin(BinOp::Xor, a, b, _) => match (deeper(a), deeper(b)) {
            (Worked::Known(p), Worked::Known(q)) => Worked::Known(p != q),
            (Worked::Runtime, _) | (_, Worked::Runtime) => Worked::Runtime,
            _ => Worked::Unknown,
        },
        Expr::Cast(..) => Worked::Runtime,
        _ if constant(x) && !names_any(x) => Worked::Unknown,
        Expr::ClassConst {
            class: ClassRef::Named(_),
            name: MemberName::Named(_),
            ..
        } => Worked::Unknown,
        _ => Worked::Runtime,
    }
}

/// Whether `x` names a variable.
fn names_any(x: &Expr<'_>) -> bool {
    let mut found = Vec::new();
    expr_vars(
        x,
        &mut Naming {
            names: &mut found,
            deep: false,
        },
    );
    !found.is_empty()
}
