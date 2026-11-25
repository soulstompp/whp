// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! The copiler: a page's statements into whp's own instructions, once per page. A compiled page
//! is kept by the store and only read by the requests that run it.

use std::collections::HashMap;

use crate::Refusal;
use crate::builtins;
use crate::lex::lex;
use crate::parse::{
    AsValue, Attribute, BinOp, CastTo, ClassKind, ClassRef, Expr, IncludeKind, Item, Member,
    MemberName, Modifiers, Param, Part, Pattern, Stmt, StmtKind, Target, UnOp, Visibility,
    EXIT, TOO_DEEP, parse_page, significant,
};

/// One step of a place, from its variable outward: an element's key (none for `[]`), or a
/// property's name.
enum Step<'a, 's> {
    Key(Option<&'a Expr<'s>>),
    Prop(&'a MemberName<'s>),
}

const REFERENCES: &str = "references";
const LONG_PLACE: &str = "a place of more than 32 elements and properties";
const REJECTED: &str = "a class PHP rejects as it is declared";
const CLASSES: &str = "classes";
const OBJECTS: &str = "objects";
const EXCEPTIONS: &str = "exceptions";
/// What `$this` meets where no object is: at a page's top level, in a function, or in a static
/// method.
pub(crate) const THIS_OUTSIDE: &str = "$this outside an object, an error PHP throws";
/// How deeply a constant expression may nest for whp to compute it.
const CONST_DEPTH: u32 = 64;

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
/// both as `C::m`; empty outside them.
fn magic(e: &Emitter, m: crate::lex::Magic) -> Vec<u8> {
    use crate::lex::Magic;
    let class = e.class_name.as_deref().unwrap_or(b"");
    let func = e.func.as_deref().unwrap_or(b"");
    match m {
        Magic::Class => class.to_vec(),
        Magic::Function => func.to_vec(),
        Magic::Method if class.is_empty() => func.to_vec(),
        Magic::Method => [class, b"::", func].concat(),
        _ => Vec::new(),
    }
}
/// The names PHP keeps from classes, in lowercase.
const RESERVED: &[&[u8]] = &[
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
/// The magic methods whp does not run yet; `__construct` and `__destruct` it runs.
const MAGIC: &[&[u8]] = &[
    b"__call",
    b"__callstatic",
    b"__get",
    b"__set",
    b"__isset",
    b"__unset",
    b"__sleep",
    b"__wakeup",
    b"__serialize",
    b"__unserialize",
    b"__tostring",
    b"__invoke",
    b"__set_state",
    b"__clone",
    b"__debuginfo",
];
pub(crate) const NON_VARIABLE_RETURNED: &str = "a non-variable returned by reference";

/// `$GLOBALS`, which whp has only where it is indexed: `$GLOBALS[k]` is the request's variable
/// named k.
const GLOBALS: &[u8] = b"GLOBALS";
const GLOBALS_WHOLE: &str = "$GLOBALS as a whole";
const GLOBALS_WRITTEN: &str = "$GLOBALS written as a whole, which PHP refuses";
const GLOBALS_REFERENCE: &str = "a reference to $GLOBALS as a whole, which PHP refuses";
const GLOBALS_APPEND: &str = "[] on $GLOBALS, which PHP refuses";

/// The variables PHP itself defines, which whp does not have yet: a page that names one is
/// refused, since it would read them as unset.
pub(crate) const PREDEFINED: &[&[u8]] = &[
    b"_SERVER",
    b"_GET",
    b"_POST",
    b"_FILES",
    b"_COOKIE",
    b"_SESSION",
    b"_REQUEST",
    b"_ENV",
    b"argv",
    b"argc",
    b"http_response_header",
];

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
    pub root: Box<[u8]>,
    pub key: Box<[u8]>,
}

/// A method as a class has it: the class that declares it, by its place among the page's
/// classes, and its place among that class's own methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodRef {
    pub class: u32,
    pub method: u32,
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
}

/// A static property: its name, who may reach it, and its default, computed at the class's first
/// use of its static properties.
#[derive(Debug)]
pub struct StaticProp {
    pub name: Box<[u8]>,
    pub vis: Visibility,
    pub default: CExpr,
    pub line: u32,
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
}

impl Class {
    /// The place among the declared properties of the one named `name` that the class itself
    /// sees: its own, or one it inherits that is not private.
    pub fn declared(&self, name: &[u8]) -> Option<usize> {
        self.props
            .iter()
            .zip(&self.info)
            .rposition(|(p, i)| **p == *name && (i.vis != Visibility::Private || i.owner == self.key))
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
    is_final: false,
});

/// A property's default: a literal, an array of them, or a constant expression computed when an
/// object is made.
#[derive(Debug, Clone)]
pub enum Konst {
    Lit(Lit),
    /// The items in order, each with its key where it names one.
    Array(Vec<(Option<Lit>, Konst)>),
    Expr(CExpr),
}

#[derive(Debug)]
pub struct Function {
    pub name: Box<[u8]>,
    /// The name, lowercased: functions are found without regard to case.
    pub key: Box<[u8]>,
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
    pub code: Code,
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
    /// A function's variables, by name, in the order a returning call lets them go: its
    /// parameters, then the others in the order PHP numbers them. A page's, in the order its code
    /// first names them, as the request's end walks them.
    pub vars: Vec<u32>,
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
    /// Pops a value into a variable and pushes it back: an assignment is an expression.
    Store(u32),
    /// Pops a key and pushes the request's variable it names, `$GLOBALS[key]`; one not set is
    /// refused, as PHP warns, or read as null where `quiet`.
    Global {
        quiet: bool,
    },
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
    DimQuiet,
    /// As [`Op::DimQuiet`], for `isset` and `empty`, which ask without a word where `??` speaks.
    DimAsk,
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
    /// the element's home, and pushed when `keep`.
    CompoundDim {
        place: Path,
        op: BinOp,
        keep: bool,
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
    /// Finds the function a call names, before its arguments run, as PHP finds it.
    Find(u32),
    /// The argument at position `n` that is a place, its keys on the stack: its slot made for a
    /// write and passed as its cell where the function found takes `n` by reference, and its
    /// value read otherwise.
    Arg {
        n: u32,
        place: Path,
    },
    /// After the argument at position `n` that is neither a place nor a call: refused where the
    /// function found takes `n` by reference.
    ArgValue(u32),
    /// After the argument at position `n` that is a call: the cell it returned passed where the
    /// function found takes `n` by reference, and its value otherwise.
    ArgCall(u32),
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
    /// `return call();` in a function that returns by reference: the cell the call returned,
    /// refused where it returned none.
    ReturnCall,
    /// `place = &call()`, the place's keys under the call's value: the place bound to the cell
    /// the call returned, refused where it returned none.
    BindReturned(Path),
    /// Refuses the page when it is reached, as PHP stops or speaks only there.
    Refuse(&'static str),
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
    /// Moves the value under the top `n` values of the stack up to its top.
    Raise(u32),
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
    /// Ends the innermost list's source; its value pushed where `keep`.
    ListEnd {
        keep: bool,
    },
    /// `new C`, `new self`, `new parent`, `new static`, or `new` of the class named by the value
    /// it pops (a string, or an object of it): an object of it, its properties at their
    /// defaults, pushed, and its constructor found for the arguments after it.
    New(ClassSpec),
    /// Pops a method's name where none is given, and finds the method of the object on the
    /// stack it names, before the call's arguments run.
    FindMethod(Option<u32>),
    /// Calls the method [`Op::FindMethod`] or [`Op::New`] found, on the object under its `argc`
    /// arguments, which it pops unless `keep`, as `new` keeps its object.
    CallMethod {
        argc: u32,
        keep: bool,
    },
    /// `C::name(…)`: finds the method the class has by the lowercased name given, or by the name
    /// it pops, before the call's arguments run; a class named by a value is popped before the
    /// name.
    FindStatic {
        class: ClassSpec,
        name: Option<u32>,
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
    /// By its lowercased name.
    Named(u32),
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

/// The stack a page is parsed on: it holds the most deeply nested page PHP parses.
const PARSE_STACK: usize = 128 * 1024 * 1024;

/// The stack the walks over a parsed page run on, before what its code's nesting adds: a chain
/// along its first operands, however long, takes none of its own.
const WALK_STACK: usize = 256 * 1024;

/// What each symbol held at once while the page was parsed ([`crate::parse::deepest`]) adds to
/// [`WALK_STACK`].
const WALK_PER_SYMBOL: usize = 4 * 1024;

/// Compiles one page from its source. `path` is the page's resolved path. It is parsed on a
/// thread of its own, whose stack holds the most deeply nested page PHP parses, and compiled on
/// another, whose stack holds the page's nesting, whatever stack the caller runs on.
pub fn compile_page(path: &[u8], source: &[u8]) -> Result<Page, Refusal> {
    on_thread(path, PARSE_STACK, || parsed(path, source))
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
            }),
        }
    })
}

/// Parses a page, then compiles it on a thread whose stack holds its nesting. A page refused
/// here is let go here, on the parser's stack.
fn parsed(path: &[u8], source: &[u8]) -> Result<Page, Refusal> {
    let refuse = |what: String, line: u32| Refusal {
        what,
        file: String::from_utf8_lossy(path).into_owned(),
        line,
    };
    let tokens = lex(source).map_err(|e| refuse(e.what.to_string(), e.line))?;
    let sig = significant(source, &tokens);
    let (stmts, unparsed) = parse_page(&sig);
    // PHP parses no further than its height, and runs nothing of a page it cannot parse.
    if let Some(e) = &unparsed
        && e.what == TOO_DEEP
    {
        return Err(refuse(e.what.clone(), e.line));
    }
    let stack = WALK_STACK + crate::parse::deepest() as usize * WALK_PER_SYMBOL;
    on_thread(path, stack, move || compiled(path, stmts, unparsed))
}

/// Compiles a parsed page, and lets its tree go.
fn compiled(
    path: &[u8],
    stmts: Vec<Stmt<'_>>,
    unparsed: Option<crate::parse::ParseError>,
) -> Result<Page, Refusal> {
    let refuse = |what: String, line: u32| Refusal {
        what,
        file: String::from_utf8_lossy(path).into_owned(),
        line,
    };
    // The first construct read and not run refuses the page ahead of everything else on it,
    // a statement after it that does not parse included.
    if let Some((what, line)) = first_unrun(&stmts) {
        return Err(refuse(what.to_string(), line));
    }
    if let Some(e) = unparsed {
        return Err(refuse(e.what, e.line));
    }
    if let Some(line) = crate::tree::too_deep_to_compile(&stmts) {
        return Err(refuse(crate::tree::TOO_DEEP_TO_COMPILE.to_string(), line));
    }
    let dir = match path.iter().rposition(|&b| b == b'/') {
        Some(0) => b"/".to_vec(),
        Some(p) => path[..p].to_vec(),
        None => b".".to_vec(),
    };
    let mut pc = PageCompiler {
        path: path.to_vec(),
        dir: dir.clone(),
        names: Vec::new(),
        name_index: HashMap::new(),
        lits: Vec::new(),
        lit_index: HashMap::new(),
        functions: Vec::new(),
        classes: Vec::new(),
        class_at: HashMap::new(),
        class_lines: Vec::new(),
        statics: 0,
    };
    let result = (|| {
        let mut main = Emitter::default();
        let mut hoisted = Vec::new();
        top_classes(&stmts, &mut hoisted);
        for c in hoisted {
            pc.class(c, true)?;
        }
        for s in &stmts {
            if let StmtKind::Function(f) = &s.kind {
                pc.function(f)?;
            }
        }
        for s in &stmts {
            if !matches!(s.kind, StmtKind::Function(_)) {
                pc.stmt(&mut main, s)?;
            }
        }
        let one = pc.lit(Lit::Int(1));
        main.emit(Op::Lit(one));
        main.emit(Op::Return);
        pc.link()?;
        let mut named: Vec<&[u8]> = Vec::new();
        named_vars(&stmts, &mut named);
        let mut code = main.code;
        code.vars = named.into_iter().map(|n| pc.name(n)).collect();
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
    })
}

struct PageCompiler {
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
    /// The statics numbered so far, across the page's functions and its top level.
    statics: u32,
}

/// Where a class and its own members are declared, for the checks PHP makes as it links the
/// class to its parent.
struct ClassLines {
    class: u32,
    props: Vec<u32>,
    methods: Vec<u32>,
    consts: Vec<u32>,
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
    /// The variables the body declares static.
    statics: Vec<u32>,
    /// The class whose method the body is, by its lowercased name: `$this` and `self` are
    /// there.
    class: Option<Box<[u8]>>,
    /// That class's name as declared, and its parent's as its declaration writes it.
    class_name: Option<Box<[u8]>>,
    parent_name: Option<Box<[u8]>>,
    /// Whether the method is static: it has no `$this`.
    is_static: bool,
    /// The function's or the method's name as declared.
    func: Option<Box<[u8]>>,
    /// The jumps of the `?->` met in the chain being compiled, to its end.
    null_jumps: Vec<usize>,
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

/// What is left of a step of a chain once its first operand is compiled, kept by
/// [`PageCompiler::chain`]. A step of a chain of members and elements keeps whether it is read
/// quietly (and how), whether it is itself the base of a step, and how many `?->` jumps were
/// open before it.
enum Then<'a, 's> {
    And(&'a Expr<'s>),
    Or(&'a Expr<'s>),
    Bin(BinOp, &'a Expr<'s>, u32),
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

    /// Points the jump at `at` to `target`.
    fn patch(&mut self, at: usize, target: u32) {
        self.code.ops[at] = match self.code.ops[at] {
            Op::Jump(_) => Op::Jump(target),
            Op::JumpIfFalse(_) => Op::JumpIfFalse(target),
            Op::JumpIfTrue(_) => Op::JumpIfTrue(target),
            Op::JumpIfTruthyKeep(_) => Op::JumpIfTruthyKeep(target),
            Op::JumpIfNotNullKeep(_) => Op::JumpIfNotNullKeep(target),
            Op::JumpIfNull(_) => Op::JumpIfNull(target),
            Op::JumpIfBound(p, _) => Op::JumpIfBound(p, target),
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
            op => unreachable!("patching {op:?}"),
        };
    }

    fn at_line(&mut self, line: u32) {
        if line > 0 {
            self.line = line;
        }
    }
}

impl PageCompiler {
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
        // Indexed, `$GLOBALS` is a place's root, which never comes here.
        if name == GLOBALS {
            return self.refuse(e, GLOBALS_WHOLE);
        }
        if PREDEFINED.contains(&name) {
            return self.refuse(
                e,
                format!(
                    "${}, which it does not have yet",
                    String::from_utf8_lossy(name)
                ),
            );
        }
        Ok(self.name(name))
    }

    /// `$this`, read: the variable a method's call binds to its object. Anywhere else PHP throws:
    /// outside a class as the page is compiled, and in a static method when the read is reached.
    fn this(&mut self, e: &mut Emitter) -> Result<u32, Refusal> {
        match e.class {
            Some(_) if e.is_static => {
                e.emit(Op::Refuse(THIS_OUTSIDE));
                Ok(self.name(b"this"))
            }
            Some(_) => Ok(self.name(b"this")),
            None => self.refuse(e, THIS_OUTSIDE),
        }
    }

    /// The class a `new`, a `::` or an `instanceof` names: by its lowercased name as written, or
    /// `self`, `parent` or `static` as the running method finds them, or by a value. Outside a
    /// class, and `parent` in a class with none, PHP rejects as the page is compiled.
    fn class_spec(&mut self, e: &Emitter, class: &ClassRef<'_>) -> Result<ClassSpec, Refusal> {
        Ok(match class {
            ClassRef::Named(n) => ClassSpec::Named(self.name(&n.to_ascii_lowercase())),
            _ if e.class.is_none() && !matches!(class, ClassRef::Dynamic(_)) => {
                return self.refuse(e, OBJECTS);
            }
            ClassRef::SelfClass => ClassSpec::Own,
            ClassRef::Parent if e.parent_name.is_none() => return self.refuse(e, REJECTED),
            ClassRef::Parent => ClassSpec::Parent,
            ClassRef::Static => ClassSpec::Called,
            ClassRef::Dynamic(_) => ClassSpec::Dynamic,
        })
    }

    /// A class, which [`first_unrun`] has let through, with its own members only: its properties
    /// in order with their defaults, a constructor's promoted parameters among them where it
    /// declares it, its methods, constants and static properties. [`Self::link`] adds what it
    /// inherits. One `hoisted` is declared with its page.
    fn class(&mut self, c: &crate::parse::Class<'_>, hoisted: bool) -> Result<(), Refusal> {
        let key: Box<[u8]> = c.name.to_ascii_lowercase().into();
        let index = self.classes.len() as u32;
        let parent = c.extends.first().map(|p| Parent {
            key: p.to_ascii_lowercase().into(),
            name: (*p).into(),
            on_page: None,
        });
        let at_class = Emitter {
            line: c.line,
            class: Some(key.clone()),
            class_name: Some(c.name.into()),
            parent_name: parent.as_ref().map(|p| p.name.clone()),
            ..Default::default()
        };
        let mut lines = ClassLines {
            class: c.line,
            props: Vec::new(),
            methods: Vec::new(),
            consts: Vec::new(),
        };
        let mut props = Vec::new();
        let mut info = Vec::new();
        let mut defaults = Vec::new();
        let mut methods = Vec::new();
        let mut consts = Vec::new();
        let mut statics = Vec::new();
        let mut ctor = None;
        let mut dtor = None;
        let own = |vis: Visibility, name: &[u8]| PropInfo {
            vis,
            owner: key.clone(),
            root: key.clone(),
            key: mangled(vis, c.name, name),
        };
        for m in &c.members {
            match m {
                Member::Property(p) => {
                    let vis = p.modifiers.visibility.unwrap_or(Visibility::Public);
                    for (name, default) in &p.items {
                        if p.modifiers.is_static {
                            let default = match default {
                                Some(d) => self.cexpr(&at_class, d, 0)?,
                                None => CExpr::Lit(Lit::Null),
                            };
                            statics.push(StaticProp {
                                name: (*name).into(),
                                vis,
                                default,
                                line: p.line,
                            });
                            continue;
                        }
                        props.push((*name).into());
                        info.push(own(vis, name));
                        lines.props.push(p.line);
                        defaults.push(match default {
                            Some(d) => match self.fold(&at_class, d) {
                                Some(k) => k,
                                None => Konst::Expr(self.cexpr(&at_class, d, 0)?),
                            },
                            None => Konst::Lit(Lit::Null),
                        });
                    }
                }
                Member::Const(k) => {
                    let vis = k.modifiers.visibility.unwrap_or(Visibility::Public);
                    for (name, value) in &k.items {
                        if consts.iter().any(|c: &ClassConst| *c.name == **name) {
                            let mut e = Emitter::default();
                            e.at_line(k.line);
                            return self.refuse(&e, REJECTED);
                        }
                        consts.push(ClassConst {
                            name: (*name).into(),
                            vis,
                            is_final: k.modifiers.is_final,
                            value: self.cexpr(&at_class, value, 0)?,
                            line: k.line,
                        });
                        lines.consts.push(k.line);
                    }
                }
                Member::Method(m) => {
                    let promoted: Vec<&[u8]> = m
                        .params
                        .iter()
                        .filter(|p| p.modifiers.any())
                        .map(|p| p.param.name)
                        .collect();
                    for p in m.params.iter().filter(|p| p.modifiers.any()) {
                        let vis = p.modifiers.visibility.unwrap_or(Visibility::Public);
                        props.push(p.param.name.into());
                        info.push(own(vis, p.param.name));
                        lines.props.push(p.param.line);
                        defaults.push(Konst::Lit(Lit::Null));
                    }
                    let mut e = Emitter {
                        line: m.line,
                        returns_ref: m.by_ref.is_some(),
                        in_function: true,
                        class: Some(key.clone()),
                        class_name: Some(c.name.into()),
                        parent_name: parent.as_ref().map(|p| p.name.clone()),
                        is_static: m.modifiers.is_static,
                        func: Some(m.name.into()),
                        ..Default::default()
                    };
                    let params: Vec<&Param<'_>> = m.params.iter().map(|p| &p.param).collect();
                    let body = m.body.as_deref().expect("a method with a body");
                    let mut f = self.routine(&mut e, m.name, &params, &promoted, body, m.end)?;
                    f.class = Some(c.name.into());
                    f.class_at = Some(index);
                    f.is_static = m.modifiers.is_static;
                    f.vis = m.modifiers.visibility.unwrap_or(Visibility::Public);
                    if *f.key == *b"__construct" {
                        ctor = Some(methods.len());
                    }
                    if *f.key == *b"__destruct" {
                        dtor = Some(methods.len());
                    }
                    lines.methods.push(m.line);
                    methods.push(f);
                }
                _ => unreachable!("a member whp runs"),
            }
        }
        let at = |i: usize| MethodRef {
            class: index,
            method: i as u32,
        };
        let table = methods
            .iter()
            .enumerate()
            .map(|(i, f)| MethodEntry {
                key: f.key.clone(),
                name: f.name.clone(),
                vis: f.vis,
                owner: key.clone(),
                root: key.clone(),
                is_static: f.is_static,
                at: at(i),
            })
            .collect();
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
            is_final: c.modifiers.is_final,
        });
        Ok(())
    }

    /// Links each class the page declares to its parent, where the page declares the parent
    /// too, parents first: what it inherits added to what it declares, and PHP's checks made as it
    /// links them. A class whose parent the page does not declare is declared when its statement
    /// runs, and finds its parent then.
    fn link(&mut self) -> Result<(), Refusal> {
        let mut state = vec![Linking::Not; self.classes.len()];
        for i in 0..self.classes.len() {
            self.link_one(i, &mut state)?;
        }
        Ok(())
    }

    fn link_one(&mut self, i: usize, state: &mut [Linking]) -> Result<(), Refusal> {
        let at_line = |line: u32| {
            let mut e = Emitter::default();
            e.at_line(line);
            e
        };
        let class_line = self.class_lines[i].class;
        match state[i] {
            Linking::Done => return Ok(()),
            Linking::Now => return self.refuse(&at_line(class_line), REJECTED),
            Linking::Not => state[i] = Linking::Now,
        }
        let Some(parent) = &self.classes[i].parent else {
            state[i] = Linking::Done;
            return Ok(());
        };
        let pkey = parent.key.clone();
        if *pkey == *b"stdclass" {
            self.classes[i].dynamic = true;
            state[i] = Linking::Done;
            return Ok(());
        }
        let found: Vec<usize> = (0..self.classes.len())
            .filter(|&j| self.classes[j].key == pkey)
            .collect();
        let j = match found[..] {
            [j] => j,
            [] if builtins::php_has_class(&pkey) => {
                return self.refuse(&at_line(class_line), CLASSES);
            }
            [] => {
                // Its parent is found when its statement runs.
                self.classes[i].hoisted = false;
                state[i] = Linking::Done;
                return Ok(());
            }
            _ => {
                return self.refuse(
                    &at_line(class_line),
                    "a class whose parent the page declares more than once",
                );
            }
        };
        self.link_one(j, state)?;
        let rejected = |this: &Self, line: u32| this.refuse::<()>(&at_line(line), REJECTED);
        let (p, c) = (&self.classes[j], &self.classes[i]);
        if p.is_final {
            return rejected(self, class_line);
        }
        let lines = &self.class_lines[i];
        // Properties: the parent's first; one redeclared takes the parent's place.
        let mut props = p.props.clone();
        let mut info = p.info.clone();
        let mut defaults = p.defaults.clone();
        for (n, name) in c.props.iter().enumerate() {
            let mine = &c.info[n];
            if self.static_in_line(j, name).is_some() {
                return rejected(self, lines.props[n]);
            }
            match (0..props.len()).find(|&k| props[k] == *name && info[k].vis != Visibility::Private)
            {
                Some(k) => {
                    if rank(mine.vis) > rank(info[k].vis) {
                        return rejected(self, lines.props[n]);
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
            if p.declared(&s.name).is_some() {
                return rejected(self, s.line);
            }
            if let Some((k, at)) = self.static_in_line(j, &s.name) {
                let theirs = &self.classes[k].statics[at];
                if theirs.vis != Visibility::Private && rank(s.vis) > rank(theirs.vis) {
                    return rejected(self, s.line);
                }
            }
        }
        // Constants: a final one is never redeclared, and one redeclared keeps its reach.
        for (n, k) in c.consts.iter().enumerate() {
            if let Some(theirs) = self.const_in_line(j, &k.name)
                && theirs.vis != Visibility::Private
                && (theirs.is_final || rank(k.vis) > rank(theirs.vis))
            {
                return rejected(self, lines.consts[n]);
            }
        }
        // Methods: its own first, then those it inherits in its parent's order.
        let mut table = c.table.clone();
        for (n, mine) in table.iter_mut().enumerate() {
            let Some(theirs) = p.method(&mine.key) else {
                continue;
            };
            if theirs.vis == Visibility::Private {
                continue;
            }
            let f = &c.methods[n];
            let g = &self.classes[theirs.at.class as usize].methods[theirs.at.method as usize];
            let fits = f.params.len() >= g.params.len()
                && f.required <= g.required
                && g.by_ref.iter().zip(&f.by_ref).all(|(a, b)| a == b);
            if theirs.is_static != mine.is_static
                || rank(mine.vis) > rank(theirs.vis)
                || (*mine.key != *b"__construct" && !fits)
            {
                return rejected(self, lines.methods[n]);
            }
            mine.root = theirs.root.clone();
        }
        for theirs in &p.table {
            if !table.iter().any(|m| m.key == theirs.key) {
                table.push(theirs.clone());
            }
        }
        let ctor = c.ctor.or(p.ctor);
        let dtor = c.dtor.or(p.dtor);
        let dynamic = c.dynamic || p.dynamic;
        let hoisted = c.hoisted && p.hoisted && j < i;
        let c = &mut self.classes[i];
        (c.props, c.info, c.defaults, c.table) = (props, info, defaults, table);
        (c.ctor, c.dtor, c.dynamic, c.hoisted) = (ctor, dtor, dynamic, hoisted);
        if let Some(parent) = &mut c.parent {
            parent.on_page = Some(j as u32);
        }
        state[i] = Linking::Done;
        Ok(())
    }

    /// The static property `name` of class `i` or of the nearest of its parents the page declares
    /// that declares it: the class's place, and the property's among its own.
    fn static_in_line(&self, i: usize, name: &[u8]) -> Option<(usize, usize)> {
        let mut at = Some(i);
        while let Some(k) = at {
            let c = &self.classes[k];
            if let Some(n) = c.statics.iter().position(|s| *s.name == *name) {
                return Some((k, n));
            }
            at = c.parent.as_ref().and_then(|p| p.on_page).map(|p| p as usize);
        }
        None
    }

    /// The constant `name` of class `i` or of the nearest of its parents the page declares that
    /// declares it.
    fn const_in_line(&self, i: usize, name: &[u8]) -> Option<&ClassConst> {
        let mut at = Some(i);
        while let Some(k) = at {
            let c = &self.classes[k];
            if let Some(found) = c.consts.iter().find(|s| *s.name == *name) {
                return Some(found);
            }
            at = c.parent.as_ref().and_then(|p| p.on_page).map(|p| p as usize);
        }
        None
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
            Expr::Magic(m, _) => CExpr::Lit(Lit::Str(magic(e, *m).into())),
            Expr::Constant(name, line) => {
                at.at_line(*line);
                return self.refuse(&at, format!("the constant {name}"));
            }
            Expr::Refused { what, line } => {
                at.at_line(*line);
                return self.refuse(&at, *what);
            }
            Expr::Unary(op, a, _) => CExpr::Unary(*op, sub(self, a)?),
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
            _ => return self.refuse(&at, REJECTED),
        })
    }

    fn function(&mut self, f: &crate::parse::Function<'_>) -> Result<(), Refusal> {
        let mut e = Emitter {
            line: f.line,
            returns_ref: f.by_ref.is_some(),
            in_function: true,
            func: Some(f.name.into()),
            ..Default::default()
        };
        if let Some((what, line)) = f.refused {
            e.at_line(line);
            return self.refuse(&e, what);
        }
        let key: Box<[u8]> = f.name.to_ascii_lowercase().into();
        if builtins::php_has(&key) {
            return self.refuse(
                &e,
                format!(
                    "declaring {}(), which PHP already has",
                    String::from_utf8_lossy(f.name)
                ),
            );
        }
        let params: Vec<&Param<'_>> = f.params.iter().collect();
        let func = self.routine(&mut e, f.name, &params, &[], &f.body, f.end)?;
        if self.functions.iter().any(|g| g.key == key) {
            return self.refuse(&e, "a function declared twice");
        }
        self.functions.push(func);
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
        let mut params = Vec::new();
        let mut required = 0;
        let mut seen_default = false;
        for (n, p) in given.iter().enumerate() {
            let idx = self.var(e, p.name)?;
            if params.contains(&idx) {
                return self.refuse(e, "a parameter named twice");
            }
            params.push(idx);
            match &p.default {
                Some(d) if !constant(d) && !new_default(d) => {
                    return self.refuse(e, "a parameter default that is not a constant expression");
                }
                Some(d) if object_cast_in(d).is_some() => {
                    e.at_line(object_cast_in(d).unwrap_or(e.line));
                    return self.refuse(e, OBJECTS);
                }
                Some(d) => {
                    seen_default = true;
                    let jump = e.emit(Op::JumpIfBound(idx, 0));
                    self.expr(e, d)?;
                    e.emit(Op::Store(idx));
                    e.emit(Op::Pop);
                    let here = e.here();
                    e.patch(jump, here);
                }
                None if seen_default => {
                    return self.refuse(
                        e,
                        "a required parameter after an optional one, a deprecation PHP prints",
                    );
                }
                None => required = n + 1,
            }
        }
        for p in promoted {
            let idx = self.name(p);
            e.emit(Op::Promote(idx));
        }
        for s in body {
            self.stmt(e, s)?;
        }
        if e.returns_ref {
            // Running off the end of a function that returns by reference returns null, which
            // PHP notices at its closing brace.
            e.at_line(end);
            e.emit(Op::Refuse(NON_VARIABLE_RETURNED));
        } else {
            let null = self.lit(Lit::Null);
            e.emit(Op::Lit(null));
            e.emit(Op::Return);
        }
        let mut named: Vec<&[u8]> = Vec::new();
        for p in given {
            name_var(p.name, &mut named);
        }
        named_vars(body, &mut named);
        let mut code = std::mem::take(&mut e.code);
        code.vars = named.into_iter().map(|n| self.name(n)).collect();
        Ok(Function {
            name: name.into(),
            key: name.to_ascii_lowercase().into(),
            class: None,
            class_at: None,
            is_static: false,
            vis: Visibility::Public,
            params,
            lines: given.iter().map(|p| p.line).collect(),
            by_ref: given.iter().map(|p| p.by_ref.is_some()).collect(),
            required,
            code,
        })
    }

    fn body(&mut self, e: &mut Emitter, stmts: &[Stmt<'_>]) -> Result<(), Refusal> {
        for s in stmts {
            self.stmt(e, s)?;
        }
        Ok(())
    }

    fn stmt(&mut self, e: &mut Emitter, s: &Stmt<'_>) -> Result<(), Refusal> {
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
                e.at_line(s.line);
                e.emit(Op::DeclareClass(n));
            }
            StmtKind::Try { .. } => {
                let (what, line) = unrun_stmt(s, Ctx::TOP).unwrap_or((CLASSES, s.line));
                e.at_line(line);
                return self.refuse(e, what);
            }
            StmtKind::Html(text) => {
                let l = self.lit(Lit::Str((*text).into()));
                e.emit(Op::Lit(l));
                e.emit(Op::Echo);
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
                self.body(e, body)?;
                e.emit(Op::Jump(top));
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
                self.body(e, body)?;
                let cont = e.here();
                for x in step {
                    self.expr(e, x)?;
                    e.emit(Op::Pop);
                }
                e.emit(Op::Jump(top));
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
                    true if is_place(subject) => {
                        let place = self.path(e, subject, false)?;
                        e.at_line(s.line);
                        e.emit(Op::IterInitRef(Some(place)));
                    }
                    true => {
                        self.expr(e, subject)?;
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
            StmtKind::Break(levels) => self.jump_out(e, *levels, true)?,
            StmtKind::Continue(levels) => self.jump_out(e, *levels, false)?,
            StmtKind::Return(x) if e.returns_ref => match x {
                Some(x) if is_place(x) => {
                    let place = self.path(e, x, false)?;
                    e.at_line(s.line);
                    e.emit(Op::ReturnRef(place));
                }
                Some(Expr::Call { name, args, line }) => {
                    self.call(e, name, args, *line, true)?;
                    e.at_line(s.line);
                    e.emit(Op::ReturnCall);
                }
                // PHP returns the value, and notices.
                Some(x) => {
                    self.expr(e, x)?;
                    e.at_line(s.line);
                    e.emit(Op::Refuse(NON_VARIABLE_RETURNED));
                }
                None => {
                    e.emit(Op::Refuse(NON_VARIABLE_RETURNED));
                }
            },
            StmtKind::Return(x) => {
                match x {
                    Some(x) => self.expr(e, x)?,
                    None => {
                        let null = self.lit(Lit::Null);
                        e.emit(Op::Lit(null));
                    }
                }
                e.emit(Op::Return);
            }
            StmtKind::Function(_) => return self.refuse(e, "a function declared inside a block"),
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

    /// `break n` or `continue n`: the walks of the loops left are popped, then the jump.
    fn jump_out(&mut self, e: &mut Emitter, levels: u32, is_break: bool) -> Result<(), Refusal> {
        let n = levels as usize;
        if n > e.loops.len() {
            return self.refuse(e, "break or continue outside as many loops");
        }
        let target = e.loops.len() - n;
        if !is_break && e.loops[target].kind == LoopKind::Switch {
            return self.refuse(e, "continue targeting a switch, which PHP warns about");
        }
        let left: Vec<LoopKind> = e.loops[target + 1..].iter().map(|l| l.kind).collect();
        for kind in left {
            match kind {
                LoopKind::Foreach => e.emit(Op::PopIter),
                LoopKind::Switch => e.emit(Op::Pop),
                LoopKind::Plain => continue,
            };
        }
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
        let mut keys: Vec<Step<'_, '_>> = Vec::new();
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
                        Some(Step::Prop(_)) if globals => return self.refuse(e, OBJECTS),
                        _ => {}
                    }
                    let var = if globals {
                        0
                    } else if *name == b"this" && !keys.is_empty() {
                        self.this(e)?
                    } else {
                        self.var(e, name)?
                    };
                    let props = self.keys(e, &keys, append_ok)?;
                    return Ok(Path {
                        var,
                        depth: keys.len() as u32,
                        append,
                        root: if globals { Root::Globals } else { Root::Var },
                        props,
                    });
                }
                Expr::VarVar(name, line) => {
                    self.expr(e, name)?;
                    e.at_line(*line);
                    let props = self.keys(e, &keys, append_ok)?;
                    if props >> 31 != 0 {
                        return self.refuse(e, LONG_PLACE);
                    }
                    return Ok(Path {
                        var: 0,
                        depth: keys.len() as u32 + 1,
                        append,
                        root: Root::Named,
                        props: props << 1,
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
                    });
                }
                Expr::Dim(base, key, line) => {
                    e.at_line(*line);
                    keys.push(Step::Key(key.as_deref()));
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
        for (n, k) in keys.iter().rev().enumerate() {
            match k {
                Step::Key(Some(k)) => self.expr(e, k)?,
                Step::Key(None) if n + 1 == keys.len() && append_ok => {}
                Step::Key(None) => return self.refuse(e, "[] outside an assignment"),
                Step::Prop(name) => {
                    if n >= 32 {
                        return self.refuse(e, LONG_PLACE);
                    }
                    props |= 1 << n;
                    self.member(e, name)?;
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
        let place = self.place(e, place)?;
        self.expr(e, value)?;
        e.at_line(line);
        e.emit(Op::CompoundDim { place, op, keep });
        Ok(())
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
        let place = self.place(e, place)?;
        e.at_line(line);
        let peek = e.emit(Op::CoalesceDim { place, end: 0 });
        self.expr(e, value)?;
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
            x if is_place(x) => {
                let source = self.path(e, x, false)?;
                e.at_line(line);
                e.emit(Op::ListSource(source));
                self.unpack_ref(e, pattern)?;
                e.at_line(line);
                e.emit(Op::ListEnd { keep: true });
                Ok(())
            }
            // PHP gives a notice and destructures the value.
            Expr::Call { .. } => {
                self.expr(e, value)?;
                e.at_line(line);
                e.emit(Op::Refuse(
                    "a list bound by reference to a call's value, which PHP gives a notice for",
                ));
                Ok(())
            }
            Expr::Refused { .. } | Expr::Constant(..) => self.expr(e, value),
            _ => self.refuse(
                e,
                "a list bound by reference to a value that is not a place, which PHP refuses",
            ),
        }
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
    /// returns by reference is kept for the next instruction.
    fn call(
        &mut self,
        e: &mut Emitter,
        name: &[u8],
        args: &[Expr<'_>],
        line: u32,
        want_ref: bool,
    ) -> Result<(), Refusal> {
        if name == EXIT {
            if args.len() > 1 {
                e.at_line(line);
                return self.refuse(e, "exit() given more than one argument, an error PHP throws");
            }
            for a in args {
                self.expr(e, a)?;
            }
            e.at_line(line);
            e.emit(Op::Exit(!args.is_empty()));
            return Ok(());
        }
        e.at_line(line);
        let n = self.name(&name.to_ascii_lowercase());
        e.emit(Op::Find(n));
        self.args(e, args)?;
        e.at_line(line);
        e.emit(Op::Call {
            name: n,
            argc: args.len() as u32,
            want_ref,
        });
        Ok(())
    }

    /// The arguments of the call found last, each in turn: a place as its slot or its value and a
    /// call as the cell it returns or its value, as the function takes that position.
    fn args(&mut self, e: &mut Emitter, args: &[Expr<'_>]) -> Result<(), Refusal> {
        for (at, a) in args.iter().enumerate() {
            let at = at as u32;
            match a {
                Expr::Var(_, l) | Expr::VarVar(_, l) | Expr::Dim(_, _, l)
                    if is_place(a) && !is_this(a) =>
                {
                    let place = self.place(e, a)?;
                    e.at_line(*l);
                    e.emit(Op::Arg { n: at, place });
                }
                Expr::Call { name, args, line } => {
                    self.call(e, name, args, *line, true)?;
                    e.emit(Op::ArgCall(at));
                }
                a if through_prop(a) => {
                    self.expr(e, a)?;
                    e.emit(Op::ArgProp(at));
                }
                a => {
                    self.expr(e, a)?;
                    e.emit(Op::ArgValue(at));
                }
            }
        }
        Ok(())
    }

    /// What `isset` or `empty` asks of: `$this` itself outside an object is asked of as null, as
    /// PHP asks of it there; anything else is read as [`Self::quiet`] reads it.
    fn ask(&mut self, e: &mut Emitter, x: &Expr<'_>) -> Result<(), Refusal> {
        if let Expr::Var(b"this", line) = x
            && (e.class.is_none() || e.is_static)
        {
            e.at_line(*line);
            let null = self.lit(Lit::Null);
            e.emit(Op::Lit(null));
            return Ok(());
        }
        self.quiet(e, x, true)
    }

    /// An expression read where an unset variable or a missing key is no error: it reads null.
    /// Where `ask`, as `isset` and `empty` read it.
    fn quiet(&mut self, e: &mut Emitter, x: &Expr<'_>, ask: bool) -> Result<(), Refusal> {
        self.chain(e, x, Some(ask))
    }

    fn expr(&mut self, e: &mut Emitter, x: &Expr<'_>) -> Result<(), Refusal> {
        self.chain(e, x, None)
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
                        let n = self.var(e, name)?;
                        e.emit(Op::LoadQuiet(n));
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
                    steps.push(Then::Bin(*op, b, *line));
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
                    e.at_line(line);
                    e.emit(match quiet {
                        Some(true) => Op::DimAsk,
                        Some(false) => Op::DimQuiet,
                        None => Op::Dim,
                    });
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
                            e.emit(Op::FindMethod(Some(k)));
                        }
                        MemberName::Dynamic(n) => {
                            self.expr(e, n)?;
                            e.at_line(line);
                            e.emit(Op::FindMethod(None));
                        }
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
                Then::Bin(op, b, line) => {
                    self.expr(e, b)?;
                    e.at_line(line);
                    e.emit(Op::Bin(op));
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
                e.emit(Op::New(spec));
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
                }
                let name = match name {
                    MemberName::Named(n) => Some(self.name(&n.to_ascii_lowercase())),
                    MemberName::Dynamic(n) => {
                        self.expr(e, n)?;
                        None
                    }
                };
                e.at_line(*line);
                e.emit(Op::FindStatic { class: spec, name });
                self.args(e, args)?;
                e.at_line(*line);
                e.emit(Op::CallStatic(args.len() as u32));
            }
            Expr::ClassConst { class, name, line } => {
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
                e.at_line(*line);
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
                let l = self.lit(Lit::Str(magic(e, *m).into()));
                e.emit(Op::Lit(l));
            }
            Expr::Clone { .. } | Expr::Throw(..) => {
                let (what, line) = unrun_expr(x).unwrap_or((OBJECTS, e.line));
                e.at_line(line);
                return self.refuse(e, what);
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
                let n = self.var(e, name)?;
                e.emit(Op::Load(n));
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
            Expr::Call { name, args, line } => self.call(e, name, args, *line, false)?,
            Expr::Unary(op, a, line) => {
                self.expr(e, a)?;
                e.at_line(*line);
                e.emit(Op::Unary(*op));
            }
            Expr::Cast(to, a, line) => {
                self.expr(e, a)?;
                e.at_line(*line);
                e.emit(Op::Cast(*to));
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
                        e.emit(Op::Store(n));
                    }
                    _ => {
                        let place = self.path(e, place, true)?;
                        self.expr(e, value)?;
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
                    args,
                    line: at,
                } = &**source
                {
                    let place = self.place(e, place)?;
                    self.call(e, name, args, *at, true)?;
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
                e.emit(Op::NewArray);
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
                        e.emit(Op::Unmatched);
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
            Expr::Refused { what, line } => {
                e.at_line(*line);
                return self.refuse(e, *what);
            }
            Expr::Constant(name, line) => {
                e.at_line(*line);
                return self.refuse(e, format!("the constant {name}"));
            }
        }
        Ok(())
    }
}

/// Whether an expression is one PHP takes as a constant expression, as a parameter's default
/// must be: literals, and operators, arrays and their elements made of them.
fn constant(x: &Expr<'_>) -> bool {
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
            | Expr::Constant(..)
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

/// Whether an expression is `$this` itself.
fn is_this(x: &Expr<'_>) -> bool {
    matches!(x, Expr::Var(b"this", _))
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
fn konst(x: &Expr<'_>) -> Option<Konst> {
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

/// The class statements of a page's top level, its bare blocks' among them, in the order it
/// writes them: the classes declared with the page.
fn top_classes<'a, 's>(stmts: &'a [Stmt<'s>], out: &mut Vec<&'a crate::parse::Class<'s>>) {
    for s in stmts {
        match &s.kind {
            StmtKind::Class(c) => out.push(c),
            StmtKind::Block(b) => top_classes(b, out),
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
        StmtKind::Html(_) | StmtKind::Break(_) | StmtKind::Continue(_) => None,
        StmtKind::Echo(xs) | StmtKind::Global(xs) => exprs(xs),
        StmtKind::Unset(xs) => xs.iter().find_map(unrun_write),
        StmtKind::Expr(x) => unrun_expr(x),
        StmtKind::Return(x) if ctx.ret_ref => x.as_ref().and_then(unrun_ref),
        StmtKind::Return(x) => x.as_ref().and_then(unrun_expr),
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
                            .map(|line| (OBJECTS, line))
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
        StmtKind::Switch { subject, cases } => unrun_expr(subject).or_else(|| {
            cases
                .iter()
                .find_map(|(c, b)| c.as_ref().and_then(unrun_expr).or_else(|| body(b)))
        }),
        StmtKind::Static(decls) => decls
            .iter()
            .find_map(|(_, x)| x.as_ref().and_then(unrun_expr)),
        // PHP rejects a class declared in a method.
        StmtKind::Class(c) if in_method() => Some((REJECTED, c.line)),
        StmtKind::Class(c) => unrun_decl(c),
        StmtKind::Try { .. } => Some((EXCEPTIONS, s.line)),
    }
}

/// Whether an attribute is `#[AllowDynamicProperties]`.
fn allows_dynamic(a: &Attribute<'_>) -> bool {
    a.name.eq_ignore_ascii_case(b"AllowDynamicProperties") && a.args.is_empty()
}

/// A class declaration whp does not run: what it is, and its line. whp runs a class that
/// implements no interface and uses no trait, `final` or not, marked by no attribute but
/// `#[AllowDynamicProperties]`, whose members are properties and constants with no type, static
/// or not, and methods with untyped parameters and no return type, static or not, of any
/// visibility, the constructor's promoted parameters among them; the magic methods but
/// `__construct` and `__destruct` left out. Then its methods' bodies, in order.
fn unrun_decl(c: &crate::parse::Class<'_>) -> Option<(&'static str, u32)> {
    if let Some(a) = c.attributes.first()
        && !c.attributes.iter().all(allows_dynamic)
    {
        return Some(("attributes", a.line));
    }
    if c.kind == ClassKind::Enum {
        return Some(("enums", c.line));
    }
    if RESERVED.contains(&c.name.to_ascii_lowercase().as_slice()) {
        return Some((REJECTED, c.line));
    }
    let plain = Modifiers {
        is_final: c.modifiers.is_final,
        ..Modifiers::default()
    };
    // A parent of PHP's own whp runs only where it is `stdClass`.
    let php_parent = c.extends.iter().any(|p| {
        let key = p.to_ascii_lowercase();
        key != b"stdclass" && builtins::php_has_class(&key)
    });
    if c.kind != ClassKind::Class
        || c.extends.len() > 1
        || php_parent
        || !c.implements.is_empty()
        || c.backing.is_some()
        || c.modifiers != plain
    {
        return Some((CLASSES, c.line));
    }
    // What a member may carry beyond its visibility and `static`.
    let bare = |m: &Modifiers| {
        Modifiers {
            visibility: None,
            is_static: false,
            ..*m
        } == Modifiers::default()
    };
    let mut names: Vec<&[u8]> = Vec::new();
    let mut statics: Vec<&[u8]> = Vec::new();
    let mut methods: Vec<Vec<u8>> = Vec::new();
    for m in &c.members {
        match m {
            Member::Property(p) => {
                if !p.attributes.is_empty() || p.ty.is_some() || !bare(&p.modifiers) {
                    return Some((CLASSES, c.line));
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
                if !k.attributes.is_empty() || k.ty.is_some() || plain != Modifiers::default() {
                    return Some((CLASSES, c.line));
                }
                for (_, value) in &k.items {
                    if new_line(value).is_some() {
                        return Some((REJECTED, k.line));
                    }
                }
            }
            Member::Method(m) => {
                let key = m.name.to_ascii_lowercase();
                if !m.attributes.is_empty()
                    || m.refused.is_some()
                    || m.returns.is_some()
                    || m.body.is_none()
                    || !bare(&m.modifiers)
                    || MAGIC.contains(&key.as_slice())
                {
                    return Some((CLASSES, c.line));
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
                        if !p.attributes.is_empty() || p.ty.is_some() {
                            return Some((CLASSES, c.line));
                        }
                        continue;
                    }
                    if key != b"__construct" {
                        return Some((REJECTED, p.param.line));
                    }
                    let vis = Modifiers {
                        visibility: p.modifiers.visibility,
                        ..Modifiers::default()
                    };
                    if p.modifiers != vis
                        || p.ty.is_some()
                        || !p.attributes.is_empty()
                        || p.param.by_ref.is_some()
                    {
                        return Some((CLASSES, c.line));
                    }
                    if names.contains(&p.param.name) {
                        return Some((REJECTED, p.param.line));
                    }
                    names.push(p.param.name);
                }
                methods.push(key);
            }
            _ => return Some((CLASSES, c.line)),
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
                            .map(|line| (OBJECTS, line))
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
                left.push(Look::Found(OBJECTS, line));
            }
            _ => class(left, c),
        }
    }
    while let Some(look) = left.pop() {
        let x = match look {
            Look::Found(what, line) => return Some((what, line)),
            Look::Expr(x) => x,
            Look::Write(x) => {
                write(&mut left, x);
                continue;
            }
            Look::Ref(Expr::Prop { base, line, .. }) => {
                left.push(Look::Found(OBJECTS, *line));
                left.push(Look::Ref(base));
                continue;
            }
            Look::Ref(Expr::Dim(base, key, _)) => {
                left.extend(key.as_deref().map(Look::Expr));
                left.push(Look::Ref(base));
                continue;
            }
            Look::Ref(x) => x,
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
            Expr::Var(b"this", line) if !in_method() => return Some((THIS_OUTSIDE, *line)),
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
            | Expr::Constant(..) => {}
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
            Expr::New { class: c, args, line } => match c {
                ClassRef::Static | ClassRef::Parent | ClassRef::SelfClass if !in_method() => {
                    return Some((OBJECTS, *line));
                }
                _ => {
                    exprs(&mut left, args);
                    class(&mut left, c);
                }
            },
            Expr::Clone { line, .. } => return Some((OBJECTS, *line)),
            Expr::Throw(_, line) => return Some((EXCEPTIONS, *line)),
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
            } => {
                member(&mut left, name);
                outside_method(&mut left, c, *line);
            }
            Expr::ClassName(c, line) => outside_method(&mut left, c, *line),
            Expr::InstanceOf(a, c, line) => {
                outside_method(&mut left, c, *line);
                left.push(Look::Expr(a));
            }
        }
    }
    None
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
    let rooted = match at {
        Expr::Var(name, _) => (*name != b"this" || in_method()) && *name != GLOBALS,
        Expr::VarVar(..) | Expr::StaticProp { .. } => true,
        _ => false,
    };
    // `$GLOBALS[k]` starts the place where its first step is a key.
    let globals = matches!(at, Expr::Var(name, _) if *name == GLOBALS)
        && matches!(steps.last(), Some((None, Some(_))));
    if !rooted && !globals {
        left.push(Look::Ref(x));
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
fn named_vars<'s>(stmts: &[Stmt<'s>], out: &mut Vec<&'s [u8]>) {
    for s in stmts {
        stmt_vars(s, out);
    }
}

fn name_var<'s>(name: &'s [u8], out: &mut Vec<&'s [u8]>) {
    if name != b"this" && !out.contains(&name) {
        out.push(name);
    }
}

fn stmt_vars<'s>(s: &Stmt<'s>, out: &mut Vec<&'s [u8]>) {
    let exprs =
        |xs: &[Expr<'s>], out: &mut Vec<&'s [u8]>| xs.iter().for_each(|x| expr_vars(x, out));
    match &s.kind {
        StmtKind::Html(_)
        | StmtKind::Break(_)
        | StmtKind::Continue(_)
        | StmtKind::Function(_)
        | StmtKind::Class(_)
        | StmtKind::Try { .. } => {}
        StmtKind::Echo(xs) | StmtKind::Global(xs) | StmtKind::Unset(xs) => exprs(xs, out),
        StmtKind::Expr(x) => expr_vars(x, out),
        StmtKind::Return(x) => x.iter().for_each(|x| expr_vars(x, out)),
        StmtKind::If { arms, otherwise } => {
            for (c, b) in arms {
                expr_vars(c, out);
                named_vars(b, out);
            }
            if let Some(b) = otherwise {
                named_vars(b, out);
            }
        }
        StmtKind::While { cond, body } => {
            named_vars(body, out);
            expr_vars(cond, out);
        }
        StmtKind::DoWhile { body, cond } => {
            named_vars(body, out);
            expr_vars(cond, out);
        }
        StmtKind::For {
            init,
            cond,
            step,
            body,
        } => {
            exprs(init, out);
            named_vars(body, out);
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
            named_vars(body, out);
        }
        StmtKind::Block(b) => named_vars(b, out),
        StmtKind::Switch { subject, cases } => {
            expr_vars(subject, out);
            for (c, _) in cases {
                c.iter().for_each(|c| expr_vars(c, out));
            }
            for (_, b) in cases {
                named_vars(b, out);
            }
        }
        StmtKind::Static(decls) => {
            for (name, init) in decls {
                name_var(name, out);
                init.iter().for_each(|x| expr_vars(x, out));
            }
        }
    }
}

fn target_vars<'s>(t: &AsValue<'s>, out: &mut Vec<&'s [u8]>) {
    match t {
        AsValue::Var(n) => name_var(n, out),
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

fn expr_vars<'s>(x: &Expr<'s>, out: &mut Vec<&'s [u8]>) {
    vars(Names::Expr(x), out)
}

/// The variables `first` names, in order. The parts left are kept on a stack of their own, the
/// next one last, so that no chain of operators, members or elements nests the walk on the
/// thread's.
fn vars<'a, 's>(first: Names<'a, 's>, out: &mut Vec<&'s [u8]>) {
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
            | Expr::Constant(..) => {}
            Expr::Var(n, _) => name_var(n, out),
            Expr::VarVar(a, _)
            | Expr::Unary(_, a, _)
            | Expr::Cast(_, a, _)
            | Expr::Empty(a)
            | Expr::Include(_, a, _)
            | Expr::Print(a, _)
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
        }
    }
}

/// Whether a parameter's default is a `new` of a class named as written, with constant
/// arguments, which PHP makes each time the default is taken.
fn new_default(x: &Expr<'_>) -> bool {
    matches!(x, Expr::New { class: ClassRef::Named(_), args, .. } if args.iter().all(constant))
}
