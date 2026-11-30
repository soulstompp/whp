// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The plugin interface: the one part of whp a plugin uses, and nothing else of whp is it.
//!
//! A plugin is a Rust crate compiled into a host with whp. It declares one extension with
//! [`extension!`](crate::extension): its name, its version, the extensions it requires, its
//! settings, its constants, its functions and its classes. A host compiles it in with
//! [`Host::with`], compiles its pages for it ([`Host::compile_page`]) and gives the host to each
//! request ([`crate::Request::plugins`]); a page then calls the extension's functions, by
//! position or by name, and uses its classes as it uses any built-in's.
//!
//! A plugin's class is as PHP's own classes are ([`Class`]): its constants, its properties and
//! static properties, its methods and static methods with their signatures, a parent among PHP's
//! throwables or the plugins' classes, and PHP's interfaces, so `foreach`, `instanceof`, `catch`,
//! `count()` and the printers answer as PHP does; a page's class may extend it and declare its
//! methods again where their signatures fit. A static method is given the class it was called
//! on ([`Call::called`]) and may give back an object of it ([`Object::as_class`]). A throwable
//! class of a plugin's is thrown by the plugin ([`Throw`]) and caught by the page as any
//! throwable is. One extension may add constants and methods to another's class
//! ([`Addition`]), and any constant, function or method may be deprecated ([`Deprecated`]).
//!
//! A plugin never holds a value of the request's: a call's arguments are read into Rust by PHP's
//! parameter rules ([`Args`]), and what the call gives back is plain data ([`Data`]) the request
//! copies in. An object of a plugin's class holds Rust state of the plugin's own, freed when PHP
//! frees the object. A page's variable it keeps past a call, taken by reference
//! ([`Call::keep_ref`]), the object holds in the request as one of the variable's holders, and
//! the plugin holds only its name ([`Kept`]), reading and writing it through later calls of the
//! object's methods. A class that iterates as PHP's own do ([`Class::ITERATES`]) gives PHP's
//! `InternalIterator` ([`Call::iterator`]), which steps it ([`Class::step`]). A class whose
//! objects read their members their own way, as PDO's `PDORow` does, answers for them itself
//! ([`Class::ANSWERS`]), where PHP's engine asks its own such classes; an object made to keep the
//! one whose method made it ([`Call::keeping`]) is found again by a name that holds nothing of it
//! ([`Watch`]). A call that must wait gives back a future ([`Later`]); the request hands it
//! to its host as a wait and resumes with its answer, so the thread runs other requests
//! meanwhile.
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
use crate::compile::{Class as Compiled, Page, Returns};
use crate::types::{self, Decided, Declared, Other};
use crate::value::{Key as Held, Value};

// The base's extensions, by name, in PHP's order: what a plugin may require beside the plugins
// compiled in before it.
use crate::extensions::BASE;

/// What an extension that cannot be compiled in meets where one of its names is taken.
const TAKEN: &str = "takes a name whp or a plugin compiled in has";

/// The name the code whp writes for a plugin's class calls to reach the class's Rust methods.
pub(crate) const RESERVED: &[u8] = b"__whp_plugin";

/// What a method of a plugin's class meets on an object holding another class's state, none of
/// whose parents' is the method's class's.
const OTHER_STATE: &str = "a plugin's method called on an object holding another class's state";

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
    /// `[]`, an empty array: a parameter's, a property's or a class constant's, never an
    /// extension's own constant.
    EmptyArray,
}

impl Scalar {
    fn data(self) -> Data {
        match self {
            Scalar::Null => Data::Null,
            Scalar::Bool(b) => Data::Bool(b),
            Scalar::Int(i) => Data::Int(i),
            Scalar::Float(x) => Data::Float(x),
            Scalar::Str(s) => Data::Bytes(s.as_bytes().to_vec()),
            Scalar::EmptyArray => Data::Map(Vec::new()),
        }
    }
}

/// That PHP deprecates a constant, a function or a method, as its notice says it: since a version,
/// with a message, either of them empty where it says none. Reading a deprecated constant, or
/// calling a deprecated function or method, PHP notices, so whp refuses it by name until it
/// prints PHP's notices; `defined()` still finds the constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deprecated {
    /// The version since which it is deprecated, as `8.5`.
    pub since: &'static str,
    /// What the notice says after it, as `use Pdo\Sqlite::DETERMINISTIC instead`.
    pub message: &'static str,
}

impl Deprecated {
    /// Deprecated since `since`, the notice saying `message` after it.
    pub const fn new(since: &'static str, message: &'static str) -> Self {
        Deprecated { since, message }
    }

    /// PHP's notice for `what`, as `Constant PDO::SQLITE_OPEN_CREATE`.
    fn notice(&self, what: &str) -> String {
        let mut s = format!("{what} is deprecated");
        if !self.since.is_empty() {
            s.push_str(" since ");
            s.push_str(self.since);
        }
        if !self.message.is_empty() {
            s.push_str(", ");
            s.push_str(self.message);
        }
        s
    }
}

/// What whp refuses where PHP prints the deprecation notice `said`.
pub(crate) fn deprecation(said: &str) -> String {
    format!("a deprecation, which whp does not print until its warnings: {said}")
}

/// The return type a plugin's function or method declares, as PHP source writes it: `int|false`,
/// `?string`, `static`, `\Iterator`, a class by its name as the class's own namespace reads it.
/// A tentative one, as most of PHP's own methods have, a method declared again over it may leave
/// out or change under `#[\ReturnTypeWillChange]`; PHP notices one left out without it, which whp
/// refuses by name. A real one it must keep or narrow. whp does not check what a plugin gives
/// back against it, as PHP does not check its own functions'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReturnType {
    /// The type as PHP source writes it.
    pub text: &'static str,
    /// Whether it is tentative.
    pub tentative: bool,
}

impl ReturnType {
    /// A return type a method declared again over it must keep or narrow.
    pub const fn real(text: &'static str) -> Self {
        ReturnType {
            text,
            tentative: false,
        }
    }

    /// A tentative return type.
    pub const fn tentative(text: &'static str) -> Self {
        ReturnType {
            text,
            tentative: true,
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
    /// `mixed`: any value. An object is read as the object itself ([`Given`]).
    Mixed,
    /// An object of the class of this full name, or of one extending it, read as the object
    /// itself ([`Given`]).
    Object(&'static str),
    /// Any of these types, as `string|int` declares: none of them `mixed` or a union.
    Union(&'static [Type]),
}

impl Type {
    /// The kinds and classes it takes, added to `d`.
    fn add_to(self, d: &mut Declared) {
        match self {
            Type::Int => d.kinds |= types::INT,
            Type::Float => d.kinds |= types::FLOAT,
            Type::Bool => d.kinds |= types::BOOL,
            Type::String => d.kinds |= types::STRING,
            Type::Array => d.kinds |= types::ARRAY,
            Type::Mixed => d.kinds |= types::MIXED,
            Type::Object(class) => {
                let class = class.trim_start_matches('\\');
                d.classes.push((
                    class.as_bytes().into(),
                    class.to_ascii_lowercase().into_bytes().into(),
                ));
            }
            Type::Union(members) => {
                for m in members {
                    m.add_to(d);
                }
            }
        }
    }

    /// The type as PHP source writes it, taking null too where `nullable`.
    fn text(self, nullable: bool) -> String {
        let t = match self {
            Type::Int => "int".to_string(),
            Type::Float => "float".into(),
            Type::Bool => "bool".into(),
            Type::String => "string".into(),
            Type::Array => "array".into(),
            Type::Mixed => return "mixed".into(),
            Type::Object(class) => format!("\\{}", class.trim_start_matches('\\')),
            Type::Union(members) => {
                let list: Vec<String> = members.iter().map(|m| m.text(false)).collect();
                let list = list.join("|");
                return match nullable {
                    true => format!("{list}|null"),
                    false => list,
                };
            }
        };
        match nullable {
            true => format!("?{t}"),
            false => t,
        }
    }

    /// Whether it is one whp declares: a union of two or more members, none `mixed` nor a union,
    /// and every class named a plain name in a namespace.
    fn written(self) -> bool {
        match self {
            Type::Object(class) => {
                let class = class.trim_start_matches('\\');
                !class.is_empty() && class.split('\\').all(plain)
            }
            Type::Union(members) => {
                members.len() >= 2
                    && members
                        .iter()
                        .all(|m| !matches!(m, Type::Mixed | Type::Union(_)) && m.written())
            }
            _ => true,
        }
    }
}

/// One parameter of a plugin's function or method: its name, its type, whether it takes null,
/// its default where it may be left out (and the constant that default is written as, where it
/// is one), whether it is taken by reference, and whether it is variadic. A parameter with a
/// default makes every one after it optional too, so a declaration gives defaults to its last
/// parameters; a variadic one is the last, with no default.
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
    /// The constant its default is written as, by its full name, as `PDO::PARAM_STR`.
    pub default_named: Option<&'static str>,
    /// Whether it is taken by reference: the variable the caller passes, which the call may give
    /// a new value ([`Call::write_back`]). Only a method of a plugin's class takes one.
    pub by_ref: bool,
    /// Whether it is variadic: it takes every argument from its place on, each of its type.
    pub variadic: bool,
}

impl Param {
    /// A parameter of `ty`, required, not taking null.
    pub const fn new(name: &'static str, ty: Type) -> Self {
        Param {
            name,
            ty,
            nullable: false,
            default: None,
            default_named: None,
            by_ref: false,
            variadic: false,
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

    /// A parameter taking an object of `class`, by its full name, or of a class extending it.
    pub const fn object(name: &'static str, class: &'static str) -> Self {
        Param::new(name, Type::Object(class))
    }

    /// A parameter taking any of `members`, as `string|int` declares.
    pub const fn union(name: &'static str, members: &'static [Type]) -> Self {
        Param::new(name, Type::Union(members))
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

    /// The parameter optional, its default the constant `name`, by its full name as
    /// `PDO::PARAM_STR` or `Vendor\LIMIT`, whose value is `value`.
    pub const fn or_named(self, name: &'static str, value: Scalar) -> Self {
        Param {
            default: Some(value),
            default_named: Some(name),
            ..self
        }
    }

    /// The parameter taken by reference.
    pub const fn by_ref(self) -> Self {
        Param {
            by_ref: true,
            ..self
        }
    }

    /// The parameter variadic.
    pub const fn variadic(self) -> Self {
        Param {
            variadic: true,
            ..self
        }
    }

    /// The type as PHP declares it.
    fn declared(&self) -> Declared {
        let mut d = Declared::default();
        self.ty.add_to(&mut d);
        if self.nullable && self.ty != Type::Mixed {
            d.kinds |= types::NULL;
        }
        d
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
    /// An object of the request's, passed to the call: an argument is one where it is an object,
    /// at any depth. A call may give it back, at any depth, in the call it was passed to.
    Given(Given),
    /// A new object of a class that is not a plugin's: `stdClass`, or a class the page declares,
    /// its properties given values and its constructor run, as PHP's own code makes one. A call
    /// gives one back; an argument is never one.
    Instance(Instance),
    /// An answer given back once a new object is made and kept by the method's own object past
    /// the call, as PHP's own code keeps an object it made: made by [`Data::holding`]. A method
    /// gives one back; an argument is never one.
    Held(Box<(Object, Data)>),
    /// A value given back as a call of a callable the page passed makes it: an element of a list
    /// or a map of an answer, made by [`Data::call`]. An argument is never one.
    Applied(Box<Applied>),
}

/// A call of a callable a page passed to a plugin (a closure, an object with `__invoke`, a
/// function's name, an array naming a method), with arguments: made once the answer holding it
/// is pushed, the calls of one answer in the order it holds them, each call's value taking its
/// place in the answer, as PHP's own code calls a callback (`PDO::FETCH_FUNC`). A throw out of
/// one goes on from the plugin's call, the calls after it unmade.
#[derive(Debug)]
pub struct Applied {
    pub(crate) callable: Data,
    pub(crate) args: Vec<Data>,
}

/// An object of the request's passed to a plugin's call: its class, and, where it is an object
/// of a plugin's class and the call is its parameter's, the state it holds, lent to the call.
pub struct Given {
    class: String,
    pub(crate) obj: crate::value::ObjRef,
    pub(crate) state: Option<Box<dyn Any + Send>>,
}

impl Given {
    /// The object's class, by its full name as PHP writes it.
    pub fn class(&self) -> &str {
        &self.class
    }

    /// The state the object holds, where it is an object of a plugin's class whose state is a
    /// `T`, passed as an argument of its own, not inside an array, to a parameter that is not
    /// the call's own object. It is lent for the call's run, not for the wait it gives back.
    pub fn state<T: 'static>(&self) -> Option<&T> {
        self.state.as_ref()?.downcast_ref::<T>()
    }

    /// The object's handle, which tells two objects apart: the same for the same object, while
    /// it lives.
    pub fn handle(&self) -> u64 {
        u64::from(self.obj.index)
    }
}

impl fmt::Debug for Given {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Given({})", self.class)
    }
}

/// A new object a plugin gives back of a class that is not a plugin's, made by
/// [`Instance::new`]: PHP's `stdClass`, or a class the page declares. Its properties are given
/// their values in order, each one its class declares (of any visibility) or, on `stdClass`, made
/// on it; and where it is constructed, its constructor runs with the arguments given, before its
/// properties are given their values where [`Instance::late`] says so and after them otherwise,
/// as PHP's own code makes one without `new`.
#[derive(Debug)]
pub struct Instance {
    pub(crate) class: String,
    pub(crate) props: Vec<(Key, Data)>,
    pub(crate) construct: Option<Vec<Data>>,
    pub(crate) late: bool,
    pub(crate) onto: Option<crate::value::ObjRef>,
}

impl Instance {
    /// An object of `class`, by its full name, its properties at their defaults and its
    /// constructor not run.
    pub fn new(class: &str) -> Self {
        Instance {
            class: class.trim_start_matches('\\').to_string(),
            props: Vec::new(),
            construct: None,
            late: false,
            onto: None,
        }
    }

    /// The object `g`, one of the request's the call reaches, given back itself rather than a new
    /// one, its properties given their values as code outside its class assigns them: each one
    /// its class declares public, of its type as an assignment from code not in strict mode
    /// takes a value, or, on a `stdClass`, made on it. No constructor runs for it. What PHP does
    /// otherwise there (a property out of the caller's reach, a read-only one, one a class's
    /// `__set` takes, one made on another class) is refused by name.
    pub fn onto(g: &Given) -> Self {
        Instance {
            onto: Some(g.obj),
            ..Instance::new(&g.class)
        }
    }

    /// The object with its property `name` given `value`.
    pub fn with(mut self, name: Key, value: Data) -> Self {
        self.props.push((name, value));
        self
    }

    /// The object with its constructor run with `args`, where its class has one.
    pub fn constructed(self, args: Vec<Data>) -> Self {
        Instance {
            construct: Some(args),
            ..self
        }
    }

    /// The object's properties given their values after its constructor has run.
    pub fn late(self) -> Self {
        Instance { late: true, ..self }
    }
}

/// A value as PHP gives it as a string, where it is a scalar or null: an int's digits, a float by
/// PHP's printer for `echo`, `"1"` for true and `""` for false and null.
pub fn text(d: &Data) -> Option<Vec<u8>> {
    Some(match d {
        Data::Null | Data::Bool(false) => Vec::new(),
        Data::Bool(true) => b"1".to_vec(),
        Data::Int(i) => i.to_string().into_bytes(),
        Data::Float(x) => {
            let mut out = Vec::new();
            crate::print::echo(*x, &mut out);
            out
        }
        Data::Bytes(b) => b.clone(),
        _ => return None,
    })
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

    /// A copy of this, where it is one an argument may be: plain data, and the objects passed in
    /// as the same objects, their lent states left out. None for a new object.
    pub fn copied(&self) -> Option<Data> {
        Some(match self {
            Data::Null => Data::Null,
            Data::Bool(b) => Data::Bool(*b),
            Data::Int(i) => Data::Int(*i),
            Data::Float(x) => Data::Float(*x),
            Data::Bytes(b) => Data::Bytes(b.clone()),
            Data::List(l) => Data::List(l.iter().map(Data::copied).collect::<Option<_>>()?),
            Data::Map(m) => Data::Map(
                m.iter()
                    .map(|(k, d)| Some((k.clone(), d.copied()?)))
                    .collect::<Option<_>>()?,
            ),
            Data::Given(g) => Data::Given(Given {
                class: g.class.clone(),
                obj: g.obj,
                state: None,
            }),
            Data::Object(_) | Data::Instance(_) | Data::Held(_) | Data::Applied(_) => return None,
        })
    }

    /// The value the call of `callable`, a callable the page passed, with `args` makes, taking
    /// this place in the answer once the answer is pushed ([`Applied`]). Whether a value is a
    /// callable the page may call is [`Call::callable`]'s to say.
    pub fn call(callable: Data, args: Vec<Data>) -> Data {
        Data::Applied(Box::new(Applied { callable, args }))
    }

    /// The answer `then`, given back by a method once `object` is made, before `then` is, and
    /// kept by the method's own object, which is handed the place it keeps it at
    /// ([`Class::holds`]) to let go of later ([`Call::let_go`]). The object is a holder of it as
    /// any other is, let go when the object goes.
    pub fn holding(object: Object, then: Data) -> Data {
        Data::Held(Box::new((object, then)))
    }
}

impl From<Data> for Answer {
    fn from(d: Data) -> Self {
        Answer::Data(d)
    }
}

/// A new object of a plugin's class with the state it holds, made by [`Object::new`], and the
/// values its declared properties are given.
pub struct Object {
    class: String,
    type_id: TypeId,
    state: Box<dyn Any + Send>,
    props: Vec<(&'static str, Data)>,
    construct: Option<Vec<Data>>,
    /// The object it keeps once made, where [`Call::keeping`] made it so: the method's own.
    keeps: Option<crate::value::ObjRef>,
}

impl Object {
    /// A new object of class `T`, holding `state`. PHP's `new` does not run for it; each of its
    /// properties holds its default until [`Object::with`] gives it a value.
    pub fn new<T: Class>(state: T) -> Self {
        Object {
            class: T::NAME.to_string(),
            type_id: TypeId::of::<T>(),
            state: Box::new(state),
            props: Vec::new(),
            construct: None,
            keeps: None,
        }
    }

    /// The object, of a page's class ([`Object::as_class`]), with that class's constructor run
    /// with `args`, in order, once its properties have their values, whatever the constructor's
    /// visibility, as PHP's own code runs one: a constructor that throws throws where the call
    /// was made. A class whose constructor is a plugin's, or that has none, runs none.
    pub fn constructed(self, args: Vec<Data>) -> Self {
        Object {
            construct: Some(args),
            ..self
        }
    }

    /// The object of class `class` instead, by its full name: `T` itself, or a page's class
    /// whose nearest plugin's class up its line is `T`, as a static method gives back an object
    /// of the class it was called on ([`Call::called`]). No constructor runs for it, a page's
    /// class's own among them, as PHP's own static methods make one; its properties start at
    /// their defaults.
    pub fn as_class(self, class: &str) -> Self {
        Object {
            class: class.trim_start_matches('\\').to_string(),
            ..self
        }
    }

    /// The object with its property `name`, one its class declares or inherits, given `value`,
    /// a value of the property's type, as PHP's own code sets one, read-only or not.
    pub fn with(mut self, name: &'static str, value: Data) -> Self {
        self.props.push((name, value));
        self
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
    /// How many parameters it has before a variadic one.
    fixed: usize,
}

impl Args {
    /// How many arguments the call was given.
    pub fn given(&self) -> usize {
        self.given
    }

    /// The arguments a variadic parameter at place `n`, its last, took: every one from its
    /// place on, none where the call gave none.
    pub fn rest(&self, n: usize) -> &[Data] {
        self.values.get(n.min(self.fixed)..).unwrap_or_default()
    }

    /// The object argument `n` is, where it is one.
    pub fn object(&self, n: usize) -> Option<&Given> {
        match self.values.get(n)? {
            Data::Given(g) => Some(g),
            _ => None,
        }
    }

    /// The objects passed as arguments of their own, by place, for their states to be lent.
    pub(crate) fn given_mut(&mut self) -> impl Iterator<Item = &mut Given> {
        self.values.iter_mut().filter_map(|d| match d {
            Data::Given(g) => Some(g),
            _ => None,
        })
    }

    /// Every object passed in, at any depth.
    pub(crate) fn objects(&self) -> Vec<crate::value::ObjRef> {
        fn walk(d: &Data, out: &mut Vec<crate::value::ObjRef>) {
            match d {
                Data::Given(g) => out.push(g.obj),
                Data::List(l) => l.iter().for_each(|d| walk(d, out)),
                Data::Map(m) => m.iter().for_each(|(_, d)| walk(d, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        self.values.iter().for_each(|d| walk(d, &mut out));
        out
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

/// A PHP throwable a call throws: one of PHP's own classes whp has, or a throwable class of a
/// plugin compiled in, by name, with a message, a code and the values of its properties. It is
/// thrown where the call was made, as a built-in throws.
#[derive(Debug)]
pub struct Throw {
    pub(crate) class: String,
    pub(crate) message: Vec<u8>,
    pub(crate) code: i64,
    pub(crate) props: Vec<(&'static str, Data)>,
    pub(crate) beside: bool,
    pub(crate) holding: Option<Box<Object>>,
    pub(crate) previous: Option<Box<Throw>>,
}

impl Throw {
    /// A throwable of `class`, such as `"RuntimeException"`, `"ValueError"` or a plugin's own
    /// throwable class, with `message`.
    pub fn new(class: &str, message: impl Into<Vec<u8>>) -> Self {
        Throw {
            class: class.to_string(),
            message: message.into(),
            code: 0,
            props: Vec::new(),
            beside: false,
            holding: None,
            previous: None,
        }
    }

    /// The throwable with `previous` as its previous one, made before it, as PHP's own code
    /// throws one throwable over another: for whp's base only.
    pub(crate) fn after(self, previous: Throw) -> Self {
        Throw {
            previous: Some(Box::new(previous)),
            ..self
        }
    }

    /// The throwable made after `object` is made and kept by the throwing method's own object
    /// past the call, as [`Data::holding`] keeps one: the object takes its handle first, and
    /// the method's object is handed the place it keeps it at ([`Class::holds`]).
    pub fn holding(self, object: Object) -> Self {
        Throw {
            holding: Some(Box::new(object)),
            ..self
        }
    }

    /// The throwable made while an object the call made, and lets go of after it, is still
    /// held, as PHP's own code makes an object before what it calls refuses: the throwable takes
    /// the handle after that object's, which is free again once it is thrown.
    pub fn beside_an_object(self) -> Self {
        Throw {
            beside: true,
            ..self
        }
    }

    /// The throwable with `code` as its code.
    pub fn code(self, code: i64) -> Self {
        Throw { code, ..self }
    }

    /// The throwable with its property `name`, one its class declares or inherits, given
    /// `value`, set after its message and code: `code` given a string, as PHP's own code may
    /// give it one, or a plugin's class's own property.
    pub fn with(mut self, name: &'static str, value: Data) -> Self {
        self.props.push((name, value));
        self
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
/// the call's value, a throwable, or what it refuses by name. The request hands it to its host as
/// a wait ([`crate::Wait::Later`]); the host polls it to its end on its own runtime and hands the
/// request its answer ([`crate::Request::answered`]). A future still pending when its request
/// ends is dropped with the request. A request run on its own thread ([`crate::Request::finish`],
/// [`crate::run()`]) has no runtime, and refuses a plugin's wait by name.
pub struct Later {
    future: Pin<Box<dyn Future<Output = Result<Data, Stop>> + Send>>,
    function: String,
}

impl Later {
    /// A wait for `future`, whose error is a throwable ([`Throw`]) or why the call stops
    /// ([`Stop`]).
    pub fn new<E: Into<Stop>>(
        future: impl Future<Output = Result<Data, E>> + Send + 'static,
    ) -> Self {
        Later {
            future: Box::pin(async move { future.await.map_err(Into::into) }),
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
    type Output = Result<Data, Stop>;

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

/// What a running call reaches beside its arguments: the page it writes to, its extension's
/// settings, in a static method the class it was called on, and the request's static properties
/// and the variables its parameters taken by reference are bound to.
pub struct Call<'a> {
    out: &'a mut Vec<u8>,
    settings: Settings<'a>,
    called: Option<&'a Called>,
    reach: Option<&'a mut dyn Reach>,
}

/// What a plugin's call reaches of its request, as the machine gives it.
pub(crate) trait Reach {
    /// The value of the static property `name` of the class of full name `class`.
    fn static_get(&mut self, class: &str, name: &str) -> Result<Data, Refusal>;
    /// The static property `name` of the class of full name `class` given `value`.
    fn static_set(&mut self, class: &str, name: &str, value: Data) -> Result<(), Refusal>;
    /// The variable parameter `n` of the running method, taken by reference, given `value`.
    fn write_back(&mut self, n: usize, value: Data) -> Result<(), Refusal>;
    /// The class of full name `name` the request has, where it has one.
    fn class(&mut self, name: &str) -> Option<PageClass>;
    /// Why `value`, an argument of the call, is no callable the running code may call, in PHP's
    /// words; none where it is one.
    fn callable(&mut self, value: &Data) -> Result<Option<String>, Refusal>;
    /// The variable parameter `n` of the running method, taken by reference, kept by the
    /// method's object.
    fn keep_ref(&mut self, n: usize) -> Result<Kept, Refusal>;
    /// What the running method's object keeps at `k`, read.
    fn kept_get(&mut self, k: Kept) -> Result<Data, Refusal>;
    /// What the running method's object keeps at `k`, given `value`.
    fn kept_set(&mut self, k: Kept, value: Data) -> Result<(), Refusal>;
    /// What the running method's object keeps at `k`, let go.
    fn kept_drop(&mut self, k: Kept) -> Result<(), Refusal>;
    /// A new `InternalIterator` over the running method's object, standing on `first`.
    fn iterator(&mut self, first: Option<Data>) -> Result<Data, Refusal>;
    /// The next value of the object the running method's object keeps at `k`, by its class's
    /// [`Class::step`].
    fn step_kept(&mut self, k: Kept) -> Result<Option<Data>, Stop>;
    /// Object `o`, one the running call reaches, kept by the running method's object.
    fn keep_given(&mut self, o: crate::value::ObjRef) -> Result<Kept, Refusal>;
    /// The value of the property `name` of object `o`, or of the running method's own object
    /// where none, as the base's code reads it: an object it holds the call may give back.
    fn base_property(
        &mut self,
        o: Option<crate::value::ObjRef>,
        name: &str,
    ) -> Result<Data, Refusal>;
    /// The state object `o` holds, taken out for the base's call to run on, given back by
    /// [`Reach::base_return`].
    fn base_lend(&mut self, o: crate::value::ObjRef) -> Option<Box<dyn Any + Send>>;
    /// The state lent by [`Reach::base_lend`] given back to object `o`.
    fn base_return(&mut self, o: crate::value::ObjRef, state: Box<dyn Any + Send>);
    /// Whether argument `n` of the base's call running is an array an element was removed from.
    fn base_removed(&mut self, n: usize) -> bool;
    /// The places PHP holds argument `n`'s elements in, live or empty, where whp holds the same.
    fn base_places(&mut self, n: usize) -> Option<Vec<bool>>;
    /// What the base's call running drew from a page's engine, once the draw is done, taken.
    fn base_drawn(&mut self) -> Option<Result<crate::random::Drawn, crate::random::Failure>>;
    /// The `generate()` of engine `o`, a page's object, to be called once the base's call
    /// running has ended, for the draw `pending`, which goes on with each string it returns;
    /// once the draw is done, the call runs again and is given what it drew.
    fn base_generate(&mut self, o: crate::value::ObjRef, pending: crate::random::Pending);
    /// The object whose method or step runs, where one does.
    fn running(&self) -> Option<crate::value::ObjRef>;
    /// The object `w` names, where it is still the one its name reaches, as an object the call
    /// may give back.
    fn watched(&mut self, w: Watch) -> Option<Data>;
}

/// What a plugin's object keeps past the call that gave it: a page's variable, held by
/// reference ([`Call::keep_ref`]). It names its place on the object that keeps it, and only a
/// call of that object's methods reads, writes or lets go of it. It is a holder of the variable
/// as any other is: while the object keeps it, PHP's printers show the variable a reference, and
/// it is let go when the object goes, or by [`Call::let_go`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    pub(crate) object: u32,
    pub(crate) generation: u32,
    pub(crate) at: u32,
    /// The generation of its place: a name of a place let go never reaches what is kept there
    /// next.
    pub(crate) kept: u32,
}

/// A name of an object of the request's that holds nothing of it: the object goes when its last
/// holder goes, and the name then reaches nothing, never the object made next in its place
/// ([`Call::watched`]). An object made by [`Call::keeping`] is handed its own ([`Class::made`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Watch {
    pub(crate) index: u32,
    pub(crate) generation: u32,
}

/// A member of an object whose class answers for its members ([`Class::ANSWERS`]) as the page
/// reaches it: a property by its name, as `$o->name` gives it (`$o->{0}` as `"0"`), or an offset
/// by the key `$o[key]` gives, as the page wrote it: an int, a float, a string, a bool or null.
#[derive(Debug, Clone, Copy)]
pub enum Member<'a> {
    /// `$o->name`.
    Property(&'a [u8]),
    /// `$o[key]`.
    Offset(&'a Data),
}

/// What a page asks of a member of an object whose class answers for its members, beside its
/// value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Has {
    /// Whether `isset` finds it.
    Set,
    /// Whether `empty` finds it full: `empty`'s answer is its negation.
    Filled,
    /// Whether `property_exists` finds it, a property the class does not declare.
    Exists,
}

/// A change a page makes to a member of an object whose class answers for its members, which
/// PHP's own such classes throw for ([`Class::changed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// A property written, by `=`, a compound assignment, `++`, `--` or `??=`.
    WriteProperty,
    /// An offset written, by `=`, a compound assignment or `??=`.
    WriteOffset,
    /// `[]` appended to.
    Append,
    /// A property unset.
    UnsetProperty,
    /// An offset unset.
    UnsetOffset,
}

/// What a call meets reaching its request where it runs with none: a destructor run as its
/// request ends, or a request with no machine.
const UNREACHED: &str = "a plugin's call reaching its request where it has none to reach";

/// A class the request has, as a plugin's call asks after it ([`Call::class`]): a page's, one of
/// PHP's whp has, or a plugin's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageClass {
    /// Its full name, as PHP writes it.
    pub name: String,
    /// Whether it has a constructor, its own or inherited.
    pub constructor: bool,
    /// Whether PHP can make an object of it: a class, not abstract.
    pub instantiable: bool,
    /// Whether it is an abstract class.
    pub is_abstract: bool,
    /// Whether it is an interface.
    pub is_interface: bool,
    /// The full names of the classes it is, itself first and then each parent up, as PHP writes
    /// them.
    pub line: Vec<String>,
    /// Whether its constructor, where it has one, is public.
    pub public_constructor: bool,
}

impl PageClass {
    /// Whether it is `class`, by its full name without regard to case, or extends it.
    pub fn is(&self, class: &str) -> bool {
        let key = key_of(class);
        self.line.iter().any(|c| key_of(c) == key)
    }
}

/// The class a static method was called on, as `static` names it: its name as PHP writes it,
/// and, lowercased, the classes it is, itself first and then each parent up.
#[derive(Debug, Clone)]
pub(crate) struct Called {
    pub name: String,
    pub line: Vec<String>,
}

impl Call<'_> {
    /// In a static method, the class it was called on, by its full name as PHP writes it, as
    /// `static::class` gives it: `Db` for `Db::connect()` where `Db` extends the method's class,
    /// and the class passed on by `parent::` and `self::` in a static method that calls it.
    /// None in any other call.
    pub fn called(&self) -> Option<&str> {
        self.called.map(|c| c.name.as_str())
    }

    /// Whether the class a static method was called on is `class`, by its full name without
    /// regard to case, or extends it.
    pub fn called_is(&self, class: &str) -> bool {
        let key = key_of(class);
        self.called.is_some_and(|c| c.line.contains(&key))
    }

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

    fn reach(&mut self) -> Result<&mut dyn Reach, Stop> {
        match self.reach.as_deref_mut() {
            Some(r) => Ok(r),
            None => Err(Refusal::at(UNREACHED, 0).into()),
        }
    }

    /// The value of the static property `name` of the class of full name `class`, as
    /// `Class::$name` reads it from the class's own scope: a plugin's class or a page's.
    pub fn static_property(&mut self, class: &str, name: &str) -> Result<Data, Stop> {
        self.reach()?.static_get(class, name).map_err(Stop::from)
    }

    /// The static property `name` of the class of full name `class` given `value`, as
    /// `Class::$name = …` writes it from the class's own scope, of the property's type.
    pub fn set_static_property(
        &mut self,
        class: &str,
        name: &str,
        value: Data,
    ) -> Result<(), Stop> {
        self.reach()?
            .static_set(class, name, value)
            .map_err(Stop::from)
    }

    /// The variable the caller passed to parameter `n`, one the method takes by reference
    /// ([`Param::by_ref`]), given `value`, as PHP's own functions write one back: at once, where
    /// the variable is.
    pub fn write_back(&mut self, n: usize, value: Data) -> Result<(), Stop> {
        self.reach()?.write_back(n, value).map_err(Stop::from)
    }

    /// The class of full name `name` the request has: a class a page declared so far, one of
    /// PHP's whp has, or a plugin's; none where it has none, as `class_exists` finds it without
    /// loading.
    pub fn class(&mut self, name: &str) -> Option<PageClass> {
        self.reach.as_deref_mut()?.class(name)
    }

    /// Whether `value`, an argument the call was given, is a callable the running code may call
    /// ([`Data::call`]): none where it is, and where it is not, why, in PHP's words
    /// (`function "f" not found or invalid function name`, `no array or string given`).
    pub fn callable(&mut self, value: &Data) -> Result<Option<String>, Stop> {
        self.reach()?.callable(value).map_err(Stop::from)
    }

    /// The variable the caller passed to parameter `n`, one the method takes by reference
    /// ([`Param::by_ref`]), kept by the method's object past the call ([`Kept`]): a later call of
    /// the object's methods reads it ([`Call::kept`]) as the variable is then, and writes it
    /// ([`Call::set_kept`]) as an assignment to the variable does.
    pub fn keep_ref(&mut self, n: usize) -> Result<Kept, Stop> {
        self.reach()?.keep_ref(n).map_err(Stop::from)
    }

    /// The value of what the method's object keeps at `k`: the variable as it is now.
    pub fn kept(&mut self, k: Kept) -> Result<Data, Stop> {
        self.reach()?.kept_get(k).map_err(Stop::from)
    }

    /// What the method's object keeps at `k` given `value`, as an assignment to the variable
    /// gives it.
    pub fn set_kept(&mut self, k: Kept, value: Data) -> Result<(), Stop> {
        self.reach()?.kept_set(k, value).map_err(Stop::from)
    }

    /// What the method's object keeps at `k` let go, as PHP lets go of a variable a call no
    /// longer holds.
    pub fn let_go(&mut self, k: Kept) -> Result<(), Stop> {
        self.reach()?.kept_drop(k).map_err(Stop::from)
    }

    /// The object `d` is, one of the request's the call was passed or reaches ([`Data::Given`]),
    /// kept by the method's object past the call ([`Kept`]), as a property holds it: a later
    /// call of the object's methods reads it ([`Call::kept`]) as the same object. Anything other
    /// than an object is refused by name.
    pub fn keep(&mut self, d: &Data) -> Result<Kept, Stop> {
        let Data::Given(g) = d else {
            return Err(
                Refusal::at("a plugin's object keeping a value that is not an object", 0).into(),
            );
        };
        let o = g.obj;
        self.reach()?.keep_given(o).map_err(Stop::from)
    }

    /// PHP's `InternalIterator` over the method's object, a plugin's class that iterates
    /// ([`Class::ITERATES`]), as a built-in class's `getIterator` gives it: standing on `first`,
    /// the value it is made on (none where there is none), at key 0; each `next` gives the
    /// object's next value by [`Class::step`], at the next key. It holds the object while it
    /// lives, and cannot be rewound once it has moved.
    pub fn iterator(&mut self, first: Option<Data>) -> Result<Data, Stop> {
        self.reach()?.iterator(first).map_err(Stop::from)
    }

    /// Object `o`, a new object of a plugin's class the method gives back or steps to, made to
    /// keep the method's own object once it is made, until it goes, as PHP's own objects keep
    /// the one that made them (a `PDORow` keeps its statement): the method's object goes no
    /// sooner than it. Once made, it is handed its own name ([`Class::made`]), which holds
    /// nothing of it, for the method's object to find it again by ([`Call::watched`]).
    pub fn keeping(&mut self, o: Object) -> Result<Object, Stop> {
        let Some(owner) = self.reach()?.running() else {
            return Err(Refusal::at(
                "an object made to keep the method's own where no method runs",
                0,
            )
            .into());
        };
        Ok(Object {
            keeps: Some(owner),
            ..o
        })
    }

    /// The object `w` names, where it is still the one its name reached ([`Watch`]): the same
    /// object, which the call may give back. None once it has gone.
    pub fn watched(&mut self, w: Watch) -> Result<Option<Data>, Stop> {
        Ok(self.reach()?.watched(w))
    }

    /// The base's alone: the value of property `name` of object `of`, or of the method's own
    /// object where none.
    pub(crate) fn property(&mut self, of: Option<&Given>, name: &str) -> Result<Data, Stop> {
        let o = of.map(|g| g.obj);
        self.reach()?.base_property(o, name).map_err(Stop::from)
    }

    /// The base's alone: runs `f` on the state object `g` holds, none where it holds none.
    pub(crate) fn with_state<R>(
        &mut self,
        g: &Given,
        f: impl FnOnce(Option<&mut (dyn Any + Send)>) -> R,
    ) -> Result<R, Stop> {
        let reach = self.reach()?;
        match reach.base_lend(g.obj) {
            Some(mut state) => {
                let r = f(Some(&mut *state));
                reach.base_return(g.obj, state);
                Ok(r)
            }
            None => Ok(f(None)),
        }
    }

    /// The base's alone: whether argument `n` is an array an element was removed from.
    pub(crate) fn removed(&mut self, n: usize) -> Result<bool, Stop> {
        Ok(self.reach()?.base_removed(n))
    }

    /// The base's alone: what this call drew from a page's engine, once the draw is done, taken.
    pub(crate) fn drawn(
        &mut self,
    ) -> Result<Option<Result<crate::random::Drawn, crate::random::Failure>>, Stop> {
        Ok(self.reach()?.base_drawn())
    }

    /// The base's alone: the places PHP holds the elements of argument `n`, an array, in, each
    /// live or empty, in order; none where whp does not hold the same places.
    pub(crate) fn places(&mut self, n: usize) -> Result<Option<Vec<bool>>, Stop> {
        Ok(self.reach()?.base_places(n))
    }

    /// The base's alone: the `generate()` of the page's engine `g` called once this call has
    /// ended, for the draw `pending`, which goes on with each string it returns; once it is
    /// done, the call runs again from its start and is given what it drew.
    pub(crate) fn generate_next(
        &mut self,
        g: &Given,
        pending: crate::random::Pending,
    ) -> Result<(), Stop> {
        self.reach()?.base_generate(g.obj, pending);
        Ok(())
    }
}

/// The body of a plugin's function.
pub type Body = fn(&Args, &mut Call<'_>) -> Result<Answer, Stop>;

/// One of an extension's functions, or a static method of its class: its full name as PHP writes
/// it (a namespace's with it, as `Vendor\name`; a static method's own name alone), its
/// parameters, its return type, whether it is deprecated, and its body.
#[derive(Debug, Clone, Copy)]
pub struct Function {
    /// Its full name.
    pub name: &'static str,
    /// Its parameters, in order.
    pub params: &'static [Param],
    /// Its return type, where it declares one: part of a static method's signature, which a
    /// method declared again over it is checked against.
    pub returns: Option<ReturnType>,
    /// Whether PHP deprecates it.
    pub deprecated: Option<Deprecated>,
    /// Its body.
    pub run: Body,
}

impl Function {
    /// A function named `name` taking `params`, running `run`.
    pub const fn new(name: &'static str, params: &'static [Param], run: Body) -> Self {
        Function {
            name,
            params,
            returns: None,
            deprecated: None,
            run,
        }
    }

    /// The function with `returns` as its return type.
    pub const fn returns(self, returns: ReturnType) -> Self {
        Function {
            returns: Some(returns),
            ..self
        }
    }

    /// The function deprecated.
    pub const fn deprecated(self, deprecated: Deprecated) -> Self {
        Function {
            deprecated: Some(deprecated),
            ..self
        }
    }
}

/// One of an extension's constants, or a class's: its full name, as PHP writes it (a class's
/// constant by its own name alone), its value, and whether it is deprecated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constant {
    /// Its full name: a namespace's with it, as `Vendor\NAME`.
    pub name: &'static str,
    /// Its value.
    pub value: Scalar,
    /// Whether PHP deprecates it.
    pub deprecated: Option<Deprecated>,
}

impl Constant {
    /// A constant named `name` holding `value`.
    pub const fn new(name: &'static str, value: Scalar) -> Self {
        Constant {
            name,
            value,
            deprecated: None,
        }
    }

    /// The constant deprecated.
    pub const fn deprecated(self, deprecated: Deprecated) -> Self {
        Constant {
            deprecated: Some(deprecated),
            ..self
        }
    }
}

/// A public property of a plugin's class, as PHP declares one of its own classes': its name,
/// its type where it has one, whether it takes null, its default, and whether it is read-only.
/// A typed property with no default starts uninitialized, as PHP's do; an untyped one starts
/// null.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Property {
    /// Its name, without `$`.
    pub name: &'static str,
    /// Its type, none for an untyped property.
    pub ty: Option<Type>,
    /// Whether its type takes null.
    pub nullable: bool,
    /// Its default.
    pub default: Option<Scalar>,
    /// Whether it is `readonly`: set by the plugin ([`Object::with`]) and never by a page.
    pub readonly: bool,
}

impl Property {
    /// A property of type `ty`, not taking null, with no default.
    pub const fn new(name: &'static str, ty: Type) -> Self {
        Property {
            name,
            ty: Some(ty),
            nullable: false,
            default: None,
            readonly: false,
        }
    }

    /// An untyped property, null by default.
    pub const fn untyped(name: &'static str) -> Self {
        Property {
            name,
            ty: None,
            nullable: false,
            default: None,
            readonly: false,
        }
    }

    /// The property's type taking null too.
    pub const fn nullable(self) -> Self {
        Property {
            nullable: true,
            ..self
        }
    }

    /// The property with `default` as its default.
    pub const fn or(self, default: Scalar) -> Self {
        Property {
            default: Some(default),
            ..self
        }
    }

    /// The property `readonly`.
    pub const fn readonly(self) -> Self {
        Property {
            readonly: true,
            ..self
        }
    }
}

/// A method of a plugin's class `T`: its name, its parameters, its return type, whether it is
/// deprecated, and its body, given the object's state. Its parameters and its return type are its
/// signature, which a method a page's class declares again over it is checked against, as PHP
/// checks one declared over its own classes' methods.
pub struct Method<T> {
    /// Its name.
    pub name: &'static str,
    /// Its parameters, in order.
    pub params: &'static [Param],
    /// Its return type, where it declares one.
    pub returns: Option<ReturnType>,
    /// Whether PHP deprecates it.
    pub deprecated: Option<Deprecated>,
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
        Method {
            name,
            params,
            returns: None,
            deprecated: None,
            run,
        }
    }

    /// The method with `returns` as its return type.
    pub const fn returns(self, returns: ReturnType) -> Self {
        Method {
            returns: Some(returns),
            ..self
        }
    }

    /// The method deprecated.
    pub const fn deprecated(self, deprecated: Deprecated) -> Self {
        Method {
            deprecated: Some(deprecated),
            ..self
        }
    }
}

/// A class of a plugin's, as PHP's own classes are: its constants, its properties, its methods
/// and static methods, a parent and interfaces, its objects each holding a `Self` as their
/// state. The state is made by its constructor when a page writes `new` (or `parent::__construct`
/// in a class extending it), or given back by a call ([`Object::new`]), and freed when PHP frees
/// the object, after its destructor, at PHP's moments. PHP cannot clone its objects, nor those
/// of a class extending it.
///
/// A page's class may extend it, where the page is compiled for its host
/// ([`Host::compile_page`]), add methods of its own, and declare one of the plugin's methods
/// again, with a signature that fits the plugin's as PHP's rules of inheritance read it ([`Method`],
/// [`ReturnType`]); one that does not fit PHP rejects as it declares the class, and whp refuses.
pub trait Class: Sized + Send + 'static {
    /// Its full name as PHP writes it: a namespace's with it, as `Vendor\Name`.
    const NAME: &'static str;
    /// The class it extends, by its full name: one of PHP's throwables whp has, such as
    /// `RuntimeException`, or a class of a plugin compiled in before it or listed before it in
    /// its extension.
    const PARENT: Option<&'static str> = None;
    /// The interfaces it implements, of PHP's own that whp has: `IteratorAggregate`, `Iterator`,
    /// `Countable`, `ArrayAccess`, `Stringable`. Each of their methods is one of its
    /// [`Class::METHODS`] (`__toString` for `Stringable`), declared with PHP's return type.
    const INTERFACES: &'static [&'static str] = &[];
    /// Whether it is `final`.
    const FINAL: bool = false;
    /// Its constants, each named by its own name (`FETCH_ASSOC`), in the order PHP lists them.
    const CONSTANTS: &'static [Constant] = &[];
    /// Its properties, in the order PHP lists them, after those it inherits.
    const PROPERTIES: &'static [Property] = &[];
    /// Its static properties, in the order PHP lists them: public, none read-only, each held
    /// once for the class and those extending it that do not declare it again, as PHP holds a
    /// class's static properties for each request.
    const STATIC_PROPERTIES: &'static [Property] = &[];
    /// Whether it has a constructor of its own: one that makes the object's state
    /// ([`Class::construct`]). A class without one inherits its parent's, PHP's own
    /// throwables' among them, and its objects made by `new` hold no state.
    const CONSTRUCTS: bool = true;
    /// The parameters of its constructor.
    const CONSTRUCTOR: &'static [Param] = &[];
    /// Its methods, in the order PHP lists them, after its constructor.
    const METHODS: &'static [Method<Self>] = &[];
    /// Its static methods, after its methods, each called with no object.
    const STATIC_METHODS: &'static [Function] = &[];
    /// Whether it has a destructor, run as PHP runs `__destruct`.
    const DESTRUCTS: bool = false;

    /// The object's state, made of `new`'s arguments, where it constructs
    /// ([`Class::CONSTRUCTS`]).
    fn construct(_args: &Args, _call: &mut Call<'_>) -> Result<Self, Stop> {
        Err(Refusal::at(
            "a plugin's class with no constructor of its own constructed",
            0,
        )
        .into())
    }

    /// The object its constructor makes of `new`'s arguments, where it constructs: by default
    /// one holding the state [`Class::construct`] makes, its properties at their defaults. A
    /// constructor that also gives its properties their values ([`Object::with`]), read-only
    /// ones among them, as PHP's own constructors do, makes the object here.
    fn construct_object(args: &Args, call: &mut Call<'_>) -> Result<Object, Stop> {
        Self::construct(args, call).map(Object::new)
    }

    /// Whether its constructor waits: makes the object's state with a wait
    /// ([`Class::construct_waiting`]) rather than at once ([`Class::construct`]), as a connection
    /// is opened.
    const CONSTRUCT_WAITS: bool = false;

    /// The wait that makes the object's state, of `new`'s arguments, where its constructor waits
    /// ([`Class::CONSTRUCT_WAITS`]): its answer is an object of the class ([`Object::new`]), whose
    /// state the object being constructed takes, or a throwable the constructor throws.
    fn construct_waiting(_args: &Args, _call: &mut Call<'_>) -> Result<Later, Stop> {
        Err(Refusal::at("a plugin's class whose constructor waits with no wait", 0).into())
    }

    /// Its destructor, where it declares one: run once the object's last holder has gone, the
    /// state freed after it.
    fn destruct(&mut self, _call: &mut Call<'_>) -> Result<(), Stop> {
        Ok(())
    }

    /// What a method of the class meets on an object whose state its constructor never made:
    /// an object of a page's class extending it whose constructor did not call its parent's.
    /// `class` is the object's class, as PHP names it. Refused by name, unless the class says
    /// what PHP's own class throws there.
    fn uninitialized(class: &str) -> Stop {
        Refusal::at(
            format!(
                "a plugin's method called on an object of {class} its constructor did not make"
            ),
            0,
        )
        .into()
    }

    /// The state of its parent's class within this one, where its parent is a plugin's class:
    /// what a method the class inherits from its parent runs on.
    fn parent_state(&mut self) -> Option<&mut (dyn Any + Send)> {
        None
    }

    /// Whether it iterates as PHP's own classes do: an `IteratorAggregate` whose `getIterator`
    /// gives PHP's `InternalIterator` ([`Call::iterator`]), which steps it ([`Class::step`]).
    /// The host has `InternalIterator` where a class compiled in iterates.
    const ITERATES: bool = false;

    /// Its next value, as the `InternalIterator` over it moves on: none once it has no more.
    fn step(&mut self, _call: &mut Call<'_>) -> Result<Option<Data>, Stop> {
        Err(Refusal::at("a plugin's class stepped that does not iterate", 0).into())
    }

    /// Hands the object the place `k` at which it keeps an object one of its methods made for
    /// it to keep ([`Data::holding`], [`Throw::holding`]), once that object is made: a later
    /// call of its methods lets go of it ([`Call::let_go`]). An object that keeps nothing so
    /// lets the place go only when it goes.
    fn holds(&mut self, _k: Kept) {}

    /// Whether its constructor is a private one that makes nothing, as PHP's own classes whose
    /// objects only PHP's functions make have: whp's base alone declares one, and a plugin's
    /// host refuses it.
    const PRIVATE_CONSTRUCTOR: bool = false;

    /// Whether `clone` copies its objects, their state copied by [`Class::copy`]: whp's base
    /// alone declares one that clones, and a plugin's host refuses it.
    const CLONES: bool = false;

    /// The state of a copy `clone` makes of the object, where it clones ([`Class::CLONES`]), or
    /// the throwable PHP throws there.
    fn copy(&self) -> Result<Self, Stop> {
        Err(Refusal::at("a plugin's class cloned that does not clone", 0).into())
    }

    /// The state an object `new` made holds when one of its methods first runs, where the
    /// class has no constructor of its own ([`Class::CONSTRUCTS`]) and every object of it holds
    /// the same: none for a class whose objects hold none until made otherwise.
    fn unmade() -> Option<Self> {
        None
    }

    /// Hands an object [`Call::keeping`] made its own name, once it is made.
    fn made(&mut self, _w: Watch) {}

    /// What `new` of the class throws, where PHP makes its objects only by its own code and
    /// throws for `new` with no constructor a page sees (PDO's `PDORow`): the throwable's class,
    /// one of PHP's whp has or a plugin's throwable class, and its message. The object `new`
    /// makes goes once the throwable is made.
    const NEW_THROWS: Option<(&'static str, &'static str)> = None;

    /// Whether its objects answer the page's reads of their members themselves, as PHP's own
    /// classes that read their members their own way do (PDO's `PDORow`): `$o->name`, `$o[key]`,
    /// `isset`, `empty`, `??` and `property_exists` on them ask [`Class::answer`] and
    /// [`Class::has`], a write or an unset throws what [`Class::changed`] says, and `var_dump`
    /// and `print_r` show what [`Class::shown`] gives. Its declared properties hold nothing a
    /// page reads: such a class is final, and declares none but typed ones with no default,
    /// which `foreach`, `(array)`, `get_object_vars`, `var_export` and `json_encode` pass over
    /// as unset. A reference to one of its members, or a write through one, is refused by name.
    const ANSWERS: bool = false;

    /// The value of member `at`, where the class answers for its members.
    fn answer(&self, _at: Member<'_>) -> Result<Data, Stop> {
        Err(Refusal::at(
            "a member of a plugin's class read that does not answer for them",
            0,
        )
        .into())
    }

    /// What `isset`, `empty` or `property_exists` finds of member `at` ([`Has`]), where the class
    /// answers for its members.
    fn has(&self, _at: Member<'_>, _how: Has) -> Result<bool, Stop> {
        Err(Refusal::at(
            "a member of a plugin's class asked after that does not answer for them",
            0,
        )
        .into())
    }

    /// What `var_dump` and `print_r` show of an object of the class, where it answers for its
    /// members: its members by name, in order, a string key kept as a string.
    fn shown(&self) -> Result<Vec<(Key, Data)>, Stop> {
        Err(Refusal::at(
            "an object of a plugin's class printed that does not answer for its members",
            0,
        )
        .into())
    }

    /// What a page's change to a member of an object of the class meets, where it answers for
    /// its members: the throwable PHP throws.
    fn changed(_what: Change) -> Stop {
        Refusal::at(
            "a member of a plugin's class changed that answers for its members",
            0,
        )
        .into()
    }

    /// What PHP's memory holds for an object of the class as it stands, beside the object and
    /// its properties, in bytes, never less than PHP's own count of it: what `memory_limit` holds
    /// the request to counts it so. [`string_held`] gives what PHP holds for a string. Read each
    /// time one of the class's methods has run on the object; none where the class does not say,
    /// and whp counts 4,096 bytes.
    fn memory(&self) -> Option<u64> {
        None
    }
}

/// What PHP's memory holds for a string of `len` bytes, as a class counts what its object holds
/// ([`Class::memory`]).
pub fn string_held(len: usize) -> u64 {
    crate::block::memory::string(len)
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

/// What one extension adds to a class another declares, as PHP's `pdo_sqlite` adds its constants
/// and methods to `PDO`: made by [`Addition::to`], listed by the extension that adds them
/// ([`extension!`](crate::extension)'s `adds`).
///
/// - Its constants are the class's, after its own, in the order listed, and its subclasses
///   inherit them as they inherit its own; each may be deprecated ([`Constant::deprecated`]).
/// - Its methods answer a call through `->` on an object of the class, or of a class extending
///   it, where the object's class has no method of that name, and run on the class's state, as
///   the class's own methods do; each may be deprecated ([`Method::deprecated`]). As PHP's own
///   added methods are, they are not the class's: `method_exists` and `get_class_methods` do not
///   list them, a page's class declares a method of the same name freely, and a call through
///   `::` does not reach them.
pub struct Addition(Box<dyn Adds>);

impl Addition {
    /// The `constants` and `methods` added to class `T`, a class of an extension the host
    /// compiles in before the one adding them.
    pub fn to<T: Class>(constants: &'static [Constant], methods: &'static [Method<T>]) -> Self {
        Addition(Box::new(AddTo::<T> { constants, methods }))
    }
}

impl fmt::Debug for Addition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Addition({})", self.0.class())
    }
}

/// What an extension adds to a class, its state's type let go of, as whp keeps it.
trait Adds: Send + Sync {
    fn class(&self) -> &'static str;
    fn state(&self) -> TypeId;
    fn constants(&self) -> &'static [Constant];
    fn methods(&self) -> Vec<(&'static str, &'static [Param], Option<Deprecated>)>;
    fn call(
        &self,
        state: &mut (dyn Any + Send),
        method: usize,
        args: &Args,
        call: &mut Call<'_>,
    ) -> Result<Answer, Stop>;
}

struct AddTo<T: 'static> {
    constants: &'static [Constant],
    methods: &'static [Method<T>],
}

impl<T: Class> Adds for AddTo<T> {
    fn class(&self) -> &'static str {
        T::NAME
    }

    fn state(&self) -> TypeId {
        TypeId::of::<T>()
    }

    fn constants(&self) -> &'static [Constant] {
        self.constants
    }

    fn methods(&self) -> Vec<(&'static str, &'static [Param], Option<Deprecated>)> {
        self.methods
            .iter()
            .map(|m| (m.name, m.params, m.deprecated))
            .collect()
    }

    fn call(
        &self,
        state: &mut (dyn Any + Send),
        method: usize,
        args: &Args,
        call: &mut Call<'_>,
    ) -> Result<Answer, Stop> {
        let state = state.downcast_mut::<T>().expect("the class's own state");
        (self.methods[method].run)(state, args, call)
    }
}

/// A class with its state's type let go of, as whp keeps it.
trait Erased: Send + Sync {
    fn name(&self) -> &'static str;
    fn state(&self) -> TypeId;
    fn parent(&self) -> Option<&'static str>;
    fn interfaces(&self) -> &'static [&'static str];
    fn is_final(&self) -> bool;
    fn constants(&self) -> &'static [Constant];
    fn properties(&self) -> &'static [Property];
    fn static_properties(&self) -> &'static [Property];
    fn constructs(&self) -> bool;
    fn statics(&self) -> &'static [Function];
    fn uninitialized(&self, class: &str) -> Stop;
    fn parent_state<'a>(&self, state: &'a mut (dyn Any + Send))
    -> Option<&'a mut (dyn Any + Send)>;
    fn constructor(&self) -> &'static [Param];
    fn methods(&self) -> Vec<(&'static str, &'static [Param])>;
    /// Method `n`'s return type and whether it is deprecated.
    fn method_marks(&self, n: usize) -> (Option<ReturnType>, Option<Deprecated>);
    fn destructs(&self) -> bool;
    fn construct(&self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop>;
    fn call(
        &self,
        state: &mut (dyn Any + Send),
        method: usize,
        args: &Args,
        call: &mut Call<'_>,
    ) -> Result<Answer, Stop>;
    fn destruct(&self, state: &mut (dyn Any + Send), call: &mut Call<'_>) -> Result<(), Stop>;
    fn iterates(&self) -> bool;
    fn step(&self, state: &mut (dyn Any + Send), call: &mut Call<'_>)
    -> Result<Option<Data>, Stop>;
    fn holds(&self, state: &mut (dyn Any + Send), k: Kept);
    fn private_constructor(&self) -> bool;
    fn clones(&self) -> bool;
    fn copy(&self, state: &(dyn Any + Send)) -> Result<Box<dyn Any + Send>, Stop>;
    fn unmade(&self) -> Option<Box<dyn Any + Send>>;
    fn made(&self, state: &mut (dyn Any + Send), w: Watch);
    fn new_throws(&self) -> Option<(&'static str, &'static str)>;
    fn answers(&self) -> bool;
    fn answer(&self, state: &(dyn Any + Send), at: Member<'_>) -> Result<Data, Stop>;
    fn has(&self, state: &(dyn Any + Send), at: Member<'_>, how: Has) -> Result<bool, Stop>;
    fn shown(&self, state: &(dyn Any + Send)) -> Result<Vec<(Key, Data)>, Stop>;
    fn changed(&self, what: Change) -> Stop;
    fn memory(&self, state: &(dyn Any + Send)) -> Option<u64>;
}

struct Of<T>(PhantomData<fn() -> T>);

impl<T: Class> Erased for Of<T> {
    fn name(&self) -> &'static str {
        T::NAME
    }

    fn state(&self) -> TypeId {
        TypeId::of::<T>()
    }

    fn parent(&self) -> Option<&'static str> {
        T::PARENT
    }

    fn interfaces(&self) -> &'static [&'static str] {
        T::INTERFACES
    }

    fn is_final(&self) -> bool {
        T::FINAL
    }

    fn constants(&self) -> &'static [Constant] {
        T::CONSTANTS
    }

    fn properties(&self) -> &'static [Property] {
        T::PROPERTIES
    }

    fn static_properties(&self) -> &'static [Property] {
        T::STATIC_PROPERTIES
    }

    fn constructs(&self) -> bool {
        T::CONSTRUCTS
    }

    fn statics(&self) -> &'static [Function] {
        T::STATIC_METHODS
    }

    fn uninitialized(&self, class: &str) -> Stop {
        T::uninitialized(class)
    }

    fn parent_state<'a>(
        &self,
        state: &'a mut (dyn Any + Send),
    ) -> Option<&'a mut (dyn Any + Send)> {
        state.downcast_mut::<T>()?.parent_state()
    }

    fn constructor(&self) -> &'static [Param] {
        T::CONSTRUCTOR
    }

    fn methods(&self) -> Vec<(&'static str, &'static [Param])> {
        T::METHODS.iter().map(|m| (m.name, m.params)).collect()
    }

    fn method_marks(&self, n: usize) -> (Option<ReturnType>, Option<Deprecated>) {
        (T::METHODS[n].returns, T::METHODS[n].deprecated)
    }

    fn destructs(&self) -> bool {
        T::DESTRUCTS
    }

    fn construct(&self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        if T::CONSTRUCT_WAITS {
            return T::construct_waiting(args, call).map(Answer::Later);
        }
        T::construct_object(args, call).map(|o| Answer::Data(Data::Object(o)))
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

    fn iterates(&self) -> bool {
        T::ITERATES
    }

    fn step(
        &self,
        state: &mut (dyn Any + Send),
        call: &mut Call<'_>,
    ) -> Result<Option<Data>, Stop> {
        let state = state.downcast_mut::<T>().expect("an object's own state");
        state.step(call)
    }

    fn holds(&self, state: &mut (dyn Any + Send), k: Kept) {
        if let Some(state) = state.downcast_mut::<T>() {
            state.holds(k);
        }
    }

    fn private_constructor(&self) -> bool {
        T::PRIVATE_CONSTRUCTOR
    }

    fn clones(&self) -> bool {
        T::CLONES
    }

    fn copy(&self, state: &(dyn Any + Send)) -> Result<Box<dyn Any + Send>, Stop> {
        let state = state.downcast_ref::<T>().expect("an object's own state");
        state.copy().map(|s| Box::new(s) as Box<dyn Any + Send>)
    }

    fn unmade(&self) -> Option<Box<dyn Any + Send>> {
        T::unmade().map(|s| Box::new(s) as Box<dyn Any + Send>)
    }

    fn made(&self, state: &mut (dyn Any + Send), w: Watch) {
        if let Some(state) = state.downcast_mut::<T>() {
            state.made(w);
        }
    }

    fn new_throws(&self) -> Option<(&'static str, &'static str)> {
        T::NEW_THROWS
    }

    fn answers(&self) -> bool {
        T::ANSWERS
    }

    fn answer(&self, state: &(dyn Any + Send), at: Member<'_>) -> Result<Data, Stop> {
        let state = state.downcast_ref::<T>().expect("an object's own state");
        state.answer(at)
    }

    fn has(&self, state: &(dyn Any + Send), at: Member<'_>, how: Has) -> Result<bool, Stop> {
        let state = state.downcast_ref::<T>().expect("an object's own state");
        state.has(at, how)
    }

    fn shown(&self, state: &(dyn Any + Send)) -> Result<Vec<(Key, Data)>, Stop> {
        let state = state.downcast_ref::<T>().expect("an object's own state");
        state.shown()
    }

    fn changed(&self, what: Change) -> Stop {
        T::changed(what)
    }

    fn memory(&self, state: &(dyn Any + Send)) -> Option<u64> {
        state.downcast_ref::<T>().and_then(T::memory)
    }
}

/// PHP's `InternalIterator`, as whp writes it where a plugin's class iterates: what it stands
/// on is kept by the iterator's object (the object it steps, then the value it stands on), and
/// its state is its key, whether it stands on a value, and whether it has moved.
pub(crate) struct Internal {
    pub(crate) key: i64,
    pub(crate) valid: bool,
    pub(crate) moved: bool,
    pub(crate) over: Kept,
    pub(crate) current: Kept,
}

/// What the name whp gives PHP's `InternalIterator` is.
pub(crate) const INTERNAL: &str = "InternalIterator";

impl Internal {
    fn current(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        match self.valid {
            true => call.kept(self.current).map(Answer::Data),
            false => Ok(Data::Null.into()),
        }
    }

    fn key(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(match self.valid {
            true => Data::Int(self.key),
            false => Data::Null,
        }
        .into())
    }

    fn next(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        self.moved = true;
        if !self.valid {
            return Ok(Data::Null.into());
        }
        // The value it stood on goes before the next is made.
        call.set_kept(self.current, Data::Null)?;
        match call.reach()?.step_kept(self.over)? {
            Some(d) => {
                call.set_kept(self.current, d)?;
                self.key += 1;
            }
            None => self.valid = false,
        }
        Ok(Data::Null.into())
    }

    fn valid(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Bool(self.valid).into())
    }

    fn rewind(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        match self.moved {
            true => Err(Throw::new("Error", "Iterator does not support rewinding").into()),
            false => Ok(Data::Null.into()),
        }
    }
}

impl Class for Internal {
    const NAME: &'static str = INTERNAL;
    const INTERFACES: &'static [&'static str] = &["Iterator"];
    const FINAL: bool = true;
    const CONSTRUCTS: bool = false;
    const METHODS: &'static [Method<Self>] = &[
        Method::new("current", &[], Internal::current),
        Method::new("next", &[], Internal::next),
        Method::new("key", &[], Internal::key),
        Method::new("valid", &[], Internal::valid),
        Method::new("rewind", &[], Internal::rewind),
    ];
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
    /// What it adds to the classes of extensions compiled in before it.
    fn additions(&self) -> Vec<Addition> {
        Vec::new()
    }
}

/// Declares one extension: a unit struct implementing [`Extension`], with its name, its
/// version, the extensions it requires, its settings, its constants, its functions and its
/// classes, each list written in the order PHP lists it, and, where it has any, what it adds to
/// other extensions' classes (`adds: [`[`Addition::to`]`::<T>(…)]`).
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
        classes: [$($class:ty),* $(,)?]
        $(, adds: [$($addition:expr),* $(,)?])? $(,)?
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
            fn additions(&self) -> ::std::vec::Vec<$crate::plugin::Addition> {
                ::std::vec![$($($addition),*)?]
            }
        }
    };
}

/// An extension compiled in, with the values of its settings.
struct Installed {
    ext: Box<dyn Extension>,
    settings: Vec<(&'static str, Vec<u8>)>,
    /// Whether it is whp's base, which no page learns of as an extension.
    base: bool,
}

/// How an extension is compiled into a host: a plugin; whp's base, its classes on the base's
/// one page; or whp's base as that page is written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Adding {
    Plugin,
    Base,
    BaseWritten,
}

/// A plugin's class compiled in: its extension, its class, its place on the host's page of
/// plugin classes, and its methods and static methods by lowercased name.
pub(crate) struct PluginClass {
    pub ext: usize,
    decl: ClassDecl,
    /// Its place on its page: the base's page where `base`, the host's own otherwise.
    at: usize,
    base: bool,
    methods: HashMap<Box<[u8]>, usize>,
    statics: HashMap<Box<[u8]>, usize>,
    /// The constants other extensions add to it, in the order they were compiled in.
    added_consts: Vec<&'static Constant>,
    /// The methods other extensions add to it, by lowercased name: the addition, and its place
    /// among the addition's methods.
    added: HashMap<Box<[u8]>, (u32, u32)>,
}

/// What an extension compiled in adds to a class: the class, the extension, and the addition.
struct Added {
    class: u32,
    ext: usize,
    adds: Addition,
}

impl PluginClass {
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
    /// Class `class`'s static method `method`.
    Static { class: u32, method: u32 },
    /// Class `class`'s destructor.
    Destruct { class: u32 },
    /// Method `method` of addition `addition`, added to a class by another extension.
    Added { addition: u32, method: u32 },
}

/// The extensions a host compiles in, in the order it adds them: what each request it gives
/// them to ([`crate::Request::plugins`]) can call, and the pages compiled for it
/// ([`Host::compile_page`]) can extend.
pub struct Host {
    extensions: Vec<Installed>,
    functions: Vec<(usize, &'static Function)>,
    by_name: HashMap<Box<[u8]>, u32>,
    classes: Vec<PluginClass>,
    class_keys: HashMap<Box<[u8]>, u32>,
    added: Vec<Added>,
    /// The notice PHP prints reading each deprecated constant compiled in that is not a class's,
    /// by its key.
    deprecated_constants: HashMap<Box<[u8]>, String>,
    /// The page whp wrote for every plugin class compiled in, in the host's order, the base's
    /// classes apart: those are on the base's one page, which every host shares.
    page: Option<&'static Page>,
    /// How many of its classes are the base's: its first.
    base: usize,
    /// Whether any class compiled in answers for its members.
    answers: bool,
}

impl Default for Host {
    fn default() -> Self {
        Host::new()
    }
}

impl fmt::Debug for Host {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(
                self.extensions
                    .iter()
                    .filter(|e| !e.base)
                    .map(|e| e.ext.name()),
            )
            .finish()
    }
}

/// The page whp writes once for the base's classes, which every host shares.
static BASE_PAGE: std::sync::LazyLock<&'static Page> = std::sync::LazyLock::new(|| {
    Host::bare()
        .add(crate::base::Base, Adding::BaseWritten)
        .page
        .expect("the base's page")
});

/// The host of a request given no plugins: whp's base alone.
static BASE_HOST: std::sync::LazyLock<Host> = std::sync::LazyLock::new(Host::new);

/// The page of the base's classes.
fn base_page() -> &'static Page {
    *BASE_PAGE
}

/// The host a request given no plugins has: whp's base alone.
pub(crate) fn base_host() -> &'static Host {
    &BASE_HOST
}

/// Whether `class` is one of the base's.
pub(crate) fn is_base(class: &Compiled) -> bool {
    base_page().classes.iter().any(|c| std::ptr::eq(c, class))
}

/// The base's class the lowercased full name `key` names, as every request runs it.
pub(crate) fn base_class(key: &[u8]) -> Option<&'static Compiled> {
    base_page().classes.iter().find(|c| *c.key == *key)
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

/// Whether `name` is one PHP takes as a plain name: letters, digits and `_`, not led by a digit.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && !name.as_bytes()[0].is_ascii_digit()
}

/// A value as PHP source writes it.
fn literal(v: Scalar) -> String {
    match v {
        Scalar::Null => "null".into(),
        Scalar::Bool(b) => b.to_string(),
        Scalar::Int(i64::MIN) => "\\PHP_INT_MIN".into(),
        Scalar::Int(i) => i.to_string(),
        Scalar::Float(x) if x.is_nan() => "\\NAN".into(),
        Scalar::Float(x) if x.is_infinite() => if x > 0.0 { "\\INF" } else { "-\\INF" }.into(),
        Scalar::Float(x) => format!("{x:?}"),
        Scalar::Str(s) => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        Scalar::EmptyArray => "[]".into(),
    }
}

/// A type as PHP source writes it.
fn type_text(ty: Type, nullable: bool) -> String {
    ty.text(nullable)
}

/// The methods of PHP's interfaces a class implementing `interfaces` has, with those the
/// interfaces extend.
fn interface_methods(interfaces: &[&str]) -> Vec<&'static crate::interfaces::OwnMethod> {
    let mut out = Vec::new();
    let mut keys: Vec<Vec<u8>> = interfaces.iter().map(|i| key_of(i).into_bytes()).collect();
    let mut n = 0;
    while n < keys.len() {
        if let Some(o) = crate::interfaces::own(&keys[n]) {
            out.extend(o.methods.iter());
            keys.extend(o.extends.iter().map(|k| k.to_vec()));
        }
        n += 1;
    }
    out
}

/// The interfaces a plugin's class implements: those it names, and `Stringable` where it has
/// `__toString`, as PHP gives a class.
fn implemented(d: &dyn Erased) -> Vec<&'static str> {
    let mut out = d.interfaces().to_vec();
    if d.methods()
        .iter()
        .any(|(m, _)| m.eq_ignore_ascii_case("__tostring"))
    {
        out.push("Stringable");
    }
    out
}

/// A full class or function name as whp finds it: without a leading `\`, lowercased.
fn key_of(name: &str) -> String {
    name.trim_start_matches('\\').to_ascii_lowercase()
}

/// A full class name's namespace and its own name.
fn split_name(name: &str) -> (&str, &str) {
    let name = name.trim_start_matches('\\');
    match name.rfind('\\') {
        Some(i) => (&name[..i], &name[i + 1..]),
        None => ("", name),
    }
}

/// The return type a method of PHP's interfaces declares, as PHP source writes it.
fn own_return(r: Returns) -> &'static str {
    match r {
        Returns::Mixed => "mixed",
        Returns::Void => "void",
        Returns::Bool => "bool",
        Returns::Int => "int",
        Returns::Str => "string",
        _ => "\\Iterator",
    }
}

/// Whether `text` is one whp writes as a return type: names, `|`, `&`, `?`, parentheses and
/// spaces, and something.
fn type_written(text: &str) -> bool {
    !text.trim().is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_\\|&?() ".contains(&b))
}

/// A plugin's parameters as PHP source declares them.
fn params_text(params: &[Param]) -> String {
    let list: Vec<String> = params
        .iter()
        .map(|p| {
            let default = p
                .default
                .map(|v| format!(" = {}", literal(v)))
                .unwrap_or_default();
            let by_ref = if p.by_ref { "&" } else { "" };
            let variadic = if p.variadic { "..." } else { "" };
            let ty = type_text(p.ty, p.nullable);
            format!("{ty} {by_ref}{variadic}${}{default}", p.name)
        })
        .collect();
    list.join(", ")
}

/// The name of the class whp writes, on the page of signatures, for plugin class `n`.
fn signature_class(n: usize) -> String {
    format!("{SIGNATURES}{n}")
}

/// What the classes on the page of signatures are named, each followed by its plugin class's
/// place.
const SIGNATURES: &str = "__whp_signature_";

/// The PHP whp writes for plugin class `c`, the `n`th, on the page of signatures: an abstract
/// class in its namespace, each of its methods and static methods declared with the signature its
/// plugin gives it, a method of PHP's interfaces with no return type given taking the
/// interface's, tentative. With each method's tentativeness, in its order.
fn signature_source(c: &PluginClass, n: usize) -> (String, Vec<(String, bool, bool)>) {
    let d = &c.decl.0;
    let (space, _) = split_name(d.name());
    let mut s = format!(
        "namespace {space} {{\nabstract class {} {{\n",
        signature_class(n)
    );
    let mut marks = Vec::new();
    let theirs = interface_methods(&implemented(&**d));
    for (i, (m, params)) in d.methods().into_iter().enumerate() {
        let key = m.to_ascii_lowercase();
        let (returns, _) = d.method_marks(i);
        let own = theirs.iter().find(|o| *o.key == *key.as_bytes());
        let (ret, tentative) = match (returns, own) {
            (Some(r), _) => (Some(r.text), r.tentative),
            (None, Some(_)) if key == "__tostring" => (Some("string"), false),
            (None, Some(o)) => (Some(own_return(o.returns)), true),
            (None, None) => (None, false),
        };
        let ret = ret.map(|r| format!(": {r}")).unwrap_or_default();
        s.push_str(&format!(
            "    abstract public function {m}({}){ret};\n",
            params_text(params)
        ));
        marks.push((key, false, tentative));
    }
    for f in d.statics() {
        let ret = f
            .returns
            .map(|r| format!(": {}", r.text))
            .unwrap_or_default();
        s.push_str(&format!(
            "    abstract public static function {}({}){ret};\n",
            f.name,
            params_text(f.params)
        ));
        marks.push((
            f.name.to_ascii_lowercase(),
            true,
            f.returns.is_some_and(|r| r.tentative),
        ));
    }
    s.push_str("}\n}\n");
    (s, marks)
}

/// The PHP whp writes for a plugin's class, in a block of its namespace: its constants (those
/// other extensions add after its own) and properties as declared, and each method a public one
/// that hands its arguments to the class's Rust method, those of PHP's interfaces declared with
/// PHP's return types.
fn class_source(c: &PluginClass) -> String {
    let d = &c.decl.0;
    let (space, short) = split_name(d.name());
    let mut s = format!("namespace {space} {{\n");
    if d.is_final() {
        s.push_str("final ");
    }
    s.push_str(&format!("class {short}"));
    if let Some(p) = d.parent() {
        s.push_str(&format!(" extends \\{}", p.trim_start_matches('\\')));
    }
    if !d.interfaces().is_empty() {
        let list: Vec<String> = d
            .interfaces()
            .iter()
            .map(|i| format!("\\{}", i.trim_start_matches('\\')))
            .collect();
        s.push_str(&format!(" implements {}", list.join(", ")));
    }
    s.push_str(" {\n");
    for k in d.constants().iter().chain(c.added_consts.iter().copied()) {
        s.push_str(&format!("    const {} = {};\n", k.name, literal(k.value)));
    }
    for (p, kind) in d
        .properties()
        .iter()
        .map(|p| (p, ""))
        .chain(d.static_properties().iter().map(|p| (p, "static ")))
    {
        let readonly = if p.readonly { "readonly " } else { "" };
        let ty =
            p.ty.map(|t| format!("{} ", type_text(t, p.nullable)))
                .unwrap_or_default();
        let default = p
            .default
            .map(|v| format!(" = {}", literal(v)))
            .unwrap_or_default();
        s.push_str(&format!(
            "    public {kind}{readonly}{ty}${}{default};\n",
            p.name
        ));
    }
    if d.constructs() {
        s.push_str("    public function __construct(...$args) { \\__whp_plugin(...$args); }\n");
    } else if d.name() == INTERNAL || d.private_constructor() {
        // PHP's own, whose objects only PHP's own code makes.
        s.push_str("    private function __construct() {}\n");
    }
    let theirs = interface_methods(&implemented(&**d));
    for (i, (m, params)) in d.methods().into_iter().enumerate() {
        let key = m.to_ascii_lowercase();
        // A magic method of the base's, written with as many parameters as PHP checks it by,
        // its arguments handed on whole, so its own declaration reads them.
        if key.starts_with("__") && key != "__tostring" {
            let (returns, _) = d.method_marks(i);
            let ret = returns.map(|r| format!(": {}", r.text)).unwrap_or_default();
            let give = if returns.is_some_and(|r| r.text == "void") {
                ""
            } else {
                "return "
            };
            let (taken, passed) = match params.len() {
                0 => ("", ""),
                _ => ("...$args", "...$args"),
            };
            s.push_str(&format!(
                "    public function {m}({taken}){ret} {{ {give}\\__whp_plugin({passed}); }}\n"
            ));
            continue;
        }
        let Some(own) = theirs.iter().find(|o| *o.key == *key.as_bytes()) else {
            // A method taking a parameter by reference names each of its parameters, so the
            // variable the caller passes is bound to it; the call hands on as many as were given.
            if params.iter().any(|p| p.by_ref) {
                let mut taken = Vec::new();
                let mut passed = Vec::new();
                for p in params {
                    match (p.variadic, p.by_ref) {
                        (true, _) => {
                            taken.push(format!("...${}", p.name));
                            passed.push(format!("...${}", p.name));
                        }
                        (false, by_ref) => {
                            let amp = if by_ref { "&" } else { "" };
                            taken.push(format!("{amp}${} = null", p.name));
                            passed.push(format!("${}", p.name));
                        }
                    }
                }
                s.push_str(&format!(
                    "    public function {m}({}) {{ return \\__whp_plugin({}); }}\n",
                    taken.join(", "),
                    passed.join(", ")
                ));
                continue;
            }
            s.push_str(&format!(
                "    public function {m}(...$args) {{ return \\__whp_plugin(...$args); }}\n"
            ));
            continue;
        };
        let ret = own_return(own.returns);
        let give = if own.returns == Returns::Void {
            ""
        } else {
            "return "
        };
        if own.params == 0 && key != "__tostring" {
            s.push_str(&format!(
                "    public function {m}(...$args): {ret} {{ {give}\\__whp_plugin(...$args); }}\n"
            ));
            continue;
        }
        let names: Vec<String> = params.iter().map(|p| format!("${}", p.name)).collect();
        let typed: Vec<String> = names.iter().map(|n| format!("mixed {n}")).collect();
        s.push_str(&format!(
            "    public function {m}({}): {ret} {{ {give}\\__whp_plugin({}); }}\n",
            typed.join(", "),
            names.join(", ")
        ));
    }
    for f in d.statics() {
        s.push_str(&format!(
            "    public static function {}(...$args) {{ return \\__whp_plugin(...$args); }}\n",
            f.name
        ));
    }
    if d.destructs() {
        s.push_str("    public function __destruct() { \\__whp_plugin(); }\n");
    }
    s.push_str("}\n}\n");
    s
}

/// The magic methods whp's base may declare, by lowercased name, which a plugin's class may not.
const BASE_MAGIC: [&str; 4] = ["__debuginfo", "__serialize", "__unserialize", "__clone"];

/// Whether class `decl`, to be compiled in after the classes `before` (by lowercased name) and
/// beside `beside`, those of its own extension listed before it, is one whp writes: why not where
/// it is not. Where `base`, it is one of whp's base's, which may declare what a plugin's may not:
/// a private constructor, state that clones, and PHP's magic methods of [`BASE_MAGIC`].
fn check_class(decl: &ClassDecl, before: &dyn Fn(&str) -> bool, base: bool) -> Result<(), String> {
    let d = &decl.0;
    let name = d.name();
    if !base && (d.private_constructor() || d.clones()) {
        return Err(format!(
            "its class {name} has a private constructor or clones its state, which only whp's \
             base declares"
        ));
    }
    if d.private_constructor() && d.constructs() {
        return Err(format!(
            "its class {name} has a private constructor and one of its own"
        ));
    }
    if d.new_throws().is_some() && (d.constructs() || d.private_constructor()) {
        return Err(format!(
            "its class {name} throws for new and has a constructor"
        ));
    }
    if d.answers()
        && (!d.is_final()
            || d.iterates()
            || !d.interfaces().is_empty()
            || d.properties()
                .iter()
                .any(|p| p.ty.is_none() || p.default.is_some()))
    {
        return Err(format!(
            "its class {name} answers for its members and is not final, iterates, implements an \
             interface, or declares a property that is untyped or has a default"
        ));
    }
    if let Some(p) = d.parent() {
        let k = key_of(p);
        if crate::throwables::class(k.as_bytes()).is_none() && !before(&k) {
            return Err(format!(
                "its class {name} extends {p}, which is neither one of PHP's throwables whp has \
                 nor a plugin's class compiled in before it"
            ));
        }
    }
    let theirs = interface_methods(&implemented(&**d));
    for i in d.interfaces() {
        if crate::interfaces::own(key_of(i).as_bytes()).is_none() {
            return Err(format!(
                "its class {name} implements {i}, which is not one of PHP's interfaces whp has"
            ));
        }
    }
    let mut names: Vec<String> = Vec::new();
    for c in d.constants() {
        if !plain(c.name) || c.name.eq_ignore_ascii_case("class") || names.contains(&c.name.into())
        {
            return Err(format!(
                "its constant {name}::{} is not a name it may take",
                c.name
            ));
        }
        names.push(c.name.into());
    }
    names.clear();
    for p in d.properties() {
        if !plain(p.name) || names.contains(&p.name.into()) || (p.readonly && p.ty.is_none()) {
            return Err(format!(
                "its property {name}::${} is not one whp declares",
                p.name
            ));
        }
        if p.readonly && p.default.is_some() {
            return Err(format!(
                "its read-only property {name}::${} has a default",
                p.name
            ));
        }
        names.push(p.name.into());
    }
    for p in d.static_properties() {
        if !plain(p.name) || names.contains(&p.name.into()) || p.readonly {
            return Err(format!(
                "its static property {name}::${} is not one whp declares",
                p.name
            ));
        }
        names.push(p.name.into());
    }
    if !d.constructs() && !d.constructor().is_empty() {
        return Err(format!(
            "its class {name} takes constructor parameters with no constructor"
        ));
    }
    check_params(name, d.constructor(), false)?;
    let mut keys: Vec<String> = Vec::new();
    for (m, params) in d.methods() {
        let k = m.to_ascii_lowercase();
        let magic = k.starts_with("__") && k != "__tostring";
        if !plain(m) || (magic && !(base && BASE_MAGIC.contains(&k.as_str()))) || keys.contains(&k)
        {
            return Err(format!(
                "its method {name}::{m}() is not a name it may take"
            ));
        }
        if let Some(own) = theirs.iter().find(|o| *o.key == *k.as_bytes())
            && (own.params > 0 || k == "__tostring")
            && params.len() != own.params
        {
            return Err(format!(
                "its method {name}::{m}() does not take the {} parameters PHP's interface gives it",
                own.params
            ));
        }
        check_params(m, params, true)?;
        if let (Some(r), _) = d.method_marks(keys.len())
            && !type_written(r.text)
        {
            return Err(format!(
                "its method {name}::{m}() returns {}, not a type whp writes",
                r.text
            ));
        }
        keys.push(k);
    }
    for f in d.statics() {
        let k = f.name.to_ascii_lowercase();
        if !plain(f.name) || k.starts_with("__") || keys.contains(&k) {
            return Err(format!(
                "its static method {name}::{}() is not a name it may take",
                f.name
            ));
        }
        check_params(f.name, f.params, false)?;
        if let Some(r) = f.returns
            && !type_written(r.text)
        {
            return Err(format!(
                "its static method {name}::{}() returns {}, not a type whp writes",
                f.name, r.text
            ));
        }
        keys.push(k);
    }
    Ok(())
}

impl Host {
    /// A host with no plugin compiled in: whp's base alone, PHP's own classes that hold state of
    /// whp's own, which every host has.
    pub fn new() -> Self {
        Host::bare().add(crate::base::Base, Adding::Base)
    }

    /// A host with nothing compiled in, not even the base.
    fn bare() -> Self {
        Host {
            extensions: Vec::new(),
            functions: Vec::new(),
            by_name: HashMap::new(),
            classes: Vec::new(),
            class_keys: HashMap::new(),
            added: Vec::new(),
            deprecated_constants: HashMap::new(),
            page: None,
            base: 0,
            answers: false,
        }
    }

    /// Compiles one page for this host, as [`crate::compile_page`] does: a class of the page may
    /// extend a plugin's class. A host's store compiles its pages so, once every extension is
    /// compiled in.
    pub fn compile_page(&self, path: &[u8], source: &[u8]) -> Result<Page, Refusal> {
        self.compile_page_with(path, source, crate::compile::Options::PHP)
    }

    /// Compiles one page for this host as [`Host::compile_page`] does, under the settings
    /// `options` holds, as [`crate::compile_page_with`] does.
    pub fn compile_page_with(
        &self,
        path: &[u8],
        source: &[u8],
        options: crate::compile::Options,
    ) -> Result<Page, Refusal> {
        match self.page {
            Some(host) => crate::compile::compile_for(path, source, host, options),
            None => crate::compile::compile_page_with(path, source, options),
        }
    }

    /// The host with `extension` compiled in, after those it has.
    ///
    /// # Panics
    ///
    /// Where the extension cannot be compiled in, naming why: its name is taken, it requires an
    /// extension the host does not have, or one of its functions, classes, constants or
    /// settings takes a name whp or another extension has. A host stops at its start.
    pub fn with(self, extension: impl Extension) -> Self {
        self.add(extension, Adding::Plugin)
    }

    /// The host with `extension` compiled in, after those it has, as `how` says.
    fn add(mut self, extension: impl Extension, how: Adding) -> Self {
        let base = how != Adding::Plugin;
        let ext = extension.name();
        let stop =
            |why: String| -> ! { panic!("the extension {ext} cannot be compiled in: {why}") };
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
            check_params(f.name, f.params, false).unwrap_or_else(|w| stop(w));
            if let Some(r) = f.returns
                && !type_written(r.text)
            {
                stop(format!(
                    "its function {}() returns {}, not a type whp writes",
                    f.name, r.text
                ));
            }
            self.by_name
                .insert(key.into_bytes().into(), self.functions.len() as u32);
            self.functions.push((n, f));
        }
        let first_class = self.classes.len();
        for decl in extension.classes() {
            let name = decl.0.name();
            let key = key_of(name);
            if whp_class(key.as_bytes()) || self.class_keys.contains_key(key.as_bytes()) {
                stop(format!("its class {name} {TAKEN}"));
            }
            if !base && crate::extensions::base_class(key.as_bytes()) {
                stop(format!(
                    "its class {name} is one of PHP's own, which only whp's base declares"
                ));
            }
            let before = |k: &str| self.class_keys.contains_key(k.as_bytes());
            check_class(&decl, &before, base).unwrap_or_else(|w| stop(w));
            let methods = decl
                .0
                .methods()
                .into_iter()
                .enumerate()
                .map(|(i, (m, _))| (m.to_ascii_lowercase().into_bytes().into_boxed_slice(), i))
                .collect();
            let statics = decl
                .0
                .statics()
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    (
                        f.name.to_ascii_lowercase().into_bytes().into_boxed_slice(),
                        i,
                    )
                })
                .collect();
            self.class_keys
                .insert(key.into_bytes().into(), self.classes.len() as u32);
            self.classes.push(PluginClass {
                ext: n,
                decl,
                at: self.classes.len() - self.base,
                base: how == Adding::Base,
                methods,
                statics,
                added_consts: Vec::new(),
                added: HashMap::new(),
            });
        }
        if how == Adding::Base {
            self.base = self.classes.len();
        }
        // PHP's `InternalIterator`, which the classes that iterate give, written once, with the
        // first extension that has one.
        let iterates = self.classes[first_class..]
            .iter()
            .any(|c| c.decl.0.iterates());
        let internal = key_of(INTERNAL);
        if iterates && !self.class_keys.contains_key(internal.as_bytes()) {
            let decl = ClassDecl::of::<Internal>();
            let methods = decl
                .0
                .methods()
                .into_iter()
                .enumerate()
                .map(|(i, (m, _))| (m.to_ascii_lowercase().into_bytes().into_boxed_slice(), i))
                .collect();
            self.class_keys
                .insert(internal.into_bytes().into(), self.classes.len() as u32);
            self.classes.push(PluginClass {
                ext: n,
                decl,
                at: self.classes.len() - self.base,
                base: false,
                methods,
                statics: HashMap::new(),
                added_consts: Vec::new(),
                added: HashMap::new(),
            });
        }
        let additions = extension.additions();
        let adds_any = !additions.is_empty();
        for adds in additions {
            let target = adds.0.class();
            let Some(&ci) = self.class_keys.get(key_of(target).as_bytes()) else {
                stop(format!(
                    "it adds to the class {target}, which no extension compiled in has"
                ));
            };
            let class = &mut self.classes[ci as usize];
            if state_type(class) != adds.0.state() {
                stop(format!(
                    "it adds to the class {target} as a class of another state"
                ));
            }
            let mut names: Vec<&str> = class.decl.0.constants().iter().map(|k| k.name).collect();
            names.extend(class.added_consts.iter().map(|k| k.name));
            for k in adds.0.constants() {
                if !plain(k.name) || k.name.eq_ignore_ascii_case("class") || names.contains(&k.name)
                {
                    stop(format!(
                        "the constant it adds, {target}::{}, is not a name it may take",
                        k.name
                    ));
                }
                names.push(k.name);
            }
            class.added_consts.extend(adds.0.constants().iter());
            for (i, (m, params, _)) in adds.0.methods().into_iter().enumerate() {
                let k = m.to_ascii_lowercase();
                let key: Box<[u8]> = k.as_bytes().into();
                let own = class.methods.contains_key(&key) || class.statics.contains_key(&key);
                if !plain(m) || k.starts_with("__") || own || class.added.contains_key(&key) {
                    stop(format!(
                        "the method it adds, {target}::{m}(), is not a name it may take"
                    ));
                }
                check_params(m, params, false).unwrap_or_else(|w| stop(w));
                class.added.insert(key, (self.added.len() as u32, i as u32));
            }
            self.added.push(Added {
                class: ci,
                ext: n,
                adds,
            });
        }
        // Every plugin class compiled in is written on one page, so a class may extend one listed
        // before it, of its own extension or of another; the base's are on the base's page.
        if how != Adding::Base && (self.classes.len() > first_class || adds_any) {
            let mut source = String::from("<?php\n");
            for c in self.classes.iter().filter(|c| !c.base) {
                source.push_str(&class_source(c));
            }
            let path: &[u8] = match how {
                Adding::BaseWritten => b"[base]",
                _ => b"[plugins]",
            };
            let mut page = crate::compile::compile_host(path, source.as_bytes())
                .unwrap_or_else(|r| stop(format!("its classes: {r}")));
            for c in &self.classes[first_class..] {
                let compiled = &page.classes[c.at];
                if *compiled.key != *key_of(c.name()).as_bytes() {
                    stop(format!(
                        "its class {} was not written as declared",
                        c.name()
                    ));
                }
                if compiled.kin.rejected.is_some() {
                    stop(format!("its class {} is one PHP rejects", c.name()));
                }
            }
            for c in self.classes.iter().filter(|c| !c.base) {
                page.classes[c.at].kin.answers = c.decl.0.answers();
            }
            self.answers = self.classes.iter().any(|c| c.decl.0.answers());
            self.sign(&mut page).unwrap_or_else(|w| stop(w));
            self.page = Some(Box::leak(Box::new(page)));
        }
        let mut seen: Vec<String> = Vec::new();
        for c in extension.constants() {
            let key = String::from_utf8_lossy(&crate::compile::const_key(
                c.name.trim_start_matches('\\').as_bytes(),
            ))
            .into_owned();
            let php =
                !key.contains('\\') && builtins::php_defines(key.as_bytes(), false).unwrap_or(true);
            let other = self
                .extensions
                .iter()
                .flat_map(|e| e.ext.constants())
                .any(|o| o.name.trim_start_matches('\\') == c.name.trim_start_matches('\\'));
            if c.value == Scalar::EmptyArray {
                stop(format!(
                    "its constant {} is an array, which only a class constant may be",
                    c.name
                ));
            }
            if php || other || seen.contains(&key) {
                stop(format!("its constant {} {TAKEN}", c.name));
            }
            if let Some(d) = c.deprecated {
                let said = d.notice(&format!("Constant {}", c.name.trim_start_matches('\\')));
                self.deprecated_constants
                    .insert(key.as_bytes().into(), said);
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
                stop(format!(
                    "its setting {} takes a name a plugin compiled in has",
                    s.name
                ));
            }
            settings.push((s.name, s.default.as_bytes().to_vec()));
        }
        self.extensions.push(Installed {
            ext: Box::new(extension),
            settings,
            base,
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

    /// The page of plugin classes `page` given what PHP checks of its classes beside what it
    /// runs: each method's signature, as its plugin declares it, written and compiled on a page of
    /// its own, and each deprecated constant's notice.
    fn sign(&self, page: &mut Page) -> Result<(), String> {
        let mut source = String::from("<?php\n");
        let mut marks = Vec::new();
        for (n, c) in self.classes.iter().filter(|c| !c.base).enumerate() {
            let (s, m) = signature_source(c, n);
            source.push_str(&s);
            marks.push(m);
        }
        let signed = crate::compile::compile_host(b"[signatures]", source.as_bytes())
            .map_err(|r| format!("its methods' signatures: {r}"))?;
        let signed: &'static Page = Box::leak(Box::new(signed));
        for (n, c) in self.classes.iter().filter(|c| !c.base).enumerate() {
            let sig = &signed.classes[n];
            if !sig.key.ends_with(signature_class(n).as_bytes()) {
                return Err(format!(
                    "the signatures of {} were not written as declared",
                    c.name()
                ));
            }
            let compiled = &mut page.classes[c.at];
            for (key, is_static, tentative) in &marks[n] {
                let s = sig.methods.iter().find(|f| *f.key == *key.as_bytes());
                let f = compiled
                    .methods
                    .iter_mut()
                    .find(|f| *f.key == *key.as_bytes() && f.is_static == *is_static);
                if let (Some(s), Some(f)) = (s, f) {
                    f.signed = Some((s, *tentative));
                }
            }
            let d = &c.decl.0;
            for k in d.constants().iter().chain(c.added_consts.iter().copied()) {
                let Some(dep) = k.deprecated else {
                    continue;
                };
                let said = dep.notice(&format!("Constant {}::{}", c.name(), k.name));
                if let Some(at) = compiled
                    .consts
                    .iter_mut()
                    .find(|x| *x.name == *k.name.as_bytes())
                {
                    at.deprecated = Some(said.into());
                }
            }
        }
        Ok(())
    }

    /// The notice PHP prints reading the deprecated constant of key `key` compiled in that is not
    /// a class's.
    pub(crate) fn deprecated_constant(&self, key: &[u8]) -> Option<&str> {
        if self.deprecated_constants.is_empty() {
            return None;
        }
        self.deprecated_constants.get(key).map(String::as_str)
    }

    /// The method another extension adds by lowercased name `key` that answers on an object of
    /// `class`, a plugin's class or one extending one: the first along its line up that has one
    /// added, with the notice PHP prints calling it where it is deprecated.
    pub(crate) fn added_method(
        &self,
        line: impl Iterator<Item = &'static Compiled>,
        key: &[u8],
    ) -> Option<(Target, Option<String>)> {
        if self.added.is_empty() {
            return None;
        }
        for c in line {
            let Some(i) = self.class_at(c) else {
                continue;
            };
            let class = &self.classes[i as usize];
            if let Some(&(addition, method)) = class.added.get(key) {
                let (name, _, dep) =
                    self.added[addition as usize].adds.0.methods()[method as usize];
                let said = dep.map(|d| d.notice(&format!("Method {}::{name}()", class.name())));
                return Some((Target::Added { addition, method }, said));
            }
        }
        None
    }

    /// The notice PHP prints calling `t`, where it is deprecated.
    pub(crate) fn deprecated(&self, t: Target) -> Option<String> {
        let d = match t {
            Target::Function(n) => self.functions[n as usize].1.deprecated,
            Target::Method { class, method } => {
                self.classes[class as usize]
                    .decl
                    .0
                    .method_marks(method as usize)
                    .1
            }
            Target::Static { class, method } => {
                self.classes[class as usize].decl.0.statics()[method as usize].deprecated
            }
            Target::Added { .. } | Target::Construct { .. } | Target::Destruct { .. } => None,
        }?;
        let what = match t {
            Target::Function(_) => "Function",
            _ => "Method",
        };
        let (_, shown, _) = self.about(t);
        Some(d.notice(&format!("{what} {shown}()")))
    }

    /// The names of the extensions compiled in, in order.
    pub fn names(&self) -> Vec<&'static str> {
        self.installed().map(|e| e.name()).collect()
    }

    /// The extensions compiled in, in the order the host added them: the plugins, never whp's
    /// base, whose classes are PHP's own extensions'.
    pub(crate) fn installed(&self) -> impl Iterator<Item = &dyn Extension> {
        self.extensions.iter().filter(|e| !e.base).map(|e| &*e.ext)
    }

    /// Whether the extension at place `n` is whp's base.
    pub(crate) fn is_base_extension(&self, n: usize) -> bool {
        self.extensions[n].base
    }

    /// What `php -m` prints on PHP's command line, for a command line with this host's plugins
    /// compiled in: the base's extensions and the plugins', sorted without regard to case, then
    /// the Zend extensions.
    pub fn modules(&self) -> String {
        let mut names: Vec<&str> = crate::extensions::base().map(|e| e.name).collect();
        names.extend(self.installed().map(|e| e.name()));
        names.sort_by_key(|n| n.to_ascii_lowercase());
        let mut out = String::from("[PHP Modules]\n");
        for n in names {
            out.push_str(n);
            out.push('\n');
        }
        out.push_str("\n[Zend Modules]\n");
        for e in crate::extensions::base().filter(|e| e.zend) {
            out.push_str(e.name);
            out.push('\n');
        }
        out.push('\n');
        out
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
        self.class_keys.get(key).map(|&i| &self.classes[i as usize])
    }

    /// The page whp wrote for every plugin class compiled in, the base's apart.
    pub(crate) fn page(&self) -> Option<&'static Page> {
        self.page
    }

    /// The page plugin class `c` is on: the base's, or the host's own.
    fn page_of(&self, c: &PluginClass) -> &'static Page {
        match c.base {
            true => base_page(),
            false => self.page.expect("a host's page of plugin classes"),
        }
    }

    /// Plugin class `c` as the request runs it.
    pub(crate) fn compiled(&self, c: &PluginClass) -> &'static Compiled {
        &self.page_of(c).classes[c.at]
    }

    /// Every class compiled in, as the request runs it, with the page it is on.
    pub(crate) fn classes(&self) -> impl Iterator<Item = (&'static Compiled, &'static Page)> + '_ {
        self.classes
            .iter()
            .map(|c| (self.compiled(c), self.page_of(c)))
    }

    /// The place of a class whp runs, where it is a plugin's.
    pub(crate) fn class_at(&self, class: &Compiled) -> Option<u32> {
        let i = *self.class_keys.get(&class.key)?;
        std::ptr::eq(self.compiled(&self.classes[i as usize]), class).then_some(i)
    }

    /// Whether `page` is one whp wrote for the plugin classes: the host's own, or the base's.
    pub(crate) fn owns_page(&self, page: &Page) -> bool {
        self.page.is_some_and(|p| std::ptr::eq(p, page))
            || (self.base > 0 && std::ptr::eq(base_page(), page))
    }

    /// Whether `clone` copies objects of plugin class `class`.
    pub(crate) fn clones(&self, class: u32) -> bool {
        self.classes[class as usize].decl.0.clones()
    }

    /// The state of a copy `clone` makes of an object of plugin class `class` holding `state`.
    pub(crate) fn copy(
        &self,
        class: u32,
        state: &(dyn Any + Send),
    ) -> Result<Box<dyn Any + Send>, Stop> {
        self.classes[class as usize].decl.0.copy(state)
    }

    /// The state an object of plugin class `class` holds when a method first meets it holding
    /// none, where every object of it holds the same.
    pub(crate) fn unmade(&self, class: u32) -> Option<Box<dyn Any + Send>> {
        self.classes[class as usize].decl.0.unmade()
    }

    /// What PHP's memory holds for an object's state `state`, as its class says
    /// ([`Class::memory`]): none where no class compiled in holds such state, or its class does
    /// not say.
    pub(crate) fn state_memory(&self, state: &(dyn Any + Send)) -> Option<u64> {
        let t = state.type_id();
        let c = self.classes.iter().find(|c| c.decl.0.state() == t)?;
        c.decl.0.memory(state)
    }

    /// The method `key`, lowercased, of class `class`, by its place: `__construct` and
    /// `__destruct` by their own targets, a static method where `is_static`.
    pub(crate) fn method(&self, class: u32, key: &[u8], is_static: bool) -> Option<Target> {
        let c = &self.classes[class as usize];
        match key {
            b"__construct" => Some(Target::Construct { class }),
            b"__destruct" => Some(Target::Destruct { class }),
            _ if is_static => c.statics.get(key).map(|&m| Target::Static {
                class,
                method: m as u32,
            }),
            _ => c.methods.get(key).map(|&m| Target::Method {
                class,
                method: m as u32,
            }),
        }
    }

    /// What a method of class `class` meets on an object of class `object` holding no state.
    pub(crate) fn uninitialized(&self, class: u32, object: &str) -> Stop {
        self.classes[class as usize].decl.0.uninitialized(object)
    }

    /// The state of class `class` within `state`, an object's: the object's own, or one its
    /// class holds of its parent's, and so on up.
    fn reach<'a>(
        &self,
        class: u32,
        state: &'a mut (dyn Any + Send),
    ) -> Option<&'a mut (dyn Any + Send)> {
        let want = self.classes[class as usize].decl.0.state();
        if (*state).type_id() == want {
            return Some(state);
        }
        let holder = self
            .classes
            .iter()
            .find(|c| c.decl.0.state() == (*state).type_id())?;
        let inner = holder.decl.0.parent_state(state)?;
        self.reach(class, inner)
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
                (
                    c.ext,
                    format!("{}::__construct", c.name()),
                    c.decl.0.constructor(),
                )
            }
            Target::Method { class, method } => {
                let c = &self.classes[class as usize];
                let (m, params) = c.decl.0.methods()[method as usize];
                (c.ext, format!("{}::{m}", c.name()), params)
            }
            Target::Static { class, method } => {
                let c = &self.classes[class as usize];
                let f = &c.decl.0.statics()[method as usize];
                (c.ext, format!("{}::{}", c.name(), f.name), f.params)
            }
            Target::Destruct { class } => {
                let c = &self.classes[class as usize];
                (c.ext, format!("{}::__destruct", c.name()), &[])
            }
            Target::Added { addition, method } => {
                let a = &self.added[addition as usize];
                let (m, params, _) = a.adds.0.methods()[method as usize];
                let c = &self.classes[a.class as usize];
                (a.ext, format!("{}::{m}", c.name()), params)
            }
        }
    }

    /// Runs function `n` with `args`, writing to `out`, reaching the request through `reach`.
    pub(crate) fn run_function(
        &self,
        n: u32,
        args: &Args,
        out: &mut Vec<u8>,
        reach: Option<&mut dyn Reach>,
    ) -> Result<Answer, Stop> {
        let (e, f) = self.functions[n as usize];
        let mut call = self.call(e, out, reach);
        (f.run)(args, &mut call)
    }

    /// Makes the state of an object of class `class` with `args`, writing to `out`: now, as an
    /// object of the class holding it, or a wait whose answer is one.
    pub(crate) fn construct(
        &self,
        class: u32,
        args: &Args,
        out: &mut Vec<u8>,
        reach: Option<&mut dyn Reach>,
    ) -> Result<Answer, Stop> {
        let c = &self.classes[class as usize];
        let mut call = self.call(c.ext, out, reach);
        c.decl.0.construct(args, &mut call)
    }

    /// Runs method `method` of class `class` on `state` with `args`, writing to `out`.
    pub(crate) fn run_method(
        &self,
        (class, method): (u32, u32),
        state: &mut (dyn Any + Send),
        args: &Args,
        out: &mut Vec<u8>,
        reach: Option<&mut dyn Reach>,
    ) -> Result<Answer, Stop> {
        let c = &self.classes[class as usize];
        let Some(state) = self.reach(class, state) else {
            return Err(Refusal::at(OTHER_STATE, 0).into());
        };
        let mut call = self.call(c.ext, out, reach);
        c.decl.0.call(state, method as usize, args, &mut call)
    }

    /// What the `__debugInfo` of an object of the base's class `class`, holding `state`, gives:
    /// run with no arguments and reaching nothing of the request, as the base's own reach
    /// nothing there. None for a class of a page's plugin, or one with no `__debugInfo`.
    pub(crate) fn base_debug(
        &self,
        class: &Compiled,
        state: &mut (dyn Any + Send),
    ) -> Option<Data> {
        if !is_base(class) {
            return None;
        }
        let i = self.class_at(class)?;
        let Some(Target::Method { class, method }) = self.method(i, b"__debuginfo", false) else {
            return None;
        };
        let args = Args {
            values: Vec::new(),
            given: 0,
            fixed: 0,
        };
        let mut out = Vec::new();
        match self.run_method((class, method), state, &args, &mut out, None) {
            Ok(Answer::Data(d)) => Some(d),
            _ => None,
        }
    }

    /// Runs static method `method` of class `class` with `args`, writing to `out`.
    pub(crate) fn run_static(
        &self,
        (class, method): (u32, u32),
        args: &Args,
        called: &Called,
        out: &mut Vec<u8>,
        reach: Option<&mut dyn Reach>,
    ) -> Result<Answer, Stop> {
        let c = &self.classes[class as usize];
        let f = &c.decl.0.statics()[method as usize];
        let mut call = self.call(c.ext, out, reach);
        call.called = Some(called);
        (f.run)(args, &mut call)
    }

    /// Runs method `method` of addition `addition` on `state`, an object's, with `args`, writing
    /// to `out`.
    pub(crate) fn run_added(
        &self,
        (addition, method): (u32, u32),
        state: &mut (dyn Any + Send),
        args: &Args,
        out: &mut Vec<u8>,
        reach: Option<&mut dyn Reach>,
    ) -> Result<Answer, Stop> {
        let a = &self.added[addition as usize];
        let Some(state) = self.reach(a.class, state) else {
            return Err(Refusal::at(OTHER_STATE, 0).into());
        };
        let mut call = self.call(a.ext, out, reach);
        a.adds.0.call(state, method as usize, args, &mut call)
    }

    /// The name of the class addition `addition` adds to, and of its method `method`.
    pub(crate) fn added_names(&self, addition: u32, method: u32) -> (&'static str, &'static str) {
        let a = &self.added[addition as usize];
        let class = self.classes[a.class as usize].name();
        (class, a.adds.0.methods()[method as usize].0)
    }

    /// The class addition `addition` adds to, by its place among those compiled in.
    pub(crate) fn added_class(&self, addition: u32) -> u32 {
        self.added[addition as usize].class
    }

    /// Steps `state`, an object's of class `class` or of one extending it, by the nearest class
    /// up its line that iterates, writing to `out`.
    pub(crate) fn step(
        &self,
        class: u32,
        state: &mut (dyn Any + Send),
        out: &mut Vec<u8>,
        reach: Option<&mut dyn Reach>,
    ) -> Result<Option<Data>, Stop> {
        let c = &self.classes[class as usize];
        let Some(state) = self.reach(class, state) else {
            return Err(Refusal::at(OTHER_STATE, 0).into());
        };
        let mut call = self.call(c.ext, out, reach);
        c.decl.0.step(state, &mut call)
    }

    /// Hands `state`, an object's of class `class` or of one extending it, the place `k` at
    /// which it keeps what one of class `class`'s methods made for it to keep.
    pub(crate) fn holds(&self, class: u32, state: &mut (dyn Any + Send), k: Kept) {
        if let Some(state) = self.reach(class, state) {
            self.classes[class as usize].decl.0.holds(state, k);
        }
    }

    /// Hands `state`, of an object of class `class` made to keep the method's own object, its
    /// own name.
    pub(crate) fn made(&self, class: u32, state: &mut (dyn Any + Send), w: Watch) {
        self.classes[class as usize].decl.0.made(state, w);
    }

    /// What `new` of plugin class `class` throws, where it throws.
    pub(crate) fn new_throws(&self, class: u32) -> Option<(&'static str, &'static str)> {
        self.classes[class as usize].decl.0.new_throws()
    }

    /// Whether any class compiled in answers for its members.
    pub(crate) fn answers_any(&self) -> bool {
        self.answers
    }

    /// The value of member `at` of an object of plugin class `class` holding `state`.
    pub(crate) fn answer(
        &self,
        class: u32,
        state: &(dyn Any + Send),
        at: Member<'_>,
    ) -> Result<Data, Stop> {
        self.classes[class as usize].decl.0.answer(state, at)
    }

    /// What `isset`, `empty` or `property_exists` finds of member `at` of an object of plugin
    /// class `class` holding `state`.
    pub(crate) fn has(
        &self,
        class: u32,
        state: &(dyn Any + Send),
        at: Member<'_>,
        how: Has,
    ) -> Result<bool, Stop> {
        self.classes[class as usize].decl.0.has(state, at, how)
    }

    /// What the printers show of an object of plugin class `class` holding `state`.
    pub(crate) fn shown(
        &self,
        class: u32,
        state: &(dyn Any + Send),
    ) -> Result<Vec<(Key, Data)>, Stop> {
        self.classes[class as usize].decl.0.shown(state)
    }

    /// What a change to a member of an object of plugin class `class` meets.
    pub(crate) fn changed(&self, class: u32, what: Change) -> Stop {
        self.classes[class as usize].decl.0.changed(what)
    }

    /// Whether plugin class `class` iterates.
    pub(crate) fn iterates(&self, class: u32) -> bool {
        self.classes[class as usize].decl.0.iterates()
    }

    /// Runs the destructor of class `class` on `state`, writing to `out`.
    pub(crate) fn destruct(
        &self,
        class: u32,
        state: &mut (dyn Any + Send),
        out: &mut Vec<u8>,
        reach: Option<&mut dyn Reach>,
    ) -> Result<(), Stop> {
        let c = &self.classes[class as usize];
        let Some(state) = self.reach(class, state) else {
            return Err(Refusal::at(OTHER_STATE, 0).into());
        };
        let mut call = self.call(c.ext, out, reach);
        c.decl.0.destruct(state, &mut call)
    }

    fn call<'a, 'r: 'a>(
        &'a self,
        ext: usize,
        out: &'a mut Vec<u8>,
        reach: Option<&'a mut (dyn Reach + 'r)>,
    ) -> Call<'a> {
        Call {
            out,
            settings: Settings {
                values: &self.extensions[ext].settings,
            },
            called: None,
            reach: reach.map(|r| r as &'a mut (dyn Reach + 'a)),
        }
    }
}

/// Whether a declaration's parameters are ones whp reads: each name a plain one, used once, its
/// type one whp declares; every parameter after one with a default given one too; a variadic
/// one last, with no default; and one taken by reference only where `by_ref` allows it.
fn check_params(owner: &str, params: &[Param], by_ref: bool) -> Result<(), String> {
    let mut optional = false;
    for (i, p) in params.iter().enumerate() {
        let plain = !p.name.is_empty()
            && p.name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            && !p.name.as_bytes()[0].is_ascii_digit();
        if !plain || params[..i].iter().any(|q| q.name == p.name) {
            return Err(format!(
                "{owner}: its parameter ${} is not a name it may take",
                p.name
            ));
        }
        if !p.ty.written() {
            return Err(format!(
                "{owner}: its parameter ${} has a type whp does not declare",
                p.name
            ));
        }
        if p.variadic && (i + 1 != params.len() || p.default.is_some()) {
            return Err(format!(
                "{owner}: its variadic parameter ${} is not its last",
                p.name
            ));
        }
        if p.by_ref && !by_ref {
            return Err(format!(
                "{owner}: its parameter ${} is taken by reference, which only a method takes",
                p.name
            ));
        }
        if optional && p.default.is_none() && !p.variadic {
            return Err(format!(
                "{owner}: its parameter ${} follows an optional one",
                p.name
            ));
        }
        optional |= p.default.is_some();
    }
    Ok(())
}

/// What decides an object against a class a parameter names, as the machine asks it.
pub(crate) type Asks<'a> = &'a dyn Fn(&Blocks, &Declared, Value) -> Other;

/// What a call of a plugin's function or method, named `shown` as PHP's messages write it, takes
/// of `args` before it runs, from code in strict mode where `strict`: their count checked, then
/// each taken into its parameter's type in order (a variadic one's for every argument from its
/// place on), as PHP takes a built-in's arguments, `other` deciding an object against the class a
/// type names. What PHP throws there is a refusal that throws; what it warns about or deprecates
/// on the way, a refusal by name.
pub(crate) fn bind(
    b: &Blocks,
    shown: &str,
    params: &[Param],
    args: &[Value],
    strict: bool,
    other: Asks<'_>,
    line: u32,
) -> Result<Args, Refusal> {
    let given = args.len();
    let variadic = params.last().is_some_and(|p| p.variadic);
    let fixed = params.len() - usize::from(variadic);
    let required = params
        .iter()
        .take_while(|p| p.default.is_none() && !p.variadic)
        .count();
    if given < required || (given > fixed && !variadic) {
        let how = match (given < required, required == params.len()) {
            (_, true) => "exactly",
            (true, false) => "at least",
            (false, false) => "at most",
        };
        let n = if given < required { required } else { fixed };
        let plural = if n == 1 { "" } else { "s" };
        let m = format!("{shown}() expects {how} {n} argument{plural}, {given} given");
        return Err(Refusal::throws(b"ArgumentCountError", m, line));
    }
    let mut values = Vec::with_capacity(given.max(fixed));
    for (n, &v) in args.iter().enumerate() {
        let p = &params[n.min(params.len() - 1)];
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
        let scalar = !matches!(p.ty, Type::Mixed | Type::Array | Type::Object(_));
        if matches!(v, Value::Null) && !p.nullable && p.ty != Type::Mixed {
            if strict || !scalar {
                return Err(wrong());
            }
            return Err(Refusal::at(
                "null passed to a plugin's scalar parameter (PHP deprecates)",
                line,
            ));
        }
        let taken = match types::decide(b, &t, v, strict, other, line) {
            Decided::Kept => v,
            Decided::Takes(new) => new,
            Decided::Text(text) => {
                values.push(Data::Bytes(text.bytes().to_vec()));
                continue;
            }
            Decided::Refused => return Err(wrong()),
            Decided::Unrun(what) => return Err(Refusal::at(what, line)),
        };
        values.push(data_of(b, taken));
    }
    for p in params.iter().take(fixed).skip(given) {
        values.push(p.default.expect("an optional parameter").data());
    }
    Ok(Args {
        values,
        given,
        fixed,
    })
}

/// What a plugin is given of an argument: a copy of it as plain data, an array's elements in
/// order, each reference read through, and an object, at any depth, as the object itself.
pub(crate) fn data_of(b: &Blocks, v: Value) -> Data {
    match v {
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
                m.push((k, data_of(b, v)));
            }
            Data::Map(m)
        }
        Value::Object(o) => Data::Given(Given {
            class: String::from_utf8_lossy(&b.class_of(o).name).into_owned(),
            obj: o,
            state: None,
        }),
    }
}

/// An object given back, in its parts: its class's name, the type its state must be of for its
/// class, its state, and the values its properties are given.
pub(crate) type Parts = (
    String,
    TypeId,
    Box<dyn Any + Send>,
    Vec<(&'static str, Data)>,
);

/// An object given back, in its parts.
pub(crate) fn object_parts(o: Object) -> Parts {
    (o.class, o.type_id, o.state, o.props)
}

/// The arguments the constructor of an object given back is to run with, where it is to run.
pub(crate) fn object_construct(o: &mut Object) -> Option<Vec<Data>> {
    o.construct.take()
}

/// The object an object given back is to keep once made, where [`Call::keeping`] made it so.
pub(crate) fn object_keeps(o: &mut Object) -> Option<crate::value::ObjRef> {
    o.keeps.take()
}

/// The name [`Class::made`] hands object `o`.
pub(crate) fn watch_of(o: crate::value::ObjRef) -> Watch {
    Watch {
        index: o.index,
        generation: o.generation,
    }
}

/// The type of state class `c` holds.
pub(crate) fn state_type(c: &PluginClass) -> TypeId {
    c.decl.0.state()
}

impl Host {
    /// The type of state the plugin class at place `class` holds.
    pub(crate) fn state_at(&self, class: u32) -> TypeId {
        state_type(&self.classes[class as usize])
    }
}
