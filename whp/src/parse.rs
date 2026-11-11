// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! The parser: a page's tokens into statements, one function per production of the grammar the
//! PHP manual describes. A construct whp does not run yet parses to a `Refused` node, or fails
//! with the construct named, so a page is refused whole and never run wrongly.

use winnow::combinator::{alt, delimited, fail, opt, preceded, repeat, separated, terminated};
use winnow::error::ContextError;
use winnow::prelude::*;
use winnow::token::any;

use crate::lex::{Cast, Kind, Kw, Magic, Op, Token};

/// A token as the parser sees it: whitespace, comments and open tags are gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tok<'s> {
    pub kind: Kind,
    pub text: &'s [u8],
    pub line: u32,
}

type In<'a, 's> = &'a [Tok<'s>];
type PResult<T> = winnow::Result<T, ContextError>;

/// A statement, and the line it begins on.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt<'s> {
    pub line: u32,
    pub kind: StmtKind<'s>,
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
    /// `continue`, with how many loops it leaves.
    Continue(u32),
    Return(Option<Expr<'s>>),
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
    /// A class, an interface, a trait or an enum.
    Class(Class<'s>),
    /// `try { … } catch (A | B $e) { … } finally { … }`.
    Try {
        body: Vec<Stmt<'s>>,
        catches: Vec<Catch<'s>>,
        finally: Option<Vec<Stmt<'s>>>,
    },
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

/// One attribute of a `#[…]`: its name, its arguments, and the line of its `#[`.
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute<'s> {
    pub name: &'s [u8],
    pub args: Vec<Expr<'s>>,
    pub line: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassKind {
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
    pub ty: Option<Type<'s>>,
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
    pub returns: Option<Type<'s>>,
    /// None for an abstract or interface method, written with `;`.
    pub body: Option<Vec<Stmt<'s>>>,
    pub line: u32,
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
    pub ty: Option<Type<'s>>,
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
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function<'s> {
    pub name: &'s [u8],
    pub params: Vec<Param<'s>>,
    pub body: Vec<Stmt<'s>>,
    pub line: u32,
    /// The line of its closing `}`, where a call that runs off its end returns.
    pub end: u32,
    /// The line of the `&` before the name, when the function returns by reference.
    pub by_ref: Option<u32>,
    /// A part of the declaration whp does not run yet, and its line.
    pub refused: Option<(&'static str, u32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param<'s> {
    pub name: &'s [u8],
    /// The line of its name, where PHP reports a call that leaves it out.
    pub line: u32,
    pub default: Option<Expr<'s>>,
    /// The line of the `&` before the name, when the parameter is taken by reference.
    pub by_ref: Option<u32>,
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
    Call {
        name: &'s [u8],
        args: Vec<Expr<'s>>,
        line: u32,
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
    Match {
        subject: Box<Expr<'s>>,
        arms: Vec<(Option<Vec<Expr<'s>>>, Expr<'s>)>,
        line: u32,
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
    /// `C::NAME` or `C::{expr}`, and the line of its `::`.
    ClassConst {
        class: ClassRef<'s>,
        name: MemberName<'s>,
        line: u32,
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
        match self {
            Expr::Var(..) | Expr::VarVar(..) | Expr::StaticProp { .. } => true,
            Expr::Prop { nullsafe, .. } => !nullsafe,
            Expr::Dim(base, _, _) => base.is_place(),
            _ => false,
        }
    }

    /// Whether it is a chain of members and elements with a `?->` in it.
    pub fn nullsafe_chain(&self) -> bool {
        match self {
            Expr::Prop { base, nullsafe, .. } | Expr::MethodCall { base, nullsafe, .. } => {
                *nullsafe || base.nullsafe_chain()
            }
            Expr::Dim(base, _, _) => base.nullsafe_chain(),
            _ => false,
        }
    }

    /// Whether it is a call of any kind, or a `new`.
    fn is_call(&self) -> bool {
        matches!(
            self,
            Expr::Call { .. }
                | Expr::MethodCall { .. }
                | Expr::StaticCall { .. }
                | Expr::New { .. }
        )
    }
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

/// Parses a page's significant tokens into its statements: every statement up to the first that
/// does not parse, and why that one does not, if there is one.
pub fn parse_page<'s>(toks: &[Tok<'s>]) -> (Vec<Stmt<'s>>, Option<ParseError>) {
    let mut input: In<'_, 's> = toks;
    let stmts: Vec<Stmt<'s>> = repeat(0.., statement)
        .parse_next(&mut input)
        .unwrap_or_default();
    if input.is_empty() {
        return (stmts, None);
    }
    let at = toks.len() - input.len();
    (stmts, Some(explain(toks, at)))
}

/// Names what stopped the parser: a construct whp does not run yet, or the token itself.
fn explain(toks: &[Tok<'_>], at: usize) -> ParseError {
    let line = toks[at].line;
    let end = toks[at..]
        .iter()
        .position(|t| matches!(t.kind, Kind::Char(b';') | Kind::CloseTag))
        .map_or(toks.len(), |p| at + p + 1);
    for (n, t) in toks[at..end].iter().enumerate() {
        if let Some(what) = construct(t, toks.get(at + n + 1)) {
            return ParseError {
                line: t.line,
                what: what.to_string(),
            };
        }
    }
    ParseError {
        line,
        what: format!(
            "cannot parse at `{}`",
            String::from_utf8_lossy(toks[at].text)
        ),
    }
}

/// The constructs outside whp's subset, by the token that starts them and the one after it.
fn construct(t: &Tok<'_>, next: Option<&Tok<'_>>) -> Option<&'static str> {
    let next_kind = next.map(|n| n.kind);
    Some(match t.kind {
        Kind::Keyword(Kw::Static)
            if matches!(next_kind, Some(Kind::Keyword(Kw::Fn | Kw::Function))) =>
        {
            "closures"
        }
        Kind::String
            if t.text.eq_ignore_ascii_case(b"enum") && matches!(next_kind, Some(Kind::String)) =>
        {
            "enums"
        }
        Kind::Keyword(Kw::Function) if next_kind == Some(Kind::Char(b'(')) => "closures",
        Kind::Keyword(k) => match k {
            Kw::Class | Kw::Interface | Kw::Trait | Kw::Abstract | Kw::Final | Kw::Readonly => {
                "classes"
            }
            Kw::New | Kw::Clone | Kw::InstanceOf => "objects",
            Kw::Fn => "arrow functions",
            // `static $$name` and `static ${…}`, which PHP cannot parse.
            Kw::Static if next_kind == Some(Kind::Char(b'$')) => {
                "a variable variable declared static, which PHP cannot parse"
            }
            Kw::Static => "static variables",
            Kw::Try | Kw::Catch | Kw::Finally | Kw::Throw => "exceptions",
            Kw::Yield => "generators",
            Kw::Namespace | Kw::Use => "namespaces",
            Kw::Goto => "goto",
            Kw::Declare | Kw::EndDeclare => "declare",
            Kw::Eval => "eval",
            Kw::Exit | Kw::Die => "exit",
            Kw::Const => "constants",
            _ => return None,
        },
        Kind::Magic(Magic::Namespace) => "namespaces",
        Kind::Op(Op::Arrow | Op::NullsafeArrow) => "objects",
        Kind::Op(Op::DoubleColon) => "classes",
        Kind::Op(Op::Pipe) => "the pipe operator",
        Kind::Op(Op::Ellipsis) => "variadics and spreads",
        Kind::AmpVar | Kind::AmpNotVar => "references",
        Kind::Attribute => "attributes",
        Kind::NameQualified | Kind::NameRelative => "namespaces",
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
            any.parse_next(i)?;
            Expr::Var(&t.text[1..], t.line)
        }
        Kind::Char(b'$') => variable_variable(i)?,
        Kind::Char(b'{') => {
            any.parse_next(i)?;
            if let [s, close, ..] = *i
                && s.kind == Kind::ConstantEncapsedString
                && close.kind == Kind::Char(b'}')
            {
                let written = &s.text[1..s.text.len() - 1];
                if constant_string(s.text).is_ok_and(|cooked| cooked == written) {
                    any.parse_next(i)?;
                    any.parse_next(i)?;
                    return Ok(Expr::Var(written, dollar.line));
                }
            }
            terminated(expr, ch(b'}')).parse_next(i)?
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
    let Some(first) = i.first().copied() else {
        return fail.parse_next(i);
    };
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
        Kind::Keyword(Kw::Continue) => jump(i).map(StmtKind::Continue),
        Kind::Keyword(Kw::Return) => delimited(any, opt(expr), end)
            .map(StmtKind::Return)
            .parse_next(i),
        Kind::Keyword(Kw::Unset) => delimited(
            (any, ch(b'(')),
            terminated(separated(1.., expr, ch(b',')), opt(ch(b','))),
            (ch(b')'), end),
        )
        .map(StmtKind::Unset)
        .parse_next(i),
        Kind::Keyword(Kw::Function)
            if i.get(1).is_some_and(|t| t.kind == Kind::String)
                || (i.get(1).is_some_and(|t| is_amp(t.kind))
                    && i.get(2).is_some_and(|t| t.kind == Kind::String)) =>
        {
            function_declaration.map(StmtKind::Function).parse_next(i)
        }
        Kind::Keyword(Kw::Static) if i.get(1).is_some_and(|t| t.kind == Kind::Variable) => {
            static_statement(i)
        }
        Kind::Keyword(Kw::Global) => delimited(any, separated(1.., global_name, ch(b',')), end)
            .map(StmtKind::Global)
            .parse_next(i),
        Kind::Keyword(Kw::Try) => try_statement(i),
        _ if class_ahead(i) => class_declaration.map(StmtKind::Class).parse_next(i),
        Kind::Char(b'{') => block.map(StmtKind::Block).parse_next(i),
        Kind::Char(b';') | Kind::CloseTag => end.map(|_| StmtKind::Block(Vec::new())).parse_next(i),
        _ => terminated(expr, end).map(StmtKind::Expr).parse_next(i),
    }?;
    Ok(Stmt {
        line: first.line,
        kind,
    })
}

/// echo_args: `expr, expr, …` and the statement's end.
fn echo_args<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Expr<'s>>> {
    terminated(separated(1.., expr, ch(b',')), end).parse_next(i)
}

fn block<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Stmt<'s>>> {
    delimited(ch(b'{'), repeat(0.., statement), ch(b'}')).parse_next(i)
}

/// The statements of an alternative-syntax body, up to its closing keyword.
fn inner<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Stmt<'s>>> {
    repeat(0.., statement).parse_next(i)
}

fn paren<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    delimited(ch(b'('), expr, ch(b')')).parse_next(i)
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

/// if_statement: `if (c) s elseif (c) s else s`, or the same with `:` and `endif;`.
fn if_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    let cond = preceded(kw(Kw::If), paren).parse_next(i)?;
    if opt(ch(b':')).parse_next(i)?.is_some() {
        let mut arms = vec![(cond, inner(i)?)];
        while opt(kw(Kw::ElseIf)).parse_next(i)?.is_some() {
            let c = terminated(paren, ch(b':')).parse_next(i)?;
            arms.push((c, inner(i)?));
        }
        let otherwise = opt(preceded((kw(Kw::Else), ch(b':')), inner)).parse_next(i)?;
        (kw(Kw::EndIf), end).parse_next(i)?;
        return Ok(StmtKind::If { arms, otherwise });
    }
    let mut arms = vec![(cond, body(i)?)];
    while opt(kw(Kw::ElseIf)).parse_next(i)?.is_some() {
        let c = paren(i)?;
        arms.push((c, body(i)?));
    }
    let otherwise = opt(preceded(kw(Kw::Else), body)).parse_next(i)?;
    Ok(StmtKind::If { arms, otherwise })
}

fn while_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    let cond = preceded(kw(Kw::While), paren).parse_next(i)?;
    let body = alt((delimited(ch(b':'), inner, (kw(Kw::EndWhile), end)), body)).parse_next(i)?;
    Ok(StmtKind::While { cond, body })
}

fn do_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    let body = preceded(kw(Kw::Do), body).parse_next(i)?;
    let cond = delimited(kw(Kw::While), paren, end).parse_next(i)?;
    Ok(StmtKind::DoWhile { body, cond })
}

fn expr_list<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Expr<'s>>> {
    separated(0.., expr, ch(b',')).parse_next(i)
}

fn for_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    let (_, _, init, _, cond, _, step, _) = (
        kw(Kw::For),
        ch(b'('),
        expr_list,
        ch(b';'),
        expr_list,
        ch(b';'),
        expr_list,
        ch(b')'),
    )
        .parse_next(i)?;
    let body = alt((delimited(ch(b':'), inner, (kw(Kw::EndFor), end)), body)).parse_next(i)?;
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
    let (_, _, subject, _, (first_ref, first)) =
        (kw(Kw::Foreach), ch(b'('), expr, kw(Kw::As), foreach_target).parse_next(i)?;
    let second = opt(preceded(kind(Kind::Op(Op::DoubleArrow)), foreach_target)).parse_next(i)?;
    ch(b')').parse_next(i)?;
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
    let body = alt((delimited(ch(b':'), inner, (kw(Kw::EndForeach), end)), body)).parse_next(i)?;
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
    let one = (variable_name, opt(preceded(ch(b'='), expr)));
    delimited(kw(Kw::Static), separated(1.., one, ch(b',')), end)
        .map(StmtKind::Static)
        .parse_next(i)
}

/// switch_statement: `switch (subject) { case c: … default: … }`, or the same with `:` and
/// `endswitch;`. What PHP refuses or deprecates in one (two defaults, a case ending in `;`, HTML
/// before the first case) refuses the statement, which is read whole either way.
fn switch_statement<'s>(i: &mut In<'_, 's>) -> PResult<StmtKind<'s>> {
    let subject = preceded(kw(Kw::Switch), paren).parse_next(i)?;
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
                Some(expr(i)?)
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
                refused.get_or_insert(("a case ending in ;, which PHP 8.5 deprecates", sep.line));
            }
            _ => return fail.parse_next(i),
        }
        cases.push((cond, inner(i)?));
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

/// function_declaration: `function name($a, $b = default) { … }`. Types on the parameters or the
/// return are parsed so that the function can be refused by name.
fn function_declaration<'s>(i: &mut In<'_, 's>) -> PResult<Function<'s>> {
    let (f, by_ref, name) = (kw(Kw::Function), amp, kind(Kind::String)).parse_next(i)?;
    let params: Vec<(Param<'s>, Option<u32>)> = delimited(
        ch(b'('),
        terminated(separated(0.., param, ch(b',')), opt(ch(b','))),
        ch(b')'),
    )
    .parse_next(i)?;
    let returns = opt(preceded(ch(b':'), type_declaration)).parse_next(i)?;
    let (body, close): (Vec<Stmt<'s>>, Tok<'s>) =
        (preceded(ch(b'{'), repeat(0.., statement)), ch(b'}')).parse_next(i)?;
    let typed = params.iter().find_map(|(_, t)| *t).or(returns);
    Ok(Function {
        name: name.text,
        params: params.into_iter().map(|(p, _)| p).collect(),
        body,
        line: f.line,
        end: close.line,
        by_ref,
        refused: typed.map(|line| ("type declarations", line)),
    })
}

/// A parameter, and the line of its type if it has one.
fn param<'s>(i: &mut In<'_, 's>) -> PResult<(Param<'s>, Option<u32>)> {
    let typed = opt(type_declaration).parse_next(i)?;
    let by_ref = amp(i)?;
    let line = i.first().map_or(0, |t| t.line);
    let name = variable_name(i)?;
    let default = opt(preceded(ch(b'='), expr)).parse_next(i)?;
    Ok((
        Param {
            name,
            line,
            default,
            by_ref,
        },
        typed,
    ))
}

/// type_declaration: a type's names with `?`, `|` and `&` among them. Gives back its line.
fn type_declaration(i: &mut In<'_, '_>) -> PResult<u32> {
    let toks: Vec<Tok<'_>> = repeat(
        1..,
        any.verify(|t: &Tok<'_>| {
            matches!(
                t.kind,
                Kind::String
                    | Kind::NameQualified
                    | Kind::NameFullyQualified
                    | Kind::Keyword(Kw::Array | Kw::Callable | Kw::Static)
                    | Kind::Char(b'?' | b'|')
                    | Kind::AmpNotVar
            )
        }),
    )
    .parse_next(i)?;
    Ok(toks[0].line)
}

/// A type of one name or its nullable form: `int`, `?Foo`, `self`, `static`, `array`.
fn single_type<'s>(i: &mut In<'_, 's>) -> PResult<Type<'s>> {
    let q = opt(ch(b'?')).parse_next(i)?;
    let t = any
        .verify(|t: &Tok<'_>| {
            matches!(
                t.kind,
                Kind::String
                    | Kind::NameFullyQualified
                    | Kind::Keyword(Kw::Array | Kw::Callable | Kw::Static)
            )
        })
        .parse_next(i)?;
    let name = if t.kind == Kind::NameFullyQualified {
        &t.text[1..]
    } else {
        t.text
    };
    Ok(Type {
        name,
        nullable: q.is_some(),
        line: q.map_or(t.line, |q| q.line),
    })
}

// ---------------------------------------------------------------------------------------------
// Classes and exceptions

/// A class's name: a name, or a fully qualified one without its leading `\`.
fn class_name<'s>(i: &mut In<'_, 's>) -> PResult<&'s [u8]> {
    any.verify_map(|t: Tok<'s>| match t.kind {
        Kind::String => Some(t.text),
        Kind::NameFullyQualified => Some(&t.text[1..]),
        _ => None,
    })
    .parse_next(i)
}

/// A member's name as written: a name, or a word PHP reserves elsewhere.
fn ident<'s>(i: &mut In<'_, 's>) -> PResult<&'s [u8]> {
    any.verify_map(|t: Tok<'s>| matches!(t.kind, Kind::String | Kind::Keyword(_)).then_some(t.text))
        .parse_next(i)
}

fn class_ref(name: &[u8]) -> ClassRef<'_> {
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
    let body = preceded(kw(Kw::Try), block).parse_next(i)?;
    let mut catches = Vec::new();
    while let Some(t) = opt(kw(Kw::Catch)).parse_next(i)? {
        ch(b'(').parse_next(i)?;
        let types = separated(1.., class_name, ch(b'|')).parse_next(i)?;
        let var = opt(variable_name).parse_next(i)?;
        ch(b')').parse_next(i)?;
        let body = block(i)?;
        catches.push(Catch {
            types,
            var,
            body,
            line: t.line,
        });
    }
    let finally = match opt(kw(Kw::Finally)).parse_next(i)? {
        Some(_) => Some(block(i)?),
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
        Kind::String => {
            t.text.eq_ignore_ascii_case(b"enum")
                && i.get(k + 1).is_some_and(|n| n.kind == Kind::String)
        }
        _ => false,
    }
}

/// class_declaration: its attributes and modifiers, `class`, `interface`, `trait` or `enum`, its
/// name, what it extends and implements, and its members.
fn class_declaration<'s>(i: &mut In<'_, 's>) -> PResult<Class<'s>> {
    let attributes = attributes(i)?;
    let line = i.first().map_or(0, |t| t.line);
    let mut modifiers = Modifiers::default();
    loop {
        match i.first().map(|t| t.kind) {
            Some(Kind::Keyword(Kw::Abstract)) => modifiers.is_abstract = true,
            Some(Kind::Keyword(Kw::Final)) => modifiers.is_final = true,
            Some(Kind::Keyword(Kw::Readonly)) => modifiers.is_readonly = true,
            _ => break,
        }
        any.parse_next(i)?;
    }
    let t = any.parse_next(i)?;
    let class_kind = match t.kind {
        Kind::Keyword(Kw::Class) => ClassKind::Class,
        Kind::Keyword(Kw::Interface) => ClassKind::Interface,
        Kind::Keyword(Kw::Trait) => ClassKind::Trait,
        Kind::String if t.text.eq_ignore_ascii_case(b"enum") => ClassKind::Enum,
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
    let (members, close) = preceded(ch(b'{'), (repeat(0.., member), ch(b'}'))).parse_next(i)?;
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
        let visibility = match t.kind {
            Kind::Keyword(Kw::Public | Kw::Var) => Some(Visibility::Public),
            Kind::Keyword(Kw::Protected) => Some(Visibility::Protected),
            Kind::Keyword(Kw::Private) => Some(Visibility::Private),
            Kind::Keyword(Kw::Static) => {
                m.is_static = true;
                None
            }
            Kind::Keyword(Kw::Abstract) => {
                m.is_abstract = true;
                None
            }
            Kind::Keyword(Kw::Final) => {
                m.is_final = true;
                None
            }
            Kind::Keyword(Kw::Readonly) => {
                m.is_readonly = true;
                None
            }
            _ => break,
        };
        any.parse_next(i)?;
        let Some(v) = visibility else {
            continue;
        };
        if let [open, set, close, ..] = **i
            && open.kind == Kind::Char(b'(')
            && set.kind == Kind::String
            && set.text.eq_ignore_ascii_case(b"set")
            && close.kind == Kind::Char(b')')
        {
            (any, any, any).parse_next(i)?;
            m.set_visibility = Some(v);
        } else {
            m.visibility = Some(v);
        }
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
            let value = opt(preceded(ch(b'='), expr)).parse_next(i)?;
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
            let items =
                separated(1.., (ident, preceded(ch(b'='), expr)), ch(b',')).parse_next(i)?;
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
            let ty = opt(single_type).parse_next(i)?;
            let items = separated(
                1..,
                (variable_name, opt(preceded(ch(b'='), expr))),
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
    let (_, by_ref, name) = (kw(Kw::Function), amp, ident).parse_next(i)?;
    let params: Vec<MethodParam<'s>> = delimited(
        ch(b'('),
        terminated(separated(0.., method_param, ch(b',')), opt(ch(b','))),
        ch(b')'),
    )
    .parse_next(i)?;
    let returns = opt(preceded(ch(b':'), single_type)).parse_next(i)?;
    let (body, end) = match opt(ch(b';')).parse_next(i)? {
        Some(semi) => (None, semi.line),
        None => {
            let (body, close): (Vec<Stmt<'s>>, Tok<'s>) =
                (preceded(ch(b'{'), repeat(0.., statement)), ch(b'}')).parse_next(i)?;
            (Some(body), close.line)
        }
    };
    // Types on parameters not promoted wait for milestone 7.
    let refused = params
        .iter()
        .find(|p| !p.modifiers.any() && p.ty.is_some())
        .and_then(|p| p.ty)
        .map(|t| ("type declarations", t.line));
    Ok(Method {
        attributes,
        modifiers,
        name,
        params,
        returns,
        body,
        line,
        end,
        by_ref,
        refused,
    })
}

/// A method's parameter, with its attributes, the modifiers that promote it, and its type.
fn method_param<'s>(i: &mut In<'_, 's>) -> PResult<MethodParam<'s>> {
    let attributes = attributes(i)?;
    let modifiers = modifiers(i)?;
    let ty = opt(single_type).parse_next(i)?;
    let by_ref = amp(i)?;
    let line = i.first().map_or(0, |t| t.line);
    let name = variable_name(i)?;
    let default = opt(preceded(ch(b'='), expr)).parse_next(i)?;
    Ok(MethodParam {
        param: Param {
            name,
            line,
            default,
            by_ref,
        },
        attributes,
        modifiers,
        ty,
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
    let alias = opt(ident).parse_next(i)?;
    if visibility.is_none() && alias.is_none() {
        return fail.parse_next(i);
    }
    ch(b';').parse_next(i)?;
    Ok(TraitRule::Alias {
        trait_name,
        method,
        visibility,
        alias,
    })
}

// ---------------------------------------------------------------------------------------------
// Objects

/// The arguments of a call: `(a, b, …)`, a trailing comma allowed.
fn paren_args<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Expr<'s>>> {
    delimited(
        ch(b'('),
        terminated(separated(0.., argument, ch(b',')), opt(ch(b','))),
        ch(b')'),
    )
    .parse_next(i)
}

/// new_expr: `new` and the class, by name, `static`, a variable or a parenthesised value, then
/// its arguments if it has them.
fn new_expr<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let t = kw(Kw::New).parse_next(i)?;
    let Some(c) = i.first().copied() else {
        return fail.parse_next(i);
    };
    let class = match c.kind {
        Kind::String | Kind::NameFullyQualified => class_ref(class_name(i)?),
        Kind::Keyword(Kw::Static) => {
            any.parse_next(i)?;
            ClassRef::Static
        }
        Kind::Char(b'(') => ClassRef::Dynamic(Box::new(paren(i)?)),
        Kind::Variable | Kind::Char(b'$') => ClassRef::Dynamic(Box::new(new_variable(i)?)),
        _ => return fail.parse_next(i),
    };
    let args = match opt(paren_args).parse_next(i)? {
        Some(args) => args,
        // `new C->m()` is a parse error: a member of a `new` needs its argument list.
        None => match i.first() {
            Some(t) if t.kind == Kind::Op(Op::Arrow) => {
                return Ok(Expr::Refused {
                    what: "cannot parse at `->`",
                    line: t.line,
                });
            }
            Some(t) if t.kind == Kind::Op(Op::NullsafeArrow) => {
                return Ok(Expr::Refused {
                    what: "cannot parse at `?->`",
                    line: t.line,
                });
            }
            _ => Vec::new(),
        },
    };
    Ok(Expr::New {
        class,
        args,
        line: t.line,
    })
}

/// The variable a `new` takes its class from, with its elements and properties, never a call.
fn new_variable<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let mut base = match i.first() {
        Some(t) if t.kind == Kind::Char(b'$') => variable_variable(i)?,
        _ => kind(Kind::Variable)
            .map(|t| Expr::Var(&t.text[1..], t.line))
            .parse_next(i)?,
    };
    while let Some(t) = i.first().copied() {
        base = match t.kind {
            Kind::Char(b'[') => {
                let key = delimited(any, expr, ch(b']')).parse_next(i)?;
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
        Kind::Char(b'{') => {
            MemberName::Dynamic(Box::new(delimited(any, expr, ch(b'}')).parse_next(i)?))
        }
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
    match variable_variable(i)? {
        Expr::Var(name, _) => Ok(MemberName::Named(name)),
        Expr::VarVar(name, _) => Ok(MemberName::Dynamic(name)),
        _ => fail.parse_next(i),
    }
}

/// After a value: `->name` or `?->name`, a property, or with arguments a method call.
fn arrow<'s>(i: &mut In<'_, 's>, base: Expr<'s>) -> PResult<Expr<'s>> {
    let t = any.parse_next(i)?;
    let nullsafe = t.kind == Kind::Op(Op::NullsafeArrow);
    let name = member_name(i)?;
    Ok(match opt(paren_args).parse_next(i)? {
        Some(args) => Expr::MethodCall {
            base: Box::new(base),
            name,
            args,
            nullsafe,
            line: t.line,
        },
        None => Expr::Prop {
            base: Box::new(base),
            name,
            nullsafe,
            line: t.line,
        },
    })
}

/// After a class: `::$name`, `::name(args)`, `::$name(args)`, `::NAME`, `::{expr}` or `::class`.
fn static_member<'s>(i: &mut In<'_, 's>, class: ClassRef<'s>) -> PResult<Expr<'s>> {
    let line = kind(Kind::Op(Op::DoubleColon)).parse_next(i)?.line;
    let Some(t) = i.first().copied() else {
        return fail.parse_next(i);
    };
    let name = match t.kind {
        Kind::Variable if i.get(1).is_some_and(|n| n.kind == Kind::Char(b'(')) => {
            any.parse_next(i)?;
            MemberName::Dynamic(Box::new(Expr::Var(&t.text[1..], t.line)))
        }
        Kind::Variable | Kind::Char(b'$') => {
            let name = static_prop_name(i)?;
            return Ok(Expr::StaticProp { class, name, line });
        }
        Kind::String => {
            any.parse_next(i)?;
            if t.text.eq_ignore_ascii_case(b"class")
                && !i.first().is_some_and(|n| n.kind == Kind::Char(b'('))
            {
                return Ok(Expr::ClassName(class, line));
            }
            MemberName::Named(t.text)
        }
        Kind::Char(b'{') => {
            MemberName::Dynamic(Box::new(delimited(any, expr, ch(b'}')).parse_next(i)?))
        }
        _ => return fail.parse_next(i),
    };
    Ok(match opt(paren_args).parse_next(i)? {
        Some(args) => Expr::StaticCall {
            class,
            name,
            args,
            line,
        },
        None => Expr::ClassConst { class, name, line },
    })
}

/// clone_expr: `clone value`, or PHP 8.5's `clone(value)` and `clone(value, [properties])`.
fn clone_expr<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let t = kw(Kw::Clone).parse_next(i)?;
    if i.first().is_some_and(|n| n.kind == Kind::Char(b'(')) {
        let mut args: Vec<Expr<'s>> = delimited(
            ch(b'('),
            terminated(separated(1..=2, expr, ch(b',')), opt(ch(b','))),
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
    let subject = expr_from(i, power::POSTFIX)?;
    Ok(Expr::Clone {
        subject: Box::new(subject),
        with: None,
        line: t.line,
    })
}

/// The class on the right of `instanceof`: a name, `static`, or a value.
fn instanceof_class<'s>(i: &mut In<'_, 's>, power: i64) -> PResult<ClassRef<'s>> {
    match i.first().map(|t| t.kind) {
        Some(Kind::String | Kind::NameFullyQualified) => Ok(class_ref(class_name(i)?)),
        Some(Kind::Keyword(Kw::Static)) => {
            any.parse_next(i)?;
            Ok(ClassRef::Static)
        }
        _ => Ok(ClassRef::Dynamic(Box::new(expr_from(i, power)?))),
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
}

#[derive(Clone, Copy)]
enum Prefix {
    Unary(UnOp),
    IncDec(bool),
    Print,
    Include(IncludeKind),
    Cast(Cast),
    Throw,
    Refused(&'static str),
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
        Kind::Char(b'@') => (power::UNARY, Prefix::Refused("@")),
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
    let (items, short, line) = match list {
        Expr::Array(items, line, short) => (items.into_iter().map(Some).collect(), short, line),
        Expr::List(items, short, line) => (items, short, line),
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
                Cast::Integer | Cast::Boolean | Cast::Double | Cast::Binary => {
                    return Ok(Expr::Refused {
                        what: "a cast by a name PHP 8.5 deprecates",
                        line,
                    });
                }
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
        Prefix::Refused(what) => Expr::Refused { what, line },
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
        // `instanceof` takes a class, not a value, on its right: read in `expr_from`.
        Infix::AssignCoalesce | Infix::InstanceOf => return Err(ContextError::new()),
    })
}

/// An expression whose operators bind at least as tightly as `min`: an operand, or a prefix
/// operator and its operand, then each postfix and infix operator that binds tightly enough.
/// Each operator's node carries its token's line.
fn expr_from<'s>(i: &mut In<'_, 's>, min: i64) -> PResult<Expr<'s>> {
    let mut lhs = match opt(operand).parse_next(i)? {
        Some(e) => e,
        None => {
            let Some((t, (power, op))) = i.first().and_then(|t| prefix(t.kind).map(|p| (*t, p)))
            else {
                return fail.parse_next(i);
            };
            any.parse_next(i)?;
            let a = expr_from(i, power)?;
            fold_prefix(op, a, t.line)?
        }
    };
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
            match op {
                Postfix::IncDec(inc) => {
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
                let source = reference_source(i)?;
                if !lhs.is_place() {
                    return fail.parse_next(i);
                }
                lhs = Expr::AssignRef(Box::new(lhs), Box::new(source), amp_line);
                bare_ternary = None;
                continue;
            }
            if matches!(op, Infix::InstanceOf) {
                let class = instanceof_class(i, right)?;
                lhs = Expr::InstanceOf(Box::new(lhs), class, t.line);
                bare_ternary = None;
                continue;
            }
            let rhs = expr_from(i, right)?;
            lhs = fold_infix(op, lhs, rhs, t.line)?;
            bare_ternary = None;
            continue;
        }
        break;
    }
    Ok(lhs)
}

/// After `?`: `then : else`, or `: else` for the short form. Gives back whether it is short.
fn ternary<'s>(i: &mut In<'_, 's>, cond: Expr<'s>) -> PResult<(Expr<'s>, bool)> {
    let then = opt(expr).parse_next(i)?;
    ch(b':').parse_next(i)?;
    let otherwise = expr_from(i, power::TERNARY + 1)?;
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
            Expr::Call { .. } | Expr::MethodCall { .. } | Expr::StaticCall { .. }
        )
    {
        return fail.parse_next(i);
    }
    Ok(source)
}

/// operand: a value, then each `[key]`, `->member`, `?->member` and `::member` after it.
fn operand<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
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
            let key = opt(expr).parse_next(i)?;
            ch(b']').parse_next(i)?;
            base = Expr::Dim(Box::new(base), key.map(Box::new), t.line);
            continue;
        }
        if let Some(t) = i.first() {
            if matches!(t.kind, Kind::Op(Op::Arrow | Op::NullsafeArrow)) {
                base = arrow(i, base)?;
                continue;
            }
            if t.kind == Kind::Op(Op::DoubleColon) {
                base = static_member(i, ClassRef::Dynamic(Box::new(base)))?;
                continue;
            }
            if t.kind == Kind::Char(b'(') && !base.is_call() {
                let line = t.line;
                let what = if matches!(base, Expr::Var(..) | Expr::VarVar(..)) {
                    "calling a variable"
                } else {
                    "calling a value"
                };
                ch(b'(').parse_next(i)?;
                let _: Vec<Expr<'s>> =
                    terminated(separated(0.., argument, ch(b',')), opt(ch(b','))).parse_next(i)?;
                ch(b')').parse_next(i)?;
                return Ok(Expr::Refused { what, line });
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
            Ok(Expr::Float(float_literal(t.text)))
        }
        Kind::ConstantEncapsedString => {
            any.parse_next(i)?;
            Ok(match constant_string(t.text) {
                Ok(s) => Expr::Str(s),
                Err(what) => Expr::Refused { what, line: t.line },
            })
        }
        Kind::Char(b'"') => double_quoted(i),
        Kind::StartHeredoc => heredoc(i),
        Kind::Char(b'(') => paren(i),
        Kind::Char(b'[') => {
            let items = delimited(ch(b'['), holed_items, ch(b']')).parse_next(i)?;
            Ok(if items.iter().all(Option::is_some) {
                Expr::Array(items.into_iter().flatten().collect(), t.line, true)
            } else {
                Expr::List(items, true, t.line)
            })
        }
        Kind::Keyword(Kw::List) if i.get(1).is_some_and(|t| t.kind == Kind::Char(b'(')) => {
            delimited((any, ch(b'(')), holed_items, ch(b')'))
                .map(|items| Expr::List(items, false, t.line))
                .parse_next(i)
        }
        Kind::Keyword(Kw::Array) if i.get(1).is_some_and(|t| t.kind == Kind::Char(b'(')) => {
            delimited((any, ch(b'(')), array_items, ch(b')'))
                .map(|items| Expr::Array(items, t.line, false))
                .parse_next(i)
        }
        Kind::Keyword(Kw::Isset) => delimited(
            (any, ch(b'(')),
            terminated(separated(1.., expr, ch(b',')), opt(ch(b','))),
            ch(b')'),
        )
        .map(Expr::Isset)
        .parse_next(i),
        Kind::Keyword(Kw::Empty) => delimited((any, ch(b'(')), expr, ch(b')'))
            .map(|e| Expr::Empty(Box::new(e)))
            .parse_next(i),
        Kind::Keyword(Kw::Match) => match_expr(i),
        Kind::Magic(Magic::Dir) => any.map(|_| Expr::Dir).parse_next(i),
        Kind::Magic(Magic::File) => any.map(|_| Expr::File).parse_next(i),
        Kind::Magic(Magic::Line) => any.map(|t: Tok<'s>| Expr::Line(t.line)).parse_next(i),
        Kind::Magic(m @ (Magic::Class | Magic::Function | Magic::Method | Magic::Trait)) => {
            any.parse_next(i)?;
            Ok(Expr::Magic(m, t.line))
        }
        Kind::Keyword(Kw::New) => new_expr(i),
        Kind::Keyword(Kw::Clone) => clone_expr(i),
        Kind::Keyword(Kw::Static)
            if i.get(1)
                .is_some_and(|n| n.kind == Kind::Op(Op::DoubleColon)) =>
        {
            any.parse_next(i)?;
            static_member(i, ClassRef::Static)
        }
        Kind::String | Kind::NameFullyQualified => name(i),
        Kind::Keyword(Kw::Function | Kw::Fn) => {
            any.parse_next(i)?;
            Ok(Expr::Refused {
                what: "closures",
                line: t.line,
            })
        }
        _ => fail.parse_next(i),
    }
}

/// A name: a call `name(args)`, a class's member `name::…`, or a constant.
fn name<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    let t = any.parse_next(i)?;
    let text = if t.kind == Kind::NameFullyQualified {
        &t.text[1..]
    } else {
        t.text
    };
    if i.first()
        .is_some_and(|n| n.kind == Kind::Op(Op::DoubleColon))
    {
        return static_member(i, class_ref(text));
    }
    if opt(ch(b'(')).parse_next(i)?.is_some() {
        let args = terminated(separated(0.., argument, ch(b',')), opt(ch(b','))).parse_next(i)?;
        ch(b')').parse_next(i)?;
        return Ok(Expr::Call {
            name: text,
            args,
            line: t.line,
        });
    }
    let lower = text.to_ascii_lowercase();
    Ok(match lower.as_slice() {
        b"true" => Expr::Bool(true),
        b"false" => Expr::Bool(false),
        b"null" => Expr::Null,
        _ => match text {
            b"PHP_EOL" => Expr::Str(b"\n".to_vec()),
            b"PHP_INT_MAX" => Expr::Int(i64::MAX),
            b"PHP_INT_MIN" => Expr::Int(i64::MIN),
            b"PHP_INT_SIZE" => Expr::Int(8),
            b"INF" => Expr::Float(f64::INFINITY),
            b"NAN" => Expr::Float(f64::NAN),
            b"PHP_FLOAT_EPSILON" => Expr::Float(f64::EPSILON),
            b"PHP_FLOAT_MAX" => Expr::Float(f64::MAX),
            b"PHP_FLOAT_MIN" => Expr::Float(f64::MIN_POSITIVE),
            b"PHP_FLOAT_DIG" => Expr::Int(15),
            b"PHP_ROUND_HALF_UP" => Expr::Int(1),
            b"PHP_ROUND_HALF_DOWN" => Expr::Int(2),
            b"PHP_ROUND_HALF_EVEN" => Expr::Int(3),
            b"PHP_ROUND_HALF_ODD" => Expr::Int(4),
            b"COUNT_NORMAL" => Expr::Int(0),
            b"COUNT_RECURSIVE" => Expr::Int(1),
            b"SORT_REGULAR" => Expr::Int(0),
            b"SORT_NUMERIC" => Expr::Int(1),
            b"SORT_STRING" => Expr::Int(2),
            b"SORT_LOCALE_STRING" => Expr::Int(5),
            b"SORT_NATURAL" => Expr::Int(6),
            b"SORT_FLAG_CASE" => Expr::Int(8),
            b"STR_PAD_LEFT" => Expr::Int(0),
            b"STR_PAD_RIGHT" => Expr::Int(1),
            b"STR_PAD_BOTH" => Expr::Int(2),
            b"M_PI" => Expr::Float(std::f64::consts::PI),
            b"JSON_HEX_TAG" => Expr::Int(1),
            b"JSON_HEX_AMP" => Expr::Int(2),
            b"JSON_HEX_APOS" => Expr::Int(4),
            b"JSON_HEX_QUOT" => Expr::Int(8),
            b"JSON_FORCE_OBJECT" => Expr::Int(16),
            b"JSON_NUMERIC_CHECK" => Expr::Int(32),
            b"JSON_UNESCAPED_SLASHES" => Expr::Int(64),
            b"JSON_PRETTY_PRINT" => Expr::Int(128),
            b"JSON_UNESCAPED_UNICODE" => Expr::Int(256),
            b"JSON_PARTIAL_OUTPUT_ON_ERROR" => Expr::Int(512),
            b"JSON_PRESERVE_ZERO_FRACTION" => Expr::Int(1024),
            b"JSON_UNESCAPED_LINE_TERMINATORS" => Expr::Int(2048),
            b"JSON_INVALID_UTF8_IGNORE" => Expr::Int(1048576),
            b"JSON_INVALID_UTF8_SUBSTITUTE" => Expr::Int(2097152),
            b"JSON_THROW_ON_ERROR" => Expr::Int(4194304),
            b"JSON_ERROR_NONE" => Expr::Int(0),
            b"JSON_ERROR_DEPTH" => Expr::Int(1),
            b"JSON_ERROR_STATE_MISMATCH" => Expr::Int(2),
            b"JSON_ERROR_CTRL_CHAR" => Expr::Int(3),
            b"JSON_ERROR_SYNTAX" => Expr::Int(4),
            b"JSON_ERROR_UTF8" => Expr::Int(5),
            b"JSON_ERROR_RECURSION" => Expr::Int(6),
            b"JSON_ERROR_INF_OR_NAN" => Expr::Int(7),
            b"JSON_ERROR_UNSUPPORTED_TYPE" => Expr::Int(8),
            b"JSON_ERROR_INVALID_PROPERTY_NAME" => Expr::Int(9),
            b"JSON_ERROR_UTF16" => Expr::Int(10),
            _ => Expr::Refused {
                what: "constants",
                line: t.line,
            },
        },
    })
}

fn argument<'s>(i: &mut In<'_, 's>) -> PResult<Expr<'s>> {
    if let (Some(a), Some(b)) = (i.first(), i.get(1)) {
        if a.kind == Kind::String && b.kind == Kind::Char(b':') {
            return Ok(Expr::Refused {
                what: "named arguments",
                line: a.line,
            });
        }
        if a.kind == Kind::Op(Op::Ellipsis) {
            let line = a.line;
            any.parse_next(i)?;
            if i.first().is_some_and(|t| t.kind == Kind::Char(b')')) {
                return Ok(Expr::Refused {
                    what: "first-class callables",
                    line,
                });
            }
            expr(i)?;
            return Ok(Expr::Refused {
                what: "spreads",
                line,
            });
        }
    }
    expr(i)
}

/// array_items: `value`, `key => value`, separated by commas, a trailing comma allowed.
fn array_items<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Item<'s>>> {
    terminated(separated(0.., array_item, ch(b',')), opt(ch(b','))).parse_next(i)
}

/// The items of `[…]` or `list(…)`, any of which may be left out, `None` for each: a list may
/// skip places. A comma after the last item is no item.
fn holed_items<'s>(i: &mut In<'_, 's>) -> PResult<Vec<Option<Item<'s>>>> {
    let mut items = Vec::new();
    loop {
        items.push(opt(array_item).parse_next(i)?);
        if opt(ch(b',')).parse_next(i)?.is_none() {
            break;
        }
    }
    if items.last().is_some_and(Option::is_none) {
        items.pop();
    }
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
        let value = reference_source(i)?;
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
        Some(_) => reference_source(i)?,
        None => expr(i)?,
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
    let subject = paren(i)?;
    let arms = delimited(
        ch(b'{'),
        terminated(separated(1.., match_arm, ch(b',')), opt(ch(b','))),
        ch(b'}'),
    )
    .parse_next(i)?;
    Ok(Expr::Match {
        subject: Box::new(subject),
        arms,
        line: t.line,
    })
}

#[allow(clippy::type_complexity)]
fn match_arm<'s>(i: &mut In<'_, 's>) -> PResult<(Option<Vec<Expr<'s>>>, Expr<'s>)> {
    let conds = alt((
        kw(Kw::Default).map(|_| None),
        terminated(separated(1.., expr, ch(b',')), opt(ch(b','))).map(Some),
    ))
    .parse_next(i)?;
    let value = preceded(kind(Kind::Op(Op::DoubleArrow)), expr).parse_next(i)?;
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
            Kind::EncapsedAndWhitespace => match cook(t.text, Quote::Double) {
                Ok(text) => parts.push(Part::Text(text)),
                Err(what) => {
                    refused.get_or_insert(Expr::Refused { what, line: t.line });
                }
            },
            _ => parts.push(Part::Expr(interpolated(i, t)?)),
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
            _ => raw.push((Err(interpolated(i, t)?), t.line)),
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
                    match cook(&out, Quote::Heredoc) {
                        Ok(text) => text,
                        Err(what) => {
                            // An escape lies on one line: the first that does not cook.
                            let at = out
                                .split(|&b| b == b'\n')
                                .position(|l| cook(l, Quote::Heredoc).is_err())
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

/// One interpolation inside a string, its first token already taken.
fn interpolated<'s>(i: &mut In<'_, 's>, t: Tok<'s>) -> PResult<Expr<'s>> {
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
        Kind::CurlyOpen => terminated(expr, ch(b'}')).parse_next(i),
        Kind::DollarOpenCurlyBraces => Ok(Expr::Refused {
            what: "${…} in strings",
            line: t.line,
        }),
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

/// A whole constant string token: single-quoted, or double-quoted with nothing interpolated.
fn constant_string(text: &[u8]) -> Result<Vec<u8>, &'static str> {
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
        cook(body, Quote::Double)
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
/// is written, backslash and all. An escape PHP refuses, or warns about, is refused.
fn cook(raw: &[u8], quote: Quote) -> Result<Vec<u8>, &'static str> {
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
            if v > 0o377 {
                return Err("an octal escape past \\377");
            }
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
        let Expr::Bin(BinOp::Concat, _, rhs, _) = e else {
            panic!("{e:?}")
        };
        assert!(matches!(*rhs, Expr::Bin(BinOp::Add, ..)));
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
    fn an_operator_carries_its_line() {
        let e = one_expr("<?php 7\n/\n2;");
        assert!(matches!(e, Expr::Bin(BinOp::Div, _, _, 2)), "{e:?}");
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
            cook(br"a\tb\q\x41\101\u{263A}\u{D800}", Quote::Double).unwrap(),
            b"a\tb\\qAA\xe2\x98\xba\xed\xa0\x80"
        );
        for bad in [
            &br"\u{}"[..],
            br"\u{zz}",
            br"\u{41",
            br"\u{110000}",
            br"\400",
        ] {
            assert!(cook(bad, Quote::Double).is_err(), "{bad:?}");
        }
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
    fn a_typed_function_is_refused_by_name() {
        let stmts = try_parse("<?php\nfunction f(int $a): string { return 'x'; }").unwrap();
        let StmtKind::Function(f) = &stmts[0].kind else {
            panic!()
        };
        assert_eq!(f.refused, Some(("type declarations", 2)));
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
        assert_eq!(c.implements, vec![&b"I"[..], &b"J"[..]]);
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
        assert!(props[0].ty.is_some_and(|t| t.nullable));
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
        assert!(g.returns.is_some_and(|t| t.nullable && t.name == b"self"));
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
    fn a_method_parameter_type_not_promoted_is_refused() {
        let c = class("<?php class A {\nfunction f(int $a) {} }");
        let Member::Method(m) = &c.members[0] else {
            panic!()
        };
        assert_eq!(m.refused, Some(("type declarations", 2)));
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
        assert!(matches!(e, Expr::MethodCall { base, .. } if matches!(*base, Expr::New { .. })));
        let e = one_expr("<?php new $a['k']();");
        assert!(
            matches!(e, Expr::New { class: ClassRef::Dynamic(c), .. } if matches!(*c, Expr::Dim(..)))
        );
    }

    #[test]
    fn properties_and_methods_through_arrows() {
        let e = one_expr("<?php $o?->p->q;");
        let Expr::Prop { base, nullsafe, .. } = e else {
            panic!()
        };
        assert!(!nullsafe);
        assert!(matches!(*base, Expr::Prop { nullsafe: true, .. }));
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
            Expr::Clone { subject, .. } if matches!(*subject, Expr::ObjectCast(..))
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
            Expr::Coalesce(_, b) if matches!(*b, Expr::Throw(..))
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
        let Expr::Interp(parts, _) = e else { panic!() };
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
    fn what_milestone_5_leaves_refused_does_not_parse() {
        for src in [
            "<?php class A { public string $s { get => 'x'; } }",
            "<?php $o = new class {};",
            "<?php class A { public int|string $u; }",
            "<?php class A { function f(int|string $a) {} }",
            "<?php class A { function f(A&B $a) {} }",
            "<?php class A { function f(): int|string {} }",
            "<?php class A { function f(...$a) {} }",
        ] {
            let err = try_parse(src).unwrap_err();
            assert!(
                matches!(err.what.as_str(), "classes" | "objects"),
                "{src}: {err:?}"
            );
        }
    }

    #[test]
    fn the_compiler_refuses_each_new_node_where_the_parser_did() {
        assert_eq!(
            refusal("<?php\n\nclass A { private function f() {} }"),
            ("classes".into(), 3)
        );
        assert_eq!(
            refusal("<?php\nfinal\nclass A extends B {}"),
            ("classes".into(), 2)
        );
        assert_eq!(
            refusal("<?php\nclass A {\n function __destruct($x) {} }"),
            ("a class PHP rejects as it is declared".into(), 3)
        );
        assert_eq!(
            refusal("<?php\nif (1) {\n class A extends B {} }"),
            ("classes".into(), 3)
        );
        assert_eq!(refusal("<?php\nenum E { case A; }"), ("enums".into(), 2));
        assert_eq!(refusal("<?php\n#[X]\nclass A {}"), ("attributes".into(), 2));
        assert_eq!(
            refusal("<?php echo 1;\n$a = new static(1);"),
            ("objects".into(), 2)
        );
        assert_eq!(
            refusal("<?php\nfunction f() {\n return $this\n->b(); }"),
            ("$this outside an object, an error PHP throws".into(), 3)
        );
        assert_eq!(
            refusal("<?php\necho 1;\necho new C\n->m();"),
            ("cannot parse at `->`".into(), 4)
        );
        assert_eq!(
            refusal("<?php\necho ($a?->b)\n->c;"),
            ("a ?-> chain in parentheses with more after it".into(), 3)
        );
        assert_eq!(refusal("<?php\n$a = &$b\n->c;"), ("objects".into(), 3));
        assert_eq!(refusal("<?php\necho C::X;"), ("classes".into(), 2));
        assert_eq!(
            refusal("<?php\ntry { } finally { }"),
            ("exceptions".into(), 2)
        );
        assert_eq!(refusal("<?php\n\nthrow new E;"), ("exceptions".into(), 3));
        assert_eq!(
            refusal("<?php\nif (1) { $x = clone $y; }"),
            ("objects".into(), 2)
        );
        // `instanceof` runs; a constant is refused where it is compiled.
        assert_eq!(
            refusal("<?php\n$a instanceof B;\nfunction f() { return FOO; }"),
            ("constants".into(), 3)
        );
        assert_eq!(
            refusal("<?php\nfunction f($a = (object) []) {}"),
            ("objects".into(), 2)
        );
    }
}
