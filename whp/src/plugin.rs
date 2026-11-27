// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! The plugin interface: the one part of whp a plugin uses, and nothing else of whp is it.
//!
//! A plugin is a Rust crate compiled into a host with whp. It declares one extension with
//! [`extension!`](crate::extension): its name, its version, the extensions it requires, its
//! settings, its constants, its functions and its classes. A host compiles it in with
//! [`Host::with`] and gives the host to each request ([`crate::Request::plugins`]); a page then
//! calls the extension's functions and makes objects of its classes as it calls any built-in.
//!
//! A plugin never holds a value of the request's: a call's arguments are read into Rust by PHP's
//! parameter rules ([`Args`]), and what the call gives back is plain data ([`Data`]) the request
//! copies in. An object of a plugin's class ([`Class`]) holds Rust state of the plugin's own,
//! freed when PHP frees the object. A call that must wait gives back a future ([`Later`]); the
//! request hands it to its host as a wait and resumes with its answer, so the thread runs other
//! requests meanwhile.
//!
//! ```
//! use whp::plugin::{Answer, Args, Call, Data, Function, Host, Param, Stop};
//!
//! fn twice(args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
//!     Ok(Data::Int(args.int(0).wrapping_mul(2)).into())
//! }
//!
//! whp::extension! {
//!     /// An extension of one function.
//!     pub struct Doubling;
//!     name: "doubling",
//!     version: "1.0.0",
//!     requires: [],
//!     settings: [],
//!     constants: [],
//!     functions: [Function::new("twice", &[Param::int("n")], twice)],
//!     classes: [],
//! }
//!
//! let host = Host::new().with(Doubling);
//! # let _ = host;
//! ```

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

use crate::Refusal;
use crate::block::Blocks;
use crate::builtins;
use crate::compile::{Class as Compiled, Page, compile_page};
use crate::types::{self, Decided, Declared, Other};
use crate::value::{Key as Held, Value};

/// The base's extensions, by name, in PHP's order: what a plugin may require beside the plugins
/// compiled in before it.
const BASE: [&str; 12] = [
    "Core",
    "date",
    "lexbor",
    "pcre",
    "uri",
    "json",
    "hash",
    "SPL",
    "Zend OPcache",
    "standard",
    "random",
    "Reflection",
];

/// What an extension that cannot be compiled in meets where one of its names is taken.
const TAKEN: &str = "takes a name whp or a plugin compiled in has";

/// The name the code whp writes for a plugin's class calls to reach the class's Rust methods.
pub(crate) const RESERVED: &[u8] = b"__whp_plugin";

/// A value written in a declaration: a parameter's default, a constant's value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scalar {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// An int.
    Int(i64),
    /// A float.
    Float(f64),
    /// A string.
    Str(&'static str),
}

impl Scalar {
    fn data(self) -> Data {
        match self {
            Scalar::Null => Data::Null,
            Scalar::Bool(b) => Data::Bool(b),
            Scalar::Int(i) => Data::Int(i),
            Scalar::Float(x) => Data::Float(x),
            Scalar::Str(s) => Data::Bytes(s.as_bytes().to_vec()),
        }
    }
}

/// The type a parameter takes, as PHP declares a built-in's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    /// `int`.
    Int,
    /// `float`.
    Float,
    /// `bool`.
    Bool,
    /// `string`, read as bytes.
    String,
    /// `array`, read as an ordered map.
    Array,
    /// `mixed`: any value but an object.
    Mixed,
}

/// One parameter of a plugin's function or method: its name, its type, whether it takes null,
/// and its default where it may be left out. A parameter with a default makes every one after
/// it optional too, so a declaration gives defaults to its last parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Param {
    /// Its name, without `$`, as PHP's messages write it.
    pub name: &'static str,
    /// Its type.
    pub ty: Type,
    /// Whether it takes null.
    pub nullable: bool,
    /// What a call that leaves it out gives it.
    pub default: Option<Scalar>,
}

impl Param {
    /// A parameter of `ty`, required, not taking null.
    pub const fn new(name: &'static str, ty: Type) -> Self {
        Param {
            name,
            ty,
            nullable: false,
            default: None,
        }
    }

    /// An `int` parameter.
    pub const fn int(name: &'static str) -> Self {
        Param::new(name, Type::Int)
    }

    /// A `float` parameter.
    pub const fn float(name: &'static str) -> Self {
        Param::new(name, Type::Float)
    }

    /// A `bool` parameter.
    pub const fn bool(name: &'static str) -> Self {
        Param::new(name, Type::Bool)
    }

    /// A `string` parameter.
    pub const fn string(name: &'static str) -> Self {
        Param::new(name, Type::String)
    }

    /// An `array` parameter.
    pub const fn array(name: &'static str) -> Self {
        Param::new(name, Type::Array)
    }

    /// A `mixed` parameter.
    pub const fn mixed(name: &'static str) -> Self {
        Param::new(name, Type::Mixed)
    }

    /// The parameter taking null too: `?int` for an `int`.
    pub const fn nullable(self) -> Self {
        Param {
            nullable: true,
            ..self
        }
    }

    /// The parameter optional, `default` given where a call leaves it out.
    pub const fn or(self, default: Scalar) -> Self {
        Param {
            default: Some(default),
            ..self
        }
    }

    /// The type as PHP declares it.
    fn declared(&self) -> Declared {
        let kinds = match self.ty {
            Type::Int => types::INT,
            Type::Float => types::FLOAT,
            Type::Bool => types::BOOL,
            Type::String => types::STRING,
            Type::Array => types::ARRAY,
            Type::Mixed => types::MIXED,
        };
        let null = if self.nullable && self.ty != Type::Mixed {
            types::NULL
        } else {
            0
        };
        Declared {
            kinds: kinds | null,
            ..Declared::default()
        }
    }
}

/// A key of an array a call gives back or reads: an int, or a string's bytes. A string that PHP
/// reads as an int key, such as `"7"`, becomes that int.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    /// An int key.
    Int(i64),
    /// A string key.
    Bytes(Vec<u8>),
}

/// Plain data: what a call reads its arguments as, and what it gives back.
#[derive(Debug)]
pub enum Data {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// An int.
    Int(i64),
    /// A float.
    Float(f64),
    /// A string, as bytes.
    Bytes(Vec<u8>),
    /// A list: an array keyed 0, 1, 2 and on.
    List(Vec<Data>),
    /// An ordered map: an array with these keys, in this order.
    Map(Vec<(Key, Data)>),
    /// A new object of a plugin's class, holding this state. A call gives one back; an argument
    /// is never one.
    Object(Object),
}

impl Data {
    /// A string of these bytes.
    pub fn bytes(b: impl Into<Vec<u8>>) -> Self {
        Data::Bytes(b.into())
    }

    /// The int this is, if it is one.
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Data::Int(i) => Some(*i),
            _ => None,
        }
    }

    /// The float this is, if it is one.
    pub fn as_float(&self) -> Option<f64> {
        match self {
            Data::Float(x) => Some(*x),
            _ => None,
        }
    }

    /// The bool this is, if it is one.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Data::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// The string's bytes, if this is one.
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Data::Bytes(b) => Some(b),
            _ => None,
        }
    }

    /// The entries of the array this is, if it is one read as an argument.
    pub fn as_map(&self) -> Option<&[(Key, Data)]> {
        match self {
            Data::Map(m) => Some(m),
            _ => None,
        }
    }

    /// Whether this is null.
    pub fn is_null(&self) -> bool {
        matches!(self, Data::Null)
    }
}

impl From<Data> for Answer {
    fn from(d: Data) -> Self {
        Answer::Data(d)
    }
}

/// A new object of a plugin's class with the state it holds, made by [`Object::new`].
pub struct Object {
    class: &'static str,
    type_id: TypeId,
    state: Box<dyn Any + Send>,
}

impl Object {
    /// A new object of class `T`, holding `state`. PHP's `new` does not run for it.
    pub fn new<T: Class>(state: T) -> Self {
        Object {
            class: T::NAME,
            type_id: TypeId::of::<T>(),
            state: Box::new(state),
        }
    }
}

impl fmt::Debug for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Object({})", self.class)
    }
}

/// What a plugin meets reading argument `n` as `what`, which its declaration does not give.
fn undeclared(n: usize, what: &str) -> ! {
    panic!("the plugin read argument {n} as {what}, which its declaration does not give")
}

/// A call's arguments, read by PHP's parameter rules before the call runs: one for each
/// parameter its declaration names, a default where the call left one out, each of the
/// parameter's type, or null where it takes null. A call given too few or too many, or one its
/// parameter does not take, PHP throws for before the plugin's code runs.
#[derive(Debug)]
pub struct Args {
    values: Vec<Data>,
    given: usize,
}

impl Args {
    /// How many arguments the call was given.
    pub fn given(&self) -> usize {
        self.given
    }

    /// The argument of parameter `n`, counted from 0.
    ///
    /// # Panics
    ///
    /// Where the declaration names no parameter `n`.
    pub fn get(&self, n: usize) -> &Data {
        &self.values[n]
    }

    fn typed<T>(&self, n: usize, what: &str, read: impl Fn(&Data) -> Option<T>) -> T {
        read(self.get(n)).unwrap_or_else(|| undeclared(n, what))
    }

    /// The `int` argument of parameter `n`.
    ///
    /// # Panics
    ///
    /// Where parameter `n` is not declared `int`, or is null.
    pub fn int(&self, n: usize) -> i64 {
        self.typed(n, "an int", Data::as_int)
    }

    /// The `float` argument of parameter `n`.
    ///
    /// # Panics
    ///
    /// Where parameter `n` is not declared `float`, or is null.
    pub fn float(&self, n: usize) -> f64 {
        self.typed(n, "a float", Data::as_float)
    }

    /// The `bool` argument of parameter `n`.
    ///
    /// # Panics
    ///
    /// Where parameter `n` is not declared `bool`, or is null.
    pub fn bool(&self, n: usize) -> bool {
        self.typed(n, "a bool", Data::as_bool)
    }

    /// The `string` argument of parameter `n`, as bytes.
    ///
    /// # Panics
    ///
    /// Where parameter `n` is not declared `string`, or is null.
    pub fn bytes(&self, n: usize) -> &[u8] {
        match self.get(n) {
            Data::Bytes(b) => b,
            _ => undeclared(n, "a string"),
        }
    }

    /// The `array` argument of parameter `n`, its entries in order.
    ///
    /// # Panics
    ///
    /// Where parameter `n` is not declared `array`, or is null.
    pub fn array(&self, n: usize) -> &[(Key, Data)] {
        match self.get(n) {
            Data::Map(m) => m,
            _ => undeclared(n, "an array"),
        }
    }
}

/// A PHP throwable a call throws: one of PHP's own classes whp has, by name, with a message and
/// a code. It is thrown where the call was made, as a built-in throws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Throw {
    pub(crate) class: String,
    pub(crate) message: Vec<u8>,
    pub(crate) code: i64,
}

impl Throw {
    /// A throwable of `class`, such as `"RuntimeException"` or `"ValueError"`, with `message`.
    pub fn new(class: &str, message: impl Into<Vec<u8>>) -> Self {
        Throw {
            class: class.to_string(),
            message: message.into(),
            code: 0,
        }
    }

    /// The throwable with `code` as its code.
    pub fn code(self, code: i64) -> Self {
        Throw { code, ..self }
    }
}

/// Why a call stopped: a throwable it throws, or what it refuses, by name, as whp refuses what
/// PHP would do otherwise. A refusal's line is the call's.
#[derive(Debug)]
pub enum Stop {
    /// It throws.
    Throw(Throw),
    /// It refuses.
    Refused(Refusal),
}

impl From<Throw> for Stop {
    fn from(t: Throw) -> Self {
        Stop::Throw(t)
    }
}

impl From<Refusal> for Stop {
    fn from(r: Refusal) -> Self {
        Stop::Refused(r)
    }
}

/// What a call gives back: its value now, or a wait.
#[derive(Debug)]
pub enum Answer {
    /// The call's value.
    Data(Data),
    /// A wait: the request gives its thread back until the future is done, and the call's value
    /// is what the future gives.
    Later(Later),
}

/// The future a call that waits gives back: std's `Future`, `Send + 'static`, whose output is
/// the call's value or a throwable. The request hands it to its host as a wait
/// ([`crate::Wait::Later`]); the host polls it to its end on its own runtime and hands the
/// request its answer ([`crate::Request::answered`]). A future still pending when its request
/// ends is dropped with the request. A request run on its own thread ([`crate::Request::finish`],
/// [`crate::run()`]) has no runtime, and refuses a plugin's wait by name.
pub struct Later {
    future: Pin<Box<dyn Future<Output = Result<Data, Throw>> + Send>>,
    function: String,
}

impl Later {
    /// A wait for `future`.
    pub fn new(future: impl Future<Output = Result<Data, Throw>> + Send + 'static) -> Self {
        Later {
            future: Box::pin(future),
            function: String::new(),
        }
    }

    /// The plugin's function or method that gave it, as PHP names it.
    pub fn function(&self) -> &str {
        &self.function
    }

    pub(crate) fn named(self, function: String) -> Self {
        Later { function, ..self }
    }
}

impl Future for Later {
    type Output = Result<Data, Throw>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.future.as_mut().poll(cx)
    }
}

impl fmt::Debug for Later {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Later({})", self.function)
    }
}

/// Who may change a setting, as PHP's `INI_*` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// `INI_ALL`: anywhere, a page among them.
    All,
    /// `INI_USER`: a page.
    User,
    /// `INI_PERDIR`: a php.ini or a directory's settings.
    PerDir,
    /// `INI_SYSTEM`: a php.ini, or the host.
    System,
}

/// How a setting's value reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reads {
    /// As text.
    Text,
    /// As a boolean: `1`, `on`, `yes` and `true` are true, any case.
    Bool,
    /// As an integer, its leading digits.
    Int,
}

/// One of an extension's settings: its name, its default, who may change it, and how its value
/// reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting {
    /// Its name, written as PHP's settings are: `extension.name`.
    pub name: &'static str,
    /// Its default.
    pub default: &'static str,
    /// Who may change it.
    pub access: Access,
    /// How its value reads.
    pub reads: Reads,
}

impl Setting {
    /// A text setting anyone may change, with `default`.
    pub const fn new(name: &'static str, default: &'static str) -> Self {
        Setting {
            name,
            default,
            access: Access::All,
            reads: Reads::Text,
        }
    }

    /// The setting with this access.
    pub const fn access(self, access: Access) -> Self {
        Setting { access, ..self }
    }

    /// The setting read this way.
    pub const fn reads(self, reads: Reads) -> Self {
        Setting { reads, ..self }
    }
}

/// The request's view of its extension's settings: each at its default, or where the host set
/// it ([`Host::set`]), at that.
#[derive(Debug, Clone, Copy)]
pub struct Settings<'a> {
    values: &'a [(&'static str, Vec<u8>)],
}

impl Settings<'_> {
    /// The value of the setting `name` as text, if the extension declares it.
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.values
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| &v[..])
    }

    /// The setting `name` read as a boolean, false where the extension does not declare it.
    pub fn bool(&self, name: &str) -> bool {
        self.get(name).is_some_and(|v| {
            matches!(
                v.to_ascii_lowercase().as_slice(),
                b"1" | b"on" | b"yes" | b"true"
            )
        })
    }

    /// The setting `name` read as an integer, its leading digits, 0 where it has none or the
    /// extension does not declare it.
    pub fn int(&self, name: &str) -> i64 {
        let v = self.get(name).unwrap_or_default();
        let v = v.trim_ascii_start();
        let (sign, digits) = match v.first() {
            Some(b'-') => (-1, &v[1..]),
            Some(b'+') => (1, &v[1..]),
            _ => (1, v),
        };
        let mut n: i64 = 0;
        for &d in digits.iter().take_while(|d| d.is_ascii_digit()) {
            n = n.saturating_mul(10).saturating_add(i64::from(d - b'0'));
        }
        sign * n
    }
}

/// What a running call reaches beside its arguments: the page it writes to, and its
/// extension's settings.
pub struct Call<'a> {
    out: &'a mut Vec<u8>,
    settings: Settings<'a>,
}

impl Call<'_> {
    /// Writes `bytes` to the page, where the call is.
    pub fn echo(&mut self, bytes: &[u8]) {
        self.out.extend_from_slice(bytes);
    }

    /// The request's view of the extension's settings.
    pub fn settings(&self) -> Settings<'_> {
        self.settings
    }

    /// What a call gives back where PHP prints a warning there: whp prints no warning yet, so
    /// the call is refused by name, with `message`, the warning's text.
    pub fn warning(&self, message: &str) -> Refusal {
        Refusal::at(
            format!("a warning, which whp does not print until its warnings: {message}"),
            0,
        )
    }
}

/// The body of a plugin's function.
pub type Body = fn(&Args, &mut Call<'_>) -> Result<Answer, Stop>;

/// One of an extension's functions: its full name as PHP writes it (a namespace's with it, as
/// `Vendor\name`), its parameters, and its body.
#[derive(Debug, Clone, Copy)]
pub struct Function {
    /// Its full name.
    pub name: &'static str,
    /// Its parameters, in order.
    pub params: &'static [Param],
    /// Its body.
    pub run: Body,
}

impl Function {
    /// A function named `name` taking `params`, running `run`.
    pub const fn new(name: &'static str, params: &'static [Param], run: Body) -> Self {
        Function { name, params, run }
    }
}

/// One of an extension's constants: its full name, as PHP writes it, and its value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constant {
    /// Its full name: a namespace's with it, as `Vendor\NAME`.
    pub name: &'static str,
    /// Its value.
    pub value: Scalar,
}

impl Constant {
    /// A constant named `name` holding `value`.
    pub const fn new(name: &'static str, value: Scalar) -> Self {
        Constant { name, value }
    }
}

/// A method of a plugin's class `T`: its name, its parameters, and its body, given the object's
/// state.
pub struct Method<T> {
    /// Its name.
    pub name: &'static str,
    /// Its parameters, in order.
    pub params: &'static [Param],
    /// Its body.
    pub run: fn(&mut T, &Args, &mut Call<'_>) -> Result<Answer, Stop>,
}

impl<T> Method<T> {
    /// A method named `name` taking `params`, running `run`.
    pub const fn new(
        name: &'static str,
        params: &'static [Param],
        run: fn(&mut T, &Args, &mut Call<'_>) -> Result<Answer, Stop>,
    ) -> Self {
        Method { name, params, run }
    }
}

/// A class of a plugin's, whose objects each hold a `Self` as their state: made by its
/// constructor when a page writes `new`, or given back by a call ([`Object::new`]), and freed
/// when PHP frees the object, after its destructor, at PHP's moments. Its objects take no
/// property, and PHP cannot clone them.
pub trait Class: Sized + Send + 'static {
    /// Its full name as PHP writes it: a namespace's with it, as `Vendor\Name`.
    const NAME: &'static str;
    /// The parameters of its constructor.
    const CONSTRUCTOR: &'static [Param];
    /// Its methods, in the order PHP lists them, after its constructor.
    const METHODS: &'static [Method<Self>];
    /// Whether it has a destructor, run as PHP runs `__destruct`.
    const DESTRUCTS: bool = false;

    /// The object's state, made of `new`'s arguments.
    fn construct(args: &Args, call: &mut Call<'_>) -> Result<Self, Stop>;

    /// Its destructor, where it declares one: run once the object's last holder has gone, the
    /// state freed after it.
    fn destruct(&mut self, _call: &mut Call<'_>) -> Result<(), Stop> {
        Ok(())
    }
}

/// A plugin's class as an extension lists it: made by [`ClassDecl::of`].
pub struct ClassDecl(Box<dyn Erased>);

impl ClassDecl {
    /// Class `T`, listed.
    pub fn of<T: Class>() -> Self {
        ClassDecl(Box::new(Of::<T>(PhantomData)))
    }
}

impl fmt::Debug for ClassDecl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ClassDecl({})", self.0.name())
    }
}

/// A class with its state's type let go of, as whp keeps it.
trait Erased: Send + Sync {
    fn name(&self) -> &'static str;
    fn state(&self) -> TypeId;
    fn constructor(&self) -> &'static [Param];
    fn methods(&self) -> Vec<(&'static str, &'static [Param])>;
    fn destructs(&self) -> bool;
    fn construct(&self, args: &Args, call: &mut Call<'_>) -> Result<Box<dyn Any + Send>, Stop>;
    fn call(
        &self,
        state: &mut (dyn Any + Send),
        method: usize,
        args: &Args,
        call: &mut Call<'_>,
    ) -> Result<Answer, Stop>;
    fn destruct(&self, state: &mut (dyn Any + Send), call: &mut Call<'_>) -> Result<(), Stop>;
}

struct Of<T>(PhantomData<fn() -> T>);

impl<T: Class> Erased for Of<T> {
    fn name(&self) -> &'static str {
        T::NAME
    }

    fn state(&self) -> TypeId {
        TypeId::of::<T>()
    }

    fn constructor(&self) -> &'static [Param] {
        T::CONSTRUCTOR
    }

    fn methods(&self) -> Vec<(&'static str, &'static [Param])> {
        T::METHODS.iter().map(|m| (m.name, m.params)).collect()
    }

    fn destructs(&self) -> bool {
        T::DESTRUCTS
    }

    fn construct(&self, args: &Args, call: &mut Call<'_>) -> Result<Box<dyn Any + Send>, Stop> {
        T::construct(args, call).map(|s| Box::new(s) as Box<dyn Any + Send>)
    }

    fn call(
        &self,
        state: &mut (dyn Any + Send),
        method: usize,
        args: &Args,
        call: &mut Call<'_>,
    ) -> Result<Answer, Stop> {
        let state = state.downcast_mut::<T>().expect("an object's own state");
        (T::METHODS[method].run)(state, args, call)
    }

    fn destruct(&self, state: &mut (dyn Any + Send), call: &mut Call<'_>) -> Result<(), Stop> {
        let state = state.downcast_mut::<T>().expect("an object's own state");
        state.destruct(call)
    }
}

/// One extension, as a host registers it: what [`extension!`](crate::extension) declares.
pub trait Extension: Send + Sync + 'static {
    /// Its name, as `extension_loaded` asks for it.
    fn name(&self) -> &'static str;
    /// Its version, as `phpversion` gives it.
    fn version(&self) -> &'static str;
    /// The extensions it requires, by name: the base's, or plugins compiled in before it.
    fn requires(&self) -> &'static [&'static str];
    /// Its settings.
    fn settings(&self) -> &'static [Setting];
    /// Its constants.
    fn constants(&self) -> &'static [Constant];
    /// Its functions.
    fn functions(&self) -> &'static [Function];
    /// Its classes.
    fn classes(&self) -> Vec<ClassDecl>;
}

/// Declares one extension: a unit struct implementing [`Extension`], with its name, its
/// version, the extensions it requires, its settings, its constants, its functions and its
/// classes, each list written in the order PHP lists it.
///
/// ```
/// whp::extension! {
///     /// An extension with nothing in it.
///     pub struct Empty;
///     name: "empty",
///     version: "0.1.0",
///     requires: ["standard"],
///     settings: [whp::plugin::Setting::new("empty.word", "none")],
///     constants: [whp::plugin::Constant::new("EMPTY_ANSWER", whp::plugin::Scalar::Int(42))],
///     functions: [],
///     classes: [],
/// }
/// ```
#[macro_export]
macro_rules! extension {
    (
        $(#[$meta:meta])*
        $vis:vis struct $ext:ident;
        name: $name:expr,
        version: $version:expr,
        requires: [$($req:expr),* $(,)?],
        settings: [$($setting:expr),* $(,)?],
        constants: [$($constant:expr),* $(,)?],
        functions: [$($function:expr),* $(,)?],
        classes: [$($class:ty),* $(,)?] $(,)?
    ) => {
        $(#[$meta])*
        $vis struct $ext;

        impl $crate::plugin::Extension for $ext {
            fn name(&self) -> &'static str {
                $name
            }
            fn version(&self) -> &'static str {
                $version
            }
            fn requires(&self) -> &'static [&'static str] {
                &[$($req),*]
            }
            fn settings(&self) -> &'static [$crate::plugin::Setting] {
                const SETTINGS: &[$crate::plugin::Setting] = &[$($setting),*];
                SETTINGS
            }
            fn constants(&self) -> &'static [$crate::plugin::Constant] {
                const CONSTANTS: &[$crate::plugin::Constant] = &[$($constant),*];
                CONSTANTS
            }
            fn functions(&self) -> &'static [$crate::plugin::Function] {
                const FUNCTIONS: &[$crate::plugin::Function] = &[$($function),*];
                FUNCTIONS
            }
            fn classes(&self) -> ::std::vec::Vec<$crate::plugin::ClassDecl> {
                ::std::vec![$($crate::plugin::ClassDecl::of::<$class>()),*]
            }
        }
    };
}

/// An extension compiled in, with the values of its settings.
struct Installed {
    ext: Box<dyn Extension>,
    settings: Vec<(&'static str, Vec<u8>)>,
}

/// A plugin's class compiled in: its extension, its class, the page whp wrote for it, and its
/// methods by lowercased name.
pub(crate) struct PluginClass {
    pub ext: usize,
    decl: ClassDecl,
    pub page: &'static Page,
    methods: HashMap<Box<[u8]>, usize>,
}

impl PluginClass {
    /// The class as the request runs it.
    pub fn class(&self) -> &'static Compiled {
        &self.page.classes[0]
    }

    /// The class's name as PHP writes it.
    pub fn name(&self) -> &'static str {
        self.decl.0.name()
    }
}

/// Where a plugin's function or method is: by its extension and its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    /// Function `n` of the host's.
    Function(u32),
    /// Class `class`'s constructor.
    Construct { class: u32 },
    /// Class `class`'s method `method`.
    Method { class: u32, method: u32 },
    /// Class `class`'s destructor.
    Destruct { class: u32 },
}

/// The extensions a host compiles in, in the order it adds them: what each request it gives
/// them to ([`crate::Request::plugins`]) can call.
pub struct Host {
    extensions: Vec<Installed>,
    functions: Vec<(usize, &'static Function)>,
    by_name: HashMap<Box<[u8]>, u32>,
    classes: Vec<PluginClass>,
    class_keys: HashMap<Box<[u8]>, u32>,
}

impl Default for Host {
    fn default() -> Self {
        Host::new()
    }
}

impl fmt::Debug for Host {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.extensions.iter().map(|e| e.ext.name()))
            .finish()
    }
}

/// Whether a lowercased name is one whp has as a function of its own, which no plugin may take.
fn whp_function(key: &[u8]) -> bool {
    key == RESERVED
        || builtins::find(key).is_some()
        || builtins::find_by_ref(key).is_some()
        || builtins::find_by_class(key).is_some()
        || builtins::waits(key)
        || matches!(
            key,
            b"gc_collect_cycles"
                | b"get_called_class"
                | b"func_num_args"
                | b"constant"
                | b"defined"
                | b"define"
                | b"function_exists"
                | b"iterator_to_array"
                | b"iterator_count"
        )
}

/// Whether a lowercased name is one of the classes or interfaces whp has, which no plugin may
/// take.
fn whp_class(key: &[u8]) -> bool {
    key == b"stdclass"
        || crate::throwables::class(key).is_some()
        || crate::interfaces::own(key).is_some()
        || matches!(
            key,
            b"traversable" | b"stringable" | b"unitenum" | b"backedenum" | b"throwable"
        )
}

/// The PHP whp writes for a plugin's class: each method a public one that hands its arguments
/// to the class's Rust method, in a namespace where the class's name has one.
fn class_source(name: &str, decl: &ClassDecl) -> String {
    let (space, short) = match name.rfind('\\') {
        Some(i) => (Some(&name[..i]), &name[i + 1..]),
        None => (None, name),
    };
    let mut s = String::from("<?php\n");
    if let Some(space) = space {
        s.push_str(&format!("namespace {space};\n"));
    }
    s.push_str(&format!("class {short} {{\n"));
    s.push_str("    public function __construct(...$args) { \\__whp_plugin(...$args); }\n");
    for (m, _) in decl.0.methods() {
        s.push_str(&format!(
            "    public function {m}(...$args) {{ return \\__whp_plugin(...$args); }}\n"
        ));
    }
    if decl.0.destructs() {
        s.push_str("    public function __destruct() { \\__whp_plugin(); }\n");
    }
    s.push_str("}\n");
    s
}

impl Host {
    /// A host with no plugin compiled in.
    pub fn new() -> Self {
        Host {
            extensions: Vec::new(),
            functions: Vec::new(),
            by_name: HashMap::new(),
            classes: Vec::new(),
            class_keys: HashMap::new(),
        }
    }

    /// The host with `extension` compiled in, after those it has.
    ///
    /// # Panics
    ///
    /// Where the extension cannot be compiled in, naming why: its name is taken, it requires an
    /// extension the host does not have, or one of its functions, classes, constants or
    /// settings takes a name whp or another extension has. A host stops at its start.
    pub fn with(mut self, extension: impl Extension) -> Self {
        let ext = extension.name();
        let stop = |why: String| -> ! {
            panic!("the extension {ext} cannot be compiled in: {why}")
        };
        let taken = |n: &str| {
            BASE.iter().any(|b| b.eq_ignore_ascii_case(n))
                || self
                    .extensions
                    .iter()
                    .any(|e| e.ext.name().eq_ignore_ascii_case(n))
        };
        if taken(ext) {
            stop("an extension of that name is compiled in".into());
        }
        for &r in extension.requires() {
            if !taken(r) {
                stop(format!("it requires {r}, which the host does not have"));
            }
        }
        let n = self.extensions.len();
        for f in extension.functions() {
            let key = f.name.trim_start_matches('\\').to_ascii_lowercase();
            if whp_function(key.as_bytes()) || self.by_name.contains_key(key.as_bytes()) {
                stop(format!("its function {}() {TAKEN}", f.name));
            }
            check_params(f.name, f.params).unwrap_or_else(|w| stop(w));
            self.by_name
                .insert(key.into_bytes().into(), self.functions.len() as u32);
            self.functions.push((n, f));
        }
        for decl in extension.classes() {
            let name = decl.0.name();
            let key = name.trim_start_matches('\\').to_ascii_lowercase();
            if whp_class(key.as_bytes()) || self.class_keys.contains_key(key.as_bytes()) {
                stop(format!("its class {name} {TAKEN}"));
            }
            check_params(name, decl.0.constructor()).unwrap_or_else(|w| stop(w));
            let mut methods = HashMap::new();
            for (i, (m, params)) in decl.0.methods().into_iter().enumerate() {
                let mk = m.to_ascii_lowercase();
                let plain = !mk.is_empty()
                    && !mk.starts_with("__")
                    && mk.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    && !mk.as_bytes()[0].is_ascii_digit();
                if !plain || methods.contains_key(mk.as_bytes()) {
                    stop(format!("its method {name}::{m}() is not a name it may take"));
                }
                check_params(m, params).unwrap_or_else(|w| stop(w));
                methods.insert(mk.into_bytes().into_boxed_slice(), i);
            }
            let path = format!("[{ext}]");
            let page = compile_page(path.as_bytes(), class_source(name, &decl).as_bytes())
                .unwrap_or_else(|r| stop(format!("its class {name}: {r}")));
            let page: &'static Page = Box::leak(Box::new(page));
            self.class_keys
                .insert(key.into_bytes().into(), self.classes.len() as u32);
            self.classes.push(PluginClass {
                ext: n,
                decl,
                page,
                methods,
            });
        }
        let mut seen: Vec<String> = Vec::new();
        for c in extension.constants() {
            let key = String::from_utf8_lossy(&crate::compile::const_key(
                c.name.trim_start_matches('\\').as_bytes(),
            ))
            .into_owned();
            let php = !key.contains('\\')
                && builtins::php_defines(key.as_bytes(), false).unwrap_or(true);
            let other = self
                .extensions
                .iter()
                .flat_map(|e| e.ext.constants())
                .any(|o| o.name.trim_start_matches('\\') == c.name.trim_start_matches('\\'));
            if php || other || seen.contains(&key) {
                stop(format!("its constant {} {TAKEN}", c.name));
            }
            seen.push(key);
        }
        let mut settings = Vec::new();
        for s in extension.settings() {
            let other = self
                .extensions
                .iter()
                .flat_map(|e| e.ext.settings())
                .any(|o| o.name == s.name);
            if other || settings.iter().any(|(n, _)| *n == s.name) {
                stop(format!("its setting {} takes a name a plugin compiled in has", s.name));
            }
            settings.push((s.name, s.default.as_bytes().to_vec()));
        }
        self.extensions.push(Installed {
            ext: Box::new(extension),
            settings,
        });
        self
    }

    /// The host with the setting `name` of an extension compiled in at `value`, as a php.ini
    /// would set it: every request's view of it starts there.
    ///
    /// # Panics
    ///
    /// Where no extension compiled in declares the setting.
    pub fn set(mut self, name: &str, value: &str) -> Self {
        let slot = self
            .extensions
            .iter_mut()
            .flat_map(|e| e.settings.iter_mut())
            .find(|(n, _)| *n == name)
            .unwrap_or_else(|| panic!("no extension compiled in declares the setting {name}"));
        slot.1 = value.as_bytes().to_vec();
        self
    }

    /// The names of the extensions compiled in, in order.
    pub fn names(&self) -> Vec<&'static str> {
        self.extensions.iter().map(|e| e.ext.name()).collect()
    }

    /// The function the lowercased full name `key` names, by its place.
    pub(crate) fn function(&self, key: &[u8]) -> Option<u32> {
        if self.by_name.is_empty() {
            return None;
        }
        self.by_name.get(key).copied()
    }

    /// The full name of function `n`, as declared.
    pub(crate) fn function_name(&self, n: u32) -> &'static [u8] {
        self.functions[n as usize]
            .1
            .name
            .trim_start_matches('\\')
            .as_bytes()
    }

    /// The class the lowercased full name `key` names.
    pub(crate) fn class_named(&self, key: &[u8]) -> Option<&PluginClass> {
        if self.class_keys.is_empty() {
            return None;
        }
        self.class_keys
            .get(key)
            .map(|&i| &self.classes[i as usize])
    }

    /// Every class compiled in, with its place.
    pub(crate) fn classes(&self) -> impl Iterator<Item = (u32, &PluginClass)> {
        self.classes.iter().enumerate().map(|(i, c)| (i as u32, c))
    }

    /// The place of a class whp runs, where it is a plugin's.
    pub(crate) fn class_at(&self, class: &Compiled) -> Option<u32> {
        let i = *self.class_keys.get(&class.key)?;
        std::ptr::eq(self.classes[i as usize].class(), class).then_some(i)
    }

    /// Whether `page` is one whp wrote for a plugin's class.
    pub(crate) fn owns_page(&self, page: &Page) -> bool {
        self.classes.iter().any(|c| std::ptr::eq(c.page, page))
    }

    /// The method `key`, lowercased, of class `class`, by its place: `__construct` and
    /// `__destruct` by their own targets.
    pub(crate) fn method(&self, class: u32, key: &[u8]) -> Option<Target> {
        match key {
            b"__construct" => Some(Target::Construct { class }),
            b"__destruct" => Some(Target::Destruct { class }),
            _ => self.classes[class as usize]
                .methods
                .get(key)
                .map(|&m| Target::Method {
                    class,
                    method: m as u32,
                }),
        }
    }

    /// Every constant compiled in, with its value.
    pub(crate) fn constants(&self) -> impl Iterator<Item = &'static Constant> + '_ {
        self.extensions.iter().flat_map(|e| e.ext.constants())
    }

    /// The name of the extension at place `n`.
    pub(crate) fn extension_name(&self, n: usize) -> &'static str {
        self.extensions[n].ext.name()
    }

    /// The extension a target belongs to, the target's name as PHP's messages write it, and its
    /// parameters.
    pub(crate) fn about(&self, t: Target) -> (usize, String, &'static [Param]) {
        match t {
            Target::Function(n) => {
                let (e, f) = self.functions[n as usize];
                (e, f.name.trim_start_matches('\\').to_string(), f.params)
            }
            Target::Construct { class } => {
                let c = &self.classes[class as usize];
                (c.ext, format!("{}::__construct", c.name()), c.decl.0.constructor())
            }
            Target::Method { class, method } => {
                let c = &self.classes[class as usize];
                let (m, params) = c.decl.0.methods()[method as usize];
                (c.ext, format!("{}::{m}", c.name()), params)
            }
            Target::Destruct { class } => {
                let c = &self.classes[class as usize];
                (c.ext, format!("{}::__destruct", c.name()), &[])
            }
        }
    }

    /// Runs function `n` with `args`, writing to `out`.
    pub(crate) fn run_function(
        &self,
        n: u32,
        args: &Args,
        out: &mut Vec<u8>,
    ) -> Result<Answer, Stop> {
        let (e, f) = self.functions[n as usize];
        let mut call = self.call(e, out);
        (f.run)(args, &mut call)
    }

    /// Makes the state of an object of class `class` with `args`, writing to `out`.
    pub(crate) fn construct(
        &self,
        class: u32,
        args: &Args,
        out: &mut Vec<u8>,
    ) -> Result<Box<dyn Any + Send>, Stop> {
        let c = &self.classes[class as usize];
        let mut call = self.call(c.ext, out);
        c.decl.0.construct(args, &mut call)
    }

    /// Runs method `method` of class `class` on `state` with `args`, writing to `out`.
    pub(crate) fn run_method(
        &self,
        (class, method): (u32, u32),
        state: &mut (dyn Any + Send),
        args: &Args,
        out: &mut Vec<u8>,
    ) -> Result<Answer, Stop> {
        let c = &self.classes[class as usize];
        let mut call = self.call(c.ext, out);
        c.decl.0.call(state, method as usize, args, &mut call)
    }

    /// Runs the destructor of class `class` on `state`, writing to `out`.
    pub(crate) fn destruct(
        &self,
        class: u32,
        state: &mut (dyn Any + Send),
        out: &mut Vec<u8>,
    ) -> Result<(), Stop> {
        let c = &self.classes[class as usize];
        let mut call = self.call(c.ext, out);
        c.decl.0.destruct(state, &mut call)
    }

    fn call<'a>(&'a self, ext: usize, out: &'a mut Vec<u8>) -> Call<'a> {
        Call {
            out,
            settings: Settings {
                values: &self.extensions[ext].settings,
            },
        }
    }
}

/// Whether a declaration's parameters are ones whp reads: each name a plain one, used once, and
/// every parameter after one with a default given one too.
fn check_params(owner: &str, params: &[Param]) -> Result<(), String> {
    let mut optional = false;
    for (i, p) in params.iter().enumerate() {
        let plain = !p.name.is_empty()
            && p.name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            && !p.name.as_bytes()[0].is_ascii_digit();
        if !plain || params[..i].iter().any(|q| q.name == p.name) {
            return Err(format!("{owner}: its parameter ${} is not a name it may take", p.name));
        }
        if optional && p.default.is_none() {
            return Err(format!("{owner}: its parameter ${} follows an optional one", p.name));
        }
        optional |= p.default.is_some();
    }
    Ok(())
}

/// What a call of a plugin's function or method, named `shown` as PHP's messages write it, takes
/// of `args` before it runs, from code in strict mode where `strict`: their count checked, then
/// each taken into its parameter's type in order, as PHP takes a built-in's arguments. What PHP
/// throws there is a refusal that throws; what it warns about or deprecates on the way, a
/// refusal by name.
pub(crate) fn bind(
    b: &Blocks,
    shown: &str,
    params: &[Param],
    args: &[Value],
    strict: bool,
    line: u32,
) -> Result<Args, Refusal> {
    let given = args.len();
    let most = params.len();
    let required = params.iter().take_while(|p| p.default.is_none()).count();
    if given < required || given > most {
        let how = match (given < required, required == most) {
            (_, true) => "exactly",
            (true, false) => "at least",
            (false, false) => "at most",
        };
        let n = if given < required { required } else { most };
        let plural = if n == 1 { "" } else { "s" };
        let m = format!("{shown}() expects {how} {n} argument{plural}, {given} given");
        return Err(Refusal::throws(b"ArgumentCountError", m, line));
    }
    let other = |_: &Blocks, _: &Declared, _: Value| Other::No;
    let mut values = Vec::with_capacity(most);
    for (n, (&v, p)) in args.iter().zip(params).enumerate() {
        let t = p.declared();
        let wrong = || {
            let m = format!(
                "{shown}(): Argument #{} (${}) must be of type {}, {} given",
                n + 1,
                p.name,
                String::from_utf8_lossy(&t.shown()),
                String::from_utf8_lossy(&types::given(b, v))
            );
            Refusal::throws(b"TypeError", m, line)
        };
        if matches!(v, Value::Null) && !p.nullable && p.ty != Type::Mixed && p.ty != Type::Array {
            if strict {
                return Err(wrong());
            }
            return Err(Refusal::at(
                "null passed to a plugin's scalar parameter (PHP deprecates)",
                line,
            ));
        }
        let taken = match types::decide(b, &t, v, strict, &other) {
            Decided::Kept => v,
            Decided::Takes(new) => new,
            Decided::Text(text) => {
                values.push(Data::Bytes(text.bytes().to_vec()));
                continue;
            }
            Decided::Refused => return Err(wrong()),
            Decided::Unrun(what) => return Err(Refusal::at(what, line)),
        };
        values.push(data_of(b, taken, line)?);
    }
    for p in &params[given..] {
        values.push(p.default.expect("an optional parameter").data());
    }
    Ok(Args { values, given })
}

/// What a plugin is given of an argument: a copy of it as plain data, an array's elements in
/// order, each reference read through. An object, at any depth, it is not given.
fn data_of(b: &Blocks, v: Value, line: u32) -> Result<Data, Refusal> {
    Ok(match v {
        Value::Null => Data::Null,
        Value::Bool(x) => Data::Bool(x),
        Value::Int(i) => Data::Int(i),
        Value::Float(x) => Data::Float(x),
        Value::Str(s) => Data::Bytes(b.bytes(s).to_vec()),
        Value::Array(a) => {
            let mut m = Vec::with_capacity(b.len(a));
            for (k, v) in b.entries(a) {
                let k = match k {
                    Held::Int(i) => Key::Int(i),
                    Held::Str(s) => Key::Bytes(b.bytes(s).to_vec()),
                };
                m.push((k, data_of(b, v, line)?));
            }
            Data::Map(m)
        }
        Value::Object(_) => {
            return Err(Refusal::at(
                "an object passed to a plugin's function, which takes only plain data",
                line,
            ));
        }
    })
}

/// The state an object given back holds, and the type it must be of for its class.
pub(crate) fn object_parts(o: Object) -> (&'static str, TypeId, Box<dyn Any + Send>) {
    (o.class, o.type_id, o.state)
}

/// The type of state class `c` holds.
pub(crate) fn state_type(c: &PluginClass) -> TypeId {
    c.decl.0.state()
}
