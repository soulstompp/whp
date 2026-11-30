// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The parser: a page's tokens into statements, one function per production of the grammar the
//! PHP manual describes. A construct whp does not run yet parses to a `Refused` node, or fails
//! with the construct named, so a page is refused whole and never run wrongly.

use winnow::combinator::{alt, delimited, fail, opt, preceded, repeat, separated, terminated};
use winnow::error::ContextError;
use winnow::prelude::*;

use crate::lex::{Cast, Kind, Kw, Magic, Op, Token};
use crate::said::{E_COMPILE_WARNING, E_DEPRECATED, When, note, place};

/// A token as the parser sees it: whitespace, comments and open tags are gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tok<'s> {
    pub kind: Kind,
    pub text: &'s [u8],
    pub line: u32,
}

type In<'a, 's> = &'a [Tok<'s>];
type PResult<T> = winnow::Result<T, ContextError>;

/// The next token, noted as reached: what stops a statement that does not parse is named by the
/// furthest token its parse reached.
fn any<'s>(i: &mut In<'_, 's>) -> PResult<Tok<'s>> {
    if let Some(t) = i.first() {
        reached(t);
    }
    winnow::token::any.parse_next(i)
}

/// Notes `t` as reached by the parser, where it lies further into the page than every token
/// reached before.
fn reached(t: &Tok<'_>) {
    let at = std::ptr::from_ref(t) as usize;
    FURTHEST.with(|f| f.set(f.get().max(at)));
}

/// What a page is refused as when its code nests deeper than PHP's parser takes.
pub const TOO_DEEP: &str = "code nested deeper than PHP parses";

/// The name `exit` and `die` are called by.
pub const EXIT: &[u8] = b"exit";

/// The most symbols PHP's parser holds at once, counted from a page's top level, read off the
/// oracle: each construct holds the tokens and the finished parts written before the part being
/// read, and a page that would hold more is a parse error.
const PHP_HEIGHT: u32 = 9997;

thread_local! {
    /// The symbols held by the constructs the parser is inside.
    static HEIGHT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// How many expressions and statements the parser is inside.
    static NESTED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// The line where the page went past PHP's height, once it has.
    static OVER: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    /// The most symbols held at once while the page was parsed.
    static PEAK: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// The furthest token of the page the parser has reached, by its address.
    static FURTHEST: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The `precision` a float literal joined to a string as the page is read is written at.
    static JOIN_PRECISION: std::cell::Cell<i64> =
        const { std::cell::Cell::new(crate::print::PRECISION) };
    /// Whether the statements being parsed are in a namespace other than the global one.
    static IN_NAMESPACE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The names a `use const` of the block being parsed has imported so far, as written.
    static CONST_ALIASES: std::cell::RefCell<Vec<Vec<u8>>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Where a `declare` read next at the page's top level stands among its statements.
    static LEADING: std::cell::Cell<Place> = const { std::cell::Cell::new(Place::First) };
    /// Whether the code being read is an assertion read again to be written back as PHP writes
    /// it: every constant and class keeps its name as written, none folded to its value.
    static AS_WRITTEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Where a `declare` stands: among the page's first statements, which only `declare`s and empty
/// statements come before; there, with a shebang line before them; or anywhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    First,
    AfterShebang,
    Later,
}

/// Marks a `declare` read at the page's top level with where it stands, and notes whether the
/// statement `s`, begun by token `first`, leaves the statements after it among the first:
/// another `declare`, an empty statement, or a shebang line alone as the page's first.
fn lead(s: &mut Stmt<'_>, first: Tok<'_>, page_first: bool) {
    let here = LEADING.with(|l| l.get());
    match &mut s.kind {
        StmtKind::Declare { place, block, .. } => {
            *place = here;
            if block.is_some() {
                LEADING.with(|l| l.set(Place::Later));
            }
        }
        StmtKind::Block(b)
            if b.is_empty() && matches!(first.kind, Kind::Char(b';') | Kind::CloseTag) => {}
        StmtKind::Html(text)
            if page_first
                && text.starts_with(b"#!")
                && text
                    .iter()
                    .position(|&c| c == b'\n')
                    .is_some_and(|n| n + 1 == text.len()) =>
        {
            LEADING.with(|l| l.set(Place::AfterShebang));
        }
        _ => LEADING.with(|l| l.set(Place::Later)),
    }
}

/// Whether a `use const` of the block being parsed has imported `name` so far.
fn const_imported(name: &[u8]) -> bool {
    CONST_ALIASES.with(|c| c.borrow().iter().any(|a| a == name))
}

/// Marks the page as nested too deep at the next token, and fails.
fn too_deep<T>(i: &In<'_, '_>) -> PResult<T> {
    if OVER.with(|o| o.get()).is_none() {
        let line = i.first().map_or(0, |t| t.line);
        OVER.with(|o| o.set(Some(line)));
    }
    Err(ContextError::new())
}

/// Fails where `more` symbols on top of those held would pass PHP's height, or where the page
/// has passed it already.
fn fits(i: &In<'_, '_>, more: u32) -> PResult<()> {
    if OVER.with(|o| o.get()).is_some() || HEIGHT.with(|h| h.get()) + more > PHP_HEIGHT {
        return too_deep(i);
    }
    Ok(())
}

/// Runs `f` inside a construct holding `held` symbols before the part `f` reads, which holds one
/// at least.
fn within<'a, 's: 'a, T>(
    i: &mut In<'a, 's>,
    held: u32,
    mut f: impl FnMut(&mut In<'a, 's>) -> PResult<T>,
) -> PResult<T> {
    fits(i, held + 1)?;
    let now = HEIGHT.with(|h| h.get()) + held;
    HEIGHT.with(|h| h.set(now));
    PEAK.with(|p| p.set(p.get().max(now)));
    let r = f(i);
    HEIGHT.with(|h| h.set(h.get() - held));
    r
}

/// Runs `f`, one expression or statement further in. Each is read inside a construct whose tokens
/// PHP holds, but for a statement at the page's top and its expression, so no page PHP parses
/// nests more deeply than its height and those two.
fn nested<'a, 's: 'a, T>(
    i: &mut In<'a, 's>,
    f: impl FnOnce(&mut In<'a, 's>) -> PResult<T>,
) -> PResult<T> {
    if NESTED.with(|n| n.get()) >= PHP_HEIGHT + 2 {
        return too_deep(i);
    }
    NESTED.with(|n| n.set(n.get() + 1));
    let r = f(i);
    NESTED.with(|n| n.set(n.get() - 1));
    r
}

/// A statement, the line it begins on and the line of its last token.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt<'s> {
    pub line: u32,
    pub kind: StmtKind<'s>,
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind<'s> {
    Html(&'s [u8]),
    Echo(Vec<Expr<'s>>),
    Expr(Expr<'s>),
    If {
        arms: Vec<(Expr<'s>, Vec<Stmt<'s>>)>,
        otherwise: Option<Vec<Stmt<'s>>>,
    },
    While {
        cond: Expr<'s>,
        body: Vec<Stmt<'s>>,
    },
    DoWhile {
        body: Vec<Stmt<'s>>,
        cond: Expr<'s>,
    },
    For {
        init: Vec<Expr<'s>>,
        cond: Vec<Expr<'s>>,
        step: Vec<Expr<'s>>,
        body: Vec<Stmt<'s>>,
    },
    Foreach {
        subject: Expr<'s>,
        /// What the key is written to: a variable, or a variable whose name is computed.
        key: Option<AsValue<'s>>,
        value: AsValue<'s>,
        /// The line of the `&` before the value, when the value is taken by reference.
        by_ref: Option<u32>,
        body: Vec<Stmt<'s>>,
    },
    /// `break`, with how many loops it leaves.
    Break(u32),
    /// `continue`, with how many loops it leaves, and where its keyword stands in the page's
    /// source, which orders what PHP says of it as it compiles it.
    Continue(u32, usize),
    /// The value returned, and the line PHP names for it: the line its tokens are on, 0 where
    /// they span lines.
    Return(Option<Expr<'s>>, u32),
    Function(Function<'s>),
    Unset(Vec<Expr<'s>>),
    Block(Vec<Stmt<'s>>),
    /// `switch`: its subject, and each case's condition (none for `default`) with its statements.
    Switch {
        subject: Expr<'s>,
        #[allow(clippy::type_complexity)]
        cases: Vec<(Option<Expr<'s>>, Vec<Stmt<'s>>)>,
    },
    /// `static $a = value, $b;`: each variable, and the value it starts with.
    Static(Vec<(&'s [u8], Option<Expr<'s>>)>),
    /// `global $a, $b;`: each variable, a variable or one whose name is computed (`global $$n`).
    Global(Vec<Expr<'s>>),
    /// `const A = 1, B = A + 1;` at the top level: each constant's name, its value, and the line
    /// of its name.
    #[allow(clippy::type_complexity)]
    Const(Vec<(&'s [u8], Expr<'s>, u32)>),
    /// A class, an interface, a trait or an enum.
    Class(Class<'s>),
    /// `try { … } catch (A | B $e) { … } finally { … }`.
    Try {
        body: Vec<Stmt<'s>>,
        catches: Vec<Catch<'s>>,
        finally: Option<Vec<Stmt<'s>>>,
    },
    /// `namespace Name;`, `namespace Name {` or `namespace {`: the name as written, none for the
    /// global namespace, and whether it is braced. A braced namespace's statements follow it at
    /// the page's top level, up to its [`StmtKind::NamespaceEnd`].
    Namespace {
        name: Option<&'s [u8]>,
        braced: bool,
    },
    /// The `}` that closes a braced namespace.
    NamespaceEnd,
    /// `use …;` at the page's top level: the names it imports, in the order it writes them.
    Use(Vec<Import<'s>>),
    /// `declare(…)`: its directives in order, the statements of its block where it has one, and
    /// where it stands.
    Declare {
        directives: Vec<Directive<'s>>,
        block: Option<Vec<Stmt<'s>>>,
        place: Place,
    },
}

/// One directive of a `declare`: its name as written, its value and the line of its name.
#[derive(Debug, Clone, PartialEq)]
pub struct Directive<'s> {
    pub name: &'s [u8],
    pub value: Expr<'s>,
    pub line: u32,
}

/// What a `use` imports a name as: a class (or a namespace, as a prefix), a function or a
/// constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UseKind {
    Class,
    Function,
    Const,
}

/// One name a `use` imports: its kind, the prefix of the group it is written in (without its
/// leading `\`), its name as written (without a leading `\`), its alias, and the line of its
/// name.
#[derive(Debug, Clone, PartialEq)]
pub struct Import<'s> {
    pub kind: UseKind,
    pub prefix: Option<&'s [u8]>,
    pub name: &'s [u8],
    pub alias: Option<&'s [u8]>,
    pub line: u32,
}

impl Import<'_> {
    /// The name the import is reached by: its alias, or else the last part of its name.
    pub fn alias_or_last(&self) -> &[u8] {
        self.alias.unwrap_or_else(|| {
            let at = self
                .name
                .iter()
                .rposition(|&b| b == b'\\')
                .map_or(0, |p| p + 1);
            &self.name[at..]
        })
    }

    /// The full name it imports, as written: the group's prefix and its name.
    pub fn target(&self) -> Vec<u8> {
        match self.prefix {
            Some(p) => [p, b"\\", self.name].concat(),
            None => self.name.to_vec(),
        }
    }
}

/// How a page writes a function's name: `f`, `A\f`, `\A\f` or `namespace\f`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Unqualified,
    Qualified,
    Fully,
    Relative,
}

/// One `catch`: the classes it takes, the variable it binds if any, and its line.
#[derive(Debug, Clone, PartialEq)]
pub struct Catch<'s> {
    pub types: Vec<&'s [u8]>,
    pub var: Option<&'s [u8]>,
    pub body: Vec<Stmt<'s>>,
    pub line: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Protected,
    Private,
}

/// The modifiers written before a class, a member or a promoted parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub visibility: Option<Visibility>,
    /// `private(set)` or `protected(set)`: who may write the property.
    pub set_visibility: Option<Visibility>,
    pub is_static: bool,
    pub is_abstract: bool,
    pub is_final: bool,
    pub is_readonly: bool,
    /// The line of a modifier written twice, or of a second visibility, which PHP rejects.
    pub repeated: Option<u32>,
}

impl Modifiers {
    pub fn any(&self) -> bool {
        *self != Modifiers::default()
    }
}

/// A type of one name, or its nullable form `?Name`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Type<'s> {
    pub name: &'s [u8],
    pub nullable: bool,
    pub line: u32,
}

/// A type a function's parameter or return declares, as written: its names in order, whether it
/// is written `?T`, what in it whp does not run or PHP cannot read, and the line it begins on.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeDecl<'s> {
    pub names: Vec<TypeName<'s>>,
    pub nullable: bool,
    pub unrun: Option<&'static str>,
    pub line: u32,
}

/// A name in a type, as written, whether it is unqualified, and the intersection it is in:
/// 0 for none, and one number for each intersection of the type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeName<'s> {
    pub text: &'s [u8],
    pub plain: bool,
    pub group: u16,
}

impl<'s> TypeDecl<'s> {
    /// The type as one name or its nullable form, where it is one.
    pub fn single(&self) -> Option<Type<'s>> {
        match self.names[..] {
            [n] if n.group == 0 && self.unrun.is_none() => Some(Type {
                name: n.text,
                nullable: self.nullable,
                line: self.line,
            }),
            _ => None,
        }
    }

    /// Its names lowercased, each with its intersection, as written.
    pub fn spelled(&self) -> Vec<(Vec<u8>, u16)> {
        self.names
            .iter()
            .map(|n| (n.text.to_ascii_lowercase(), n.group))
            .collect()
    }
}

/// One attribute of a `#[…]`: its name, its arguments, and the line of its `#[`.
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute<'s> {
    pub name: &'s [u8],
    pub args: Vec<Expr<'s>>,
    pub line: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClassKind {
    #[default]
    Class,
    Interface,
    Trait,
    Enum,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Class<'s> {
    pub kind: ClassKind,
    pub name: &'s [u8],
    pub attributes: Vec<Attribute<'s>>,
    pub modifiers: Modifiers,
    pub extends: Vec<&'s [u8]>,
    pub implements: Vec<&'s [u8]>,
    /// An enum's backing type, `int` or `string`.
    pub backing: Option<Type<'s>>,
    pub members: Vec<Member<'s>>,
    /// The line of its first modifier or its keyword.
    pub line: u32,
    /// The line of its keyword, `class`, `interface`, `trait` or `enum`.
    pub keyword: u32,
    /// The line of its closing `}`.
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Member<'s> {
    Property(Property<'s>),
    Const(Const<'s>),
    Method(Method<'s>),
    Use(TraitUse<'s>),
    /// An enum's `case A;` or `case A = value;`.
    Case {
        name: &'s [u8],
        value: Option<Expr<'s>>,
        line: u32,
    },
}

/// `public int $a = 1, $b;`: each property and its default.
#[derive(Debug, Clone, PartialEq)]
pub struct Property<'s> {
    pub attributes: Vec<Attribute<'s>>,
    pub modifiers: Modifiers,
    pub ty: Option<TypeDecl<'s>>,
    #[allow(clippy::type_complexity)]
    pub items: Vec<(&'s [u8], Option<Expr<'s>>)>,
    pub line: u32,
}

/// `const A = 1, B = 2;` in a class.
#[derive(Debug, Clone, PartialEq)]
pub struct Const<'s> {
    pub attributes: Vec<Attribute<'s>>,
    pub modifiers: Modifiers,
    pub ty: Option<Type<'s>>,
    pub items: Vec<(&'s [u8], Expr<'s>)>,
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Method<'s> {
    pub attributes: Vec<Attribute<'s>>,
    pub modifiers: Modifiers,
    pub name: &'s [u8],
    pub params: Vec<MethodParam<'s>>,
    pub returns: Option<TypeDecl<'s>>,
    /// None for an abstract or interface method, written with `;`.
    pub body: Option<Vec<Stmt<'s>>>,
    pub line: u32,
    /// The line of its `function` keyword.
    pub keyword: u32,
    /// The line of its closing `}` or its `;`.
    pub end: u32,
    /// The line of the `&` before the name, when the method returns by reference.
    pub by_ref: Option<u32>,
    /// A part of the declaration whp does not run yet, and its line.
    pub refused: Option<(&'static str, u32)>,
}

/// A method's parameter: promoted to a property where it has modifiers.
#[derive(Debug, Clone, PartialEq)]
pub struct MethodParam<'s> {
    pub param: Param<'s>,
    pub attributes: Vec<Attribute<'s>>,
    pub modifiers: Modifiers,
}

/// `use A, B { A::m insteadof B; m as protected n; }` in a class.
#[derive(Debug, Clone, PartialEq)]
pub struct TraitUse<'s> {
    pub traits: Vec<&'s [u8]>,
    pub rules: Vec<TraitRule<'s>>,
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TraitRule<'s> {
    /// `T::m insteadof A, B;`
    InsteadOf {
        trait_name: &'s [u8],
        method: &'s [u8],
        instead_of: Vec<&'s [u8]>,
    },
    /// `T::m as protected n;`, `m as n;`, `m as private;`
    Alias {
        trait_name: Option<&'s [u8]>,
        method: &'s [u8],
        visibility: Option<Visibility>,
        alias: Option<&'s [u8]>,
        /// A modifier written in the visibility's place but a visibility, `static`, `abstract`,
        /// `final` or `readonly`, and its line.
        modifier: Option<(Kw, u32)>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function<'s> {
    pub name: &'s [u8],
    pub params: Vec<Param<'s>>,
    /// Its return type, as written.
    pub returns: Option<TypeDecl<'s>>,
    pub body: Vec<Stmt<'s>>,
    pub line: u32,
    /// The line of its closing `}`, where a call that runs off its end returns.
    pub end: u32,
    /// The line of the `&` before the name, when the function returns by reference.
    pub by_ref: Option<u32>,
    /// A part of the declaration whp does not run yet, and its line.
    pub refused: Option<(&'static str, u32)>,
}

/// A closure, `function (…) use (…) { … }`, or an arrow function, `fn (…) => …`, whose body is
/// one `return` of its expression.
#[derive(Debug, Clone, PartialEq)]
pub struct Closure<'s> {
    pub params: Vec<Param<'s>>,
    /// The variables a closure's `use` takes, in order; an arrow function names none.
    pub uses: Vec<Capture<'s>>,
    pub returns: Option<TypeDecl<'s>>,
    pub body: Vec<Stmt<'s>>,
    pub arrow: bool,
    pub is_static: bool,
    /// The line of the `&` before its parameters, when it returns by reference.
    pub by_ref: Option<u32>,
    /// The line of its `function` or `fn` keyword.
    pub line: u32,
    /// The line of its closing `}`, or of its arrow's body.
    pub end: u32,
    /// A part of the declaration whp does not run yet, or PHP rejects, and its line.
    pub refused: Option<(&'static str, u32)>,
}

/// A variable a closure's `use` takes: its name, whether by reference, and its line.
#[derive(Debug, Clone, PartialEq)]
pub struct Capture<'s> {
    pub name: &'s [u8],
    pub by_ref: bool,
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param<'s> {
    pub name: &'s [u8],
    /// Its type, as written.
    pub ty: Option<TypeDecl<'s>>,
    /// The line of its name, where PHP reports a call that leaves it out.
    pub line: u32,
    pub default: Option<Expr<'s>>,
    /// The line of the `&` before the name, when the parameter is taken by reference.
    pub by_ref: Option<u32>,
    /// Whether its default names a constant, which PHP reads as the call takes the default.
    pub default_names: bool,
    /// Whether it is variadic, `...$name`, collecting the arguments past those before it.
    pub variadic: bool,
}

/// An item of an array literal: its key if it names one, and its value.
#[derive(Debug, Clone, PartialEq)]
pub struct Item<'s> {
    pub key: Option<Expr<'s>>,
    pub value: Expr<'s>,
    /// The line of the `&` before the value, when the value is taken by reference.
    pub by_ref: Option<u32>,
}

/// What a `foreach` writes each value to: a variable, a variable whose name is computed, a
/// property, or the places of a list.
#[derive(Debug, Clone, PartialEq)]
pub enum AsValue<'s> {
    Var(&'s [u8]),
    /// `$$name` or `${expr}`.
    Named(Expr<'s>),
    /// A property, or an element of one.
    Place(Expr<'s>),
    List(Pattern<'s>),
}

/// A list on the left of `=` or after `as`, `[…]` or `list(…)`: its places in order, `None` for
/// each one left out, and the line of its opening bracket.
#[derive(Debug, Clone, PartialEq)]
pub struct Pattern<'s> {
    pub places: Vec<Option<ListPlace<'s>>>,
    pub line: u32,
}

/// One place of a list: the key it reads, if it names one, what it writes, and the line of the
/// `&` before it, when the place is bound by reference.
#[derive(Debug, Clone, PartialEq)]
pub struct ListPlace<'s> {
    pub key: Option<Expr<'s>>,
    pub target: Target<'s>,
    pub by_ref: Option<u32>,
}

/// What a list's place writes: a variable or an element, or the places of a list inside it.
#[derive(Debug, Clone, PartialEq)]
pub enum Target<'s> {
    Place(Expr<'s>),
    List(Pattern<'s>),
}

impl Pattern<'_> {
    /// Whether a place of the list, or of a list inside it, is bound by reference.
    pub fn has_ref(&self) -> bool {
        self.places.iter().flatten().any(|p| {
            p.by_ref.is_some() || matches!(&p.target, Target::List(inner) if inner.has_ref())
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Concat,
    Equal,
    NotEqual,
    Identical,
    NotIdentical,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    Spaceship,
    And,
    Or,
    Xor,
    BitAnd,
    BitOr,
    BitXor,
    ShiftLeft,
    ShiftRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Not,
    Neg,
    Plus,
    BitNot,
    /// `@`: what its operand raises is kept out of the page while it runs.
    Silence,
}

/// What a cast makes of its operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastTo {
    Int,
    Float,
    Str,
    Bool,
    Array,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncludeKind {
    Include,
    IncludeOnce,
    Require,
    RequireOnce,
}

/// A piece of an interpolated string.
#[derive(Debug, Clone, PartialEq)]
pub enum Part<'s> {
    Text(Vec<u8>),
    Expr(Expr<'s>),
}

/// An expression. Its derived `Debug`, `Clone` and `PartialEq` go into it on the thread's stack,
/// and only tests use them, on small pages; it is let go by a loop of its own.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr<'s> {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Vec<u8>),
    Interp(Vec<Part<'s>>, u32),
    Var(&'s [u8], u32),
    /// A variable whose name is computed when it runs: `$$name`, `${expr}`, and the line of
    /// its `$`.
    VarVar(Box<Expr<'s>>, u32),
    /// `base[key]`; a missing key is `base[]`, which only an assignment may name.
    Dim(Box<Expr<'s>>, Option<Box<Expr<'s>>>, u32),
    /// A call of a function by its name: as written, without the leading `\` of a fully
    /// qualified name or the `namespace\` of a relative one, and how it was written; `ends` is
    /// the line its last argument ends on where that is a value as written, else 0. For
    /// `call_user_func()` and `call_user_func_array()`, `ends` is the line PHP's compiler is on
    /// once it has compiled the arguments after the callable, 0 for none, and `callable` the line
    /// it is on once it has compiled the callable ([`leaves_of`]); `callable` is 0 for any other.
    Call {
        name: &'s [u8],
        form: Form,
        args: Vec<Expr<'s>>,
        line: u32,
        ends: u32,
        callable: u32,
    },
    Unary(UnOp, Box<Expr<'s>>, u32),
    Cast(CastTo, Box<Expr<'s>>, u32),
    Bin(BinOp, Box<Expr<'s>>, Box<Expr<'s>>, u32),
    Coalesce(Box<Expr<'s>>, Box<Expr<'s>>),
    Ternary(Box<Expr<'s>>, Option<Box<Expr<'s>>>, Box<Expr<'s>>),
    Assign(Box<Expr<'s>>, Box<Expr<'s>>, u32),
    /// `place = &source`, and the line of its `&`.
    AssignRef(Box<Expr<'s>>, Box<Expr<'s>>, u32),
    AssignOp(BinOp, Box<Expr<'s>>, Box<Expr<'s>>, u32),
    /// `place ??= value`: the value is computed and written only where the place reads null.
    AssignCoalesce(Box<Expr<'s>>, Box<Expr<'s>>, u32),
    IncDec {
        pre: bool,
        inc: bool,
        place: Box<Expr<'s>>,
        line: u32,
    },
    /// An array literal, and whether it is written `[…]` rather than `array(…)`: only the first
    /// may be a list.
    Array(Vec<Item<'s>>, u32, bool),
    /// `list(…)`, or `[…]` with an item left out, whether it is written `[…]`, and its line:
    /// only the left of `=` or a `foreach`'s `as` may hold one.
    List(Vec<Option<Item<'s>>>, bool, u32),
    /// `list = value`, and the line of its `=`.
    Destructure(Pattern<'s>, Box<Expr<'s>>, u32),
    /// `match`, the line of its keyword, and the lines of the `)` that ends its subject and of
    /// the `}` that ends its arms.
    Match {
        subject: Box<Expr<'s>>,
        arms: Vec<(Option<Vec<Expr<'s>>>, Expr<'s>)>,
        line: u32,
        subject_end: u32,
        end: u32,
    },
    Isset(Vec<Expr<'s>>),
    Empty(Box<Expr<'s>>),
    Include(IncludeKind, Box<Expr<'s>>, u32),
    Print(Box<Expr<'s>>, u32),
    Dir,
    File,
    Line(u32),
    Refused {
        what: &'static str,
        line: u32,
    },
    /// An argument `...value`, spread over the call's parameters, and the line of its `...`.
    Spread(Box<Expr<'s>>, u32),
    /// An argument `name: value`, passed by its parameter's name, and the line of its name.
    Named {
        name: &'s [u8],
        value: Box<Expr<'s>>,
        line: u32,
    },
    /// A constant read when it runs: its name as written, without a leading `\` or
    /// `namespace\`, how it is written, and its line.
    ConstName {
        name: &'s [u8],
        form: Form,
        line: u32,
    },
    /// `new C(args)`, and the line of `new`.
    New {
        class: ClassRef<'s>,
        args: Vec<Expr<'s>>,
        line: u32,
    },
    /// `base->name` or `base?->name`, and the line of its arrow.
    Prop {
        base: Box<Expr<'s>>,
        name: MemberName<'s>,
        nullsafe: bool,
        line: u32,
    },
    /// `base->name(args)` or `base?->name(args)`, and the line of its arrow.
    MethodCall {
        base: Box<Expr<'s>>,
        name: MemberName<'s>,
        args: Vec<Expr<'s>>,
        nullsafe: bool,
        line: u32,
    },
    /// `C::$name`, and the line of its `::`.
    StaticProp {
        class: ClassRef<'s>,
        name: MemberName<'s>,
        line: u32,
    },
    /// `C::name(args)`, and the line of its `::`.
    StaticCall {
        class: ClassRef<'s>,
        name: MemberName<'s>,
        args: Vec<Expr<'s>>,
        line: u32,
    },
    /// `C::NAME` or `C::{expr}`, the line its name ends on, and the line of its class.
    ClassConst {
        class: ClassRef<'s>,
        name: MemberName<'s>,
        line: u32,
        class_line: u32,
    },
    /// `C::class`, and the line of its `::`.
    ClassName(ClassRef<'s>, u32),
    /// `value instanceof C`, and the line of `instanceof`.
    InstanceOf(Box<Expr<'s>>, ClassRef<'s>, u32),
    /// `clone $x`, `clone($x)` or `clone($x, [...])`, and the line of `clone`.
    Clone {
        subject: Box<Expr<'s>>,
        with: Option<Box<Expr<'s>>>,
        line: u32,
    },
    /// `throw value`, and the line of `throw`.
    Throw(Box<Expr<'s>>, u32),
    /// `(object) value`, and the line of the cast.
    ObjectCast(Box<Expr<'s>>, u32),
    /// `__CLASS__`, `__FUNCTION__`, `__METHOD__` or `__TRAIT__`, and its line.
    Magic(Magic, u32),
    /// A closure or an arrow function.
    Closure(Box<Closure<'s>>),
    /// A call of a value: `$f(args)`, `(expr)(args)`, `f()(args)`, and the line of its `(`.
    CallValue {
        callee: Box<Expr<'s>>,
        args: Vec<Expr<'s>>,
        line: u32,
    },
    /// The `...` of a first-class callable, `f(...)`, its call's only argument, and its line.
    Fcc(u32),
    /// `yield`, `yield value` or `yield key => value`, and the line of `yield`.
    Yield {
        key: Option<Box<Expr<'s>>>,
        value: Option<Box<Expr<'s>>>,
        line: u32,
    },
    /// `yield from value`, and the line of `yield`.
    YieldFrom(Box<Expr<'s>>, u32),
    /// `value |> callable`, and the line of `|>`. Where `direct`, the callable was a first-class
    /// callable of a function or a method, and `call` is that call given the value; else `call`
    /// is the callable, called with the value.
    Pipe {
        value: Box<Expr<'s>>,
        call: Box<Expr<'s>>,
        direct: bool,
        line: u32,
    },
    /// The only argument of a pipe's direct call: the pipe's value, under the `raise` operands
    /// the call's finding leaves on the stack.
    Piped {
        raise: u32,
        line: u32,
    },
}

/// The class a `new`, a `::` or an `instanceof` names.
#[derive(Debug, Clone, PartialEq)]
pub enum ClassRef<'s> {
    Named(&'s [u8]),
    SelfClass,
    Parent,
    Static,
    /// A value naming the class, or an object of it.
    Dynamic(Box<Expr<'s>>),
}

/// A member's name: as written, or computed (`$name`, `{expr}`).
#[derive(Debug, Clone, PartialEq)]
pub enum MemberName<'s> {
    Named(&'s [u8]),
    Dynamic(Box<Expr<'s>>),
}

impl Expr<'_> {
    /// A place an assignment may write: a variable, a property, or an element of one at any
    /// depth.
    pub fn is_place(&self) -> bool {
        let mut at = self;
        loop {
            match at {
                Expr::Var(..) | Expr::VarVar(..) | Expr::StaticProp { .. } => return true,
                Expr::Prop { nullsafe, .. } => return !nullsafe,
                Expr::Dim(base, _, _) => at = base,
                _ => return false,
            }
        }
    }

    /// Whether it is a chain of members and elements with a `?->` in it.
    pub fn nullsafe_chain(&self) -> bool {
        let mut at = self;
        loop {
            match at {
                Expr::Prop { base, nullsafe, .. } | Expr::MethodCall { base, nullsafe, .. } => {
                    if *nullsafe {
                        return true;
                    }
                    at = base;
                }
                Expr::Dim(base, _, _) => at = base,
                _ => return false,
            }
        }
    }
}

/// Whether PHP calls a value written as `base` followed by `(`: a variable, an element, a
/// property, a static property, a string, an array, a closure, or what a call gives.
fn is_callee(base: &Expr<'_>) -> bool {
    matches!(
        base,
        Expr::Var(..)
            | Expr::VarVar(..)
            | Expr::Dim(..)
            | Expr::Prop { .. }
            | Expr::StaticProp { .. }
            | Expr::Str(_)
            | Expr::Interp(..)
            | Expr::Array(..)
            | Expr::Closure(_)
            | Expr::Call { .. }
            | Expr::MethodCall { .. }
            | Expr::StaticCall { .. }
            | Expr::CallValue { .. }
    )
}

/// Why a page could not be parsed: the line, and what was found there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: u32,
    pub what: String,
}

/// The parser's view of a page's tokens.
pub fn significant<'s>(src: &'s [u8], tokens: &[Token]) -> Vec<Tok<'s>> {
    tokens
        .iter()
        .filter(|t| {
            !matches!(
                t.kind,
                Kind::Whitespace | Kind::Comment | Kind::DocComment | Kind::OpenTag
            )
        })
        .map(|t| Tok {
            kind: t.kind,
            text: t.text(src),
            line: t.line,
        })
        .collect()
}

/// The first parse error PHP raises in a page's tokens that whp knows the words of, and its line:
/// a comment not closed, a decimal number written with a leading zero and a digit octal has not,
/// an argument list opened with a comma, a `new` of a class's member, a trait or an interface that
/// implements, a trait that extends.
pub(crate) fn misread(src: &[u8], tokens: &[Token], toks: &[Tok<'_>]) -> Option<(Vec<u8>, u32)> {
    let mut found: Vec<(u32, Vec<u8>)> = Vec::new();
    if let Some(t) = tokens.iter().find(|t| {
        let s = t.text(src);
        matches!(t.kind, Kind::Comment | Kind::DocComment)
            && s.starts_with(b"/*")
            && (s.len() < 4 || !s.ends_with(b"*/"))
    }) {
        let text = format!("Unterminated comment starting line {}", t.line);
        found.push((t.line, text.into_bytes()));
    }
    let unexpected = |t: &Tok<'_>, then: &str| -> Vec<u8> {
        let what = match t.kind {
            Kind::String => format!("identifier \"{}\"", String::from_utf8_lossy(t.text)),
            _ => format!("token \"{}\"", String::from_utf8_lossy(t.text)),
        };
        format!("syntax error, unexpected {what}{then}").into_bytes()
    };
    let named = |t: Option<&Tok<'_>>| {
        t.is_some_and(|t| {
            matches!(
                t.kind,
                Kind::String | Kind::NameQualified | Kind::NameFullyQualified | Kind::NameRelative
            )
        })
    };
    for (n, t) in toks.iter().enumerate() {
        let at = |k: usize| toks.get(n + k);
        let back = |k: usize| n.checked_sub(k).and_then(|j| toks.get(j));
        let declares = matches!(
            back(2).map(|b| b.kind),
            Some(Kind::Keyword(Kw::Function | Kw::Fn) | Kind::AmpVar | Kind::AmpNotVar)
        );
        match t.kind {
            Kind::LNumber | Kind::DNumber
                if t.text.len() > 1
                    && t.text[0] == b'0'
                    && t.text.iter().all(|&b| b.is_ascii_digit() || b == b'_')
                    && t.text.iter().any(|&b| b == b'8' || b == b'9') =>
            {
                found.push((t.line, b"Invalid numeric literal".to_vec()));
            }
            Kind::Char(b'(')
                if at(1).is_some_and(|c| c.kind == Kind::Char(b','))
                    && (matches!(
                        back(1).map(|b| b.kind),
                        Some(Kind::Variable | Kind::Keyword(Kw::Isset))
                    ) || (named(back(1)) && !declares)) =>
            {
                let c = at(1).expect("a comma");
                found.push((c.line, unexpected(c, "")));
            }
            Kind::Keyword(Kw::New)
                if (named(at(1)) || at(1).is_some_and(|c| c.kind == Kind::Keyword(Kw::Static)))
                    && at(2).is_some_and(|c| c.kind == Kind::Op(Op::DoubleColon))
                    && at(3).is_some_and(|c| {
                        matches!(c.kind, Kind::String | Kind::Keyword(Kw::Class))
                    }) =>
            {
                let c = at(3).expect("a name");
                found.push((c.line, unexpected(c, ", expecting variable or \"$\"")));
            }
            Kind::Keyword(Kw::Trait | Kw::Interface)
                if at(1).is_some_and(|c| c.kind == Kind::String)
                    && at(2).is_some_and(|c| {
                        c.kind == Kind::Keyword(Kw::Implements)
                            || (t.kind == Kind::Keyword(Kw::Trait)
                                && c.kind == Kind::Keyword(Kw::Extends))
                    }) =>
            {
                let c = at(2).expect("a keyword");
                found.push((c.line, unexpected(c, ", expecting \"{\"")));
            }
            _ => {}
        }
    }
    found
        .into_iter()
        .min_by_key(|&(line, _)| line)
        .map(|(line, text)| (text, line))
}

/// Parses a page's significant tokens into its statements: every statement up to the first that
/// does not parse, and why that one does not, if there is one.
pub fn parse_page<'s>(toks: &[Tok<'s>]) -> (Vec<Stmt<'s>>, Option<ParseError>) {
    let mut input: In<'_, 's> = toks;
    crate::said::clear();
    crate::said::take_stops();
    HEIGHT.with(|h| h.set(0));
    NESTED.with(|n| n.set(0));
    OVER.with(|o| o.set(None));
    PEAK.with(|p| p.set(0));
    FURTHEST.with(|f| f.set(0));
    IN_NAMESPACE.with(|n| n.set(false));
    CONST_ALIASES.with(|c| c.borrow_mut().clear());
    LEADING.with(|l| l.set(Place::First));
    let mut stmts: Vec<Stmt<'s>> = Vec::new();
    top_statements(&mut input, &mut stmts, false);
    if let Some(line) = OVER.with(|o| o.take()) {
        let what = TOO_DEEP.to_string();
        return (stmts, Some(ParseError { line, what }));
    }
    if input.is_empty() {
        return (stmts, None);
    }
    let at = toks.len() - input.len();
    let far = furthest(toks).filter(|&far| far >= at).unwrap_or(at);
    (stmts, Some(explain(toks, at, far)))
}

/// Where in `toks` the parser reached furthest, if it reached any of them.
fn furthest(toks: &[Tok<'_>]) -> Option<usize> {
    let base = toks.as_ptr() as usize;
    let at = FURTHEST.with(|f| f.get()).checked_sub(base)? / size_of::<Tok<'_>>();
    (at < toks.len()).then_some(at)
}

/// The most symbols the constructs of the page [`parse_page`] parsed last on this thread held at
/// once: how deep its code nests, a chain along its first operands not counted.
pub fn deepest() -> u32 {
    PEAK.with(|p| p.get())
}

/// Sets the `precision` the pages parsed next on this thread join float literals to strings at,
/// as PHP's compiler joins them as it reads the page.
pub(crate) fn join_at(precision: i64) {
    JOIN_PRECISION.with(|p| p.set(precision));
}

/// top_statement: the statements of a page's top level, or of a braced namespace's where
/// `braced`, into `out`, up to the first that does not parse, or a braced namespace's `}`. A
/// namespace's declaration is a statement of its own, and a braced one's statements follow it,
/// then its end.
fn top_statements<'s>(i: &mut In<'_, 's>, out: &mut Vec<Stmt<'s>>, braced: bool) {
    loop {
        let Some(first) = i.first().copied() else {
            return;
        };
        if braced && first.kind == Kind::Char(b'}') {
            return;
        }
        let start = *i;
        if first.kind == Kind::Keyword(Kw::Namespace) {
            let Ok((name, has_body)) = namespace_header(i) else {
                *i = start;
                return;
            };
            out.push(Stmt {
                line: first.line,
                kind: StmtKind::Namespace {
                    name,
                    braced: has_body,
                },
                end: first.line,
            });
            LEADING.with(|l| l.set(Place::Later));
            IN_NAMESPACE.with(|n| n.set(name.is_some()));
            CONST_ALIASES.with(|c| c.borrow_mut().clear());
            if has_body {
                // `namespace name {` and the statements so far.
                let _ = within(i, 3, |i: &mut In<'_, 's>| {
                    top_statements(i, out, true);
                    Ok(())
                });
                match ch(b'}').parse_next(i) {
                    Ok(close) => out.push(Stmt {
                        line: close.line,
                        kind: StmtKind::NamespaceEnd,
                        end: close.line,
                    }),
                    Err(_) => return,
                }
                IN_NAMESPACE.with(|n| n.set(false));
                CONST_ALIASES.with(|c| c.borrow_mut().clear());
            }
            continue;
        }
        // `__halt_compiler();` at the page's top level ends it: what follows is data, never run.
        if !braced
            && first.kind == Kind::Keyword(Kw::HaltCompiler)
            && let [_, a, b, end, rest @ ..] = *i
            && a.kind == Kind::Char(b'(')
            && b.kind == Kind::Char(b')')
            && matches!(end.kind, Kind::Char(b';') | Kind::CloseTag)
            && rest.iter().all(|t| t.kind == Kind::InlineHtml)
        {
            *i = &[];
            return;
        }
        let parsed = if first.kind == Kind::Keyword(Kw::Const) {
            nested(i, const_statement)
        } else if first.kind == Kind::Keyword(Kw::Use) {
            nested(i, use_statement)
        } else {
            statement.parse_next(i)
        };
        match parsed {
            Ok(mut s) => {
                lead(&mut s, first, out.is_empty() && !braced);
                out.push(s);
            }
            Err(_) => {
                *i = start;
                return;
            }
        }
    }
}

/// `namespace Name;`, `namespace Name {` or `namespace {`: the name, none for the global
/// namespace, and whether a block follows. A name is one token, any word PHP reserves among
/// them.
fn namespace_header<'s>(i: &mut In<'_, 's>) -> PResult<(Option<&'s [u8]>, bool)> {
    kw(Kw::Namespace).parse_next(i)?;
    let name = opt(any.verify(|t: &Tok<'_>| {
        matches!(
            t.kind,
            Kind::String | Kind::NameQualified | Kind::Keyword(_) | Kind::Magic(_) | Kind::Enum
        )
    }))
    .parse_next(i)?;
    if opt(ch(b'{')).parse_next(i)?.is_some() {
        return Ok((name.map(|t| t.text), true));
    }
    match name {
        Some(t) => {
            end(i)?;
            Ok((Some(t.text), false))
        }
        None => fail.parse_next(i),
    }
}

/// Names what stopped the parser in the statement at `at`, the furthest token it reached being
/// at `far`: the construct outside the subset the statement holds, where its first token names
/// one; else what the parser met at `far`; else the token there and the construct it stands in.
fn explain(toks: &[Tok<'_>], at: usize, far: usize) -> ParseError {
    let named = named_first(toks, at);
    let named_wide = |e: &ParseError| {
        AREAS.contains(&e.what.as_str()) || STATEMENT_WIDE.contains(&e.what.as_str())
    };
    match named {
        Some(e) if !named_wide(&e) => e,
        named => met(toks, at, far)
            .or(named.filter(|e| !AREAS.contains(&e.what.as_str())))
            .unwrap_or_else(|| stood_in(toks, at, far)),
    }
}

/// What the first construct outside the subset in the statement at `at` names.
fn named_first(toks: &[Tok<'_>], at: usize) -> Option<ParseError> {
    let end = toks[at..]
        .iter()
        .position(|t| matches!(t.kind, Kind::Char(b';') | Kind::CloseTag))
        .map_or(toks.len(), |p| at + p + 1);
    let first = |from: usize, to: usize, skip_closures: bool| {
        toks[from..to].iter().enumerate().find_map(|(n, t)| {
            construct(t, toks.get(from + n + 1))
                .filter(|what| !(skip_closures && CLOSURES_UNPARSED.contains(what)))
                .map(|what| ParseError {
                    line: t.line,
                    what: what.to_string(),
                })
        })
    };
    match first(at, end, false) {
        // A closure that does not parse is named by what in its body does not, where something
        // does: its statement read to its end, braces and all.
        Some(e) if CLOSURES_UNPARSED.contains(&e.what.as_str()) => {
            let mut depth = 0i64;
            let whole = toks[at..]
                .iter()
                .position(|t| {
                    match t.kind {
                        Kind::Char(b'{') | Kind::CurlyOpen | Kind::DollarOpenCurlyBraces => {
                            depth += 1
                        }
                        Kind::Char(b'}') => depth -= 1,
                        _ => {}
                    }
                    depth < 0 || (depth == 0 && matches!(t.kind, Kind::Char(b';') | Kind::CloseTag))
                })
                .map_or(toks.len(), |p| at + p + 1);
            Some(first(at, whole, true).unwrap_or(e))
        }
        e => e,
    }
}

/// The words [`construct`] gives a family of constructs by the token that starts it: never a
/// refusal's, which names what the parser met in its place.
const AREAS: [&str; 9] = [
    "classes",
    "objects",
    "exceptions",
    "generators",
    "variadics and spreads",
    "references",
    "attributes",
    "enums",
    "static variables",
];

/// What [`construct`] names beside the families by a token that may stand in a statement before
/// the one the parser stopped at: named so only where the parser met nothing else.
const STATEMENT_WIDE: [&str; 2] = ["goto", "@"];

/// A token as a refusal quotes it: its text on one line, cut short.
fn quoted(t: &Tok<'_>) -> String {
    let text = String::from_utf8_lossy(t.text);
    let text = text.trim();
    let line = text.lines().next().unwrap_or("");
    match line.char_indices().nth(24) {
        Some((cut, _)) => format!("`{}…`", &line[..cut]),
        None => format!("`{line}`"),
    }
}

/// Where the statement holding `far` starts, at or after `at`: after the last `;`, `{` or `}`
/// before it.
fn statement_start(toks: &[Tok<'_>], at: usize, far: usize) -> usize {
    (at..far)
        .rev()
        .find(|&n| {
            matches!(
                toks[n].kind,
                Kind::Char(b';' | b'{' | b'}') | Kind::CloseTag
            )
        })
        .map_or(at, |n| n + 1)
}

/// The bracket `far` stands inside, `(`, `[`, `{` or `#[`, by its place: the nearest before it
/// left open.
fn enclosing(toks: &[Tok<'_>], far: usize) -> Option<usize> {
    let mut depth = 0i64;
    for n in (0..far).rev() {
        match toks[n].kind {
            Kind::Char(b')' | b']' | b'}') => depth += 1,
            Kind::Char(b'(' | b'[' | b'{')
            | Kind::Attribute
            | Kind::CurlyOpen
            | Kind::DollarOpenCurlyBraces => {
                if depth == 0 {
                    return Some(n);
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    None
}

/// Whether the token at `n` stands in a class's body, among its members: inside a `{` its
/// declaration's header opens.
fn in_class_body(toks: &[Tok<'_>], n: usize) -> bool {
    let Some(open) = enclosing(toks, n).filter(|&o| toks[o].kind == Kind::Char(b'{')) else {
        return false;
    };
    toks[..open]
        .iter()
        .rev()
        .take_while(|t| !matches!(t.kind, Kind::Char(b';' | b'{' | b'}')))
        .any(|t| {
            matches!(
                t.kind,
                Kind::Keyword(Kw::Class | Kw::Interface | Kw::Trait) | Kind::Enum
            )
        })
}

/// The place of the bracket that closes the one opened at `open`.
fn closing(toks: &[Tok<'_>], open: usize) -> Option<usize> {
    let mut depth = 0i64;
    for (n, t) in toks.iter().enumerate().skip(open) {
        match t.kind {
            Kind::Char(b'(' | b'[' | b'{')
            | Kind::Attribute
            | Kind::CurlyOpen
            | Kind::DollarOpenCurlyBraces => depth += 1,
            Kind::Char(b')' | b']' | b'}') => {
                depth -= 1;
                if depth == 0 {
                    return Some(n);
                }
            }
            _ => {}
        }
    }
    None
}

/// What the attribute group opened at `open` is named as: its first attribute, and what the
/// groups before the declaration mark.
fn attribute_at(toks: &[Tok<'_>], open: usize) -> ParseError {
    let name = toks
        .get(open + 1)
        .filter(|t| {
            matches!(
                t.kind,
                Kind::String | Kind::NameQualified | Kind::NameFullyQualified | Kind::NameRelative
            )
        })
        .map_or_else(
            || "…".to_string(),
            |t| String::from_utf8_lossy(t.text.strip_prefix(b"\\").unwrap_or(t.text)).into_owned(),
        );
    // The declaration after the groups.
    let mut after = open;
    while toks.get(after).is_some_and(|t| t.kind == Kind::Attribute) {
        match closing(toks, after) {
            Some(close) => after = close + 1,
            None => break,
        }
    }
    let on = match (
        toks.get(after).map(|t| t.kind),
        toks.get(after + 1).map(|t| t.kind),
    ) {
        (Some(Kind::Keyword(Kw::Function)), Some(Kind::Char(b'('))) => " on a closure",
        (Some(Kind::Keyword(Kw::Function)), _) => " on a function",
        (Some(Kind::Keyword(Kw::Fn)), _) => " on an arrow function",
        (Some(Kind::Keyword(Kw::Static)), Some(Kind::Keyword(Kw::Function))) => " on a closure",
        (Some(Kind::Keyword(Kw::Static)), Some(Kind::Keyword(Kw::Fn))) => " on an arrow function",
        (Some(Kind::Keyword(Kw::Const)), _) => " on a constant",
        (Some(Kind::Keyword(Kw::Case)), _) => " on an enum case",
        _ if toks
            .get(enclosing(toks, open).unwrap_or(usize::MAX))
            .is_some_and(|t| t.kind == Kind::Char(b'(')) =>
        {
            " on a parameter"
        }
        _ => "",
    };
    ParseError {
        line: toks[open].line,
        what: format!("the attribute #[{name}]{on}"),
    }
}

/// Whether `k` writes the place before it: an assignment, compound or not.
fn writes(k: Kind) -> bool {
    matches!(
        k,
        Kind::Char(b'=')
            | Kind::Op(
                Op::PlusEqual
                    | Op::MinusEqual
                    | Op::MulEqual
                    | Op::DivEqual
                    | Op::ConcatEqual
                    | Op::ModEqual
                    | Op::AndEqual
                    | Op::OrEqual
                    | Op::XorEqual
                    | Op::PowEqual
                    | Op::ShiftLeftEqual
                    | Op::ShiftRightEqual
                    | Op::CoalesceEqual
                    | Op::Inc
                    | Op::Dec
            )
    )
}

/// A write the statement from `start` to `far` makes that the parser stops in: a write or a
/// reference through `?->`, or a write through a call's result.
fn write_met(toks: &[Tok<'_>], start: usize, far: usize) -> Option<ParseError> {
    let span = &toks[start..=far];
    // A `?->` on the side a write or a reference takes: before the write, after the `&` or a
    // foreach's `as`.
    if let Some(n) = span
        .iter()
        .position(|t| t.kind == Kind::Op(Op::NullsafeArrow))
    {
        let reference = span[..n].iter().any(|t| is_amp(t.kind));
        let written = span[n..].iter().any(|t| writes(t.kind))
            || span[..n]
                .iter()
                .any(|t| matches!(t.kind, Kind::Keyword(Kw::As) | Kind::Op(Op::Inc | Op::Dec)));
        if reference || written {
            return Some(ParseError {
                line: span[n].line,
                what: match reference {
                    true => "?-> in a reference",
                    false => "?-> in a write",
                }
                .to_string(),
            });
        }
    }
    // The place before each write: a call's result, or an element or a property of one.
    span.iter().enumerate().find_map(|(n, t)| {
        let before = match t.kind {
            Kind::Op(Op::Inc | Op::Dec) if n + 1 < span.len() && n == 0 => {
                // `++f()`: the place after it.
                return span[n + 1..]
                    .windows(2)
                    .position(|w| {
                        w[1].kind == Kind::Char(b'(') && matches!(w[0].kind, Kind::String)
                    })
                    .filter(|_| span.last().is_some_and(|l| l.kind == Kind::Char(b';')))
                    .map(|_| ParseError {
                        line: t.line,
                        what: "a write through a call's result".to_string(),
                    });
            }
            k if writes(k) && n > 0 => n - 1,
            _ => return None,
        };
        // Back over the elements and properties to what they start from.
        let mut b = before;
        loop {
            match span[b].kind {
                Kind::Char(b']') => {
                    let mut depth = 0i64;
                    let open = (0..=b).rev().find(|&m| {
                        match span[m].kind {
                            Kind::Char(b']') => depth += 1,
                            Kind::Char(b'[') => depth -= 1,
                            _ => {}
                        }
                        depth == 0
                    })?;
                    b = open.checked_sub(1)?;
                }
                Kind::String | Kind::Variable
                    if b >= 2 && span[b - 1].kind == Kind::Op(Op::Arrow) =>
                {
                    b -= 2;
                }
                Kind::String
                    if b == before && b >= 1 && span[b - 1].kind == Kind::Op(Op::DoubleColon) =>
                {
                    return Some(ParseError {
                        line: t.line,
                        what: "a write to a class constant".to_string(),
                    });
                }
                Kind::Char(b')') => {
                    return Some(ParseError {
                        line: t.line,
                        what: "a write through a call's result".to_string(),
                    });
                }
                _ => return None,
            }
        }
    })
}

/// What begins at the token at `n`, where the parser stopped at it or before it: the construct
/// it starts, by it and the tokens around it.
fn begun(toks: &[Tok<'_>], n: usize) -> Option<ParseError> {
    let t = toks.get(n)?;
    let kind = |m: usize| toks.get(m).map(|t| t.kind);
    let prev = n.checked_sub(1).and_then(kind);
    let next = kind(n + 1);
    let found = |line: u32, what: &str| {
        Some(ParseError {
            line,
            what: what.to_string(),
        })
    };
    let lower = |m: usize| toks.get(m).map(|t| t.text.to_ascii_lowercase());
    let class_body = || in_class_body(toks, n);
    match t.kind {
        // `{` after a property, opening its hooks.
        Kind::Char(b'{')
            if lower(n + 1).is_some_and(|w| w == b"get" || w == b"set")
                || matches!(
                    next,
                    Some(
                        Kind::AmpVar | Kind::AmpNotVar | Kind::Attribute | Kind::Keyword(Kw::Final)
                    )
                )
                || (prev == Some(Kind::Variable) && class_body()) =>
        {
            found(t.line, "a property hook")
        }
        // `$a{0}`, an offset in braces.
        Kind::Char(b'{') if matches!(prev, Some(Kind::Variable | Kind::Char(b']'))) => {
            found(t.line, "an offset in braces, $a{…}, which PHP rejects")
        }
        // A type of a class constant, a union or an intersection.
        Kind::Char(b'|') | Kind::AmpVar | Kind::AmpNotVar
            if class_body()
                && toks[..n]
                    .iter()
                    .rev()
                    .take_while(|t| !matches!(t.kind, Kind::Char(b';' | b'{' | b'}')))
                    .any(|t| t.kind == Kind::Keyword(Kw::Const)) =>
        {
            found(
                t.line,
                "a union or an intersection as a class constant's type",
            )
        }
        Kind::Keyword(Kw::New)
            if matches!(
                next,
                Some(
                    Kind::Keyword(Kw::Class | Kw::Readonly | Kw::Final | Kw::Abstract)
                        | Kind::Attribute
                )
            ) =>
        {
            found(t.line, "an anonymous class")
        }
        Kind::Keyword(Kw::Eval) => found(t.line, "eval()"),
        Kind::Keyword(Kw::Goto) => found(t.line, "goto"),
        // A label: a name and `:` where a statement starts.
        Kind::String | Kind::Keyword(Kw::Exit | Kw::Die)
            if next == Some(Kind::Char(b':'))
                && matches!(
                    prev,
                    None | Some(Kind::Char(b';' | b'{' | b'}' | b':') | Kind::CloseTag)
                ) =>
        {
            found(t.line, "a goto label")
        }
        Kind::Char(b':')
            if matches!(prev, Some(Kind::String | Kind::Keyword(Kw::Exit | Kw::Die)))
                && matches!(
                    n.checked_sub(2).and_then(kind),
                    None | Some(Kind::Char(b';' | b'{' | b'}' | b':') | Kind::CloseTag)
                ) =>
        {
            found(toks[n - 1].line, "a goto label")
        }
        Kind::Op(Op::Ellipsis) => {
            let open = enclosing(toks, n)?;
            let array = match toks[open].kind {
                Kind::Char(b'[') => true,
                Kind::Char(b'(') => {
                    open.checked_sub(1).and_then(kind) == Some(Kind::Keyword(Kw::Array))
                }
                _ => false,
            };
            if !array {
                return None;
            }
            let assigned = closing(toks, open)
                .and_then(|close| kind(close + 1))
                .is_some_and(|k| k == Kind::Char(b'='));
            match assigned {
                true => found(t.line, "a spread among a list's places"),
                false => found(t.line, "array unpacking, a spread in an array"),
            }
        }
        Kind::Attribute => Some(attribute_at(toks, n)),
        // The declaration after an attribute group the parser stopped at.
        _ if prev == Some(Kind::Char(b']')) => {
            let mut depth = 0i64;
            let open = (0..n).rev().find(|&m| {
                match toks[m].kind {
                    Kind::Char(b']') => depth += 1,
                    Kind::Char(b'[') | Kind::Attribute => depth -= 1,
                    _ => {}
                }
                depth == 0
            })?;
            // The first group of those before the declaration.
            let mut first = open;
            while first > 0
                && toks[first].kind == Kind::Attribute
                && toks[first - 1].kind == Kind::Char(b']')
            {
                let mut depth = 0i64;
                match (0..first).rev().find(|&m| {
                    match toks[m].kind {
                        Kind::Char(b']') => depth += 1,
                        Kind::Char(b'[') | Kind::Attribute => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                }) {
                    Some(m) if toks[m].kind == Kind::Attribute => first = m,
                    _ => break,
                }
            }
            (toks[first].kind == Kind::Attribute).then(|| attribute_at(toks, first))
        }
        // `static` where a class's name goes.
        Kind::Keyword(Kw::Static)
            if matches!(
                prev,
                Some(Kind::Keyword(
                    Kw::Class
                        | Kw::Interface
                        | Kw::Trait
                        | Kw::Extends
                        | Kw::Implements
                        | Kw::Use
                        | Kw::InsteadOf
                ))
            ) || (prev == Some(Kind::Char(b'('))
                && n.checked_sub(2).and_then(kind) == Some(Kind::Keyword(Kw::Catch)))
                || (next == Some(Kind::Op(Op::DoubleColon)) && prev == Some(Kind::Char(b'{'))) =>
        {
            found(t.line, "static as a class's name, which PHP rejects")
        }
        // `b"…"`, a string marked binary.
        Kind::ConstantEncapsedString | Kind::Char(b'"') | Kind::StartHeredoc
            if n > 0
                && toks[n - 1].kind == Kind::String
                && toks[n - 1].text.eq_ignore_ascii_case(b"b") =>
        {
            found(t.line, "a string marked binary, b\"…\"")
        }
        // `fn() use (…)`, an arrow function given a `use`.
        Kind::Keyword(Kw::Use)
            if prev == Some(Kind::Char(b')'))
                && toks[..n]
                    .iter()
                    .rev()
                    .take_while(|t| !matches!(t.kind, Kind::Char(b';' | b'{' | b'}')))
                    .any(|t| t.kind == Kind::Keyword(Kw::Fn)) =>
        {
            found(
                t.line,
                "an arrow function with a use, which PHP cannot parse",
            )
        }
        // A `use` declaration inside a block or a function.
        Kind::Keyword(Kw::Use)
            if matches!(prev, Some(Kind::Char(b';' | b'{' | b'}')))
                && enclosing(toks, n).is_some_and(|o| toks[o].kind == Kind::Char(b'{'))
                && !class_body() =>
        {
            found(
                t.line,
                "a use declaration inside a block or a function, which PHP cannot parse",
            )
        }
        // `static $$name`.
        Kind::Keyword(Kw::Static) if next == Some(Kind::Char(b'$')) => found(
            t.line,
            "a variable variable declared static, which PHP cannot parse",
        ),
        // A name PHP reserves, given to a class or as an alias.
        Kind::Keyword(_)
            if matches!(
                prev,
                Some(Kind::Keyword(Kw::Class | Kw::Interface | Kw::Trait) | Kind::Enum)
            ) || (prev == Some(Kind::Keyword(Kw::As))
                && toks[statement_start(toks, 0, n)].kind == Kind::Keyword(Kw::Use)) =>
        {
            let of = match prev {
                Some(Kind::Keyword(Kw::As)) => "an alias",
                Some(Kind::Keyword(Kw::Interface)) => "an interface",
                Some(Kind::Keyword(Kw::Trait)) => "a trait",
                Some(Kind::Enum) => "an enum",
                _ => "a class",
            };
            Some(ParseError {
                line: t.line,
                what: format!("{of} named {}, a name PHP reserves", quoted(t)),
            })
        }
        // A name PHP reserves, declared as a function or a constant.
        Kind::Keyword(_) | Kind::Magic(_)
            if matches!(prev, Some(Kind::Keyword(Kw::Function | Kw::Const))) && !class_body() =>
        {
            let of = match prev {
                Some(Kind::Keyword(Kw::Function)) => "a function",
                _ => "a constant",
            };
            Some(ParseError {
                line: t.line,
                what: format!("{of} named {}, a name PHP reserves", quoted(t)),
            })
        }
        // An element as a foreach's value: `as $v[0]`.
        Kind::Char(b'[')
            if prev == Some(Kind::Variable)
                && n.checked_sub(2).and_then(kind) == Some(Kind::Keyword(Kw::As)) =>
        {
            found(t.line, "an element as a foreach's target")
        }
        // A number run into a name or a `_`: `100_`, `0xg1`.
        Kind::String
            if matches!(prev, Some(Kind::LNumber | Kind::DNumber))
                && toks[n - 1].line == t.line
                && t.text
                    .first()
                    .is_some_and(|&c| c == b'_' || c.is_ascii_alphabetic()) =>
        {
            Some(ParseError {
                line: t.line,
                what: format!("a number run into {}, which PHP cannot parse", quoted(t)),
            })
        }
        // `break 0`, `continue $x`.
        _ if matches!(prev, Some(Kind::Keyword(Kw::Break | Kw::Continue)))
            && !matches!(t.kind, Kind::Char(b';') | Kind::CloseTag)
            && !(t.kind == Kind::LNumber
                && t.text.iter().all(u8::is_ascii_digit)
                && t.text != b"0") =>
        {
            found(
                t.line,
                "break or continue with a level other than a whole number above 0",
            )
        }
        Kind::Char(b';')
            if matches!(
                n.checked_sub(2).and_then(kind),
                Some(Kind::Keyword(Kw::Break | Kw::Continue))
            ) && toks[n - 1].text == b"0" =>
        {
            found(
                t.line,
                "break or continue with a level other than a whole number above 0",
            )
        }
        _ => None,
    }
}

/// What the parser met where it stopped, at `far`, in the statement the page's top level
/// started at `at`: a write it cannot take, or the construct the token there begins, or the one
/// after it, where the parser stopped as it looked at that one.
fn met(toks: &[Tok<'_>], at: usize, far: usize) -> Option<ParseError> {
    let start = statement_start(toks, at, far);
    write_met(toks, start, far)
        .or_else(|| begun(toks, far))
        .or_else(|| begun(toks, far + 1))
}

/// The construct a token the parser stopped at stands in, where it begins none it names: the
/// bracket it is inside, by what opens it, or its statement.
fn stood_in(toks: &[Tok<'_>], at: usize, far: usize) -> ParseError {
    let t = &toks[far];
    let kind = |m: usize| toks.get(m).map(|t| t.kind);
    // The statement it stands in, where its first token names one.
    let statement = match toks[statement_start(toks, at, far)].kind {
        Kind::Keyword(Kw::Use) => Some("a use declaration"),
        Kind::Keyword(Kw::Function) => Some("a function's declaration"),
        Kind::Keyword(Kw::Const) => Some("a const declaration"),
        Kind::Keyword(Kw::Global) => Some("a global statement"),
        Kind::Keyword(Kw::Static) => Some("a static statement"),
        Kind::Keyword(Kw::Echo) => Some("an echo"),
        Kind::Keyword(Kw::Return) => Some("a return"),
        Kind::Keyword(Kw::Yield) | Kind::YieldFrom => Some("a yield"),
        _ => None,
    };
    let within = match enclosing(toks, far).filter(|&open| open >= at) {
        Some(open) => {
            let before = open.checked_sub(1).and_then(kind);
            let header = |k: Kw| -> Option<&'static str> {
                Some(match k {
                    Kw::Foreach => "a foreach's header",
                    Kw::For => "a for's header",
                    Kw::While => "a while's condition",
                    Kw::If | Kw::ElseIf => "an if's condition",
                    Kw::Switch => "a switch's subject",
                    Kw::Match => "a match's subject",
                    Kw::Catch => "a catch's types",
                    Kw::Array => "an array",
                    Kw::List => "a list",
                    Kw::Isset => "isset()",
                    Kw::Unset => "unset()",
                    Kw::Empty => "empty()",
                    Kw::Declare => "a declare",
                    Kw::Use => "a closure's use",
                    Kw::Function | Kw::Fn => "a function's parameters",
                    _ => return None,
                })
            };
            match (toks[open].kind, before) {
                (Kind::Char(b'('), Some(Kind::Keyword(k))) => header(k).unwrap_or("parentheses"),
                (Kind::Char(b'('), Some(Kind::String))
                    if open >= 2 && kind(open - 2) == Some(Kind::Keyword(Kw::Function)) =>
                {
                    "a function's parameters"
                }
                (
                    Kind::Char(b'('),
                    Some(
                        Kind::String
                        | Kind::NameQualified
                        | Kind::NameFullyQualified
                        | Kind::Variable
                        | Kind::Char(b')' | b']'),
                    ),
                ) => "a call's arguments",
                (Kind::Char(b'('), _) => "parentheses",
                (Kind::Char(b'['), _) => "an array or an element's key",
                (Kind::Attribute, _) => "an attribute",
                (Kind::Char(b'{'), Some(Kind::NsSeparator | Kind::Char(b'\\'))) => "a group use",
                (Kind::Char(b'{'), Some(Kind::Char(b')')))
                    if toks[at..open]
                        .iter()
                        .rposition(|t| t.kind == Kind::Keyword(Kw::Match))
                        .is_some_and(|m| closing(toks, at + m + 1) == Some(open - 1)) =>
                {
                    "a match's arms"
                }
                (Kind::Char(b'{'), _) if in_class_body(toks, far) => "a class's body",
                (Kind::Char(b'{'), _) => statement.unwrap_or("a block"),
                _ => "a string's interpolation",
            }
        }
        None => statement.unwrap_or("a statement"),
    };
    let after = match far.checked_sub(1).map(|p| toks[p].kind) {
        Some(Kind::EndHeredoc) => " after a heredoc's closing label",
        _ => "",
    };
    ParseError {
        line: t.line,
        what: format!("{}{after} in {within}", quoted(t)),
    }
}

/// What a closure or an arrow function that does not parse is named as, where nothing else in
/// its statement names why.
const CLOSURES_UNPARSED: [&str; 2] = [
    "a closure PHP cannot parse",
    "an arrow function PHP cannot parse",
];

/// The constructs outside whp's subset, by the token that starts them and the one after it.
fn construct(t: &Tok<'_>, next: Option<&Tok<'_>>) -> Option<&'static str> {
    let next_kind = next.map(|n| n.kind);
    Some(match t.kind {
        Kind::Keyword(Kw::Static)
            if matches!(next_kind, Some(Kind::Keyword(Kw::Fn | Kw::Function))) =>
        {
            "a closure PHP cannot parse"
        }
        Kind::Enum => "enums",
        Kind::Keyword(Kw::Function) if next_kind == Some(Kind::Char(b'(')) => {
            "a closure PHP cannot parse"
        }
        Kind::Keyword(k) => match k {
            Kw::Class | Kw::Interface | Kw::Trait | Kw::Abstract | Kw::Final | Kw::Readonly => {
                "classes"
            }
            Kw::New | Kw::Clone | Kw::InstanceOf => "objects",
            Kw::Fn => "an arrow function PHP cannot parse",
            // `static $$name` and `static ${…}`, which PHP cannot parse.
            Kw::Static if next_kind == Some(Kind::Char(b'$')) => {
                "a variable variable declared static, which PHP cannot parse"
            }
            Kw::Static => "static variables",
            Kw::Try | Kw::Catch | Kw::Finally | Kw::Throw => "exceptions",
            Kw::Yield => "generators",
            Kw::Namespace => "a namespace declaration PHP cannot parse",
            Kw::Goto => "goto",
            Kw::HaltCompiler => "__halt_compiler where PHP rejects it",
            Kw::Declare | Kw::EndDeclare => "declare",
            Kw::Eval => "eval()",
            Kw::Const => "a const declaration PHP cannot parse",
            _ => return None,
        },
        Kind::Op(Op::Arrow | Op::NullsafeArrow) => "objects",
        Kind::Op(Op::DoubleColon) => "classes",
        Kind::Op(Op::Pipe) => "an assignment on the right of |>, or another |> whp cannot parse",
        Kind::Op(Op::Ellipsis) => "variadics and spreads",
        Kind::AmpVar | Kind::AmpNotVar => "references",
        Kind::Attribute => "attributes",
        Kind::DollarOpenCurlyBraces => "${…} in strings",
        Kind::Char(b'@') => "@",
        Kind::Char(b'`') => "backticks",
        _ => return None,
    })
}

// ---------------------------------------------------------------------------------------------
// Tokens

fn kind<'a, 's: 'a>(k: Kind) -> impl Parser<In<'a, 's>, Tok<'s>, ContextError> {
    any.verify(move |t: &Tok<'s>| t.kind == k)
}

fn ch<'a, 's: 'a>(c: u8) -> impl Parser<In<'a, 's>, Tok<'s>, ContextError> {
    kind(Kind::Char(c))
}

fn kw<'a, 's: 'a>(k: Kw) -> impl Parser<In<'a, 's>, Tok<'s>, ContextError> {
    kind(Kind::Keyword(k))
}

/// The end of a statement: `;`, or `?>`, which implies one.
fn end(i: &mut In<'_, '_>) -> PResult<()> {
    alt((ch(b';'), kind(Kind::CloseTag))).void().parse_next(i)
}

fn variable_name<'s>(i: &mut In<'_, 's>) -> PResult<&'s [u8]> {
    kind(Kind::Variable).map(|t| &t.text[1..]).parse_next(i)
}

/// A variable `global` names: `$name`, or one whose name is computed, `$$name` or `${expr}`.
fn global_name<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    match i.first() {
        Some(t) if t.kind == Kind::Char(b'$') => variable_variable(i),
        _ => kind(Kind::Variable)
            .map(|t| Expr::Var(&t.text[1..], t.line))
            .parse_next(i),
    }
}

/// A variable whose name is computed when it runs: `$` and then a variable (`$$name`), another
/// such variable (`$$$name`), or an expression in braces (`${expr}`). A constant string in the
/// braces with nothing to cook names the variable as written, so `${'a'}` is `$a` itself.
fn variable_variable<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let dollar = ch(b'$').parse_next(i)?;
    let Some(t) = i.first().copied() else {
        return fail.parse_next(i);
    };
    let name = match t.kind {
        Kind::Variable => {
            // `$` and the variable.
            fits(i, 2)?;
            any.parse_next(i)?;
            Expr::Var(&t.text[1..], t.line)
        }
        Kind::Char(b'$') => within(i, 1, variable_variable)?,
        Kind::Char(b'{') => {
            any.parse_next(i)?;
            if let [s, close, ..] = *i
                && s.kind == Kind::ConstantEncapsedString
                && close.kind == Kind::Char(b'}')
            {
                let written = &s.text[1..s.text.len() - 1];
                if constant_string(s.text, s.line).is_ok_and(|cooked| cooked == written) {
                    any.parse_next(i)?;
                    any.parse_next(i)?;
                    return Ok(Expr::Var(written, dollar.line));
                }
            }
            terminated(value_within(2), ch(b'}')).parse_next(i)?
        }
        _ => return fail.parse_next(i),
    };
    Ok(Expr::VarVar(Box::new(name), dollar.line))
}

fn is_amp(k: Kind) -> bool {
    matches!(k, Kind::AmpVar | Kind::AmpNotVar)
}

/// An `&`, if one is next: its line.
fn amp(i: &mut In<'_, '_>) -> PResult<Option<u32>> {
    opt(any.verify(|t: &Tok<'_>| is_amp(t.kind)))
        .map(|t: Option<Tok<'_>>| t.map(|t| t.line))
        .parse_next(i)
}

// ---------------------------------------------------------------------------------------------
// Statements

/// statement: one statement of a page, a block, or a function's body.
fn statement<'s>(i: &mut In<'_, 's>) -> PResult<Stmt<'s>> {
    nested(i, statement_here)
}

fn statement_here<'s>(i: &mut In<'_, 's>) -> PResult<Stmt<'s>> {
    let Some(first) = i.first().copied() else {
        return fail.parse_next(i);
    };
    let before = *i;
    fits(i, 1)?;
    let kind = match first.kind {
        Kind::InlineHtml => any.map(|t: Tok<'s>| StmtKind::Html(t.text)).parse_next(i),
        Kind::OpenTagWithEcho | Kind::Keyword(Kw::Echo) => {
            preceded(any, echo_args).map(StmtKind::Echo).parse_next(i)
        }
        Kind::Keyword(Kw::If) => if_statement(i),
        Kind::Keyword(Kw::While) => while_statement(i),
        Kind::Keyword(Kw::Do) => do_statement(i),
        Kind::Keyword(Kw::For) => for_statement(i),
        Kind::Keyword(Kw::Foreach) => foreach_statement(i),
        Kind::Keyword(Kw::Switch) => switch_statement(i),
        Kind::Keyword(Kw::Break) => jump(i).map(StmtKind::Break),
        Kind::Keyword(Kw::Continue) => jump(i).map(|n| StmtKind::Continue(n, place(first.text))),
        Kind::Keyword(Kw::Return) => {
            any.parse_next(i)?;
            let before = *i;
            let value = within(i, 1, |i: &mut In<'_, 's>| opt(expr).parse_next(i))?;
            let first = before.first().map_or(0, |t| t.line);
            let at = match last_line(before, i) == first {
                true => first,
                false => 0,
            };
            end.parse_next(i)?;
            Ok(StmtKind::Return(value, at))
        }
        Kind::Keyword(Kw::Unset) => delimited(
            (any, ch(b'(')),
            terminated(
                separated(1.., items_within(2, expr), ch(b',')),
                opt(ch(b',')),
            ),
            (ch(b')'), end),
        )
        .map(StmtKind::Unset)
        .parse_next(i),
        Kind::Keyword(Kw::Function)
            if i.get(1).is_some_and(|t| function_name(t.kind))
                || (i.get(1).is_some_and(|t| is_amp(t.kind))
                    && i.get(2).is_some_and(|t| function_name(t.kind))) =>
        {
            function_declaration.map(StmtKind::Function).parse_next(i)
        }
        Kind::Keyword(Kw::Static) if i.get(1).is_some_and(|t| t.kind == Kind::Variable) => {
            static_statement(i)
        }
        Kind::Keyword(Kw::Global) => delimited(
            any,
            separated(1.., items_within(1, global_name), ch(b',')),
            end,
        )
        .map(StmtKind::Global)
        .parse_next(i),
        Kind::Keyword(Kw::Try) => try_statement(i),
        Kind::Keyword(Kw::Declare) => declare_statement(i),
        _ if class_ahead(i) => class_declaration.map(StmtKind::Class).parse_next(i),
        Kind::Char(b'{') => block.map(StmtKind::Block).parse_next(i),
        Kind::Char(b';') | Kind::CloseTag => end.map(|_| StmtKind::Block(Vec::new())).parse_next(i),
        // `__halt_compiler();` but at the page's top level: a call by its name, which PHP
        // rejects where it stands.
        Kind::Keyword(Kw::HaltCompiler)
            if i.get(1).is_some_and(|t| t.kind == Kind::Char(b'('))
                && i.get(2).is_some_and(|t| t.kind == Kind::Char(b')')) =>
        {
            let t = any.parse_next(i)?;
            (ch(b'('), ch(b')'), end).parse_next(i)?;
            Ok(StmtKind::Expr(Expr::Call {
                name: t.text,
                form: Form::Unqualified,
                args: Vec::new(),
                line: t.line,
                ends: 0,
                callable: 0,
            }))
        }
        _ => {
            let x = expr(i)?;
            fits(i, 2)?;
            end(i)?;
            Ok(StmtKind::Expr(x))
        }
    }?;
    Ok(Stmt {
        line: first.line,
        kind,
        end: last_line(before, i),
    })
}

/// The line of the last token read from `before` to `now`.
fn last_line(before: In<'_, '_>, now: &In<'_, '_>) -> u32 {
    let used = before.len() - now.len();
    before.get(used.wrapping_sub(1)).map_or(0, |t| t.line)
}

/// declare_statement: `declare(name = value, …)`, then `;`, one statement, or `: … enddeclare;`.
fn declare_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    kw(Kw::Declare).parse_next(i)?;
    let directive = |i: &mut In<'_, 's>| -> PResult<Directive<'s>> {
        let name = kind(Kind::String).parse_next(i)?;
        ch(b'=').parse_next(i)?;
        let value = value_within(3).parse_next(i)?;
        Ok(Directive {
            name: name.text,
            value,
            line: name.line,
        })
    };
    let directives = delimited(
        ch(b'('),
        separated(1.., items_within(2, directive), ch(b',')),
        ch(b')'),
    )
    .parse_next(i)?;
    let block = if opt(ch(b':')).parse_next(i)?.is_some() {
        let body = inner_within(i, 6)?;
        (kw(Kw::EndDeclare), end).parse_next(i)?;
        Some(body)
    } else if matches!(
        i.first().map(|t| t.kind),
        Some(Kind::Char(b';') | Kind::CloseTag)
    ) {
        end(i)?;
        None
    } else {
        Some(body_within(i, 4)?)
    };
    Ok(StmtKind::Declare {
        directives,
        block,
        place: Place::Later,
    })
}

/// A list's items, each read by `f`: the first inside `held` symbols, each later one inside two
/// more, the list so far and its comma.
fn items_within<'a, 's: 'a, T>(
    held: u32,
    mut f: impl FnMut(&mut In<'a, 's>) -> PResult<T>,
) -> impl FnMut(&mut In<'a, 's>) -> PResult<T> {
    let mut read = 0;
    move |i: &mut In<'a, 's>| {
        let r = within(i, if read == 0 { held } else { held + 2 }, &mut f);
        if r.is_ok() {
            read += 1;
        }
        r
    }
}

/// An expression read inside `held` symbols.
fn value_within<'a, 's: 'a>(held: u32) -> impl FnMut(&mut In<'a, 's>) -> PResult<Expr<'s>> {
    move |i: &mut In<'a, 's>| within(i, held, expr)
}

/// echo_args: `expr, expr, …` and the statement's end.
fn echo_args<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Expr<'s>>> {
    terminated(separated(1.., items_within(1, expr), ch(b',')), end).parse_next(i)
}

/// `{`, statements, `}`.
fn block<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Stmt<'s>>> {
    ch(b'{').parse_next(i)?;
    let stmts = within(i, 2, inner)?;
    fits(i, 3)?;
    ch(b'}').parse_next(i)?;
    Ok(stmts)
}

/// The statements of an alternative-syntax body, up to its closing keyword.
fn inner<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Stmt<'s>>> {
    repeat(0.., statement).parse_next(i)
}

/// The statements of an alternative-syntax body, inside `held` symbols.
fn inner_within<'s>(i: &mut In<'_, 's>, held: u32) -> PResult<Vec<Stmt<'s>>> {
    within(i, held, inner)
}

/// `(expr)`, after `held` symbols of the construct it stands in.
fn paren_at<'s>(i: &mut In<'_, 's>, held: u32) -> PResult<Expr<'s>> {
    ch(b'(').parse_next(i)?;
    let x = within(i, held + 1, expr)?;
    fits(i, held + 3)?;
    ch(b')').parse_next(i)?;
    Ok(x)
}

fn paren<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    paren_at(i, 0)
}

/// A body: one statement, which a block may be.
fn body<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Stmt<'s>>> {
    statement
        .map(|s| match s.kind {
            StmtKind::Block(b) => b,
            _ => vec![s],
        })
        .parse_next(i)
}

/// A body inside `held` symbols.
fn body_within<'s>(i: &mut In<'_, 's>, held: u32) -> PResult<Vec<Stmt<'s>>> {
    within(i, held, body)
}

/// if_statement: `if (c) s elseif (c) s else s`, or the same with `:` and `endif;`.
fn if_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    kw(Kw::If).parse_next(i)?;
    let cond = paren_at(i, 1)?;
    if opt(ch(b':')).parse_next(i)?.is_some() {
        let mut arms = vec![(cond, inner_within(i, 6)?)];
        while opt(kw(Kw::ElseIf)).parse_next(i)?.is_some() {
            let c = terminated(|i: &mut In<'_, 's>| paren_at(i, 2), ch(b':')).parse_next(i)?;
            arms.push((c, inner_within(i, 7)?));
        }
        let otherwise = opt(preceded((kw(Kw::Else), ch(b':')), |i: &mut In<'_, 's>| {
            inner_within(i, 4)
        }))
        .parse_next(i)?;
        (kw(Kw::EndIf), end).parse_next(i)?;
        return Ok(StmtKind::If { arms, otherwise });
    }
    let mut arms = vec![(cond, body_within(i, 4)?)];
    while opt(kw(Kw::ElseIf)).parse_next(i)?.is_some() {
        let c = paren_at(i, 2)?;
        arms.push((c, body_within(i, 5)?));
    }
    let otherwise = opt(preceded(kw(Kw::Else), |i: &mut In<'_, 's>| {
        body_within(i, 2)
    }))
    .parse_next(i)?;
    Ok(StmtKind::If { arms, otherwise })
}

fn while_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    kw(Kw::While).parse_next(i)?;
    let cond = paren_at(i, 1)?;
    let body = alt((
        delimited(
            ch(b':'),
            |i: &mut In<'_, 's>| inner_within(i, 6),
            (kw(Kw::EndWhile), end),
        ),
        |i: &mut In<'_, 's>| body_within(i, 4),
    ))
    .parse_next(i)?;
    Ok(StmtKind::While { cond, body })
}

fn do_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    kw(Kw::Do).parse_next(i)?;
    let body = body_within(i, 1)?;
    kw(Kw::While).parse_next(i)?;
    let cond = paren_at(i, 3)?;
    // `do statement while ( cond ) ;` before it is one statement.
    fits(i, 7)?;
    end(i)?;
    Ok(StmtKind::DoWhile { body, cond })
}

/// The expressions of one part of a `for`'s head, inside `held` symbols.
fn expr_list<'s>(i: &mut In<'_, 's>, held: u32) -> PResult<Vec<Expr<'s>>> {
    separated(0.., items_within(held, expr), ch(b',')).parse_next(i)
}

fn for_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    let (_, _, init, _, cond, _, step, _) = (
        kw(Kw::For),
        ch(b'('),
        |i: &mut In<'_, 's>| expr_list(i, 2),
        ch(b';'),
        |i: &mut In<'_, 's>| expr_list(i, 4),
        ch(b';'),
        |i: &mut In<'_, 's>| expr_list(i, 6),
        ch(b')'),
    )
        .parse_next(i)?;
    let body = alt((
        delimited(
            ch(b':'),
            |i: &mut In<'_, 's>| inner_within(i, 10),
            (kw(Kw::EndFor), end),
        ),
        |i: &mut In<'_, 's>| body_within(i, 8),
    ))
    .parse_next(i)?;
    Ok(StmtKind::For {
        init,
        cond,
        step,
        body,
    })
}

/// What a `foreach` writes after `as` or `=>`: `&` and a variable, a variable, one whose name is
/// computed, or a list, which is refused by name where PHP refuses it.
#[allow(clippy::type_complexity)]
fn foreach_target<'s>(
    i: &mut In<'_, 's>,
) -> PResult<(Option<u32>, Result<AsValue<'s>, (&'static str, u32)>)> {
    let by_ref = amp(i)?;
    if i.first().is_some_and(|t| t.kind == Kind::Char(b'$')) {
        return Ok((by_ref, Ok(AsValue::Named(variable_variable(i)?))));
    }
    if i.first().is_some_and(|t| t.kind == Kind::Variable)
        && i.get(1).is_some_and(|t| {
            matches!(
                t.kind,
                Kind::Op(Op::Arrow | Op::NullsafeArrow | Op::DoubleColon)
            )
        })
    {
        let place = operand(i)?;
        if !place.is_place() {
            return fail.parse_next(i);
        }
        return Ok((by_ref, Ok(AsValue::Place(place))));
    }
    if by_ref.is_some() || i.first().is_some_and(|t| t.kind == Kind::Variable) {
        return Ok((by_ref, Ok(AsValue::Var(variable_name(i)?))));
    }
    let list = primary(i)?;
    if !matches!(list, Expr::Array(_, _, true) | Expr::List(..)) {
        return fail.parse_next(i);
    }
    Ok((None, pattern_of(list, None).map(AsValue::List)))
}

fn foreach_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    let (_, _, subject, _, (first_ref, first)) = (
        kw(Kw::Foreach),
        ch(b'('),
        |i: &mut In<'_, 's>| within(i, 2, expr),
        kw(Kw::As),
        |i: &mut In<'_, 's>| within(i, 4, foreach_target),
    )
        .parse_next(i)?;
    let second = opt(preceded(
        kind(Kind::Op(Op::DoubleArrow)),
        |i: &mut In<'_, 's>| within(i, 6, foreach_target),
    ))
    .parse_next(i)?;
    ch(b')').parse_next(i)?;
    // `foreach ( subject as value )`, and `=> key` where there is a key.
    let head = if second.is_some() { 8 } else { 6 };
    let (key, value, by_ref) = match (first, second) {
        // A key is never taken by reference, and never a list.
        (Ok(k @ (AsValue::Var(_) | AsValue::Named(_) | AsValue::Place(_))), Some((by_ref, v)))
            if first_ref.is_none() =>
        {
            (Some(k), v, by_ref)
        }
        (_, Some(_)) => return fail.parse_next(i),
        (v, None) => (None, v, first_ref),
    };
    let body = alt((
        delimited(
            ch(b':'),
            |i: &mut In<'_, 's>| inner_within(i, head + 2),
            (kw(Kw::EndForeach), end),
        ),
        |i: &mut In<'_, 's>| body_within(i, head),
    ))
    .parse_next(i)?;
    let value = match value {
        Ok(v) => v,
        Err((what, line)) => return Ok(StmtKind::Expr(Expr::Refused { what, line })),
    };
    Ok(StmtKind::Foreach {
        subject,
        key,
        value,
        by_ref,
        body,
    })
}

/// static_statement: `static $a = value, $b;`.
fn static_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    let one = |i: &mut In<'_, 's>| {
        let name = variable_name(i)?;
        let value = opt(preceded(ch(b'='), value_within(2))).parse_next(i)?;
        Ok((name, value))
    };
    delimited(
        kw(Kw::Static),
        separated(1.., items_within(1, one), ch(b',')),
        end,
    )
    .map(StmtKind::Static)
    .parse_next(i)
}

/// `const A = value, B = value;`, which stands only at the top level: each name one word.
fn const_statement<'s>(i: &mut In<'_, 's>) -> PResult<Stmt<'s>> {
    let first = kw(Kw::Const).parse_next(i)?;
    fits(i, 1)?;
    let one = |i: &mut In<'_, 's>| {
        let name = any
            .verify(|t: &Tok<'_>| matches!(t.kind, Kind::String | Kind::Enum))
            .parse_next(i)?;
        let value = preceded(ch(b'='), value_within(2)).parse_next(i)?;
        Ok((name.text, value, name.line))
    };
    let items = terminated(separated(1.., items_within(1, one), ch(b',')), end).parse_next(i)?;
    Ok(Stmt {
        line: first.line,
        kind: StmtKind::Const(items),
        end: first.line,
    })
}

/// use_statement at a page's top level: `use A\B, C as D;`, `use function A\f;`,
/// `use const A\K;`, or a group `use A\{B, function f, const K as L,};`, the kind written inside
/// a group only where none is written before it.
fn use_statement<'s>(i: &mut In<'_, 's>) -> PResult<Stmt<'s>> {
    let first = kw(Kw::Use).parse_next(i)?;
    let kind_word = |i: &mut In<'_, 's>| {
        Ok(match i.first().map(|t| t.kind) {
            Some(Kind::Keyword(Kw::Function)) => {
                any.parse_next(i)?;
                Some(UseKind::Function)
            }
            Some(Kind::Keyword(Kw::Const)) => {
                any.parse_next(i)?;
                Some(UseKind::Const)
            }
            _ => None,
        })
    };
    let alias = |i: &mut In<'_, 's>| -> PResult<Option<&'s [u8]>> {
        if opt(kw(Kw::As)).parse_next(i)?.is_none() {
            return Ok(None);
        }
        any.verify_map(|t: Tok<'s>| matches!(t.kind, Kind::String | Kind::Enum).then_some(t.text))
            .map(Some)
            .parse_next(i)
    };
    let written = kind_word(i)?;
    let outer = written.unwrap_or(UseKind::Class);
    let head = any
        .verify(|t: &Tok<'_>| {
            matches!(
                t.kind,
                Kind::String | Kind::NameQualified | Kind::NameFullyQualified
            )
        })
        .parse_next(i)?;
    let mut imports = Vec::new();
    if i.first().is_some_and(|t| t.kind == Kind::NsSeparator) {
        kind(Kind::NsSeparator).parse_next(i)?;
        ch(b'{').parse_next(i)?;
        let prefix = head.text.strip_prefix(b"\\").unwrap_or(head.text);
        loop {
            let inner = match written {
                Some(_) => None,
                None => kind_word(i)?,
            };
            let t = any
                .verify(|t: &Tok<'_>| matches!(t.kind, Kind::String | Kind::NameQualified))
                .parse_next(i)?;
            imports.push(Import {
                kind: inner.unwrap_or(outer),
                prefix: Some(prefix),
                name: t.text,
                alias: alias(i)?,
                line: t.line,
            });
            if opt(ch(b',')).parse_next(i)?.is_none()
                || i.first().is_some_and(|t| t.kind == Kind::Char(b'}'))
            {
                break;
            }
        }
        ch(b'}').parse_next(i)?;
    } else {
        let mut t = head;
        loop {
            imports.push(Import {
                kind: outer,
                prefix: None,
                name: t.text.strip_prefix(b"\\").unwrap_or(t.text),
                alias: alias(i)?,
                line: t.line,
            });
            if opt(ch(b',')).parse_next(i)?.is_none() {
                break;
            }
            t = any
                .verify(|t: &Tok<'_>| {
                    matches!(
                        t.kind,
                        Kind::String | Kind::NameQualified | Kind::NameFullyQualified
                    )
                })
                .parse_next(i)?;
        }
    }
    end(i)?;
    CONST_ALIASES.with(|c| {
        let mut c = c.borrow_mut();
        for m in imports.iter().filter(|m| m.kind == UseKind::Const) {
            c.push(m.alias_or_last().to_vec());
        }
    });
    Ok(Stmt {
        line: first.line,
        kind: StmtKind::Use(imports),
        end: first.line,
    })
}

/// switch_statement: `switch (subject) { case c: … default: … }`, or the same with `:` and
/// `endswitch;`. What PHP refuses in one (two defaults, HTML before the first case) refuses the
/// statement, which is read whole either way; a case ending in `;` is noted, as PHP deprecates it.
fn switch_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    kw(Kw::Switch).parse_next(i)?;
    let subject = paren_at(i, 1)?;
    let alternative = opt(ch(b':')).parse_next(i)?.is_some();
    if !alternative {
        ch(b'{').parse_next(i)?;
    }
    opt(end).parse_next(i)?;
    let mut refused: Option<(&'static str, u32)> = None;
    let mut cases = Vec::new();
    let mut defaults = 0;
    loop {
        let Some(t) = i.first().copied() else {
            return fail.parse_next(i);
        };
        let cond = match t.kind {
            Kind::Keyword(Kw::Case) => {
                any.parse_next(i)?;
                Some(within(i, 7, expr)?)
            }
            Kind::Keyword(Kw::Default) => {
                any.parse_next(i)?;
                defaults += 1;
                if defaults == 2 {
                    refused.get_or_insert(("two defaults in a switch", t.line));
                }
                None
            }
            Kind::InlineHtml if cases.is_empty() => {
                refused.get_or_insert(("HTML before a switch's first case", t.line));
                any.parse_next(i)?;
                continue;
            }
            _ => break,
        };
        let sep = any.parse_next(i)?;
        match sep.kind {
            Kind::Char(b':') => {}
            Kind::Char(b';') => {
                let text =
                    b"Case statements followed by a semicolon (;) are deprecated, use a colon \
                             (:) instead";
                note(
                    When::Compiling,
                    place(t.text),
                    E_DEPRECATED,
                    text.to_vec(),
                    t.line,
                );
            }
            _ => return fail.parse_next(i),
        }
        // `switch ( subject ) { cases case cond :`, or `default :` in place of `case cond :`.
        let held = if cond.is_some() { 10 } else { 9 };
        cases.push((cond, inner_within(i, held)?));
    }
    if alternative {
        (kw(Kw::EndSwitch), end).parse_next(i)?;
    } else {
        ch(b'}').parse_next(i)?;
    }
    if let Some((what, line)) = refused {
        return Ok(StmtKind::Expr(Expr::Refused { what, line }));
    }
    Ok(StmtKind::Switch { subject, cases })
}

/// `break` or `continue`: how many loops it leaves.
fn jump(i: &mut In<'_, '_>) -> PResult<u32> {
    any.parse_next(i)?;
    let levels = opt(kind(Kind::LNumber)).parse_next(i)?;
    end.parse_next(i)?;
    let levels = match levels {
        Some(n) => std::str::from_utf8(n.text)
            .ok()
            .and_then(|s| s.parse().ok())
            .filter(|&n| n > 0),
        None => Some(1),
    };
    match levels {
        Some(n) => Ok(n),
        None => fail.parse_next(i),
    }
}

/// function_declaration: `function name(T $a, $b = default): R { … }`, with what whp refuses in
/// its signature, or PHP rejects as it compiles it, noted.
fn function_declaration<'s>(i: &mut In<'_, 's>) -> PResult<Function<'s>> {
    let name = any.verify(|t: &Tok<'_>| function_name(t.kind));
    let (f, by_ref, name) = (kw(Kw::Function), amp, name).parse_next(i)?;
    let params: Vec<Param<'s>> = delimited(
        ch(b'('),
        terminated(
            separated(0.., items_within(5, param), ch(b',')),
            opt(ch(b',')),
        ),
        ch(b')'),
    )
    .parse_next(i)?;
    let returns = opt(preceded(ch(b':'), type_decl)).parse_next(i)?;
    // `function & name ( parameters ) : type {` and the statements so far.
    let (body, close): (Vec<Stmt<'s>>, Tok<'s>) = (
        preceded(ch(b'{'), |i: &mut In<'_, 's>| inner_within(i, 11)),
        ch(b'}'),
    )
        .parse_next(i)?;
    let given: Vec<&Param<'s>> = params.iter().collect();
    let refused =
        crate::types::signature_error(&given, returns.as_ref(), &body, f.line, Default::default());
    Ok(Function {
        name: name.text,
        params,
        returns,
        body,
        line: f.line,
        end: close.line,
        by_ref,
        refused,
    })
}

/// Whether a token may name a function a page declares: a name, or `readonly`.
fn function_name(k: Kind) -> bool {
    matches!(k, Kind::String | Kind::Keyword(Kw::Readonly))
}

/// A parameter: its type, `&`, `...`, its name and its default.
fn param<'s>(i: &mut In<'_, 's>) -> PResult<Param<'s>> {
    let ty = opt(type_decl).parse_next(i)?;
    let by_ref = amp(i)?;
    // PHP reports a typed parameter at its type's line.
    let line = ty
        .as_ref()
        .map_or_else(|| i.first().map_or(0, |t| t.line), |t| t.line);
    let variadic = opt(kind(Kind::Op(Op::Ellipsis))).parse_next(i)?.is_some();
    let name = variable_name(i)?;
    let before = *i;
    let default = opt(preceded(ch(b'='), value_within(3))).parse_next(i)?;
    let written = &before[..before.len() - i.len()];
    Ok(Param {
        name,
        ty,
        line,
        default,
        by_ref,
        default_names: written.iter().any(names_constant),
        variadic,
    })
}

/// Whether a token of a default names a constant, which PHP reads as the call takes the default:
/// a name but `true`, `false` and `null`.
fn names_constant(t: &Tok<'_>) -> bool {
    let named = matches!(
        t.kind,
        Kind::String | Kind::NameQualified | Kind::NameFullyQualified | Kind::NameRelative
    );
    let text = t.text.strip_prefix(b"\\").unwrap_or(t.text);
    named
        && ![&b"true"[..], b"false", b"null"]
            .iter()
            .any(|w| text.eq_ignore_ascii_case(w))
}

/// A name a type may hold: a name, qualified or not, `array`, `callable` or `static`.
fn type_name<'s>(i: &mut In<'_, 's>) -> PResult<TypeName<'s>> {
    any.verify_map(|t: Tok<'s>| match t.kind {
        Kind::String | Kind::Keyword(Kw::Array | Kw::Callable | Kw::Static) => Some(TypeName {
            text: t.text,
            plain: true,
            group: 0,
        }),
        Kind::NameQualified | Kind::NameFullyQualified | Kind::NameRelative => Some(TypeName {
            text: t.text,
            plain: false,
            group: 0,
        }),
        _ => None,
    })
    .parse_next(i)
}

/// type_decl: a type, `?T`, a union of types with `|`, an intersection with `&`, or a union of
/// intersections in parentheses. A `?T` in a union, a nullable intersection, an intersection in
/// a union without parentheses and parentheses around one name, which PHP cannot parse, are
/// read through and marked.
fn type_decl<'s>(i: &mut In<'_, 's>) -> PResult<TypeDecl<'s>> {
    let Some(first) = i.first().copied() else {
        return fail.parse_next(i);
    };
    let nullable = opt(ch(b'?')).parse_next(i)?.is_some();
    let mut unrun = None;
    let mut names: Vec<TypeName<'s>> = Vec::new();
    let mut groups: u16 = 0;
    let mut unions = false;
    let mut bare = false;
    loop {
        if opt(ch(b'(')).parse_next(i)?.is_some() {
            groups += 1;
            let start = names.len();
            names.push(type_name(i)?);
            while opt(kind(Kind::AmpNotVar)).parse_next(i)?.is_some() {
                names.push(type_name(i)?);
            }
            ch(b')').parse_next(i)?;
            if names.len() - start < 2 {
                unrun = unrun.or(Some(PARENTHESIZED));
            }
            for n in &mut names[start..] {
                n.group = groups;
            }
        } else {
            let start = names.len();
            names.push(type_name(i)?);
            if matches!(i.first(), Some(t) if t.kind == Kind::AmpNotVar) {
                groups += 1;
                while opt(kind(Kind::AmpNotVar)).parse_next(i)?.is_some() {
                    names.push(type_name(i)?);
                }
                for n in &mut names[start..] {
                    n.group = groups;
                }
                bare = true;
            }
        }
        if opt(ch(b'|')).parse_next(i)?.is_some() {
            unions = true;
            if nullable {
                unrun = unrun.or(Some(NULLABLE_UNION));
            }
            continue;
        }
        break;
    }
    if bare && unions {
        unrun = unrun.or(Some(BARE_INTERSECTION));
    }
    if nullable && groups > 0 {
        unrun = unrun.or(Some(NULLABLE_INTERSECTION));
    }
    Ok(TypeDecl {
        names,
        nullable,
        unrun,
        line: first.line,
    })
}

/// What an intersection in a union without parentheses is refused as.
pub const BARE_INTERSECTION: &str =
    "an intersection in a union without parentheses, which PHP cannot parse";

/// What a nullable intersection is refused as.
pub const NULLABLE_INTERSECTION: &str = "a nullable intersection type, which PHP cannot parse";

/// What parentheses around one name of a type are refused as.
pub const PARENTHESIZED: &str = "parentheses around one name of a type, which PHP cannot parse";

/// What a `?T` in a union is refused as.
pub const NULLABLE_UNION: &str = "a nullable type in a union, which PHP cannot parse";

/// A type of one name or its nullable form: `int`, `?Foo`, `self`, `static`, `array`.
fn single_type<'s>(i: &mut In<'_, 's>) -> PResult<Type<'s>> {
    let q = opt(ch(b'?')).parse_next(i)?;
    let t = any
        .verify(|t: &Tok<'_>| {
            matches!(
                t.kind,
                Kind::String
                    | Kind::NameFullyQualified
                    | Kind::NameQualified
                    | Kind::NameRelative
                    | Kind::Keyword(Kw::Array | Kw::Callable | Kw::Static)
            )
        })
        .parse_next(i)?;
    Ok(Type {
        name: t.text,
        nullable: q.is_some(),
        line: q.map_or(t.line, |q| q.line),
    })
}

// ---------------------------------------------------------------------------------------------
// Classes and exceptions

/// A class's name as written, a leading `\` or `namespace\` kept: the compiler reads it as a full
/// name where it stands.
fn class_name<'s>(i: &mut In<'_, 's>) -> PResult<&'s [u8]> {
    any.verify_map(|t: Tok<'s>| {
        matches!(
            t.kind,
            Kind::String | Kind::NameFullyQualified | Kind::NameQualified | Kind::NameRelative
        )
        .then_some(t.text)
    })
    .parse_next(i)
}

/// A member's name as written: a name, or a word PHP reserves elsewhere.
fn ident<'s>(i: &mut In<'_, 's>) -> PResult<&'s [u8]> {
    any.verify_map(|t: Tok<'s>| matches!(t.kind, Kind::String | Kind::Keyword(_)).then_some(t.text))
        .parse_next(i)
}

fn class_ref(name: &[u8]) -> ClassRef<'_> {
    if AS_WRITTEN.with(|w| w.get()) {
        return ClassRef::Named(name);
    }
    if name.eq_ignore_ascii_case(b"self") {
        ClassRef::SelfClass
    } else if name.eq_ignore_ascii_case(b"parent") {
        ClassRef::Parent
    } else {
        ClassRef::Named(name)
    }
}

/// try_statement: `try { … }`, each `catch (A | B $e) { … }`, then `finally { … }`.
fn try_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    kw(Kw::Try).parse_next(i)?;
    let body = within(i, 1, block)?;
    let mut catches = Vec::new();
    while let Some(t) = opt(kw(Kw::Catch)).parse_next(i)? {
        ch(b'(').parse_next(i)?;
        let types = separated(1.., class_name, ch(b'|')).parse_next(i)?;
        let var = opt(variable_name).parse_next(i)?;
        ch(b')').parse_next(i)?;
        let body = within(i, 8, block)?;
        catches.push(Catch {
            types,
            var,
            body,
            line: t.line,
        });
    }
    let finally = match opt(kw(Kw::Finally)).parse_next(i)? {
        Some(_) => Some(within(i, 6, block)?),
        None => None,
    };
    if catches.is_empty() && finally.is_none() {
        return fail.parse_next(i);
    }
    Ok(StmtKind::Try {
        body,
        catches,
        finally,
    })
}

/// Whether a class, an interface, a trait or an enum is declared next.
fn class_ahead(i: &In<'_, '_>) -> bool {
    let mut k = 0;
    while i.get(k).is_some_and(|t| {
        matches!(
            t.kind,
            Kind::Keyword(Kw::Abstract | Kw::Final | Kw::Readonly)
        )
    }) {
        k += 1;
    }
    let Some(t) = i.get(k) else {
        return false;
    };
    match t.kind {
        Kind::Attribute => k == 0,
        Kind::Keyword(Kw::Class | Kw::Interface | Kw::Trait) => true,
        Kind::Enum => true,
        _ => false,
    }
}

/// class_declaration: its attributes and modifiers, `class`, `interface`, `trait` or `enum`, its
/// name, what it extends and implements, and its members.
fn class_declaration<'s>(i: &mut In<'_, 's>) -> PResult<Class<'s>> {
    let attributes = attributes(i)?;
    let line = i.first().map_or(0, |t| t.line);
    let mut modifiers = Modifiers::default();
    while let Some(at) = i.first().copied() {
        let flag = match at.kind {
            Kind::Keyword(Kw::Abstract) => &mut modifiers.is_abstract,
            Kind::Keyword(Kw::Final) => &mut modifiers.is_final,
            Kind::Keyword(Kw::Readonly) => &mut modifiers.is_readonly,
            _ => break,
        };
        if *flag && modifiers.repeated.is_none() {
            modifiers.repeated = Some(at.line);
        }
        *flag = true;
        any.parse_next(i)?;
    }
    let t = any.parse_next(i)?;
    let keyword = t.line;
    let class_kind = match t.kind {
        Kind::Keyword(Kw::Class) => ClassKind::Class,
        Kind::Keyword(Kw::Interface) => ClassKind::Interface,
        Kind::Keyword(Kw::Trait) => ClassKind::Trait,
        Kind::Enum => ClassKind::Enum,
        _ => return fail.parse_next(i),
    };
    let name = kind(Kind::String).parse_next(i)?.text;
    let backing = match class_kind {
        ClassKind::Enum => opt(preceded(ch(b':'), single_type)).parse_next(i)?,
        _ => None,
    };
    let extends = match opt(kw(Kw::Extends)).parse_next(i)? {
        Some(_) if class_kind == ClassKind::Interface => {
            separated(1.., class_name, ch(b',')).parse_next(i)?
        }
        Some(_) if class_kind == ClassKind::Class => vec![class_name(i)?],
        Some(_) => return fail.parse_next(i),
        None => Vec::new(),
    };
    let implements = match opt(kw(Kw::Implements)).parse_next(i)? {
        Some(_) => separated(1.., class_name, ch(b',')).parse_next(i)?,
        None => Vec::new(),
    };
    let (members, close) = preceded(
        ch(b'{'),
        (
            repeat(0.., |i: &mut In<'_, 's>| within(i, 7, member)),
            ch(b'}'),
        ),
    )
    .parse_next(i)?;
    Ok(Class {
        kind: class_kind,
        name,
        attributes,
        modifiers,
        extends,
        implements,
        backing,
        members,
        line,
        keyword,
        end: close.line,
    })
}

/// The attribute groups `#[A, B(args)]` before a declaration.
fn attributes<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Attribute<'s>>> {
    let mut out = Vec::new();
    while let Some(open) = opt(kind(Kind::Attribute)).parse_next(i)? {
        #[allow(clippy::type_complexity)]
        let group: Vec<(&'s [u8], Option<Vec<Expr<'s>>>)> = terminated(
            separated(1.., (class_name, opt(paren_args)), ch(b',')),
            opt(ch(b',')),
        )
        .parse_next(i)?;
        ch(b']').parse_next(i)?;
        out.extend(group.into_iter().map(|(name, args)| Attribute {
            name,
            args: args.unwrap_or_default(),
            line: open.line,
        }));
    }
    Ok(out)
}

/// The modifiers before a member or a promoted parameter, `private(set)` among them.
fn modifiers(i: &mut In<'_, '_>) -> PResult<Modifiers> {
    let mut m = Modifiers::default();
    while let Some(t) = i.first().copied() {
        let mut flag = |set: &mut bool| {
            if *set && m.repeated.is_none() {
                m.repeated = Some(t.line);
            }
            *set = true;
        };
        let set = match t.kind {
            Kind::PublicSet => Some(Visibility::Public),
            Kind::ProtectedSet => Some(Visibility::Protected),
            Kind::PrivateSet => Some(Visibility::Private),
            _ => None,
        };
        if let Some(v) = set {
            any.parse_next(i)?;
            if m.set_visibility.is_some() && m.repeated.is_none() {
                m.repeated = Some(t.line);
            }
            m.set_visibility = Some(v);
            continue;
        }
        let visibility = match t.kind {
            Kind::Keyword(Kw::Public | Kw::Var) => Some(Visibility::Public),
            Kind::Keyword(Kw::Protected) => Some(Visibility::Protected),
            Kind::Keyword(Kw::Private) => Some(Visibility::Private),
            Kind::Keyword(Kw::Static) => {
                flag(&mut m.is_static);
                None
            }
            Kind::Keyword(Kw::Abstract) => {
                flag(&mut m.is_abstract);
                None
            }
            Kind::Keyword(Kw::Final) => {
                flag(&mut m.is_final);
                None
            }
            Kind::Keyword(Kw::Readonly) => {
                flag(&mut m.is_readonly);
                None
            }
            _ => break,
        };
        any.parse_next(i)?;
        let Some(v) = visibility else {
            continue;
        };
        if m.visibility.is_some() && m.repeated.is_none() {
            m.repeated = Some(t.line);
        }
        m.visibility = Some(v);
    }
    Ok(m)
}

/// member: a property, a constant, a method, a trait's `use`, or an enum's `case`.
fn member<'s>(i: &mut In<'_, 's>) -> PResult<Member<'s>> {
    let attributes = attributes(i)?;
    let Some(first) = i.first().copied() else {
        return fail.parse_next(i);
    };
    match first.kind {
        Kind::Keyword(Kw::Use) if attributes.is_empty() => return trait_use(i).map(Member::Use),
        Kind::Keyword(Kw::Case) if attributes.is_empty() => {
            any.parse_next(i)?;
            let name = ident(i)?;
            let value = opt(preceded(ch(b'='), value_within(3))).parse_next(i)?;
            ch(b';').parse_next(i)?;
            return Ok(Member::Case {
                name,
                value,
                line: first.line,
            });
        }
        _ => {}
    }
    let modifiers = modifiers(i)?;
    match i.first().map(|t| t.kind) {
        Some(Kind::Keyword(Kw::Const)) => {
            any.parse_next(i)?;
            let ty = match i.get(1) {
                Some(n) if n.kind != Kind::Char(b'=') => Some(single_type(i)?),
                _ => None,
            };
            let items = separated(1.., (ident, preceded(ch(b'='), value_within(3))), ch(b','))
                .parse_next(i)?;
            ch(b';').parse_next(i)?;
            Ok(Member::Const(Const {
                attributes,
                modifiers,
                ty,
                items,
                line: first.line,
            }))
        }
        Some(Kind::Keyword(Kw::Function)) => {
            method(i, attributes, modifiers, first.line).map(Member::Method)
        }
        _ if modifiers.any() => {
            let ty = opt(type_decl).parse_next(i)?;
            let items = separated(
                1..,
                (variable_name, opt(preceded(ch(b'='), value_within(3)))),
                ch(b','),
            )
            .parse_next(i)?;
            ch(b';').parse_next(i)?;
            Ok(Member::Property(Property {
                attributes,
                modifiers,
                ty,
                items,
                line: first.line,
            }))
        }
        _ => fail.parse_next(i),
    }
}

/// method: `function name(params): type { … }`, or `;` in place of the body.
fn method<'s>(
    i: &mut In<'_, 's>,
    attributes: Vec<Attribute<'s>>,
    modifiers: Modifiers,
    line: u32,
) -> PResult<Method<'s>> {
    let (function, by_ref, name) = (kw(Kw::Function), amp, ident).parse_next(i)?;
    let params: Vec<MethodParam<'s>> = delimited(
        ch(b'('),
        terminated(
            separated(0.., items_within(5, method_param), ch(b',')),
            opt(ch(b',')),
        ),
        ch(b')'),
    )
    .parse_next(i)?;
    let returns = opt(preceded(ch(b':'), type_decl)).parse_next(i)?;
    let (body, end) = match opt(ch(b';')).parse_next(i)? {
        Some(semi) => (None, semi.line),
        None => {
            let (body, close): (Vec<Stmt<'s>>, Tok<'s>) = (
                preceded(ch(b'{'), |i: &mut In<'_, 's>| inner_within(i, 11)),
                ch(b'}'),
            )
                .parse_next(i)?;
            (Some(body), close.line)
        }
    };
    let refused = None;
    Ok(Method {
        attributes,
        modifiers,
        name,
        params,
        returns,
        body,
        line,
        keyword: function.line,
        end,
        by_ref,
        refused,
    })
}

/// A method's parameter, with its attributes, the modifiers that promote it, and its type.
fn method_param<'s>(i: &mut In<'_, 's>) -> PResult<MethodParam<'s>> {
    let attributes = attributes(i)?;
    let modifiers = modifiers(i)?;
    let param = param(i)?;
    Ok(MethodParam {
        param,
        attributes,
        modifiers,
    })
}

/// trait_use: `use A, B;` or `use A, B { A::m insteadof B; m as protected n; }`.
fn trait_use<'s>(i: &mut In<'_, 's>) -> PResult<TraitUse<'s>> {
    let t = kw(Kw::Use).parse_next(i)?;
    let traits = separated(1.., class_name, ch(b',')).parse_next(i)?;
    let rules = match opt(ch(b'{')).parse_next(i)? {
        Some(_) => terminated(repeat(0.., trait_rule), ch(b'}')).parse_next(i)?,
        None => {
            ch(b';').parse_next(i)?;
            Vec::new()
        }
    };
    Ok(TraitUse {
        traits,
        rules,
        line: t.line,
    })
}

fn trait_rule<'s>(i: &mut In<'_, 's>) -> PResult<TraitRule<'s>> {
    let (trait_name, method) = if i
        .get(1)
        .is_some_and(|t| t.kind == Kind::Op(Op::DoubleColon))
    {
        let (t, _, m) = (class_name, kind(Kind::Op(Op::DoubleColon)), ident).parse_next(i)?;
        (Some(t), m)
    } else {
        (None, ident(i)?)
    };
    if opt(kw(Kw::InsteadOf)).parse_next(i)?.is_some() {
        let Some(trait_name) = trait_name else {
            return fail.parse_next(i);
        };
        let instead_of =
            terminated(separated(1.., class_name, ch(b',')), ch(b';')).parse_next(i)?;
        return Ok(TraitRule::InsteadOf {
            trait_name,
            method,
            instead_of,
        });
    }
    kw(Kw::As).parse_next(i)?;
    let visibility = opt(any.verify_map(|t: Tok<'_>| match t.kind {
        Kind::Keyword(Kw::Public) => Some(Visibility::Public),
        Kind::Keyword(Kw::Protected) => Some(Visibility::Protected),
        Kind::Keyword(Kw::Private) => Some(Visibility::Private),
        _ => None,
    }))
    .parse_next(i)?;
    // A modifier but a visibility, then `;` or a name: PHP reads it as the modifier.
    let modifier = match (visibility, i.first(), i.get(1)) {
        (None, Some(t), Some(next))
            if matches!(
                t.kind,
                Kind::Keyword(Kw::Static | Kw::Abstract | Kw::Final | Kw::Readonly)
            ) && (next.kind == Kind::Char(b';') || next.kind == Kind::String) =>
        {
            let Kind::Keyword(k) = t.kind else {
                unreachable!("a modifier")
            };
            any.parse_next(i)?;
            Some((k, t.line))
        }
        _ => None,
    };
    let alias = opt(ident).parse_next(i)?;
    if visibility.is_none() && alias.is_none() && modifier.is_none() {
        return fail.parse_next(i);
    }
    ch(b';').parse_next(i)?;
    Ok(TraitRule::Alias {
        trait_name,
        method,
        visibility,
        alias,
        modifier,
    })
}

// ---------------------------------------------------------------------------------------------
// Objects

/// The arguments of a call: `(a, b, …)`, a trailing comma allowed.
fn paren_args<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Expr<'s>>> {
    args_at(i, 1)
}

/// `(a, b, …)` after `held` symbols of the call they are passed to, a trailing comma allowed.
fn args_at<'s>(i: &mut In<'_, 's>, held: u32) -> PResult<Vec<Expr<'s>>> {
    ch(b'(').parse_next(i)?;
    let args = args_after(i, held)?;
    ch(b')').parse_next(i)?;
    Ok(args)
}

/// The arguments after a call's `(`, up to its `)`, after `held` symbols of the call.
fn args_after<'s>(i: &mut In<'_, 's>, held: u32) -> PResult<Vec<Expr<'s>>> {
    let args: Vec<Expr<'s>> = terminated(
        separated(0.., items_within(held + 1, argument), ch(b',')),
        opt(ch(b',')),
    )
    .parse_next(i)?;
    fits(i, held + if args.is_empty() { 2 } else { 3 })?;
    Ok(args)
}

/// new_expr: `new` and the class, by name, `static`, a variable or a parenthesised value, then
/// its arguments if it has them. The `new` is on the line of the class that follows it.
fn new_expr<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    kw(Kw::New).parse_next(i)?;
    let Some(c) = i.first().copied() else {
        return fail.parse_next(i);
    };
    let class = match c.kind {
        Kind::String | Kind::NameFullyQualified | Kind::NameQualified | Kind::NameRelative => {
            class_ref(class_name(i)?)
        }
        Kind::Keyword(Kw::Static) => {
            any.parse_next(i)?;
            ClassRef::Static
        }
        Kind::Char(b'(') => ClassRef::Dynamic(Box::new(paren_at(i, 1)?)),
        Kind::Variable | Kind::Char(b'$') => {
            ClassRef::Dynamic(Box::new(within(i, 1, new_variable)?))
        }
        _ => return fail.parse_next(i),
    };
    // `new C::$name`: the class is the static property's value.
    let class = match i.first().copied() {
        Some(d)
            if d.kind == Kind::Op(Op::DoubleColon)
                && !matches!(class, ClassRef::Dynamic(_))
                && i.get(1)
                    .is_some_and(|n| matches!(n.kind, Kind::Variable | Kind::Char(b'$'))) =>
        {
            any.parse_next(i)?;
            let base = Expr::StaticProp {
                class,
                name: static_prop_name(i)?,
                line: d.line,
            };
            ClassRef::Dynamic(Box::new(new_variable_from(i, base)?))
        }
        _ => class,
    };
    let args = match opt(|i: &mut In<'_, 's>| args_at(i, 2)).parse_next(i)? {
        Some(args) => args,
        // `new C->m()` is a parse error: a member of a `new` needs its argument list.
        None => match i.first() {
            Some(t) if t.kind == Kind::Op(Op::Arrow) => {
                return Ok(Expr::Refused {
                    what: "-> after a new without its argument list, which PHP cannot parse",
                    line: t.line,
                });
            }
            Some(t) if t.kind == Kind::Op(Op::NullsafeArrow) => {
                return Ok(Expr::Refused {
                    what: "?-> after a new without its argument list, which PHP cannot parse",
                    line: t.line,
                });
            }
            _ => Vec::new(),
        },
    };
    Ok(Expr::New {
        class,
        args,
        line: c.line,
    })
}

/// The variable a `new` takes its class from, with its elements and properties, never a call.
fn new_variable<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let base = match i.first() {
        Some(t) if t.kind == Kind::Char(b'$') => variable_variable(i)?,
        _ => kind(Kind::Variable)
            .map(|t| Expr::Var(&t.text[1..], t.line))
            .parse_next(i)?,
    };
    new_variable_from(i, base)
}

/// The rest of the variable a `new` takes its class from, after `base`.
fn new_variable_from<'s>(i: &mut In<'_, 's>, mut base: Expr<'s>) -> PResult<Expr<'s>> {
    while let Some(t) = i.first().copied() {
        base = match t.kind {
            Kind::Char(b'[') => {
                let key = delimited(any, value_within(2), ch(b']')).parse_next(i)?;
                Expr::Dim(Box::new(base), Some(Box::new(key)), t.line)
            }
            Kind::Op(Op::Arrow | Op::NullsafeArrow) => {
                any.parse_next(i)?;
                Expr::Prop {
                    base: Box::new(base),
                    name: member_name(i)?,
                    nullsafe: t.kind == Kind::Op(Op::NullsafeArrow),
                    line: t.line,
                }
            }
            Kind::Op(Op::DoubleColon) => {
                any.parse_next(i)?;
                Expr::StaticProp {
                    class: ClassRef::Dynamic(Box::new(base)),
                    name: static_prop_name(i)?,
                    line: t.line,
                }
            }
            _ => break,
        };
    }
    Ok(base)
}

/// A member's name after `->`: as written, a variable, or `{expr}`.
fn member_name<'s>(i: &mut In<'_, 's>) -> PResult<MemberName<'s>> {
    let Some(t) = i.first().copied() else {
        return fail.parse_next(i);
    };
    Ok(match t.kind {
        Kind::String => {
            any.parse_next(i)?;
            MemberName::Named(t.text)
        }
        Kind::Variable => {
            any.parse_next(i)?;
            MemberName::Dynamic(Box::new(Expr::Var(&t.text[1..], t.line)))
        }
        Kind::Char(b'$') => MemberName::Dynamic(Box::new(variable_variable(i)?)),
        Kind::Char(b'{') => MemberName::Dynamic(Box::new(
            delimited(any, value_within(3), ch(b'}')).parse_next(i)?,
        )),
        _ => return fail.parse_next(i),
    })
}

/// A static property's name after `::`: `$name`, or one computed, `$$name` or `${expr}`.
fn static_prop_name<'s>(i: &mut In<'_, 's>) -> PResult<MemberName<'s>> {
    if let Some(t) = i.first().copied()
        && t.kind == Kind::Variable
    {
        any.parse_next(i)?;
        return Ok(MemberName::Named(&t.text[1..]));
    }
    match &mut variable_variable(i)? {
        Expr::Var(name, _) => Ok(MemberName::Named(name)),
        Expr::VarVar(name, _) => Ok(MemberName::Dynamic(Box::new(std::mem::replace(
            &mut **name,
            Expr::Null,
        )))),
        _ => fail.parse_next(i),
    }
}

/// After a value: `->name` or `?->name`, a property, or with arguments a method call.
fn arrow<'s>(i: &mut In<'_, 's>, base: Expr<'s>) -> PResult<Expr<'s>> {
    let t = any.parse_next(i)?;
    let nullsafe = t.kind == Kind::Op(Op::NullsafeArrow);
    let named_at = i.first().map_or(t.line, |n| n.line);
    let from: In<'_, 's> = i;
    let name = member_name(i)?;
    // A property is read on the line its name leaves.
    let read_at = match leaves(&from[..from.len() - i.len()]) {
        0 => t.line,
        l => l,
    };
    Ok(
        match opt(|i: &mut In<'_, 's>| args_at(i, 3)).parse_next(i)? {
            // A call is on the line its name begins on.
            Some(args) => Expr::MethodCall {
                line: named_at,
                base: Box::new(base),
                name,
                args,
                nullsafe,
            },
            None => Expr::Prop {
                base: Box::new(base),
                name,
                nullsafe,
                line: read_at,
            },
        },
    )
}

/// After a class, written on `class_line`: `::$name`, `::name(args)`, `::$name(args)`, `::NAME`,
/// `::{expr}` or `::class`.
fn static_member<'s>(
    i: &mut In<'_, 's>,
    class: ClassRef<'s>,
    class_line: u32,
) -> PResult<Expr<'s>> {
    let line = kind(Kind::Op(Op::DoubleColon)).parse_next(i)?.line;
    let Some(t) = i.first().copied() else {
        return fail.parse_next(i);
    };
    let from: In<'_, 's> = i;
    let name = match t.kind {
        Kind::Variable if i.get(1).is_some_and(|n| n.kind == Kind::Char(b'(')) => {
            any.parse_next(i)?;
            MemberName::Dynamic(Box::new(Expr::Var(&t.text[1..], t.line)))
        }
        // `C::$$name(args)`: a method named by the variable's variable.
        Kind::Char(b'$') => {
            let mut v = variable_variable(i)?;
            if i.first().is_some_and(|n| n.kind == Kind::Char(b'(')) {
                MemberName::Dynamic(Box::new(v))
            } else {
                let name = match &mut v {
                    Expr::Var(name, _) => MemberName::Named(name),
                    Expr::VarVar(name, _) => {
                        MemberName::Dynamic(Box::new(std::mem::replace(&mut **name, Expr::Null)))
                    }
                    _ => return fail.parse_next(i),
                };
                return Ok(Expr::StaticProp { class, name, line });
            }
        }
        Kind::Variable => {
            let name = static_prop_name(i)?;
            return Ok(Expr::StaticProp { class, name, line });
        }
        Kind::String | Kind::Keyword(_) => {
            any.parse_next(i)?;
            if t.text.eq_ignore_ascii_case(b"class")
                && !i.first().is_some_and(|n| n.kind == Kind::Char(b'('))
            {
                return Ok(Expr::ClassName(class, line));
            }
            MemberName::Named(t.text)
        }
        Kind::Char(b'{') => MemberName::Dynamic(Box::new(
            delimited(any, value_within(3), ch(b'}')).parse_next(i)?,
        )),
        _ => return fail.parse_next(i),
    };
    // A constant is read on the line its name ends on.
    let read_at = from[..from.len() - i.len()].last().map_or(line, |n| n.line);
    Ok(
        match opt(|i: &mut In<'_, 's>| args_at(i, 3)).parse_next(i)? {
            // A call is on the line its name begins on.
            Some(args) => Expr::StaticCall {
                line: t.line,
                class,
                name,
                args,
            },
            None => Expr::ClassConst {
                class,
                name,
                line: read_at,
                class_line,
            },
        },
    )
}

/// clone_expr: `clone value`, or PHP 8.5's `clone(value)` and `clone(value, [properties])`.
fn clone_expr<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let t = kw(Kw::Clone).parse_next(i)?;
    if i.first().is_some_and(|n| n.kind == Kind::Char(b'(')) {
        let mut args: Vec<Expr<'s>> = delimited(
            ch(b'('),
            terminated(
                separated(1..=2, items_within(2, expr), ch(b',')),
                opt(ch(b',')),
            ),
            ch(b')'),
        )
        .parse_next(i)?;
        let with = (args.len() == 2).then(|| Box::new(args.remove(1)));
        return Ok(Expr::Clone {
            subject: Box::new(args.remove(0)),
            with,
            line: t.line,
        });
    }
    let from: In<'_, 's> = i;
    let subject = within(i, 1, |i: &mut In<'_, 's>| expr_from(i, power::POSTFIX))?;
    // On the line its value leaves.
    let line = match leaves_of(&subject, &from[..from.len() - i.len()], i.first()) {
        0 => t.line,
        l => l,
    };
    Ok(Expr::Clone {
        subject: Box::new(subject),
        with: None,
        line,
    })
}

/// The class on the right of `instanceof`: a name, `static`, or a value.
fn instanceof_class<'s>(i: &mut In<'_, 's>, power: i64) -> PResult<ClassRef<'s>> {
    match i.first().map(|t| t.kind) {
        Some(
            Kind::String | Kind::NameFullyQualified | Kind::NameQualified | Kind::NameRelative,
        ) => Ok(class_ref(class_name(i)?)),
        Some(Kind::Keyword(Kw::Static)) => {
            any.parse_next(i)?;
            Ok(ClassRef::Static)
        }
        _ => Ok(ClassRef::Dynamic(Box::new(within(
            i,
            2,
            |i: &mut In<'_, 's>| expr_from(i, power),
        )?))),
    }
}

// ---------------------------------------------------------------------------------------------
// Expressions

/// Binding powers, from the manual's operator precedence table: higher binds tighter.
mod power {
    pub const OR: i64 = 10;
    pub const XOR: i64 = 20;
    pub const AND: i64 = 30;
    pub const PRINT: i64 = 40;
    pub const ASSIGN: i64 = 50;
    pub const TERNARY: i64 = 60;
    pub const COALESCE: i64 = 70;
    pub const BOOLEAN_OR: i64 = 80;
    pub const BOOLEAN_AND: i64 = 90;
    pub const BIT_OR: i64 = 100;
    pub const BIT_XOR: i64 = 110;
    pub const BIT_AND: i64 = 120;
    pub const EQUALITY: i64 = 130;
    pub const COMPARISON: i64 = 140;
    pub const PIPE: i64 = 145;
    pub const CONCAT: i64 = 150;
    pub const SHIFT: i64 = 160;
    pub const ADD: i64 = 170;
    pub const MUL: i64 = 180;
    pub const NOT: i64 = 190;
    pub const INSTANCEOF: i64 = 200;
    pub const UNARY: i64 = 210;
    pub const POW: i64 = 220;
    pub const POSTFIX: i64 = 230;
}

#[derive(Clone, Copy)]
enum Assoc {
    Left,
    Right,
    /// Two in a row are a parse error: `a == b == c`.
    Neither,
}

#[derive(Clone, Copy)]
enum Infix {
    Bin(BinOp),
    Assign(Option<BinOp>),
    Coalesce,
    AssignCoalesce,
    InstanceOf,
    Pipe,
}

#[derive(Clone, Copy)]
enum Prefix {
    Unary(UnOp),
    IncDec(bool),
    Print,
    Include(IncludeKind),
    Cast(Cast),
    Throw,
}

#[derive(Clone, Copy)]
enum Postfix {
    IncDec(bool),
    Ternary,
}

/// The infix operator a token is: its binding power, how it groups, and what it makes.
fn infix(k: Kind) -> Option<(i64, Assoc, Infix)> {
    use Assoc::{Left, Neither, Right};
    use Infix::{Assign, AssignCoalesce, Bin, Coalesce, InstanceOf};
    Some(match k {
        Kind::Keyword(Kw::Or) => (power::OR, Left, Bin(BinOp::Or)),
        Kind::Keyword(Kw::Xor) => (power::XOR, Left, Bin(BinOp::Xor)),
        Kind::Keyword(Kw::And) => (power::AND, Left, Bin(BinOp::And)),
        Kind::Char(b'=') => (power::ASSIGN, Right, Assign(None)),
        Kind::Op(Op::PlusEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::Add))),
        Kind::Op(Op::MinusEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::Sub))),
        Kind::Op(Op::MulEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::Mul))),
        Kind::Op(Op::DivEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::Div))),
        Kind::Op(Op::ModEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::Mod))),
        Kind::Op(Op::PowEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::Pow))),
        Kind::Op(Op::ConcatEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::Concat))),
        Kind::Op(Op::CoalesceEqual) => (power::ASSIGN, Right, AssignCoalesce),
        Kind::Op(Op::AndEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::BitAnd))),
        Kind::Op(Op::OrEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::BitOr))),
        Kind::Op(Op::XorEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::BitXor))),
        Kind::Op(Op::ShiftLeftEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::ShiftLeft))),
        Kind::Op(Op::ShiftRightEqual) => (power::ASSIGN, Right, Assign(Some(BinOp::ShiftRight))),
        Kind::Op(Op::Coalesce) => (power::COALESCE, Right, Coalesce),
        Kind::Op(Op::BooleanOr) => (power::BOOLEAN_OR, Left, Bin(BinOp::Or)),
        Kind::Op(Op::BooleanAnd) => (power::BOOLEAN_AND, Left, Bin(BinOp::And)),
        Kind::Char(b'|') => (power::BIT_OR, Left, Bin(BinOp::BitOr)),
        Kind::Char(b'^') => (power::BIT_XOR, Left, Bin(BinOp::BitXor)),
        Kind::AmpNotVar | Kind::AmpVar => (power::BIT_AND, Left, Bin(BinOp::BitAnd)),
        Kind::Op(Op::Equal) => (power::EQUALITY, Neither, Bin(BinOp::Equal)),
        Kind::Op(Op::NotEqual | Op::NotEqualAngle) => {
            (power::EQUALITY, Neither, Bin(BinOp::NotEqual))
        }
        Kind::Op(Op::Identical) => (power::EQUALITY, Neither, Bin(BinOp::Identical)),
        Kind::Op(Op::NotIdentical) => (power::EQUALITY, Neither, Bin(BinOp::NotIdentical)),
        Kind::Op(Op::Spaceship) => (power::EQUALITY, Neither, Bin(BinOp::Spaceship)),
        Kind::Char(b'<') => (power::COMPARISON, Neither, Bin(BinOp::Less)),
        Kind::Op(Op::SmallerOrEqual) => (power::COMPARISON, Neither, Bin(BinOp::LessOrEqual)),
        Kind::Char(b'>') => (power::COMPARISON, Neither, Bin(BinOp::Greater)),
        Kind::Op(Op::GreaterOrEqual) => (power::COMPARISON, Neither, Bin(BinOp::GreaterOrEqual)),
        Kind::Op(Op::Pipe) => (power::PIPE, Left, Infix::Pipe),
        Kind::Char(b'.') => (power::CONCAT, Left, Bin(BinOp::Concat)),
        Kind::Op(Op::ShiftLeft) => (power::SHIFT, Left, Bin(BinOp::ShiftLeft)),
        Kind::Op(Op::ShiftRight) => (power::SHIFT, Left, Bin(BinOp::ShiftRight)),
        Kind::Char(b'+') => (power::ADD, Left, Bin(BinOp::Add)),
        Kind::Char(b'-') => (power::ADD, Left, Bin(BinOp::Sub)),
        Kind::Char(b'*') => (power::MUL, Left, Bin(BinOp::Mul)),
        Kind::Char(b'/') => (power::MUL, Left, Bin(BinOp::Div)),
        Kind::Char(b'%') => (power::MUL, Left, Bin(BinOp::Mod)),
        Kind::Keyword(Kw::InstanceOf) => (power::INSTANCEOF, Left, InstanceOf),
        Kind::Op(Op::Pow) => (power::POW, Right, Bin(BinOp::Pow)),
        _ => return None,
    })
}

/// The prefix operator a token is, and the binding power of its operand.
fn prefix(k: Kind) -> Option<(i64, Prefix)> {
    Some(match k {
        Kind::Char(b'!') => (power::NOT, Prefix::Unary(UnOp::Not)),
        Kind::Char(b'-') => (power::UNARY, Prefix::Unary(UnOp::Neg)),
        Kind::Char(b'+') => (power::UNARY, Prefix::Unary(UnOp::Plus)),
        Kind::Op(Op::Inc) => (power::UNARY, Prefix::IncDec(true)),
        Kind::Op(Op::Dec) => (power::UNARY, Prefix::IncDec(false)),
        Kind::Char(b'~') => (power::UNARY, Prefix::Unary(UnOp::BitNot)),
        Kind::Char(b'@') => (power::UNARY, Prefix::Unary(UnOp::Silence)),
        Kind::Keyword(Kw::Throw) => (0, Prefix::Throw),
        Kind::Cast(c) => (power::UNARY, Prefix::Cast(c)),
        Kind::Keyword(Kw::Print) => (power::PRINT, Prefix::Print),
        Kind::Keyword(Kw::Include) => (power::PRINT, Prefix::Include(IncludeKind::Include)),
        Kind::Keyword(Kw::IncludeOnce) => (power::PRINT, Prefix::Include(IncludeKind::IncludeOnce)),
        Kind::Keyword(Kw::Require) => (power::PRINT, Prefix::Include(IncludeKind::Require)),
        Kind::Keyword(Kw::RequireOnce) => (power::PRINT, Prefix::Include(IncludeKind::RequireOnce)),
        _ => return None,
    })
}

/// The postfix operator a token is, and its binding power.
fn postfix(k: Kind) -> Option<(i64, Postfix)> {
    Some(match k {
        Kind::Op(Op::Inc) => (power::POSTFIX, Postfix::IncDec(true)),
        Kind::Op(Op::Dec) => (power::POSTFIX, Postfix::IncDec(false)),
        Kind::Char(b'?') => (power::TERNARY, Postfix::Ternary),
        _ => return None,
    })
}

pub fn expr<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    expr_from(i, 0)
}

fn assign<'s>(op: Option<BinOp>, place: Expr<'s>, value: Expr<'s>, line: u32) -> PResult<Expr<'s>> {
    if op.is_none() && matches!(place, Expr::Array(_, _, true) | Expr::List(..)) {
        return Ok(match pattern_of(place, None) {
            Ok(p) => Expr::Destructure(p, Box::new(value), line),
            Err((what, line)) => Expr::Refused { what, line },
        });
    }
    if !place.is_place() {
        return Err(ContextError::new());
    }
    Ok(match op {
        None => Expr::Assign(Box::new(place), Box::new(value), line),
        Some(op) => Expr::AssignOp(op, Box::new(place), Box::new(value), line),
    })
}

/// The list a `[…]` or `list(…)` on the left of `=` or after `as` writes, inside a list written
/// the way `outer` is, where there is one. What PHP refuses before the page runs is refused by
/// name: an empty list, keyed and unkeyed places mixed, a place left out of a keyed list, `[]`
/// inside `list()` or the other way round, and a place that is not a variable or an element.
fn pattern_of(list: Expr<'_>, outer: Option<bool>) -> Result<Pattern<'_>, (&'static str, u32)> {
    let mut list = list;
    let (items, short, line) = match &mut list {
        Expr::Array(items, line, short) => (
            std::mem::take(items).into_iter().map(Some).collect(),
            *short,
            *line,
        ),
        Expr::List(items, short, line) => (std::mem::take(items), *short, *line),
        _ => unreachable!("a list"),
    };
    if outer.is_some_and(|o| o != short) {
        return Err(("[] and list() mixed in one list, which PHP refuses", line));
    }
    let items: Vec<Option<Item<'_>>> = items;
    if items.iter().all(Option::is_none) {
        return Err(("an empty list, which PHP refuses", line));
    }
    let keyed = items.iter().flatten().any(|it| it.key.is_some());
    if keyed && items.iter().flatten().any(|it| it.key.is_none()) {
        return Err((
            "a list with keyed and unkeyed places mixed, which PHP refuses",
            line,
        ));
    }
    if keyed && items.iter().any(Option::is_none) {
        return Err(("a place left out of a keyed list, which PHP refuses", line));
    }
    let mut places = Vec::with_capacity(items.len());
    for item in items {
        let Some(item) = item else {
            places.push(None);
            continue;
        };
        let target = match item.value {
            Expr::Refused { what, line } => return Err((what, line)),
            v @ (Expr::Array(_, _, true) | Expr::List(..)) if item.by_ref.is_none() => {
                Target::List(pattern_of(v, Some(short))?)
            }
            v if v.is_place() => Target::Place(v),
            Expr::Call { .. } => {
                return Err(("a call's value written to, which PHP refuses", line));
            }
            _ => {
                return Err((
                    "a value that is not a place written to, which PHP refuses",
                    line,
                ));
            }
        };
        places.push(Some(ListPlace {
            key: item.key,
            target,
            by_ref: item.by_ref,
        }));
    }
    Ok(Pattern { places, line })
}

fn inc_dec<'s>(pre: bool, inc: bool, place: Expr<'s>, line: u32) -> PResult<Expr<'s>> {
    if !place.is_place() {
        return Err(ContextError::new());
    }
    Ok(Expr::IncDec {
        pre,
        inc,
        place: Box::new(place),
        line,
    })
}

/// A cast written `t` by cast `c`'s name: PHP deprecates the names it does not keep as it reads
/// them.
fn non_canonical(c: Cast, t: &Tok<'_>) {
    let (name, canonical): (&[u8], &[u8]) = match c {
        Cast::Integer => (b"integer", b"int"),
        Cast::Boolean => (b"boolean", b"bool"),
        Cast::Double => (b"double", b"float"),
        Cast::Binary => (b"binary", b"string"),
        _ => return,
    };
    let text = [
        &b"Non-canonical cast ("[..],
        name,
        b") is deprecated, use the (",
        canonical,
        b") cast instead",
    ]
    .concat();
    note(When::Reading, place(t.text), E_DEPRECATED, text, t.line);
}

fn fold_prefix<'s>(op: Prefix, a: Expr<'s>, line: u32) -> PResult<Expr<'s>> {
    Ok(match op {
        Prefix::Unary(op) => Expr::Unary(op, Box::new(a), line),
        Prefix::IncDec(inc) => return inc_dec(true, inc, a, line),
        Prefix::Print => Expr::Print(Box::new(a), line),
        Prefix::Include(kind) => Expr::Include(kind, Box::new(a), line),
        Prefix::Cast(c) => {
            let to = match c {
                Cast::Int => CastTo::Int,
                Cast::Float => CastTo::Float,
                Cast::String => CastTo::Str,
                Cast::Bool => CastTo::Bool,
                Cast::Array => CastTo::Array,
                Cast::Integer => CastTo::Int,
                Cast::Boolean => CastTo::Bool,
                Cast::Double => CastTo::Float,
                Cast::Binary => CastTo::Str,
                Cast::Object => return Ok(Expr::ObjectCast(Box::new(a), line)),
                Cast::Real | Cast::Unset | Cast::Void => {
                    return Ok(Expr::Refused {
                        what: "a cast PHP does not have",
                        line,
                    });
                }
            };
            Expr::Cast(to, Box::new(a), line)
        }
        Prefix::Throw => Expr::Throw(Box::new(a), line),
    })
}

fn fold_infix<'s>(op: Infix, a: Expr<'s>, b: Expr<'s>, line: u32) -> PResult<Expr<'s>> {
    Ok(match op {
        Infix::Bin(op) => Expr::Bin(op, Box::new(a), Box::new(b), line),
        Infix::Assign(op) => return assign(op, a, b, line),
        Infix::Coalesce => Expr::Coalesce(Box::new(a), Box::new(b)),
        Infix::AssignCoalesce if a.is_place() => {
            Expr::AssignCoalesce(Box::new(a), Box::new(b), line)
        }
        Infix::Pipe => pipe(a, b, line),
        // `instanceof` takes a class, not a value, on its right: read in `expr_from`.
        Infix::AssignCoalesce | Infix::InstanceOf => return Err(ContextError::new()),
    })
}

/// `value |> callable`: where the callable is a first-class callable of a function, a method or
/// a static method, the call of it given the value, as PHP compiles it; else the callable, called
/// with the value once both have run.
fn pipe<'s>(value: Expr<'s>, mut call: Expr<'s>, line: u32) -> Expr<'s> {
    let fcc = |args: &[Expr<'_>]| matches!(args, [Expr::Fcc(_)]);
    // What finding the call leaves on the stack above the value: a method's object.
    let raise = match &call {
        Expr::Call { args, .. } | Expr::StaticCall { args, .. } if fcc(args) => Some(0),
        Expr::MethodCall {
            args,
            nullsafe: false,
            ..
        } if fcc(args) => Some(1),
        _ => None,
    };
    if let Some(raise) = raise
        && let Expr::Call { args, .. }
        | Expr::StaticCall { args, .. }
        | Expr::MethodCall { args, .. } = &mut call
    {
        *args = vec![Expr::Piped { raise, line }];
    }
    Expr::Pipe {
        value: Box::new(value),
        call: Box::new(call),
        direct: raise.is_some(),
        line,
    }
}

/// An expression whose operators bind at least as tightly as `min`: an operand, or a prefix
/// operator and its operand, then each postfix and infix operator that binds tightly enough.
/// Each operator's node carries its token's line.
fn expr_from<'s>(i: &mut In<'_, 's>, min: i64) -> PResult<Expr<'s>> {
    nested(i, |i| expr_here(i, min))
}

/// Whether `tokens` are literals only, numbers and strings joined by `.` in parentheses or not,
/// which PHP joins as it reads them.
fn literal_tokens(tokens: &[Tok<'_>]) -> bool {
    tokens.iter().all(|t| {
        matches!(
            t.kind,
            Kind::LNumber
                | Kind::DNumber
                | Kind::ConstantEncapsedString
                | Kind::Char(b'(' | b')' | b'.')
        )
    })
}

/// Whether `x` is a number or a string, and the tokens it was read from are literals only.
fn literal(x: &Expr<'_>, read: &[Tok<'_>]) -> bool {
    matches!(x, Expr::Int(_) | Expr::Float(_) | Expr::Str(_)) && literal_tokens(read)
}

/// A literal's bytes, as a concatenation joins them.
fn literal_bytes(x: &Expr<'_>, out: &mut Vec<u8>) {
    match x {
        Expr::Int(n) => out.extend_from_slice(n.to_string().as_bytes()),
        Expr::Float(f) => crate::print::at_precision(*f, JOIN_PRECISION.with(|p| p.get()), out),
        Expr::Str(s) => out.extend_from_slice(s),
        _ => unreachable!("a literal"),
    }
}

fn expr_here<'s>(i: &mut In<'_, 's>, min: i64) -> PResult<Expr<'s>> {
    let start: In<'_, 's> = i;
    let mut lhs = match opt(operand).parse_next(i)? {
        Some(e) => e,
        None => match yield_expr(i)? {
            Some(y) => y,
            None => {
                let Some((t, (power, op))) =
                    i.first().and_then(|t| prefix(t.kind).map(|p| (*t, p)))
                else {
                    return fail.parse_next(i);
                };
                any.parse_next(i)?;
                if let Prefix::Cast(c) = op {
                    non_canonical(c, &t);
                }
                let from: In<'_, 's> = i;
                let mut a = within(i, 1, |i: &mut In<'_, 's>| expr_from(i, power))?;
                // A place an assignment follows is the assignment's, which the operator then
                // takes whole: PHP reads `@$a = $b` and `!$a = f()` as `@($a = $b)`, `!($a = f())`.
                if matches!(op, Prefix::Unary(_) | Prefix::Cast(_))
                    && (a.is_place() || matches!(a, Expr::Array(_, _, true) | Expr::List(..)))
                    && i.first().is_some_and(|n| {
                        matches!(
                            infix(n.kind),
                            Some((_, _, Infix::Assign(_) | Infix::AssignCoalesce))
                        )
                    })
                {
                    *i = from;
                    a = within(i, 1, |i: &mut In<'_, 's>| expr_from(i, power::ASSIGN))?;
                }
                // A cast, a unary operator or `print` is on the line its operand leaves.
                let line = match op {
                    Prefix::Cast(_)
                    | Prefix::Print
                    | Prefix::Unary(UnOp::Neg | UnOp::Plus | UnOp::Not | UnOp::BitNot) => {
                        match leaves_of(&a, &from[..from.len() - i.len()], i.first()) {
                            0 => t.line,
                            l => l,
                        }
                    }
                    _ => t.line,
                };
                fold_prefix(op, a, line)?
            }
        },
    };
    // Whether `lhs` is literals joined by `.`, which PHP joins into one string as it reads them.
    let mut lhs_literal = literal(&lhs, &start[..start.len() - i.len()]);
    // The power of the last infix operator when it groups neither way.
    let mut last_neither = None;
    // Whether `lhs` is a ternary just made here, without parentheses, and whether it is short.
    let mut bare_ternary: Option<bool> = None;
    while let Some(t) = i.first().copied() {
        if let Some((power, op)) = postfix(t.kind) {
            if power < min {
                break;
            }
            any.parse_next(i)?;
            lhs_literal = false;
            match op {
                Postfix::IncDec(inc) => {
                    fits(i, 2)?;
                    lhs = inc_dec(false, inc, lhs, t.line)?;
                    bare_ternary = None;
                }
                Postfix::Ternary => {
                    let (made, short) = ternary(i, lhs)?;
                    lhs = match bare_ternary {
                        Some(inner_short) if !(inner_short && short) => Expr::Refused {
                            what: "a ternary inside a ternary without parentheses",
                            line: t.line,
                        },
                        _ => made,
                    };
                    bare_ternary = Some(short);
                }
            }
            continue;
        }
        if let Some((power, assoc, op)) = infix(t.kind) {
            if power < min || last_neither == Some(power) {
                break;
            }
            let right = match assoc {
                Assoc::Left | Assoc::Neither => power + 1,
                Assoc::Right => power - 1,
            };
            last_neither = matches!(assoc, Assoc::Neither).then_some(power);
            any.parse_next(i)?;
            if matches!(op, Infix::Assign(None))
                && let Some(amp_line) = amp(i)?
            {
                let source = within(i, 3, reference_source)?;
                if !lhs.is_place() {
                    return fail.parse_next(i);
                }
                lhs = Expr::AssignRef(Box::new(lhs), Box::new(source), amp_line);
                lhs_literal = false;
                bare_ternary = None;
                continue;
            }
            if matches!(op, Infix::InstanceOf) {
                let class = instanceof_class(i, right)?;
                lhs = Expr::InstanceOf(Box::new(lhs), class, t.line);
                lhs_literal = false;
                bare_ternary = None;
                continue;
            }
            // An arrow function on the right of `|>` must be in parentheses, or PHP refuses it.
            let bare_arrow = matches!(op, Infix::Pipe)
                && matches!(
                    (i.first().map(|t| t.kind), i.get(1).map(|t| t.kind)),
                    (Some(Kind::Keyword(Kw::Fn)), _)
                        | (Some(Kind::Keyword(Kw::Static)), Some(Kind::Keyword(Kw::Fn)))
                );
            let from: In<'_, 's> = i;
            let rhs = within(i, 2, |i: &mut In<'_, 's>| expr_from(i, right))?;
            if bare_arrow {
                lhs = Expr::Refused {
                    what: "an arrow function on the right of |> without parentheses, which PHP refuses",
                    line: t.line,
                };
                lhs_literal = false;
                bare_ternary = None;
                continue;
            }
            if lhs_literal
                && matches!(op, Infix::Bin(BinOp::Concat))
                && literal(&rhs, &from[..from.len() - i.len()])
            {
                let mut joined = match &mut lhs {
                    Expr::Str(s) => std::mem::take(s),
                    other => {
                        let mut s = Vec::new();
                        literal_bytes(other, &mut s);
                        s
                    }
                };
                literal_bytes(&rhs, &mut joined);
                lhs = Expr::Str(joined);
                bare_ternary = None;
                continue;
            }
            // A binary operator is on the line its second operand leaves.
            let line = match op {
                Infix::Bin(BinOp::And | BinOp::Or) => t.line,
                Infix::Bin(_) => match leaves_of(&rhs, &from[..from.len() - i.len()], i.first()) {
                    0 => t.line,
                    l => l,
                },
                _ => t.line,
            };
            lhs = fold_infix(op, lhs, rhs, line)?;
            lhs_literal = false;
            bare_ternary = None;
            continue;
        }
        break;
    }
    Ok(lhs)
}

/// `yield`, `yield value`, `yield key => value` or `yield from value`, where one starts here:
/// what `yield` yields reaches as far as an assignment does, and a `=>` after it makes it a key.
fn yield_expr<'s>(i: &mut In<'_, 's>) -> PResult<Option<Expr<'s>>> {
    let Some(t) = i.first().copied() else {
        return Ok(None);
    };
    match t.kind {
        Kind::YieldFrom => {
            any.parse_next(i)?;
            let a = within(i, 1, |i: &mut In<'_, 's>| expr_from(i, power::ASSIGN + 1))?;
            Ok(Some(Expr::YieldFrom(Box::new(a), t.line)))
        }
        Kind::Keyword(Kw::Yield) => {
            any.parse_next(i)?;
            let first = opt(|i: &mut In<'_, 's>| within(i, 1, |i| expr_from(i, power::ASSIGN)))
                .parse_next(i)?;
            let Some(first) = first else {
                return Ok(Some(Expr::Yield {
                    key: None,
                    value: None,
                    line: t.line,
                }));
            };
            if opt(kind(Kind::Op(Op::DoubleArrow)))
                .parse_next(i)?
                .is_none()
            {
                return Ok(Some(Expr::Yield {
                    key: None,
                    value: Some(Box::new(first)),
                    line: t.line,
                }));
            }
            let value = within(i, 3, |i: &mut In<'_, 's>| expr_from(i, power::ASSIGN))?;
            Ok(Some(Expr::Yield {
                key: Some(Box::new(first)),
                value: Some(Box::new(value)),
                line: t.line,
            }))
        }
        _ => Ok(None),
    }
}

/// After `?`: `then : else`, or `: else` for the short form. Gives back whether it is short.
fn ternary<'s>(i: &mut In<'_, 's>, cond: Expr<'s>) -> PResult<(Expr<'s>, bool)> {
    let then = opt(value_within(2)).parse_next(i)?;
    ch(b':').parse_next(i)?;
    // `cond ? then :`, or `cond ? :` for the short form.
    let held = if then.is_some() { 4 } else { 3 };
    let otherwise = within(i, held, |i: &mut In<'_, 's>| {
        expr_from(i, power::TERNARY + 1)
    })?;
    let short = then.is_none();
    Ok((
        Expr::Ternary(Box::new(cond), then.map(Box::new), Box::new(otherwise)),
        short,
    ))
}

/// What an `&` may take a reference to: a variable, a property, an element of one, or a call.
fn reference_source<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let source = operand(i)?;
    if !source.is_place()
        && !matches!(
            source,
            Expr::Call { .. }
                | Expr::MethodCall { .. }
                | Expr::StaticCall { .. }
                | Expr::CallValue { .. }
        )
    {
        return fail.parse_next(i);
    }
    Ok(source)
}

/// operand: a value, then each `[key]`, `->member`, `?->member` and `::member` after it.
fn operand<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    fits(i, 1)?;
    let opens = i.first().is_some_and(|t| t.kind == Kind::Char(b'('));
    let mut base = primary(i)?;
    // A `?->` chain in parentheses ends there, which the tree does not keep: one with more
    // members after it is refused.
    if opens
        && base.nullsafe_chain()
        && let Some(t) = i.first()
        && matches!(
            t.kind,
            Kind::Char(b'[') | Kind::Op(Op::Arrow | Op::NullsafeArrow | Op::DoubleColon)
        )
    {
        base = Expr::Refused {
            what: "a ?-> chain in parentheses with more after it",
            line: t.line,
        };
    }
    loop {
        if let Some(t) = opt(ch(b'[')).parse_next(i)? {
            let from: In<'_, 's> = i;
            let key = opt(value_within(2)).parse_next(i)?;
            // An element is read on the line its key leaves.
            let line = match &key {
                Some(k) => match leaves_of(k, &from[..from.len() - i.len()], i.first()) {
                    0 => t.line,
                    l => l,
                },
                None => t.line,
            };
            fits(i, 4)?;
            ch(b']').parse_next(i)?;
            base = Expr::Dim(Box::new(base), key.map(Box::new), line);
            continue;
        }
        if let Some(t) = i.first() {
            if matches!(t.kind, Kind::Op(Op::Arrow | Op::NullsafeArrow)) {
                base = arrow(i, base)?;
                continue;
            }
            if t.kind == Kind::Op(Op::DoubleColon) {
                // A `?->` chain's null passes over a `::` member after it, which whp does not
                // compile into the chain.
                let line = t.line;
                let safe = base.nullsafe_chain();
                base = static_member(i, ClassRef::Dynamic(Box::new(base)), line)?;
                if safe {
                    base = Expr::Refused {
                        what: "a :: member of a ?-> chain",
                        line,
                    };
                }
                continue;
            }
            // A value called: a variable, an element, a property in parentheses, a string or an
            // array, a closure in parentheses, or what a call gives. `new C()` takes its own
            // arguments, and a `?->` chain is refused before it.
            if t.kind == Kind::Char(b'(')
                && !matches!(base, Expr::Refused { .. })
                && (opens || (!matches!(base, Expr::New { .. }) && is_callee(&base)))
            {
                let line = t.line;
                let args = args_at(i, 1)?;
                base = Expr::CallValue {
                    callee: Box::new(base),
                    args,
                    line,
                };
                continue;
            }
        }
        return Ok(base);
    }
}

/// primary: a literal, a variable, a call, a parenthesised expression, an array, or a construct.
fn primary<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let Some(t) = i.first().copied() else {
        return fail.parse_next(i);
    };
    match t.kind {
        Kind::Variable => {
            any.parse_next(i)?;
            Ok(Expr::Var(&t.text[1..], t.line))
        }
        Kind::Char(b'$') => variable_variable(i),
        Kind::LNumber => {
            any.parse_next(i)?;
            Ok(Expr::Int(int_literal(t.text)))
        }
        Kind::DNumber => {
            any.parse_next(i)?;
            Ok(match radix_past_int(t.text) {
                Some(what) => Expr::Refused { what, line: t.line },
                None => Expr::Float(float_literal(t.text)),
            })
        }
        Kind::ConstantEncapsedString => {
            any.parse_next(i)?;
            Ok(match constant_string(t.text, t.line) {
                Ok(s) => Expr::Str(s),
                Err(what) => Expr::Refused { what, line: t.line },
            })
        }
        Kind::Char(b'"') => double_quoted(i),
        Kind::StartHeredoc => heredoc(i),
        Kind::Char(b'(') => paren(i),
        Kind::Char(b'[') => {
            any.parse_next(i)?;
            let items = holed_items(i, 1)?;
            ch(b']').parse_next(i)?;
            Ok(if items.iter().all(Option::is_some) {
                Expr::Array(items.into_iter().flatten().collect(), t.line, true)
            } else {
                Expr::List(items, true, t.line)
            })
        }
        Kind::Keyword(Kw::List) if i.get(1).is_some_and(|t| t.kind == Kind::Char(b'(')) => {
            delimited(
                (any, ch(b'(')),
                |i: &mut In<'_, 's>| holed_items(i, 2),
                ch(b')'),
            )
            .map(|items| Expr::List(items, false, t.line))
            .parse_next(i)
        }
        Kind::Keyword(Kw::Array) if i.get(1).is_some_and(|t| t.kind == Kind::Char(b'(')) => {
            delimited(
                (any, ch(b'(')),
                |i: &mut In<'_, 's>| array_items(i, 2),
                ch(b')'),
            )
            .map(|items| Expr::Array(items, t.line, false))
            .parse_next(i)
        }
        Kind::Keyword(Kw::Isset) => delimited(
            (any, ch(b'(')),
            terminated(
                separated(1.., items_within(2, expr), ch(b',')),
                opt(ch(b',')),
            ),
            (|i: &mut In<'_, 's>| fits(i, 4), ch(b')')),
        )
        .map(Expr::Isset)
        .parse_next(i),
        Kind::Keyword(Kw::Empty) => delimited(
            (any, ch(b'(')),
            value_within(2),
            (|i: &mut In<'_, 's>| fits(i, 4), ch(b')')),
        )
        .map(|e| Expr::Empty(Box::new(e)))
        .parse_next(i),
        Kind::Keyword(Kw::Match) => match_expr(i),
        Kind::Magic(Magic::Dir) => any.map(|_| Expr::Dir).parse_next(i),
        Kind::Magic(Magic::File) => any.map(|_| Expr::File).parse_next(i),
        Kind::Magic(Magic::Line) => any.map(|t: Tok<'s>| Expr::Line(t.line)).parse_next(i),
        Kind::Magic(
            m @ (Magic::Class | Magic::Function | Magic::Method | Magic::Trait | Magic::Namespace),
        ) => {
            any.parse_next(i)?;
            Ok(Expr::Magic(m, t.line))
        }
        // `exit` and `die`, with or without their parentheses: a call of `exit`, which no page can
        // declare.
        Kind::Keyword(Kw::Exit | Kw::Die) => {
            any.parse_next(i)?;
            let args = if opt(ch(b'(')).parse_next(i)?.is_some() {
                let args = args_after(i, 1)?;
                ch(b')').parse_next(i)?;
                args
            } else {
                Vec::new()
            };
            Ok(Expr::Call {
                name: EXIT,
                form: Form::Fully,
                args,
                line: t.line,
                ends: 0,
                callable: 0,
            })
        }
        // `readonly(…)` calls the global function of that name, wherever it is written.
        Kind::Keyword(Kw::Readonly) if i.get(1).is_some_and(|n| n.kind == Kind::Char(b'(')) => {
            any.parse_next(i)?;
            ch(b'(').parse_next(i)?;
            let args = args_after(i, 1)?;
            ch(b')').parse_next(i)?;
            Ok(Expr::Call {
                name: t.text,
                form: Form::Fully,
                args,
                line: t.line,
                ends: 0,
                callable: 0,
            })
        }
        Kind::Keyword(Kw::New) => new_expr(i),
        Kind::Keyword(Kw::Clone) => clone_expr(i),
        Kind::Keyword(Kw::Static)
            if i.get(1)
                .is_some_and(|n| n.kind == Kind::Op(Op::DoubleColon)) =>
        {
            let s = any.parse_next(i)?;
            static_member(i, ClassRef::Static, s.line)
        }
        Kind::String | Kind::NameFullyQualified | Kind::NameQualified | Kind::NameRelative => {
            name(i)
        }
        Kind::Keyword(Kw::Function | Kw::Fn) => closure(i, false),
        Kind::Keyword(Kw::Static)
            if i.get(1)
                .is_some_and(|n| matches!(n.kind, Kind::Keyword(Kw::Function | Kw::Fn))) =>
        {
            any.parse_next(i)?;
            closure(i, true)
        }
        _ => fail.parse_next(i),
    }
}

/// A closure, `function &(params) use ($a, &$b): T { … }`, or an arrow function,
/// `fn &(params): T => expr`, `static` where `is_static`; whose `use`, parameters and return
/// type PHP rejects as it compiles it noted.
fn closure<'s>(i: &mut In<'_, 's>, is_static: bool) -> PResult<Expr<'s>> {
    let t = any.parse_next(i)?;
    let arrow = t.kind == Kind::Keyword(Kw::Fn);
    let by_ref = amp(i)?;
    let params: Vec<Param<'s>> = delimited(
        ch(b'('),
        terminated(
            separated(0.., items_within(5, param), ch(b',')),
            opt(ch(b',')),
        ),
        ch(b')'),
    )
    .parse_next(i)?;
    let mut uses = Vec::new();
    if !arrow && opt(kw(Kw::Use)).parse_next(i)?.is_some() {
        let taken: Vec<Capture<'s>> = delimited(
            ch(b'('),
            terminated(
                separated(
                    1..,
                    |i: &mut In<'_, 's>| {
                        let by_ref = amp(i)?;
                        let v = kind(Kind::Variable).parse_next(i)?;
                        Ok(Capture {
                            name: &v.text[1..],
                            by_ref: by_ref.is_some(),
                            line: v.line,
                        })
                    },
                    ch(b','),
                ),
                opt(ch(b',')),
            ),
            ch(b')'),
        )
        .parse_next(i)?;
        uses = taken;
    }
    let returns = opt(preceded(ch(b':'), type_decl)).parse_next(i)?;
    let (body, end) = if arrow {
        let at = kind(Kind::Op(Op::DoubleArrow)).parse_next(i)?.line;
        let from: In<'_, 's> = i;
        let value = within(i, 4, expr)?;
        let read = &from[..from.len() - i.len()];
        let end = read.last().map_or(at, |t| t.line);
        let line = if read.first().map(|t| t.line) == Some(end) {
            end
        } else {
            0
        };
        let ret = Stmt {
            line: read.first().map_or(at, |t| t.line),
            kind: StmtKind::Return(Some(value), line),
            end,
        };
        (vec![ret], end)
    } else {
        let (body, close): (Vec<Stmt<'s>>, Tok<'s>) = (
            preceded(ch(b'{'), |i: &mut In<'_, 's>| inner_within(i, 11)),
            ch(b'}'),
        )
            .parse_next(i)?;
        (body, close.line)
    };
    let given: Vec<&Param<'s>> = params.iter().collect();
    let refused =
        crate::types::signature_error(&given, returns.as_ref(), &body, t.line, Default::default());
    Ok(Expr::Closure(Box::new(Closure {
        params,
        uses,
        returns,
        body,
        arrow,
        is_static,
        by_ref,
        line: t.line,
        end,
        refused,
    })))
}

/// Whether `x` is a value as written: a scalar, or an array of them.
pub(crate) fn written(x: &Expr<'_>) -> bool {
    match x {
        Expr::Null | Expr::Bool(_) | Expr::Int(_) | Expr::Float(_) | Expr::Str(_) => true,
        Expr::Array(items, ..) => items.iter().all(|it| {
            it.by_ref.is_none() && it.key.as_ref().is_none_or(written) && written(&it.value)
        }),
        _ => false,
    }
}

/// The line the last of `args`, read from the tokens `read`, ends on where it is a value as
/// written, else 0.
fn value_ends(read: &[Tok<'_>], args: &[Expr<'_>]) -> u32 {
    match args.last() {
        Some(last) if written(last) => read
            .iter()
            .rev()
            .find(|t| t.kind != Kind::Char(b','))
            .map_or(0, |t| t.line),
        _ => 0,
    }
}

/// The line PHP's compiler is on once it has compiled `x`, read from its tokens `read` and the
/// token after them, `next`, where the instruction that takes `x` as its last operand stands
/// (read off the oracle): a variable assigned, or one given a `??=`, is on its own line; an
/// arrow function on the line of the token after it; anything else as [`leaves`] reads it.
pub(crate) fn leaves_of(x: &Expr<'_>, read: &[Tok<'_>], next: Option<&Tok<'_>>) -> u32 {
    match x {
        Expr::Assign(place, ..) | Expr::AssignCoalesce(place, ..)
            if let Expr::Var(_, line) = &**place =>
        {
            *line
        }
        Expr::Destructure(_, _, line) => *line,
        // The token after an arrow function: the `)` of parentheses around it, or the next.
        Expr::Closure(c) if c.arrow => {
            let (mut lo, mut hi) = (0, read.len());
            while hi > lo + 1
                && read[lo].kind == Kind::Char(b'(')
                && opener(&read[..hi], hi - 1) == Some(lo)
            {
                lo += 1;
                hi -= 1;
            }
            match read.get(hi) {
                Some(t) => t.line,
                None => next.map_or(c.end, |t| t.line),
            }
        }
        _ => leaves(read),
    }
}

/// The line PHP's compiler is on once it has compiled the expression whose tokens are `t`, read
/// off the oracle: the line of its last part, past the brackets, quotes and commas that close
/// it, a `++` or `--` after it, and an `instanceof` with the class it names. A call with no
/// arguments is on the line of its `(`, an empty array on that of its `]`, an array of constants
/// on that of its first element's value, and a closure on that of its `}`. 0 for no tokens.
pub(crate) fn leaves(t: &[Tok<'_>]) -> u32 {
    let mut end = t.len();
    while let Some(i) = end.checked_sub(1) {
        let k = t[i];
        let before = i.checked_sub(1).map(|b| t[b]);
        match k.kind {
            Kind::Char(b',' | b'"' | b'`') => end = i,
            Kind::Char(b')' | b']' | b'}') => {
                let Some(j) = opener(t, i) else {
                    return k.line;
                };
                let after = j.checked_sub(1).map(|b| t[b]);
                let array = match k.kind {
                    Kind::Char(b')') => after.is_some_and(|a| a.kind == Kind::Keyword(Kw::Array)),
                    Kind::Char(b']') => {
                        t[j].kind == Kind::Char(b'[') && !after.is_some_and(ends_operand)
                    }
                    _ => false,
                };
                if array {
                    return array_leaves(&t[j + 1..i], k.line);
                }
                if k.kind == Kind::Char(b'}') && function_body(&t[..j]) {
                    return k.line;
                }
                if j + 1 == i {
                    return t[j].line;
                }
                end = i;
            }
            Kind::EndHeredoc if before.is_some_and(|b| b.kind == Kind::StartHeredoc) => {
                return k.line;
            }
            Kind::EndHeredoc => end = i,
            Kind::Op(Op::Inc | Op::Dec) if before.is_some_and(ends_operand) => end = i,
            Kind::String | Kind::NameQualified | Kind::NameFullyQualified | Kind::NameRelative
                if before.is_some_and(|b| b.kind == Kind::Keyword(Kw::InstanceOf)) =>
            {
                end = i - 1;
            }
            // `C::class`, worked out while compiling, is on the line of the class's name.
            Kind::Keyword(Kw::Class)
                if i >= 2
                    && t[i - 1].kind == Kind::Op(Op::DoubleColon)
                    && matches!(
                        t[i - 2].kind,
                        Kind::String | Kind::NameQualified | Kind::NameFullyQualified
                    ) =>
            {
                return t[i - 2].line;
            }
            _ => return k.line,
        }
    }
    0
}

/// Where the bracket closed at `t[close]` opens, counting every bracket between.
fn opener(t: &[Tok<'_>], close: usize) -> Option<usize> {
    let mut depth = 0u32;
    for j in (0..=close).rev() {
        match t[j].kind {
            Kind::Char(b')' | b']' | b'}') => depth += 1,
            Kind::Char(b'(' | b'[' | b'{')
            | Kind::CurlyOpen
            | Kind::DollarOpenCurlyBraces
            | Kind::Attribute => {
                depth -= 1;
                if depth == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
    }
    None
}

/// Whether a token ends a value, so that a `[` after it reads an element rather than starting an
/// array, and a `++` after it is the value's.
fn ends_operand(t: Tok<'_>) -> bool {
    matches!(
        t.kind,
        Kind::Variable
            | Kind::String
            | Kind::NameQualified
            | Kind::NameFullyQualified
            | Kind::NameRelative
            | Kind::ConstantEncapsedString
            | Kind::Magic(_)
            | Kind::Char(b')' | b']' | b'}' | b'"')
    )
}

/// Whether the `{` after the tokens `t` opens a function's body: after its parameters, its
/// `use` and its return type.
fn function_body(t: &[Tok<'_>]) -> bool {
    let mut end = t.len();
    // A return type: back to its `:`.
    if t.last().is_some_and(|l| l.kind != Kind::Char(b')')) {
        let Some(colon) = t.iter().rposition(|x| x.kind == Kind::Char(b':')) else {
            return false;
        };
        let typed = t[colon + 1..].iter().all(|x| {
            matches!(
                x.kind,
                Kind::String
                    | Kind::NameQualified
                    | Kind::NameFullyQualified
                    | Kind::NameRelative
                    | Kind::Keyword(Kw::Static | Kw::Array | Kw::Callable)
                    | Kind::Char(b'?' | b'|' | b'&' | b'(' | b')')
            )
        });
        if !typed {
            return false;
        }
        end = colon;
    }
    let Some(close) = end
        .checked_sub(1)
        .filter(|&c| t[c].kind == Kind::Char(b')'))
    else {
        return false;
    };
    let Some(open) = opener(t, close) else {
        return false;
    };
    let Some(before) = open.checked_sub(1).map(|b| t[b]) else {
        return false;
    };
    match before.kind {
        Kind::Keyword(Kw::Function | Kw::Use) => true,
        Kind::Char(b'&') => open >= 2 && t[open - 2].kind == Kind::Keyword(Kw::Function),
        _ => false,
    }
}

/// The line an array whose elements are the tokens `items`, closed on line `close`, leaves the
/// compiler on: its `]` where it has none, its first element's value where every element is a
/// constant PHP works out while compiling, and its last element otherwise.
fn array_leaves(items: &[Tok<'_>], close: u32) -> u32 {
    if items.is_empty() {
        return close;
    }
    if !items
        .iter()
        .enumerate()
        .all(|(n, x)| folded_token(items, n, x))
    {
        return leaves(items);
    }
    let mut depth = 0u32;
    let mut first = items.len();
    let mut value = 0;
    for (n, x) in items.iter().enumerate() {
        match x.kind {
            Kind::Char(b'(' | b'[') => depth += 1,
            Kind::Char(b')' | b']') => depth = depth.saturating_sub(1),
            Kind::Char(b',') if depth == 0 => {
                first = n;
                break;
            }
            Kind::Op(Op::DoubleArrow | Op::Ellipsis) if depth == 0 => value = n + 1,
            _ => {}
        }
    }
    match leaves(&items[value..first]) {
        0 => close,
        line => line,
    }
}

/// Whether the token `x`, the `n`th of `items`, belongs to a constant PHP works out while
/// compiling: a literal, a constant PHP folds, a class's `::class`, or the operators, brackets
/// and commas between them.
fn folded_token(items: &[Tok<'_>], n: usize, x: &Tok<'_>) -> bool {
    let named = |x: &Tok<'_>| {
        matches!(
            x.kind,
            Kind::String | Kind::NameQualified | Kind::NameFullyQualified | Kind::NameRelative
        )
    };
    match x.kind {
        Kind::LNumber
        | Kind::DNumber
        | Kind::ConstantEncapsedString
        | Kind::StartHeredoc
        | Kind::EncapsedAndWhitespace
        | Kind::EndHeredoc
        | Kind::Magic(_)
        | Kind::Keyword(Kw::Array) => true,
        Kind::Char(
            b'(' | b')' | b'[' | b']' | b',' | b'+' | b'-' | b'*' | b'/' | b'%' | b'.' | b'|'
            | b'&' | b'^' | b'~' | b'!' | b'<' | b'>' | b'?' | b':',
        ) => true,
        Kind::Op(
            Op::DoubleArrow
            | Op::Ellipsis
            | Op::Pow
            | Op::ShiftLeft
            | Op::ShiftRight
            | Op::Spaceship
            | Op::Equal
            | Op::NotEqual
            | Op::Identical
            | Op::NotIdentical
            | Op::SmallerOrEqual
            | Op::GreaterOrEqual
            | Op::BooleanAnd
            | Op::BooleanOr
            | Op::Coalesce,
        ) => true,
        // `C::class`.
        Kind::Op(Op::DoubleColon) => {
            n > 0
                && named(&items[n - 1])
                && items
                    .get(n + 1)
                    .is_some_and(|c| c.kind == Kind::Keyword(Kw::Class))
        }
        Kind::Keyword(Kw::Class) => n > 0 && items[n - 1].kind == Kind::Op(Op::DoubleColon),
        _ if named(x) => {
            if items
                .get(n + 1)
                .is_some_and(|c| c.kind == Kind::Op(Op::DoubleColon))
            {
                return items
                    .get(n + 2)
                    .is_some_and(|c| c.kind == Kind::Keyword(Kw::Class));
            }
            let text = match x.kind {
                Kind::NameFullyQualified => &x.text[1..],
                _ => x.text,
            };
            matches!(
                text.to_ascii_lowercase().as_slice(),
                b"true" | b"false" | b"null"
            ) || (x.kind != Kind::NameQualified
                && x.kind != Kind::NameRelative
                && crate::builtins::php_folds(text).is_some())
        }
        _ => false,
    }
}

/// For a `call_user_func()` given `args`, read from the tokens `read` and followed by `next`:
/// the line PHP's compiler is on once it has compiled the callable, and once it has compiled
/// the arguments after it (0 for none). Both 0 where the tokens do not divide into the arguments.
fn user_call_lines(read: &[Tok<'_>], args: &[Expr<'_>], next: Option<&Tok<'_>>) -> (u32, u32) {
    let mut ranges = Vec::new();
    let (mut depth, mut from) = (0u32, 0);
    for (n, t) in read.iter().enumerate() {
        match t.kind {
            Kind::Char(b'(' | b'[' | b'{')
            | Kind::CurlyOpen
            | Kind::DollarOpenCurlyBraces
            | Kind::Attribute => depth += 1,
            Kind::Char(b')' | b']' | b'}') => depth = depth.saturating_sub(1),
            Kind::Char(b',') if depth == 0 => {
                ranges.push((from, n));
                from = n + 1;
            }
            _ => {}
        }
    }
    if from < read.len() {
        ranges.push((from, read.len()));
    }
    if ranges.len() != args.len() || args.is_empty() {
        return (0, 0);
    }
    let lines = |k: usize| {
        let (a, b) = ranges[k];
        leaves_of(&args[k], &read[a..b], read.get(b).or(next))
    };
    let last = args.len() - 1;
    (lines(0), if last > 0 { lines(last) } else { 0 })
}

/// A name: a call `name(args)`, a class's member `name::…`, or a constant.
fn name<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let t = any.parse_next(i)?;
    let (form, text) = match t.kind {
        Kind::NameFullyQualified => (Form::Fully, &t.text[1..]),
        Kind::NameRelative => (Form::Relative, &t.text[b"namespace\\".len()..]),
        Kind::NameQualified => (Form::Qualified, t.text),
        _ => (Form::Unqualified, t.text),
    };
    if i.first()
        .is_some_and(|n| n.kind == Kind::Op(Op::DoubleColon))
    {
        return static_member(i, class_ref(t.text), t.line);
    }
    if opt(ch(b'(')).parse_next(i)?.is_some() {
        let from: In<'_, 's> = i;
        let mut args = args_after(i, 1)?;
        let read = &from[..from.len() - i.len()];
        let mut ends = value_ends(read, &args);
        let mut callable = 0;
        if matches!(form, Form::Unqualified | Form::Fully) && text.eq_ignore_ascii_case(b"assert") {
            describe(&mut args, read, t.line);
        }
        if matches!(form, Form::Unqualified | Form::Fully)
            && (text.eq_ignore_ascii_case(b"call_user_func")
                || text.eq_ignore_ascii_case(b"call_user_func_array"))
        {
            (callable, ends) = user_call_lines(read, &args, i.first());
        }
        ch(b')').parse_next(i)?;
        return Ok(Expr::Call {
            name: text,
            form,
            args,
            line: t.line,
            ends,
            callable,
        });
    }
    Ok(constant_name(text, form, t.line))
}

/// An `assert()` given its assertion alone is given its description as PHP compiles it: the
/// call as PHP writes it back, its arguments read again from `tokens` with every name kept as
/// written. Where PHP writes it back otherwise than whp has read, the description is refused,
/// when it is reached.
fn describe<'s>(args: &mut Vec<Expr<'s>>, tokens: &[Tok<'s>], line: u32) {
    let named = match args.as_slice() {
        [Expr::Spread(..) | Expr::Fcc(_)] => return,
        [Expr::Named { name, .. }] if !name.eq_ignore_ascii_case(b"assertion") => return,
        [Expr::Named { .. }] => true,
        [_] => false,
        _ => return,
    };
    // An assertion inside one read again is written back as it was read, with no description.
    if AS_WRITTEN.with(|w| w.get()) {
        return;
    }
    AS_WRITTEN.with(|w| w.set(true));
    let mut again: In<'_, 's> = tokens;
    let read = args_after(&mut again, 1);
    AS_WRITTEN.with(|w| w.set(false));
    let precision = JOIN_PRECISION.with(|p| p.get());
    let text = match read {
        Ok(a) => crate::assertion::described(&a, precision),
        Err(_) => Err("an assertion whp cannot read again to write it back"),
    };
    let description = match text {
        Ok(t) => Expr::Str(t),
        Err(what) => Expr::Refused { what, line },
    };
    args.push(match named {
        true => Expr::Named {
            name: b"description",
            value: Box::new(description),
            line,
        },
        false => description,
    });
}

/// A constant named `text`, written as `form`. `true`, `false` and `null` in any case are
/// their values unless qualified, and so is a constant PHP has and whp holds wherever the name
/// can only be the global one: in the global namespace, unless a `use const` imports it, or
/// fully qualified. Any other is read when it runs.
fn constant_name(text: &[u8], form: Form, line: u32) -> Expr<'_> {
    if AS_WRITTEN.with(|w| w.get()) {
        return Expr::ConstName {
            name: text,
            form,
            line,
        };
    }
    let in_namespace = IN_NAMESPACE.with(|n| n.get());
    let imported = form == Form::Unqualified && const_imported(text);
    let global = form == Form::Fully || (form != Form::Qualified && !in_namespace && !imported);
    if form == Form::Unqualified || global {
        match text.to_ascii_lowercase().as_slice() {
            b"true" => return Expr::Bool(true),
            b"false" => return Expr::Bool(false),
            b"null" => return Expr::Null,
            _ => {}
        }
    }
    if global && let Some(v) = crate::builtins::php_folds(text) {
        use crate::builtins::PhpValue;
        return match v {
            PhpValue::Int(n) => Expr::Int(*n),
            PhpValue::Float(x) => Expr::Float(*x),
            PhpValue::Str(s) => Expr::Str(s.to_vec()),
            PhpValue::Bool(b) => Expr::Bool(*b),
            PhpValue::Null | PhpValue::Resource => Expr::Null,
        };
    }
    Expr::ConstName {
        name: text,
        form,
        line,
    }
}

fn argument<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    if let (Some(&a), Some(b)) = (i.first(), i.get(1)) {
        // A name, any word PHP reserves among them, then `:`.
        if matches!(a.kind, Kind::String | Kind::Keyword(_) | Kind::Enum)
            && b.kind == Kind::Char(b':')
        {
            any.parse_next(i)?;
            any.parse_next(i)?;
            let value = within(i, 2, expr)?;
            return Ok(Expr::Named {
                name: a.text,
                value: Box::new(value),
                line: a.line,
            });
        }
        if a.kind == Kind::Op(Op::Ellipsis) {
            let line = a.line;
            any.parse_next(i)?;
            if i.first().is_some_and(|t| t.kind == Kind::Char(b')')) {
                return Ok(Expr::Fcc(line));
            }
            let value = within(i, 1, expr)?;
            return Ok(Expr::Spread(Box::new(value), line));
        }
    }
    expr(i)
}

/// array_items: `value`, `key => value`, separated by commas, a trailing comma allowed, after the
/// `open` symbols that open the array.
fn array_items<'s>(i: &mut In<'_, 's>, open: u32) -> PResult<Vec<Item<'s>>> {
    let items: Vec<Item<'s>> = terminated(
        separated(0.., items_within(open, array_item), ch(b',')),
        opt(ch(b',')),
    )
    .parse_next(i)?;
    fits(i, open + if items.is_empty() { 1 } else { 2 })?;
    Ok(items)
}

/// The items of `[…]` or `list(…)`, any of which may be left out, `None` for each: a list may
/// skip places. A comma after the last item is no item. They follow the `open` symbols that open
/// the list.
fn holed_items<'s>(i: &mut In<'_, 's>, open: u32) -> PResult<Vec<Option<Item<'s>>>> {
    let mut items = Vec::new();
    loop {
        let held = if items.is_empty() { open } else { open + 2 };
        items.push(opt(|i: &mut In<'_, 's>| within(i, held, array_item)).parse_next(i)?);
        if opt(ch(b',')).parse_next(i)?.is_none() {
            break;
        }
    }
    if items.last().is_some_and(Option::is_none) {
        items.pop();
    }
    fits(i, open + if items.is_empty() { 1 } else { 2 })?;
    Ok(items)
}

/// array_item: `value`, `key => value`, `&value` or `key => &value`.
fn array_item<'s>(i: &mut In<'_, 's>) -> PResult<Item<'s>> {
    if let Some(t) = i.first()
        && t.kind == Kind::Op(Op::Ellipsis)
    {
        return fail.parse_next(i);
    }
    if let Some(by_ref) = amp(i)? {
        let value = within(i, 1, reference_source)?;
        return Ok(Item {
            key: None,
            value,
            by_ref: Some(by_ref),
        });
    }
    let first = expr(i)?;
    if opt(kind(Kind::Op(Op::DoubleArrow)))
        .parse_next(i)?
        .is_none()
    {
        return Ok(Item {
            key: None,
            value: first,
            by_ref: None,
        });
    }
    let by_ref = amp(i)?;
    let value = match by_ref {
        Some(_) => within(i, 3, reference_source)?,
        None => within(i, 2, expr)?,
    };
    Ok(Item {
        key: Some(first),
        value,
        by_ref,
    })
}

/// match_expr: `match (subject) { a, b => x, default => y }`.
fn match_expr<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let t = kw(Kw::Match).parse_next(i)?;
    let start: In<'_, 's> = *i;
    let subject = paren_at(i, 1)?;
    let subject_end = start[start.len() - i.len() - 1].line;
    let start: In<'_, 's> = *i;
    let mut read = 0;
    #[allow(clippy::type_complexity)]
    let arms: Vec<(Option<Vec<Expr<'s>>>, Expr<'s>)> = delimited(
        ch(b'{'),
        terminated(
            separated(
                1..,
                |i: &mut In<'_, 's>| {
                    // `match ( subject ) {`, the arms so far and a comma, then the arm.
                    let arm = match_arm(i, if read == 0 { 6 } else { 7 });
                    if arm.is_ok() {
                        read += 1;
                    }
                    arm
                },
                ch(b','),
            ),
            opt(ch(b',')),
        ),
        ch(b'}'),
    )
    .parse_next(i)?;
    // A second `default` arm stops the page as PHP compiles it, at the arm.
    if arms.iter().filter(|(c, _)| c.is_none()).count() > 1 {
        let read = &start[..start.len() - i.len()];
        let mut depth = 0i32;
        let mut defaults = 0;
        for (n, t) in read.iter().enumerate() {
            match t.kind {
                Kind::Char(b'(' | b'[' | b'{') | Kind::CurlyOpen | Kind::DollarOpenCurlyBraces => {
                    depth += 1
                }
                Kind::Char(b')' | b']' | b'}') => depth -= 1,
                Kind::Keyword(Kw::Default)
                    if depth == 1
                        && read
                            .get(n + 1)
                            .is_some_and(|a| a.kind == Kind::Op(Op::DoubleArrow)) =>
                {
                    defaults += 1;
                    if defaults == 2 {
                        crate::said::stop(
                            crate::Compiled::Traced,
                            b"Match expressions may only contain one default arm".to_vec(),
                            t.line,
                        );
                    }
                }
                _ => {}
            }
        }
    }
    Ok(Expr::Match {
        subject: Box::new(subject),
        arms,
        line: t.line,
        subject_end,
        end: start[start.len() - i.len() - 1].line,
    })
}

/// One arm of a `match`, inside `held` symbols: its conditions or `default`, then its value.
#[allow(clippy::type_complexity)]
fn match_arm<'s>(i: &mut In<'_, 's>, held: u32) -> PResult<(Option<Vec<Expr<'s>>>, Expr<'s>)> {
    let conds = alt((
        kw(Kw::Default).map(|_| None),
        terminated(
            separated(1.., items_within(held, expr), ch(b',')),
            opt(ch(b',')),
        )
        .map(Some),
    ))
    .parse_next(i)?;
    let value = preceded(kind(Kind::Op(Op::DoubleArrow)), value_within(held + 2)).parse_next(i)?;
    Ok((conds, value))
}

// ---------------------------------------------------------------------------------------------
// Strings

/// A double-quoted string with interpolation: `"` parts `"`.
fn double_quoted<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let open = ch(b'"').parse_next(i)?;
    let mut parts = Vec::new();
    let mut refused = None;
    loop {
        let t = any.parse_next(i)?;
        match t.kind {
            Kind::Char(b'"') => break,
            Kind::EncapsedAndWhitespace => {
                match cook(t.text, Quote::Double, Some((place(t.text), t.line))) {
                    Ok(text) => parts.push(Part::Text(text)),
                    Err(what) => {
                        refused.get_or_insert(Expr::Refused { what, line: t.line });
                    }
                }
            }
            _ => {
                let held = if parts.is_empty() { 2 } else { 3 };
                parts.push(Part::Expr(interpolated(i, t, held)?))
            }
        }
    }
    Ok(refused.unwrap_or(Expr::Interp(parts, open.line)))
}

/// A heredoc or a nowdoc: `<<<LABEL` parts `LABEL`. The closing label's indentation is taken
/// from every line, and the last newline dropped. Every line is indented with the closing label's
/// character as far as it is indented; a line with content, or one an interpolation begins, at
/// least as far as the closing label, where a blank line may stop short.
fn heredoc<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let start = kind(Kind::StartHeredoc).parse_next(i)?;
    let nowdoc = start.text.contains(&b'\'');
    let mut raw: Vec<(Result<&'s [u8], Expr<'s>>, u32)> = Vec::new();
    let end = loop {
        let t = any.parse_next(i)?;
        match t.kind {
            Kind::EndHeredoc => break t,
            Kind::EncapsedAndWhitespace => raw.push((Ok(t.text), t.line)),
            _ => {
                let held = if raw.is_empty() { 2 } else { 3 };
                raw.push((Err(interpolated(i, t, held)?), t.line))
            }
        }
    };
    let refused = |what, line| Ok(Expr::Refused { what, line });
    let blank = |b: &u8| *b == b' ' || *b == b'\t';
    let margin = &end.text[..end.text.iter().take_while(|b| blank(b)).count()];
    if margin.contains(&b' ') && margin.contains(&b'\t') {
        return refused(
            "a heredoc's closing label indented with tabs and spaces mixed",
            end.line,
        );
    }
    let mut parts = Vec::new();
    let mut at_line_start = true;
    let last = raw.len().saturating_sub(1);
    for (n, (piece, mut line)) in raw.into_iter().enumerate() {
        let first_line = line;
        match piece {
            Ok(text) => {
                let mut out = Vec::with_capacity(text.len());
                let mut k = 0;
                while k < text.len() {
                    if at_line_start {
                        at_line_start = false;
                        let blanks = text[k..].iter().take_while(|b| blank(b)).count();
                        // A line runs to its newline; where this piece ends first, an
                        // interpolation follows on the same line.
                        let content = match text.get(k + blanks) {
                            Some(b'\n' | b'\r') => false,
                            Some(_) => true,
                            None => n < last,
                        };
                        let taken = blanks.min(margin.len());
                        if content && blanks < margin.len() {
                            return refused(
                                "a heredoc line indented less than its closing label",
                                line,
                            );
                        }
                        if text[k..k + taken].iter().any(|&b| b != margin[0]) {
                            return refused(
                                "a heredoc line indented with tabs and spaces mixed",
                                line,
                            );
                        }
                        k += taken;
                        continue;
                    }
                    out.push(text[k]);
                    at_line_start = text[k] == b'\n';
                    if at_line_start {
                        line += 1;
                    }
                    k += 1;
                }
                if n == last {
                    if out.ends_with(b"\r\n") {
                        out.truncate(out.len() - 2);
                    } else if out.ends_with(b"\n") {
                        out.pop();
                    }
                }
                let text = if nowdoc {
                    out
                } else {
                    match cook(&out, Quote::Heredoc, Some((place(text), first_line))) {
                        Ok(text) => text,
                        Err(what) => {
                            // An escape lies on one line: the first that does not cook.
                            let at = out
                                .split(|&b| b == b'\n')
                                .position(|l| cook(l, Quote::Heredoc, None).is_err())
                                .unwrap_or(0);
                            return refused(what, first_line + at as u32);
                        }
                    }
                };
                parts.push(Part::Text(text));
            }
            Err(e) => {
                if at_line_start && !margin.is_empty() {
                    return refused("a heredoc line indented less than its closing label", line);
                }
                at_line_start = false;
                parts.push(Part::Expr(e));
            }
        }
    }
    Ok(Expr::Interp(parts, start.line))
}

/// What PHP says of `${name}` in a string, as it compiles it.
const DOLLAR_BRACE_VAR: &[u8] = b"Using ${var} in strings is deprecated, use {$var} instead";

/// What PHP says of `${expr}` in a string, as it compiles it.
const DOLLAR_BRACE_EXPR: &[u8] =
    b"Using ${expr} (variable variables) in strings is deprecated, use {${expr}} instead";

/// One interpolation inside a string, its first token already taken, after `held` symbols of the
/// string.
fn interpolated<'s>(i: &mut In<'_, 's>, t: Tok<'s>, held: u32) -> PResult<Expr<'s>> {
    match t.kind {
        Kind::Variable => {
            let var = Expr::Var(&t.text[1..], t.line);
            if opt(ch(b'[')).parse_next(i)?.is_none() {
                if let [a, n, ..] = **i
                    && matches!(a.kind, Kind::Op(Op::Arrow | Op::NullsafeArrow))
                    && n.kind == Kind::String
                {
                    (any, any).parse_next(i)?;
                    return Ok(Expr::Prop {
                        base: Box::new(var),
                        name: MemberName::Named(n.text),
                        nullsafe: a.kind == Kind::Op(Op::NullsafeArrow),
                        line: a.line,
                    });
                }
                return Ok(var);
            }
            let k = any.parse_next(i)?;
            let key = match k.kind {
                Kind::String => Expr::Str(k.text.to_vec()),
                Kind::NumString => num_string(k.text, false),
                Kind::Variable => Expr::Var(&k.text[1..], k.line),
                Kind::Char(b'-') => {
                    let n = kind(Kind::NumString).parse_next(i)?;
                    num_string(n.text, true)
                }
                _ => return fail.parse_next(i),
            };
            ch(b']').parse_next(i)?;
            Ok(Expr::Dim(Box::new(var), Some(Box::new(key)), t.line))
        }
        Kind::CurlyOpen => terminated(value_within(held), ch(b'}')).parse_next(i),
        Kind::DollarOpenCurlyBraces => {
            // `${name}` and `${name[key]}` name a variable; `${expr}` a variable variable.
            if let Some(n) = opt(kind(Kind::StringVarname)).parse_next(i)? {
                let text = DOLLAR_BRACE_VAR.to_vec();
                note(When::Compiling, place(t.text), E_DEPRECATED, text, t.line);
                let var = Expr::Var(n.text, n.line);
                let x = match opt(ch(b'[')).parse_next(i)? {
                    Some(_) => {
                        let key = terminated(value_within(held + 2), ch(b']')).parse_next(i)?;
                        Expr::Dim(Box::new(var), Some(Box::new(key)), n.line)
                    }
                    None => var,
                };
                ch(b'}').parse_next(i)?;
                return Ok(x);
            }
            let name = terminated(value_within(held), ch(b'}')).parse_next(i)?;
            let text = DOLLAR_BRACE_EXPR.to_vec();
            note(When::Compiling, place(t.text), E_DEPRECATED, text, t.line);
            Ok(Expr::VarVar(Box::new(name), t.line))
        }
        _ => fail.parse_next(i),
    }
}

/// A key written bare inside a string: a whole decimal number written the one way PHP writes it
/// is an int, anything else a string (`-0` among them).
fn num_string<'s>(text: &[u8], negative: bool) -> Expr<'s> {
    let canonical =
        (text == b"0" && !negative) || (text[0] != b'0' && text.iter().all(u8::is_ascii_digit));
    let mut s = Vec::with_capacity(text.len() + 1);
    if negative {
        s.push(b'-');
    }
    s.extend_from_slice(text);
    if canonical
        && let Some(n) = std::str::from_utf8(&s)
            .ok()
            .and_then(|s| s.parse::<i64>().ok())
    {
        return Expr::Int(n);
    }
    Expr::Str(s)
}

/// What whp refuses a float literal as: a binary or octal integer too large for an int, whose
/// float PHP gives by a rounding of its own that whp does not follow.
fn radix_past_int(text: &[u8]) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    if lower.starts_with(b"0b") {
        Some(
            "a binary integer literal past PHP_INT_MAX, whose float PHP rounds by a rule of its own",
        )
    } else if lower.starts_with(b"0o")
        || (lower.len() > 1
            && lower[0] == b'0'
            && lower.iter().all(|b| b.is_ascii_digit() || *b == b'_'))
    {
        Some(
            "an octal integer literal past PHP_INT_MAX, whose float PHP rounds by a rule of its own",
        )
    } else {
        None
    }
}

/// A float literal: decimal, or an integer in any base too large for an int.
fn float_literal(text: &[u8]) -> f64 {
    let clean: String = text
        .iter()
        .filter(|&&b| b != b'_')
        .map(|&b| b as char)
        .collect::<String>()
        .to_ascii_lowercase();
    let radix = if let Some(d) = clean.strip_prefix("0x") {
        Some((16, d))
    } else if let Some(d) = clean.strip_prefix("0b") {
        Some((2, d))
    } else if let Some(d) = clean.strip_prefix("0o") {
        Some((8, d))
    } else if clean.len() > 1 && clean.starts_with('0') && clean.bytes().all(|b| b.is_ascii_digit())
    {
        Some((8, &clean[1..]))
    } else {
        None
    };
    match radix {
        Some((radix, digits)) => digits.chars().fold(0.0, |acc, c| {
            acc * radix as f64 + c.to_digit(radix).unwrap_or(0) as f64
        }),
        None => clean.parse().expect("the lexer passes only floats"),
    }
}

fn int_literal(text: &[u8]) -> i64 {
    let clean: String = text
        .iter()
        .filter(|&&b| b != b'_')
        .map(|&b| b as char)
        .collect();
    let lower = clean.to_ascii_lowercase();
    let parsed = if let Some(h) = lower.strip_prefix("0x") {
        i64::from_str_radix(h, 16)
    } else if let Some(b) = lower.strip_prefix("0b") {
        i64::from_str_radix(b, 2)
    } else if let Some(o) = lower.strip_prefix("0o") {
        i64::from_str_radix(o, 8)
    } else if lower.len() > 1 && lower.starts_with('0') {
        i64::from_str_radix(&lower[1..], 8)
    } else {
        lower.parse()
    };
    parsed.expect("the lexer passes only integers that fit")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Quote {
    Double,
    Heredoc,
}

/// A whole constant string token, on `line`: single-quoted, or double-quoted with nothing
/// interpolated.
fn constant_string(text: &[u8], line: u32) -> Result<Vec<u8>, &'static str> {
    let body = &text[1..text.len() - 1];
    if text[0] == b'\'' {
        let mut out = Vec::with_capacity(body.len());
        let mut k = 0;
        while k < body.len() {
            if body[k] == b'\\' && matches!(body.get(k + 1), Some(b'\\') | Some(b'\'')) {
                out.push(body[k + 1]);
                k += 2;
            } else {
                out.push(body[k]);
                k += 1;
            }
        }
        Ok(out)
    } else {
        cook(body, Quote::Double, Some((place(body), line)))
    }
}

/// A code point as UTF-8, a surrogate's three bytes too, as PHP writes `\u{…}`.
fn push_utf8(out: &mut Vec<u8>, c: u32) {
    let cont = |shift: u32| 0x80 | ((c >> shift) & 0x3f) as u8;
    match c {
        0..=0x7f => out.push(c as u8),
        0x80..=0x7ff => out.extend([0xc0 | (c >> 6) as u8, cont(0)]),
        0x800..=0xffff => out.extend([0xe0 | (c >> 12) as u8, cont(6), cont(0)]),
        _ => out.extend([0xf0 | (c >> 18) as u8, cont(12), cont(6), cont(0)]),
    }
}

/// The escapes of a double-quoted string or a heredoc. An escape PHP does not know stays as it
/// is written, backslash and all. An escape PHP refuses is refused. One it warns about is noted
/// where `from` says `raw` begins, its place and its line, and is noted nowhere without it.
fn cook(raw: &[u8], quote: Quote, from: Option<(usize, u32)>) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::with_capacity(raw.len());
    let mut k = 0;
    while k < raw.len() {
        let b = raw[k];
        if b != b'\\' || k + 1 >= raw.len() {
            out.push(b);
            k += 1;
            continue;
        }
        let c = raw[k + 1];
        let simple = match c {
            b'n' => Some(b'\n'),
            b't' => Some(b'\t'),
            b'r' => Some(b'\r'),
            b'v' => Some(0x0b),
            b'e' => Some(0x1b),
            b'f' => Some(0x0c),
            b'\\' => Some(b'\\'),
            b'$' => Some(b'$'),
            b'"' if quote == Quote::Double => Some(b'"'),
            _ => None,
        };
        if let Some(s) = simple {
            out.push(s);
            k += 2;
            continue;
        }
        if (b'0'..=b'7').contains(&c) {
            let digits = raw[k + 1..]
                .iter()
                .take(3)
                .take_while(|b| (b'0'..=b'7').contains(*b))
                .count();
            let v = raw[k + 1..k + 1 + digits]
                .iter()
                .fold(0u32, |v, &d| v * 8 + (d - b'0') as u32);
            if v > 0o377
                && let Some((at, line)) = from
            {
                let text = [
                    &b"Octal escape sequence overflow "[..],
                    &raw[k..k + 1 + digits],
                    b" is greater than \\377",
                ]
                .concat();
                let line = line + raw[..k].iter().filter(|&&b| b == b'\n').count() as u32;
                note(When::Reading, at + k, E_COMPILE_WARNING, text, line);
            }
            // PHP keeps the escape's low byte.
            out.push(v as u8);
            k += 1 + digits;
            continue;
        }
        if c == b'x' {
            let digits = raw[k + 2..]
                .iter()
                .take(2)
                .take_while(|b| b.is_ascii_hexdigit())
                .count();
            if digits > 0 {
                let hex = std::str::from_utf8(&raw[k + 2..k + 2 + digits]).expect("hex digits");
                out.push(u8::from_str_radix(hex, 16).expect("hex digits"));
                k += 2 + digits;
                continue;
            }
        }
        if c == b'u' && raw.get(k + 2) == Some(&b'{') {
            let bad = "a \\u{…} escape that is not a code point";
            let close = raw[k + 3..].iter().position(|&b| b == b'}').ok_or(bad)?;
            let hex = &raw[k + 3..k + 3 + close];
            let code = (!hex.is_empty() && hex.iter().all(u8::is_ascii_hexdigit))
                .then(|| u32::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok())
                .flatten()
                .filter(|&c| c <= 0x10ffff)
                .ok_or(bad)?;
            push_utf8(&mut out, code);
            k += 4 + close;
            continue;
        }
        out.push(b);
        k += 1;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lex::lex;

    fn try_parse(src: &str) -> Result<Vec<Stmt<'_>>, ParseError> {
        let toks = lex(src.as_bytes()).unwrap();
        match parse_page(&significant(src.as_bytes(), &toks)) {
            (stmts, None) => Ok(stmts),
            (_, Some(e)) => Err(e),
        }
    }

    fn one_expr(src: &str) -> Expr<'_> {
        match try_parse(src).unwrap().remove(0).kind {
            StmtKind::Expr(e) => e,
            s => panic!("{s:?}"),
        }
    }

    #[test]
    fn concatenation_binds_looser_than_addition() {
        let e = one_expr("<?php 'x' . 1 + 2;");
        let Expr::Bin(BinOp::Concat, _, ref rhs, _) = e else {
            panic!("{e:?}")
        };
        assert!(matches!(**rhs, Expr::Bin(BinOp::Add, ..)));
    }

    #[test]
    fn unary_minus_binds_looser_than_pow() {
        let e = one_expr("<?php -2 ** 2;");
        assert!(
            matches!(e, Expr::Unary(UnOp::Neg, ref a, _) if matches!(**a, Expr::Bin(BinOp::Pow, ..)))
        );
    }

    #[test]
    fn coalesce_binds_tighter_than_the_ternary() {
        let e = one_expr("<?php $a ?? $b ? 1 : 2;");
        assert!(matches!(e, Expr::Ternary(ref c, ..) if matches!(**c, Expr::Coalesce(..))));
    }

    #[test]
    fn an_operator_carries_the_line_its_second_operand_leaves() {
        let e = one_expr("<?php 7\n/\n2;");
        assert!(matches!(e, Expr::Bin(BinOp::Div, _, _, 3)), "{e:?}");
        let e = one_expr("<?php 7\n/\nf(\n2\n);");
        assert!(matches!(e, Expr::Bin(BinOp::Div, _, _, 4)), "{e:?}");
        let e = one_expr("<?php 7\n/\n[\n1,\n2\n][0];");
        assert!(matches!(e, Expr::Bin(BinOp::Div, _, _, 6)), "{e:?}");
        let e = one_expr("<?php 7\n.\n[\n1,\n2\n];");
        assert!(matches!(e, Expr::Bin(BinOp::Concat, _, _, 4)), "{e:?}");
    }

    #[test]
    fn two_comparisons_in_a_row_do_not_parse() {
        assert!(try_parse("<?php 1 == 2 == 3;").is_err());
        assert!(try_parse("<?php 1 < 2 > 3;").is_err());
    }

    #[test]
    fn a_ternary_in_a_ternary_needs_parentheses_unless_both_are_short() {
        for src in [
            "<?php 1 ? 2 : 3 ? 4 : 5;",
            "<?php 1 ?: 2 ? 3 : 4;",
            "<?php 1 ? 2 : 3 ?: 4;",
        ] {
            assert!(matches!(one_expr(src), Expr::Refused { .. }), "{src}");
        }
        for src in [
            "<?php 1 ?: 2 ?: 3;",
            "<?php (1 ? 2 : 3) ? 4 : 5;",
            "<?php 1 ? 2 ? 3 : 4 : 5;",
        ] {
            assert!(matches!(one_expr(src), Expr::Ternary(..)), "{src}");
        }
    }

    #[test]
    fn escapes_cook_and_unknown_ones_stay() {
        assert_eq!(
            cook(br"a\tb\q\x41\101\u{263A}\u{D800}", Quote::Double, None).unwrap(),
            b"a\tb\\qAA\xe2\x98\xba\xed\xa0\x80"
        );
        for bad in [&br"\u{}"[..], br"\u{zz}", br"\u{41", br"\u{110000}"] {
            assert!(cook(bad, Quote::Double, None).is_err(), "{bad:?}");
        }
        // An octal escape past `\377` keeps its low byte.
        assert_eq!(
            cook(br"\400\777", Quote::Double, None).unwrap(),
            b"\x00\xff"
        );
    }

    #[test]
    fn a_heredoc_line_is_held_to_its_closing_label() {
        let refused = |src: &str| matches!(one_expr(src), Expr::Refused { .. });
        assert!(refused("<?php <<<X\n  a\n    X;"));
        assert!(refused("<?php <<<X\n\t    a\n    X;"));
        assert!(refused("<?php <<<X\n\t a\n\t X;"));
        assert!(refused("<?php <<<X\n{$v} a\n    X;"));
        assert!(refused("<?php <<<X\n    a\n\t\n    X;"));
        assert!(!refused("<?php <<<X\n    a\n\n  \n    \tb\n    X;"));
    }

    #[test]
    fn a_minus_zero_key_in_a_string_stays_a_string() {
        assert_eq!(num_string(b"0", true), Expr::Str(b"-0".to_vec()));
        assert_eq!(num_string(b"0", false), Expr::Int(0));
        assert_eq!(num_string(b"7", true), Expr::Int(-7));
    }

    #[test]
    fn references_static_and_global_parse() {
        for src in [
            "<?php $a = &$b;",
            "<?php $a[] = &$b['p']['q'];",
            "<?php $a = &$b[];",
            "<?php $a = &f();",
            "<?php $a = [&$x, 'k' => &$y[0]];",
            "<?php foreach ($s as &$v) {}",
            "<?php foreach ($s as $k => &$v) {}",
            "<?php function &f(&$p, &$q = 1) { static $a; static $b = 1 + 2, $c; global $d, $e; }",
            "<?php static $a = 1;",
            "<?php global $a;",
            "<?php global $$x, ${'a' . $b}, $$$y;",
            "<?php $$a[0] = ${$b}[1] ?? ${'c d'};",
            "<?php foreach ($$s as $$k => &$$v) {}",
        ] {
            assert!(try_parse(src).is_ok(), "{src}");
        }
        for src in [
            "<?php $a = &1;",
            "<?php f(&$x);",
            "<?php foreach ($s as &$k => $v) {}",
            "<?php global $$x[0];",
            "<?php static $$x;",
            "<?php static function f() {}",
        ] {
            assert!(try_parse(src).is_err(), "{src}");
        }
    }

    #[test]
    fn a_function_declares_its_types() {
        let stmts =
            try_parse("<?php\nfunction f(?int $a, int|string $b): string { return 'x'; }").unwrap();
        let StmtKind::Function(f) = &stmts[0].kind else {
            panic!()
        };
        assert_eq!(f.refused, None);
        let a = f.params[0].ty.as_ref().expect("a type");
        assert!(a.nullable);
        assert_eq!(f.params[1].ty.as_ref().map(|t| t.names.len()), Some(2));
        assert_eq!(
            f.returns.as_ref().map(|t| t.names[0].text),
            Some(&b"string"[..])
        );
    }

    #[test]
    fn a_type_php_rejects_is_refused_by_name() {
        for (src, what) in [
            (
                "<?php\nfunction f(int|INT $a) {}",
                "a type naming one kind twice, a compile error PHP raises",
            ),
            ("<?php\nfunction f(?int|string $a) {}", NULLABLE_UNION),
            ("<?php\nfunction f(?A&B $a) {}", NULLABLE_INTERSECTION),
            (
                "<?php\nfunction f(): void { return 1; }",
                "a void function returning a value, a compile error PHP raises",
            ),
        ] {
            let stmts = try_parse(src).unwrap();
            let StmtKind::Function(f) = &stmts[0].kind else {
                panic!()
            };
            assert_eq!(f.refused, Some((what, 2)), "{src}");
        }
    }

    fn class(src: &str) -> Class<'_> {
        match try_parse(src).unwrap().remove(0).kind {
            StmtKind::Class(c) => c,
            s => panic!("{s:?}"),
        }
    }

    fn refusal(src: &str) -> (String, u32) {
        let r = crate::compile::compile_page(b"/t.php", src.as_bytes()).expect_err("refused");
        (r.what, r.line)
    }

    fn parses_all(srcs: &[&str]) {
        for src in srcs {
            assert!(try_parse(src).is_ok(), "{src}: {:?}", try_parse(src));
        }
    }

    #[test]
    fn a_class_with_modifiers_extends_and_implements() {
        let c = class("<?php\nabstract class A extends B implements I, \\J {}");
        assert_eq!(c.kind, ClassKind::Class);
        assert!(c.modifiers.is_abstract);
        assert_eq!(c.extends, vec![&b"B"[..]]);
        assert_eq!(c.implements, vec![&b"I"[..], &b"\\J"[..]]);
        assert_eq!((c.line, c.end), (2, 2));
        assert!(class("<?php final class A {}").modifiers.is_final);
        assert!(
            class("<?php readonly final class A {}")
                .modifiers
                .is_readonly
        );
    }

    #[test]
    fn an_interface_extends_several() {
        let c = class("<?php interface I extends J, K { const X = 1; function f(); }");
        assert_eq!(c.kind, ClassKind::Interface);
        assert_eq!(c.extends.len(), 2);
        assert_eq!(c.members.len(), 2);
    }

    #[test]
    fn a_trait_is_declared() {
        let c = class("<?php trait T { public $a = 1; function f() { return 1; } }");
        assert_eq!(c.kind, ClassKind::Trait);
        assert_eq!(c.members.len(), 2);
    }

    #[test]
    fn enums_pure_and_backed() {
        let c = class("<?php enum E { case A; case B; }");
        assert_eq!(c.kind, ClassKind::Enum);
        assert!(c.backing.is_none());
        let c = class("<?php enum S: string implements I { case A = 'a'; const X = self::A; }");
        assert_eq!(c.backing.map(|t| t.name), Some(&b"string"[..]));
        assert!(
            matches!(&c.members[0], Member::Case { name, value: Some(_), .. } if *name == b"A")
        );
        assert_eq!(
            class("<?php enum N: int { case One = 1; }").members.len(),
            1
        );
    }

    #[test]
    fn attributes_before_a_class_a_member_and_a_parameter() {
        let c = class(
            "<?php #[AllowDynamicProperties, \\X(1)]\nclass A { #[Y] public $p; #[Z] function f(#[W] $a) {} }",
        );
        assert_eq!(c.attributes.len(), 2);
        assert_eq!(c.line, 2);
        let Member::Method(m) = &c.members[1] else {
            panic!()
        };
        assert_eq!(m.attributes.len(), 1);
        assert_eq!(m.params[0].attributes.len(), 1);
    }

    #[test]
    fn properties_with_modifiers_types_and_defaults() {
        let c = class(
            "<?php class A { public static ?int $a = 1, $b; var $c; private readonly string $d; \
             public private(set) int $e = 0; protected(set) array $f = []; }",
        );
        let props: Vec<&Property<'_>> = c
            .members
            .iter()
            .map(|m| match m {
                Member::Property(p) => p,
                m => panic!("{m:?}"),
            })
            .collect();
        assert!(props[0].modifiers.is_static);
        assert_eq!(props[0].items.len(), 2);
        assert!(props[0].ty.as_ref().is_some_and(|t| t.nullable));
        assert_eq!(props[1].modifiers.visibility, Some(Visibility::Public));
        assert!(props[2].modifiers.is_readonly);
        assert_eq!(props[3].modifiers.set_visibility, Some(Visibility::Private));
        assert_eq!(
            props[4].modifiers.set_visibility,
            Some(Visibility::Protected)
        );
        assert_eq!(props[4].modifiers.visibility, None);
    }

    #[test]
    fn class_constants_with_visibility_and_final() {
        let c = class(
            "<?php class A { const X = 1, Y = 2; final public const Z = 'z'; const int N = 3; }",
        );
        let Member::Const(k) = &c.members[1] else {
            panic!()
        };
        assert!(k.modifiers.is_final);
        assert_eq!(k.modifiers.visibility, Some(Visibility::Public));
        let Member::Const(k) = &c.members[2] else {
            panic!()
        };
        assert_eq!(k.ty.map(|t| t.name), Some(&b"int"[..]));
    }

    #[test]
    fn methods_with_modifiers_return_types_and_bodies() {
        let c = class(
            "<?php abstract class A { abstract protected function f(); \
             final public static function &g($a, &$b = 1): ?self { return $a; } \
             function new() {} }",
        );
        let Member::Method(f) = &c.members[0] else {
            panic!()
        };
        assert!(f.modifiers.is_abstract && f.body.is_none());
        let Member::Method(g) = &c.members[1] else {
            panic!()
        };
        assert!(g.modifiers.is_static && g.modifiers.is_final && g.by_ref.is_some());
        assert_eq!(g.params.len(), 2);
        assert!(
            g.returns
                .as_ref()
                .is_some_and(|t| t.nullable && t.names[0].text == b"self")
        );
        assert!(g.refused.is_none());
    }

    #[test]
    fn promoted_constructor_parameters() {
        let c = class(
            "<?php class P { function __construct(public readonly int $x, private ?string $y = null, $z = 0) {} }",
        );
        let Member::Method(m) = &c.members[0] else {
            panic!()
        };
        assert!(m.params[0].modifiers.is_readonly);
        assert_eq!(m.params[1].modifiers.visibility, Some(Visibility::Private));
        assert!(!m.params[2].modifiers.any());
        assert!(m.refused.is_none());
    }

    #[test]
    fn a_method_parameter_type_not_promoted_is_read() {
        let c = class("<?php class A {\nfunction f(int $a) {} }");
        let Member::Method(m) = &c.members[0] else {
            panic!()
        };
        assert_eq!(m.refused, None);
        assert_eq!(m.params[0].param.ty.as_ref().map(|t| t.line), Some(2));
    }

    #[test]
    fn traits_used_with_rules() {
        let c = class(
            "<?php class C { use A, B { A::m insteadof B; B::m as protected n; m as o; k as private; } use D; }",
        );
        let Member::Use(u) = &c.members[0] else {
            panic!()
        };
        assert_eq!(u.traits.len(), 2);
        assert_eq!(u.rules.len(), 4);
        assert!(
            matches!(&u.rules[0], TraitRule::InsteadOf { instead_of, .. } if instead_of.len() == 1)
        );
        assert!(matches!(
            &u.rules[1],
            TraitRule::Alias { visibility: Some(Visibility::Protected), alias: Some(n), .. } if *n == b"n"
        ));
        assert!(matches!(&c.members[1], Member::Use(u) if u.rules.is_empty()));
    }

    #[test]
    fn new_in_its_forms() {
        parses_all(&[
            "<?php new C;",
            "<?php new C(1, 2);",
            "<?php new \\C();",
            "<?php new $n;",
            "<?php new $a['k'];",
            "<?php new $o->p;",
            "<?php new $o::$p;",
            "<?php new ('C' . $x);",
            "<?php new static;",
            "<?php new self();",
            "<?php new parent;",
        ]);
        let e = one_expr("<?php new C()->m();");
        assert!(
            matches!(e, Expr::MethodCall { ref base, .. } if matches!(**base, Expr::New { .. }))
        );
        let e = one_expr("<?php new $a['k']();");
        let Expr::New {
            class: ClassRef::Dynamic(ref c),
            ..
        } = e
        else {
            panic!("{e:?}")
        };
        assert!(matches!(**c, Expr::Dim(..)));
    }

    #[test]
    fn properties_and_methods_through_arrows() {
        let e = one_expr("<?php $o?->p->q;");
        let Expr::Prop {
            ref base, nullsafe, ..
        } = e
        else {
            panic!()
        };
        assert!(!nullsafe);
        assert!(matches!(**base, Expr::Prop { nullsafe: true, .. }));
        parses_all(&[
            "<?php $o->m(1)->n();",
            "<?php $o->$name;",
            "<?php $o->$m();",
            "<?php $o->{'a' . 'b'};",
            "<?php $o->{$m}();",
            "<?php $o->list;",
            "<?php $o->p = 1;",
            "<?php $o->a[] = 1;",
            "<?php $o->p++;",
            "<?php $o->p .= 'x';",
            "<?php $o->p ??= 1;",
            "<?php $a = &$o->p;",
            "<?php unset($o->p);",
            "<?php isset($o->p, $o?->q);",
        ]);
        assert!(try_parse("<?php $o?->p = 1;").is_err());
    }

    #[test]
    fn static_members_and_class_names() {
        parses_all(&[
            "<?php C::m();",
            "<?php C::$p;",
            "<?php C::$p = 1;",
            "<?php C::$$n;",
            "<?php C::$m();",
            "<?php $cls::$n;",
            "<?php $cls::m();",
            "<?php C::X;",
            "<?php C::{$c};",
            "<?php C::class;",
            "<?php $o::class;",
            "<?php self::X;",
            "<?php parent::__construct();",
            "<?php static::f();",
            "<?php \\C::m();",
        ]);
        assert!(matches!(
            one_expr("<?php C::class;"),
            Expr::ClassName(ClassRef::Named(_), _)
        ));
        assert!(matches!(
            one_expr("<?php static::$p;"),
            Expr::StaticProp {
                class: ClassRef::Static,
                name: MemberName::Named(_),
                ..
            }
        ));
        assert!(matches!(
            one_expr("<?php C::$$n;"),
            Expr::StaticProp {
                name: MemberName::Dynamic(_),
                ..
            }
        ));
        assert!(matches!(
            one_expr("<?php parent::f();"),
            Expr::StaticCall {
                class: ClassRef::Parent,
                ..
            }
        ));
    }

    #[test]
    fn instanceof_takes_a_class() {
        assert!(matches!(
            one_expr("<?php $a instanceof C;"),
            Expr::InstanceOf(_, ClassRef::Named(_), _)
        ));
        assert!(matches!(
            one_expr("<?php $a instanceof $b;"),
            Expr::InstanceOf(_, ClassRef::Dynamic(_), _)
        ));
        assert!(matches!(
            one_expr("<?php !$a instanceof ('C' . $x);"),
            Expr::Unary(UnOp::Not, ..)
        ));
        assert!(matches!(
            one_expr("<?php $a instanceof self && $b;"),
            Expr::Bin(BinOp::And, ..)
        ));
    }

    #[test]
    fn clone_and_the_object_cast() {
        assert!(matches!(
            one_expr("<?php clone $x->p;"),
            Expr::Clone { with: None, .. }
        ));
        assert!(matches!(
            one_expr("<?php clone($x);"),
            Expr::Clone { with: None, .. }
        ));
        assert!(matches!(
            one_expr("<?php clone($x, ['a' => 1]);"),
            Expr::Clone { with: Some(_), .. }
        ));
        assert!(matches!(
            one_expr("<?php clone (object) ['a' => 1];"),
            Expr::Clone { ref subject, .. } if matches!(**subject, Expr::ObjectCast(..))
        ));
        assert!(matches!(
            one_expr("<?php (object) [];"),
            Expr::ObjectCast(..)
        ));
    }

    #[test]
    fn throw_as_a_statement_and_an_expression() {
        assert!(matches!(
            one_expr("<?php throw new E('x');"),
            Expr::Throw(..)
        ));
        assert!(matches!(
            one_expr("<?php $a ?? throw new E;"),
            Expr::Coalesce(_, ref b) if matches!(**b, Expr::Throw(..))
        ));
        parses_all(&["<?php $f = $x ? 1 : throw new E;"]);
    }

    #[test]
    fn try_catch_and_finally() {
        let stmts =
            try_parse("<?php try { f(); } catch (A | \\B $e) { } catch (C) { } finally { g(); }")
                .unwrap();
        let StmtKind::Try {
            catches, finally, ..
        } = &stmts[0].kind
        else {
            panic!()
        };
        assert_eq!(catches[0].types.len(), 2);
        assert!(catches[1].var.is_none());
        assert!(finally.is_some());
        parses_all(&["<?php try { } finally { }"]);
        assert!(try_parse("<?php try { }").is_err());
    }

    #[test]
    fn properties_in_strings_and_foreach_targets() {
        let e = one_expr("<?php \"a $o->p b $o?->q {$o->r()}\";");
        let Expr::Interp(ref parts, _) = e else {
            panic!()
        };
        assert!(matches!(
            &parts[1],
            Part::Expr(Expr::Prop {
                nullsafe: false,
                ..
            })
        ));
        assert!(matches!(
            &parts[3],
            Part::Expr(Expr::Prop { nullsafe: true, .. })
        ));
        let stmts = try_parse("<?php foreach ($a as $o->k => $o->v) {}").unwrap();
        assert!(matches!(
            &stmts[0].kind,
            StmtKind::Foreach {
                key: Some(AsValue::Place(_)),
                value: AsValue::Place(_),
                ..
            }
        ));
    }

    #[test]
    fn magic_constants_of_a_class() {
        parses_all(&[
            "<?php class A { function f() { return __CLASS__ . __METHOD__ . __FUNCTION__ . __TRAIT__; } }",
        ]);
    }

    #[test]
    fn variadics_spreads_and_named_arguments() {
        let stmts = try_parse("<?php function f(int &...$xs) {} f(...$a, array: 1);").unwrap();
        let StmtKind::Function(f) = &stmts[0].kind else {
            panic!("a function");
        };
        assert!(f.params[0].variadic && f.params[0].by_ref.is_some());
        let StmtKind::Expr(Expr::Call { args, .. }) = &stmts[1].kind else {
            panic!("a call");
        };
        assert!(matches!(args[0], Expr::Spread(..)));
        assert!(matches!(args[1], Expr::Named { name: b"array", .. }));
    }

    #[test]
    fn what_milestone_5_leaves_refused_does_not_parse() {
        for (src, what) in [
            (
                "<?php class A { public string $s { get => 'x'; } }",
                "a property hook",
            ),
            ("<?php $o = new class {};", "an anonymous class"),
        ] {
            let err = try_parse(src).unwrap_err();
            assert_eq!(err.what, what, "{src}");
        }
    }

    #[test]
    fn the_compiler_refuses_each_new_node_where_the_parser_did() {
        assert_eq!(
            refusal("<?php\n\nclass A { abstract function f(); }"),
            ("a class PHP rejects as it is declared".into(), 3)
        );
        assert_eq!(
            refusal("<?php\nfinal\nclass A implements SplObserver {}"),
            ("a class implementing SplObserver".into(), 2)
        );
        assert_eq!(
            refusal("<?php\nclass A {\n function __destruct($x) {} }"),
            ("a class PHP rejects as it is declared".into(), 3)
        );
        assert_eq!(
            refusal("<?php\nif (1) {\n class A implements SplObserver {} }"),
            ("a class implementing SplObserver".into(), 3)
        );
        assert_eq!(
            refusal("<?php\nenum E implements SplObserver { case A; }"),
            ("an enum implementing SplObserver".into(), 2)
        );
        assert_eq!(
            refusal("<?php\n#[X]\nclass A {}"),
            ("the attribute #[X] on a class".into(), 2)
        );
        assert_eq!(
            refusal("<?php echo 1;\n$a = new static(1);"),
            ("new self, parent or static outside a method".into(), 2)
        );
        // `$this` outside an object compiles: PHP throws where it is read.
        let src = b"<?php\nfunction f() {\n return $this\n->b(); }";
        assert!(crate::compile::compile_page(b"/t.php", src).is_ok());
        assert_eq!(
            refusal("<?php\necho 1;\necho new C\n->m();"),
            (
                "-> after a new without its argument list, which PHP cannot parse".into(),
                4
            )
        );
        assert_eq!(
            refusal("<?php\necho ($a?->b)\n->c;"),
            ("a ?-> chain in parentheses with more after it".into(), 3)
        );
        assert_eq!(
            refusal("<?php\n$a = &f()\n->c;"),
            ("a reference through a call's result".into(), 3)
        );
        assert_eq!(
            refusal("<?php\nforeach ([1] as $x) {\n try { } finally { break; } }"),
            (
                "a break or continue out of a finally block, which PHP rejects".into(),
                3
            )
        );
        // `instanceof` runs; a `const` inside a function is refused where it stands.
        assert_eq!(
            refusal("<?php\n$a instanceof B;\nfunction f() { const K = 1; }"),
            ("a const declaration PHP cannot parse".into(), 3)
        );
        // A constant PHP has and whp does not is refused by its name.
        assert_eq!(
            refusal("<?php\necho CURLOPT_URL;"),
            (
                "the constant CURLOPT_URL: the extension curl is not in whp".into(),
                2
            )
        );
        assert_eq!(
            refusal("<?php\nfunction f($a = (object) []) {}"),
            (
                "an (object) cast or instanceof in a constant expression, which PHP does not take as one"
                    .into(),
                2
            )
        );
    }

    #[test]
    fn namespaces_braced_and_unbraced_stand_at_the_top_level() {
        let kinds = |src| {
            try_parse(src)
                .unwrap()
                .into_iter()
                .map(|s| match s.kind {
                    StmtKind::Namespace { name, braced } => {
                        format!(
                            "ns {} {braced}",
                            String::from_utf8_lossy(name.unwrap_or(b"-"))
                        )
                    }
                    StmtKind::NamespaceEnd => "end".to_string(),
                    _ => "stmt".to_string(),
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            kinds("<?php namespace A\\B; echo 1; namespace list;"),
            ["ns A\\B false", "stmt", "ns list false"]
        );
        assert_eq!(
            kinds("<?php namespace A { echo 1; } namespace { echo 2; }"),
            ["ns A true", "stmt", "end", "ns - true", "stmt", "end"]
        );
        assert!(try_parse("<?php namespace;").is_err());
        assert!(try_parse("<?php function f() { namespace A; }").is_err());
    }

    #[test]
    fn a_call_keeps_how_its_name_is_written() {
        let form = |src| match one_expr(src) {
            Expr::Call { name, form, .. } => (String::from_utf8_lossy(name).into_owned(), form),
            x => panic!("{x:?}"),
        };
        assert_eq!(form("<?php f();"), ("f".into(), Form::Unqualified));
        assert_eq!(form("<?php A\\f();"), ("A\\f".into(), Form::Qualified));
        assert_eq!(form("<?php \\A\\f();"), ("A\\f".into(), Form::Fully));
        assert_eq!(form("<?php namespace\\f();"), ("f".into(), Form::Relative));
        assert_eq!(form("<?php readonly();"), ("readonly".into(), Form::Fully));
    }

    #[test]
    fn what_namespaces_reject_is_refused_at_its_line() {
        assert_eq!(
            refusal("<?php\necho 1;\nnamespace A;"),
            ("a namespace after other code".into(), 3)
        );
        assert_eq!(
            refusal("<?php\nnamespace A { }\nnamespace B;"),
            ("braced and unbraced namespaces mixed".into(), 3)
        );
        assert_eq!(
            refusal("<?php\nnamespace A;\nuse B\\C;\nuse D\\c;"),
            (crate::names::USE_TAKEN.into(), 4)
        );
        assert_eq!(
            refusal("<?php\nnamespace A;\nuse B\\C;\nclass c {}"),
            (crate::names::USE_DECLARED.into(), 4)
        );
        assert_eq!(
            refusal("<?php\nuse Exception;"),
            (crate::names::USE_NONCOMPOUND.into(), 2)
        );
        assert_eq!(
            refusal("<?php\nnamespace A;\nuse B\\C as Int;"),
            (crate::names::USE_SPECIAL.into(), 3)
        );
    }

    #[test]
    fn a_use_parses_every_form() {
        let imports = |src| match try_parse(src).unwrap().remove(0).kind {
            StmtKind::Use(list) => list
                .iter()
                .map(|m| {
                    let kind = match m.kind {
                        UseKind::Class => "",
                        UseKind::Function => "function ",
                        UseKind::Const => "const ",
                    };
                    let alias = String::from_utf8_lossy(m.alias_or_last()).into_owned();
                    format!("{kind}{} as {alias}", String::from_utf8_lossy(&m.target()))
                })
                .collect::<Vec<_>>(),
            s => panic!("{s:?}"),
        };
        assert_eq!(
            imports("<?php use \\A\\B, C as D;"),
            ["A\\B as B", "C as D"]
        );
        assert_eq!(
            imports("<?php use function A\\f as g;"),
            ["function A\\f as g"]
        );
        assert_eq!(
            imports("<?php use A\\{B\\C, function f, const K as L,};"),
            ["A\\B\\C as C", "function A\\f as f", "const A\\K as L"]
        );
        for bad in [
            "<?php use A\\{};",
            "<?php use A\\;",
            "<?php use function A\\{f, const K};",
            "<?php use A\\{B\\{C}};",
            "<?php use namespace\\A;",
            "<?php use A\\B as list;",
        ] {
            assert!(try_parse(bad).is_err(), "{bad}");
        }
    }
}
