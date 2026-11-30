// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A declared type: the kinds of PHP's values and the classes it takes, how PHP's messages print
//! it, what PHP rejects as it reads one in a function's signature, and the table that converts a
//! value into one, in the mode of the code that hands the value over.

use crate::block::{Blocks, Home};
use crate::compile::{Konst, Lit, konst};
use crate::parse::{Expr, Param, Stmt, StmtKind, TypeDecl};
use crate::value::{
    INT_RANGE, Numeric, Piece, Text, Value, implicit_int, implicit_int_of_text, numeric,
    stringable, text_piece, truthy,
};

pub const INT: u16 = 1;
pub const FLOAT: u16 = 1 << 1;
pub const STRING: u16 = 1 << 2;
pub const BOOL: u16 = 1 << 3;
pub const FALSE: u16 = 1 << 4;
pub const TRUE: u16 = 1 << 5;
pub const NULL: u16 = 1 << 6;
pub const ARRAY: u16 = 1 << 7;
pub const OBJECT: u16 = 1 << 8;
pub const CALLABLE: u16 = 1 << 9;
pub const MIXED: u16 = 1 << 10;
pub const VOID: u16 = 1 << 11;
pub const NEVER: u16 = 1 << 12;
/// `static`: the class the call was made on.
pub const STATIC: u16 = 1 << 13;

/// A declared type as a set: the kinds it takes, the classes it names, each as written and
/// lowercased, in the order written, and its intersections, each with the number of classes
/// written before it. `iterable` is `Traversable` and `array`; `?T` is T and null; `self` and
/// `parent` are the classes they name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Declared {
    pub kinds: u16,
    pub classes: Vec<ClassName>,
    pub groups: Vec<(usize, Vec<ClassName>)>,
}

/// A class a type names: as written, and lowercased.
pub type ClassName = (Box<[u8]>, Box<[u8]>);

impl Declared {
    pub fn has(&self, k: u16) -> bool {
        self.kinds & k != 0
    }

    /// Whether it names a class, an intersection or `static`.
    pub fn names_classes(&self) -> bool {
        !self.classes.is_empty() || !self.groups.is_empty() || self.has(STATIC)
    }

    /// The type as PHP's messages print it, `static` as written.
    pub fn shown(&self) -> Vec<u8> {
        self.shown_as(b"static")
    }

    /// The type as PHP's messages print it, never as written: its classes and intersections as
    /// written, in their order, then `static` as the class `called` its call was made on, then
    /// `callable`, `object`, `array`, `string`, `int`, `float`, `bool`, `false`, `true`, and
    /// `null`, or `?T` where one member and null are all it holds.
    pub fn shown_as(&self, called: &[u8]) -> Vec<u8> {
        for (k, name) in [(MIXED, "mixed"), (VOID, "void"), (NEVER, "never")] {
            if self.has(k) {
                return name.as_bytes().to_vec();
            }
        }
        let alone = self.groups.len() == 1 && self.classes.is_empty() && self.kinds == 0;
        let group = |g: &[ClassName]| -> Vec<u8> {
            let inner = g
                .iter()
                .map(|(shown, _)| &shown[..])
                .collect::<Vec<_>>()
                .join(&b'&');
            match alone {
                true => inner,
                false => [&b"("[..], &inner, b")"].concat(),
            }
        };
        let mut parts: Vec<Vec<u8>> = Vec::new();
        let mut one_class = false;
        for n in 0..=self.classes.len() {
            for (_, g) in self.groups.iter().filter(|(at, _)| *at == n) {
                parts.push(group(g));
            }
            if let Some((shown, _)) = self.classes.get(n) {
                parts.push(shown.to_vec());
                one_class = true;
            }
        }
        if self.has(STATIC) {
            parts.push(called.to_vec());
            one_class = true;
        }
        for (k, name) in [
            (CALLABLE, "callable"),
            (OBJECT, "object"),
            (ARRAY, "array"),
            (STRING, "string"),
            (INT, "int"),
            (FLOAT, "float"),
            (BOOL, "bool"),
            (FALSE, "false"),
            (TRUE, "true"),
        ] {
            if self.has(k) {
                parts.push(name.as_bytes().to_vec());
                one_class = false;
            }
        }
        if self.has(NULL) {
            match parts.len() {
                0 => return b"null".to_vec(),
                1 if self.groups.is_empty() || one_class => return [&b"?"[..], &parts[0]].concat(),
                _ => parts.push(b"null".to_vec()),
            }
        }
        parts.join(&b'|')
    }

    /// Whether it is the same set as `other`: the same kinds, classes and intersections, in any
    /// order and any case.
    pub fn same(&self, other: &Declared) -> bool {
        let keys = |d: &Declared| {
            let mut k: Vec<Box<[u8]>> = d.classes.iter().map(|(_, k)| k.clone()).collect();
            k.sort();
            k
        };
        let groups = |d: &Declared| {
            let mut gs: Vec<Vec<Box<[u8]>>> = d
                .groups
                .iter()
                .map(|(_, g)| {
                    let mut g: Vec<Box<[u8]>> = g.iter().map(|(_, k)| k.clone()).collect();
                    g.sort();
                    g
                })
                .collect();
            gs.sort();
            gs
        };
        self.kinds == other.kinds && keys(self) == keys(other) && groups(self) == groups(other)
    }
}

/// Where a type is declared: in a class's member, the class by its name as declared and its
/// parent as its declaration writes it, or outside any class; and whether it is a property's.
#[derive(Debug, Clone, Copy, Default)]
pub struct Scope<'a> {
    pub class: Option<&'a [u8]>,
    pub parent: Option<&'a [u8]>,
    pub prop: bool,
}

/// What a name PHP reads as a class, and warns about, is refused as.
pub const WARNS_CLASS: &str = "a type name PHP warns is a class";

const DUPLICATE: &str = "a type naming one kind twice, a compile error PHP raises";
const TRUE_AND_FALSE: &str = "a type with both true and false, a compile error PHP raises";
const MIXED_NULLABLE: &str = "mixed marked nullable, a compile error PHP raises";
const MIXED_ALONE: &str = "mixed beside another type, a compile error PHP raises";
const NULL_NULLABLE: &str = "null marked nullable, a compile error PHP raises";
const VOID_ALONE: &str = "void beside another type or nullable, a compile error PHP raises";
const NEVER_ALONE: &str = "never beside another type or nullable, a compile error PHP raises";
const VOID_PARAM: &str = "void as a parameter's type, a compile error PHP raises";
const NEVER_PARAM: &str = "never as a parameter's type, a compile error PHP raises";
const OUTSIDE_CLASS: &str = "self, static or parent outside a class, a compile error PHP raises";
const NO_PARENT: &str = "parent in a class with no parent, a compile error PHP raises";
const STATIC_PARAM: &str = "the static modifier on a parameter, a compile error PHP raises";
const STATIC_PROP: &str = "static as a property's type, which PHP cannot parse";
const PROP_KIND: &str = "a property typed callable, void or never, a compile error PHP raises";
const OBJECT_AND_CLASS: &str = "a type with both object and a class, a compile error PHP raises";
const IN_INTERSECTION: &str =
    "a kind other than a class in an intersection, a compile error PHP raises";
const REDUNDANT: &str =
    "an intersection redundant beside another member, a compile error PHP raises";
const DEFAULT_TYPE: &str =
    "a default its parameter's type does not take, a compile error PHP raises";
const DEFAULT_WORKED: &str = "a typed parameter's default worked out from literals";
const IMPLICIT_NULLABLE: &str = "a parameter implicitly nullable (PHP deprecates)";
/// What a variadic parameter with a default meets.
pub const VARIADIC_DEFAULT: &str =
    "a variadic parameter with a default, a compile error PHP raises";
/// What a variadic parameter before the last meets.
pub const VARIADIC_NOT_LAST: &str =
    "a variadic parameter before the last, a compile error PHP raises";
const VOID_VALUE: &str = "a void function returning a value, a compile error PHP raises";
const NEVER_RETURN: &str = "a never-returning function with a return, a compile error PHP raises";
const VOID_LINES: &str =
    "a void function returning a value written across lines, a compile error PHP raises";
const NO_VALUE: &str =
    "a return without a value from a function with a return type, a compile error PHP raises";
/// What a `return` written across lines meets where PHP names a line of its value whp does not
/// read.
pub const RETURN_LINES: &str =
    "a typed return written across lines whose value its type does not take";

/// The set a type as written declares, a parameter's where `param`, in `scope`, or what PHP
/// rejects in it as it reads it, or whp does not run, and the line.
pub fn declared(
    t: &TypeDecl<'_>,
    param: bool,
    scope: Scope<'_>,
) -> Result<Declared, (&'static str, u32)> {
    let at = |what: &'static str| Err((what, t.line));
    if let Some(what) = t.unrun {
        return at(what);
    }
    let mut set = Declared::default();
    let alone = t.names.len() == 1;
    let first = t.names.first().map(|n| n.text.to_ascii_lowercase());
    if param && first.as_deref() == Some(b"static") {
        return at(STATIC_PARAM);
    }
    // A class a name of the type names, as written and lowercased: `self` and `parent` the
    // classes they name.
    let class_of = |text: &[u8]| -> Result<ClassName, &'static str> {
        let lower = text.to_ascii_lowercase();
        let shown: &[u8] = match &lower[..] {
            b"self" => scope.class.ok_or(OUTSIDE_CLASS)?,
            b"parent" => match (scope.class, scope.parent) {
                (None, _) => return Err(OUTSIDE_CLASS),
                (Some(_), None) => return Err(NO_PARENT),
                (Some(_), Some(p)) => p,
            },
            _ => text.strip_prefix(b"\\").unwrap_or(text),
        };
        Ok((shown.into(), shown.to_ascii_lowercase().into()))
    };
    let mut n = 0;
    while n < t.names.len() {
        let name = t.names[n];
        if name.group != 0 {
            let mut group: Vec<ClassName> = Vec::new();
            while n < t.names.len() && t.names[n].group == name.group {
                let member = t.names[n];
                n += 1;
                let lower = member.text.to_ascii_lowercase();
                if member.plain && !matches!(&lower[..], b"self" | b"parent") && is_kind(&lower) {
                    return at(IN_INTERSECTION);
                }
                let c = class_of(member.text).map_err(|w| (w, t.line))?;
                if group.iter().any(|(_, k)| *k == c.1) {
                    return at(DUPLICATE);
                }
                group.push(c);
            }
            set.groups.push((set.classes.len(), group));
            continue;
        }
        n += 1;
        let lower = name.text.to_ascii_lowercase();
        let short = lower.rsplit(|&b| b == b'\\').next().unwrap_or(&lower);
        let k = match &lower[..] {
            _ if !name.plain => 0,
            b"int" => INT,
            b"float" => FLOAT,
            b"string" => STRING,
            b"bool" => BOOL,
            b"false" => FALSE,
            b"true" => TRUE,
            b"null" => NULL,
            b"array" => ARRAY,
            b"object" => OBJECT,
            b"callable" => CALLABLE,
            b"mixed" => MIXED,
            b"void" => VOID,
            b"never" => NEVER,
            b"iterable" => {
                if set.has(ARRAY) || set.classes.iter().any(|(_, k)| &k[..] == b"traversable") {
                    return at(DUPLICATE);
                }
                set.kinds |= ARRAY;
                set.classes
                    .push((b"Traversable"[..].into(), b"traversable"[..].into()));
                continue;
            }
            b"static" if scope.class.is_none() => return at(OUTSIDE_CLASS),
            b"static" if scope.prop => return at(STATIC_PROP),
            b"static" if param => return at(STATIC_PARAM),
            b"static" => STATIC,
            _ if matches!(short, b"integer" | b"boolean" | b"double" | b"resource") => {
                return at(WARNS_CLASS);
            }
            _ => 0,
        };
        if k == 0 {
            let c = class_of(name.text).map_err(|w| (w, t.line))?;
            if set.classes.iter().any(|(_, have)| *have == c.1) {
                return at(DUPLICATE);
            }
            set.classes.push(c);
            continue;
        }
        if t.nullable {
            match k {
                MIXED => return at(MIXED_NULLABLE),
                NULL => return at(NULL_NULLABLE),
                VOID => return at(VOID_ALONE),
                NEVER => return at(NEVER_ALONE),
                _ => {}
            }
        } else if !alone {
            match k {
                MIXED => return at(MIXED_ALONE),
                VOID => return at(VOID_ALONE),
                NEVER => return at(NEVER_ALONE),
                _ => {}
            }
        }
        if set.has(k) {
            return at(DUPLICATE);
        }
        set.kinds |= k;
    }
    if set.has(BOOL) && set.has(FALSE | TRUE) {
        return at(DUPLICATE);
    }
    if set.has(FALSE) && set.has(TRUE) {
        return at(TRUE_AND_FALSE);
    }
    if set.has(OBJECT) && set.names_classes() {
        return at(OBJECT_AND_CLASS);
    }
    for (i, (_, g)) in set.groups.iter().enumerate() {
        let keys = |g: &[ClassName]| -> Vec<Box<[u8]>> {
            let mut k: Vec<Box<[u8]>> = g.iter().map(|(_, k)| k.clone()).collect();
            k.sort();
            k
        };
        let wider = g
            .iter()
            .any(|(_, k)| set.classes.iter().any(|(_, c)| c == k));
        let twice = set.groups[..i].iter().any(|(_, h)| keys(h) == keys(g));
        if wider || twice {
            return at(REDUNDANT);
        }
    }
    if param && set.has(VOID) {
        return at(VOID_PARAM);
    }
    if param && set.has(NEVER) {
        return at(NEVER_PARAM);
    }
    if scope.prop && set.has(CALLABLE | VOID | NEVER) {
        return at(PROP_KIND);
    }
    if t.nullable {
        set.kinds |= NULL;
    }
    Ok(set)
}

/// Whether a lowercased name a type holds names one of PHP's own kinds rather than a class.
fn is_kind(lower: &[u8]) -> bool {
    matches!(
        lower,
        b"int"
            | b"float"
            | b"string"
            | b"bool"
            | b"false"
            | b"true"
            | b"null"
            | b"array"
            | b"object"
            | b"callable"
            | b"mixed"
            | b"void"
            | b"never"
            | b"iterable"
            | b"static"
    )
}

/// Whether the class lowercased as the first is of the second, none where it is not known.
pub type IsA<'a> = &'a dyn Fn(&[u8], &[u8]) -> Option<bool>;

/// Whether every value type `a` takes, type `b` takes too, in the class lowercased `this`
/// (which `static` names in both): a class by its name, or one `is_a` says it is of, none
/// where the page does not have one of them. A type left out is `mixed`. `None` where PHP
/// cannot tell, for a class it does not have.
pub fn within(
    a: Option<&Declared>,
    b: Option<&Declared>,
    this: &[u8],
    is_a: IsA<'_>,
) -> Option<bool> {
    let Some(b) = b else {
        return Some(true);
    };
    if b.has(MIXED) {
        return Some(a.is_none_or(|a| !a.has(VOID)));
    }
    let Some(a) = a else {
        return Some(false);
    };
    if a.has(NEVER) {
        return Some(true);
    }
    if a.has(MIXED) || a.has(VOID) != b.has(VOID) {
        return Some(a.has(VOID) && b.has(VOID));
    }
    let scalars = INT | FLOAT | STRING | NULL | ARRAY | CALLABLE | OBJECT;
    if a.kinds & scalars & !b.kinds != 0 {
        return Some(false);
    }
    if a.has(BOOL) && !b.has(BOOL) {
        return Some(false);
    }
    for k in [FALSE, TRUE] {
        if a.has(k) && !b.has(k | BOOL) {
            return Some(false);
        }
    }
    // A class is within `b` where `b` takes any object, names it or a class it is of, or
    // names an intersection of classes it is of each.
    let class_in = |key: &[u8]| -> Option<bool> {
        if b.has(OBJECT) {
            return Some(true);
        }
        let mut unknown = false;
        for (_, k) in &b.classes {
            if **k == *key {
                return Some(true);
            }
            match is_a(key, k) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => unknown = true,
            }
        }
        for (_, g) in &b.groups {
            let mut all = Some(true);
            for (_, k) in g {
                match (**k == *key).then_some(true).or_else(|| is_a(key, k)) {
                    Some(true) => {}
                    Some(false) => all = all.and(Some(false)),
                    None => all = None,
                }
            }
            match all {
                Some(true) => return Some(true),
                None => unknown = true,
                Some(false) => {}
            }
        }
        (!unknown).then_some(false)
    };
    for (_, k) in &a.classes {
        if !class_in(k)? {
            return Some(false);
        }
    }
    if a.has(STATIC) && !b.has(STATIC) && !class_in(this)? {
        return Some(false);
    }
    for (_, g) in &a.groups {
        // An intersection is within `b` where one of its classes is, or where every class of an
        // intersection `b` names is one of its classes or is of one.
        if b.has(OBJECT) {
            continue;
        }
        let mut ok = false;
        let mut unknown = false;
        for (_, k) in g {
            match class_in(k) {
                Some(true) => ok = true,
                None => unknown = true,
                Some(false) => {}
            }
        }
        for (_, h) in &b.groups {
            let all = h.iter().all(|(_, need)| {
                g.iter()
                    .any(|(_, have)| have == need || is_a(have, need) == Some(true))
            });
            ok |= all;
        }
        if !ok {
            return (!unknown).then_some(false);
        }
    }
    Some(true)
}

/// What PHP rejects as it compiles a function's signature, or whp does not run in it, and the
/// line: each declared type, each default against its parameter's type, and each `return` of the
/// body against the return type, PHP reporting what it rejects in that type at the function's
/// `line`. The first by its line. What PHP deprecates in a signature is the compiler's to note
/// ([`implicitly_nullable`]).
pub fn signature_error(
    params: &[&Param<'_>],
    returns: Option<&TypeDecl<'_>>,
    body: &[Stmt<'_>],
    line: u32,
    scope: Scope<'_>,
) -> Option<(&'static str, u32)> {
    let mut found: Vec<(&'static str, u32)> = Vec::new();
    for (n, p) in params.iter().enumerate() {
        if p.variadic && p.default.is_some() {
            found.push((VARIADIC_DEFAULT, p.line));
        }
        if p.variadic && n + 1 < params.len() {
            found.push((VARIADIC_NOT_LAST, p.line));
        }
        if let Some(t) = &p.ty {
            match declared(t, true, scope) {
                Err(e) => found.push(e),
                Ok(set) => {
                    if let Some(d) = &p.default
                        && let Some(what) = default_error(&set, d, p.default_names)
                        && what != IMPLICIT_NULLABLE
                    {
                        found.push((what, p.line));
                    }
                }
            }
        }
    }
    if let Some(r) = returns {
        match declared(r, false, scope) {
            Err((what, _)) => found.push((what, line)),
            // A generator's `return` ends it, whatever type its function declares.
            Ok(set) if !crate::tree::yields(body) => returns_error(&set, body, &mut found),
            Ok(_) => {}
        }
    }
    found.into_iter().min_by_key(|&(_, line)| line)
}

/// Whether a parameter of type `t` whose default is `d` (naming a constant where `names`) is
/// one PHP marks nullable as it compiles it, deprecating it: its default is null and its type
/// holds no null.
pub fn implicitly_nullable(t: &Declared, d: &Expr<'_>, names: bool) -> bool {
    default_error(t, d, names) == Some(IMPLICIT_NULLABLE)
}

/// What PHP says of default `d` for a parameter of type `t` as it compiles it: a literal must be
/// of the type, an int widening to a float, and null without null in the type is deprecated.
/// A default naming a constant is converted when the call takes it.
fn default_error(t: &Declared, d: &Expr<'_>, names: bool) -> Option<&'static str> {
    if t.has(MIXED) || names {
        return None;
    }
    let fits = |k: u16| t.has(k);
    let taken = match d {
        Expr::Line(_) => fits(INT | FLOAT),
        Expr::File | Expr::Dir => fits(STRING),
        _ => match konst(d) {
            Some(Konst::Lit(Lit::Null)) => {
                return (!fits(NULL)).then_some(IMPLICIT_NULLABLE);
            }
            Some(Konst::Lit(Lit::Int(_))) => fits(INT | FLOAT),
            Some(Konst::Lit(Lit::Float(_))) => fits(FLOAT),
            Some(Konst::Lit(Lit::Str(_))) => fits(STRING),
            Some(Konst::Lit(Lit::Bool(b))) => fits(BOOL | if b { TRUE } else { FALSE }),
            Some(Konst::Array(_)) => fits(ARRAY),
            Some(_) | None => return Some(DEFAULT_WORKED),
        },
    };
    (!taken).then_some(DEFAULT_TYPE)
}

/// What PHP rejects among the `return` statements of a body whose function returns type `t`:
/// a value from a `void` function, any return from a `never` one, and a bare `return;` from
/// one of any other type. Nested functions and classes are their own.
fn returns_error(t: &Declared, body: &[Stmt<'_>], found: &mut Vec<(&'static str, u32)>) {
    for s in body {
        match &s.kind {
            StmtKind::Return(x, at) => {
                if t.has(NEVER) {
                    found.push((NEVER_RETURN, s.line));
                } else if t.has(VOID) {
                    match (x, *at) {
                        (None, _) => {}
                        (Some(_), 0) => found.push((VOID_LINES, s.line)),
                        (Some(_), at) => found.push((VOID_VALUE, at)),
                    }
                } else if x.is_none() {
                    found.push((NO_VALUE, s.line));
                }
            }
            StmtKind::If { arms, otherwise } => {
                for (_, b) in arms {
                    returns_error(t, b, found);
                }
                if let Some(b) = otherwise {
                    returns_error(t, b, found);
                }
            }
            StmtKind::While { body: b, .. }
            | StmtKind::DoWhile { body: b, .. }
            | StmtKind::For { body: b, .. }
            | StmtKind::Foreach { body: b, .. }
            | StmtKind::Block(b) => returns_error(t, b, found),
            StmtKind::Declare { block: Some(b), .. } => returns_error(t, b, found),
            StmtKind::Switch { cases, .. } => {
                for (_, b) in cases {
                    returns_error(t, b, found);
                }
            }
            StmtKind::Try {
                body: b,
                catches,
                finally,
            } => {
                returns_error(t, b, found);
                for c in catches {
                    returns_error(t, &c.body, found);
                }
                if let Some(b) = finally {
                    returns_error(t, b, found);
                }
            }
            _ => {}
        }
    }
}

/// How a value meets a declared type.
pub enum Fit {
    /// Taken as it is.
    Kept,
    /// Taken converted.
    Takes(Value),
    /// Not taken: PHP throws, naming the value's kind.
    Refused,
    /// Taken with a deprecation or a warning PHP prints, or met where whp does not run: refused
    /// by name.
    Unrun(&'static str),
}

/// What the machine says of a value the kinds alone do not decide: an object against the type's
/// classes, `object` or `callable`, and a string or an array against `callable`.
pub enum Other {
    Yes,
    No,
    Unrun(&'static str),
}

/// What an object with `__toString` meets where a string is declared.
pub const TO_STRING: &str = "an object with __toString where a string is declared";

/// `v` as type `t` takes it, from code in strict mode where `strict`, a string it makes made in
/// block `home`, as [`decide`] decides it on `line`.
pub fn convert(
    b: &mut Blocks,
    t: &Declared,
    v: Value,
    (strict, home): (bool, Home),
    other: &dyn Fn(&Blocks, &Declared, Value) -> Other,
    line: u32,
) -> Fit {
    match decide(b, t, v, strict, other, line) {
        Decided::Kept => Fit::Kept,
        Decided::Takes(new) => Fit::Takes(new),
        Decided::Text(text) => Fit::Takes(Value::Str(b.adopt(home, text.bytes().to_vec()))),
        Decided::Refused => Fit::Refused,
        Decided::Unrun(what) => Fit::Unrun(what),
    }
}

/// How a value meets a declared type, decided before anything is made: as [`Fit`], with a
/// number's digits a string is to be made of apart.
pub enum Decided {
    Kept,
    Takes(Value),
    /// Taken as a string of these digits.
    Text(Text),
    Refused,
    Unrun(&'static str),
}

/// How `v` meets type `t`, from code in strict mode where `strict`. A value of a kind in the type
/// is kept. Strict mode takes nothing else but an int where the type has float and not int.
/// Otherwise a scalar is converted to the first of int, float, string and bool the type has that
/// takes it, except that a numeric string goes to int or float as it reads where the type has
/// both; what PHP deprecates or warns about on the way is noted on `line`. `other` decides
/// objects, and strings and arrays as callables.
pub fn decide(
    b: &Blocks,
    t: &Declared,
    v: Value,
    strict: bool,
    other: &dyn Fn(&Blocks, &Declared, Value) -> Other,
    line: u32,
) -> Decided {
    use Decided as Fit;
    if t.has(MIXED) {
        return Fit::Kept;
    }
    let kept = match v {
        Value::Null => t.has(NULL),
        Value::Bool(x) => t.has(BOOL) || t.has(if x { TRUE } else { FALSE }),
        Value::Int(_) => t.has(INT),
        Value::Float(_) => t.has(FLOAT),
        Value::Str(_) => t.has(STRING),
        Value::Array(_) => t.has(ARRAY),
        Value::Object(_) => t.has(OBJECT),
    };
    if kept {
        return Fit::Kept;
    }
    let asks = match v {
        Value::Str(_) | Value::Array(_) => t.has(CALLABLE),
        Value::Object(_) => true,
        _ => false,
    };
    if asks {
        match other(b, t, v) {
            Other::Yes => return Fit::Kept,
            Other::Unrun(what) => return Fit::Unrun(what),
            Other::No => {}
        }
    }
    if strict {
        return match v {
            Value::Int(i) if t.has(FLOAT) => Fit::Takes(Value::Float(i as f64)),
            _ => Fit::Refused,
        };
    }
    match v {
        Value::Object(o) if t.has(STRING) && stringable(b, o) => return Fit::Unrun(TO_STRING),
        Value::Int(_) | Value::Float(_) | Value::Str(_) | Value::Bool(_) => {}
        _ => return Fit::Refused,
    }
    let read = match v {
        Value::Str(s) => numeric(b.bytes(s)),
        _ => Numeric::No,
    };
    if matches!(v, Value::Str(_)) && t.has(INT) && t.has(FLOAT) {
        match read {
            Numeric::Int(i) => return Fit::Takes(Value::Int(i)),
            Numeric::Float(x) => return Fit::Takes(Value::Float(x)),
            _ => {}
        }
    }
    if t.has(INT) {
        // A float in the int range is taken truncated, with PHP's deprecation where it had a
        // fraction.
        let as_int = |x: f64, text: Option<&[u8]>| -> Option<Fit> {
            if !x.is_finite() || !INT_RANGE.contains(&x) {
                return None;
            }
            Some(Fit::Takes(Value::Int(match text {
                Some(s) => implicit_int_of_text(b, s, x, line),
                None => implicit_int(b, x, line),
            })))
        };
        let to_int = match v {
            Value::Bool(x) => Some(Fit::Takes(Value::Int(x as i64))),
            Value::Float(x) => as_int(x, None),
            Value::Str(s) => match read {
                Numeric::Int(i) => Some(Fit::Takes(Value::Int(i))),
                Numeric::Float(x) => as_int(x, Some(b.bytes(s))),
                _ => None,
            },
            _ => None,
        };
        if let Some(f) = to_int {
            return f;
        }
    }
    if t.has(FLOAT) {
        let to_float = match v {
            Value::Bool(x) => Some(x as i64 as f64),
            Value::Int(i) => Some(i as f64),
            Value::Str(_) => match read {
                Numeric::Int(i) => Some(i as f64),
                Numeric::Float(x) => Some(x),
                _ => None,
            },
            _ => None,
        };
        if let Some(x) = to_float {
            return Fit::Takes(Value::Float(x));
        }
    }
    if t.has(STRING) && !matches!(v, Value::Str(_)) {
        return match text_piece(b, v, line) {
            Ok(Piece::Str(s)) => Fit::Takes(Value::Str(s)),
            Ok(Piece::Text(text)) => Fit::Text(text),
            Err(_) => Fit::Unrun(TO_STRING),
        };
    }
    if t.has(BOOL) && !matches!(v, Value::Bool(_)) {
        return match truthy(b, v, line) {
            Ok(x) => Fit::Takes(Value::Bool(x)),
            Err(_) => Fit::Refused,
        };
    }
    Fit::Refused
}

/// A value's kind as PHP's messages name what was given: `true` and `false` by their value, an
/// object by its class.
pub fn given(b: &Blocks, v: Value) -> Vec<u8> {
    match v {
        Value::Null => b"null".to_vec(),
        Value::Bool(true) => b"true".to_vec(),
        Value::Bool(false) => b"false".to_vec(),
        Value::Int(_) => b"int".to_vec(),
        Value::Float(_) => b"float".to_vec(),
        Value::Str(_) => b"string".to_vec(),
        Value::Array(_) => b"array".to_vec(),
        Value::Object(o) => b.class_of(o).name.to_vec(),
    }
}
