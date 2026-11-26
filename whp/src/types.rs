// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! A declared type: the kinds of PHP's values and the classes it takes, how PHP's messages print
//! it, what PHP rejects as it reads one in a function's signature, and the table that converts a
//! value into one, in the mode of the code that hands the value over.

use crate::block::Blocks;
use crate::compile::{Konst, Lit, konst};
use crate::parse::{Expr, Param, Stmt, StmtKind, TypeDecl};
use crate::value::{INT_RANGE, Numeric, Piece, Text, Value, numeric, stringable, text_piece, truthy};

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

/// A declared type as a set: the kinds it takes, and the classes it names, each as written and
/// lowercased, in the order written. `iterable` is `Traversable` and `array`; `?T` is T and
/// null.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    pub kinds: u16,
    pub classes: Vec<ClassName>,
}

/// A class a type names: as written, and lowercased.
pub type ClassName = (Box<[u8]>, Box<[u8]>);

impl Declared {
    pub fn has(&self, k: u16) -> bool {
        self.kinds & k != 0
    }

    /// The type as PHP's messages print it, never as written: its classes as written, then
    /// `callable`, `object`, `array`, `string`, `int`, `float`, `bool`, `false`, `true`, and
    /// `null`, or `?T` where one member and null are all it holds.
    pub fn shown(&self) -> Vec<u8> {
        for (k, name) in [(MIXED, "mixed"), (VOID, "void"), (NEVER, "never")] {
            if self.has(k) {
                return name.as_bytes().to_vec();
            }
        }
        let mut parts: Vec<&[u8]> = self.classes.iter().map(|(shown, _)| &shown[..]).collect();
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
                parts.push(name.as_bytes());
            }
        }
        if self.has(NULL) {
            match parts.len() {
                0 => return b"null".to_vec(),
                1 => return [b"?", parts[0]].concat(),
                _ => parts.push(b"null"),
            }
        }
        parts.join(&b'|')
    }
}

/// What a type naming a class is refused as, until class types are built.
pub const CLASS_TYPES: &str = "class types";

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
const STATIC_PARAM: &str = "the static modifier on a parameter, a compile error PHP raises";
const DEFAULT_TYPE: &str =
    "a default its parameter's type does not take, a compile error PHP raises";
const DEFAULT_WORKED: &str = "a typed parameter's default worked out from literals";
const IMPLICIT_NULLABLE: &str = "a parameter implicitly nullable (PHP deprecates)";
const OPTIONAL_FIRST: &str = "an optional parameter before a required one (PHP deprecates)";
const VOID_VALUE: &str = "a void function returning a value, a compile error PHP raises";
const NEVER_RETURN: &str = "a never-returning function with a return, a compile error PHP raises";
const NO_VALUE: &str =
    "a return without a value from a function with a return type, a compile error PHP raises";

/// The set a type as written declares, a parameter's where `param`, or what PHP rejects in it
/// as it reads it, or whp does not run, and the line.
pub fn declared(t: &TypeDecl<'_>, param: bool) -> Result<Declared, (&'static str, u32)> {
    let at = |what: &'static str| Err((what, t.line));
    if let Some(what) = t.unrun {
        return at(what);
    }
    let mut set = Declared {
        kinds: 0,
        classes: Vec::new(),
    };
    let alone = t.names.len() == 1;
    let first = t.names.first().map(|n| n.text.to_ascii_lowercase());
    if param && first.as_deref() == Some(b"static") {
        return at(STATIC_PARAM);
    }
    for name in &t.names {
        if !name.plain {
            return at(CLASS_TYPES);
        }
        let k = match &name.text.to_ascii_lowercase()[..] {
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
                set.classes.push((b"Traversable"[..].into(), b"traversable"[..].into()));
                continue;
            }
            b"self" | b"static" | b"parent" => return at(OUTSIDE_CLASS),
            b"integer" | b"boolean" | b"double" | b"resource" => return at(WARNS_CLASS),
            _ => return at(CLASS_TYPES),
        };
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
    if param && set.has(VOID) {
        return at(VOID_PARAM);
    }
    if param && set.has(NEVER) {
        return at(NEVER_PARAM);
    }
    if t.nullable {
        set.kinds |= NULL;
    }
    Ok(set)
}

/// What PHP rejects as it compiles a function's signature, or deprecates there, or whp does not
/// run in it, and the line: each declared type, each default against its parameter's type, an
/// optional parameter before a required one, and each `return` of the body against the return
/// type, PHP reporting what it rejects in that type at the function's `line`. The first by its
/// line.
pub fn signature_error(
    params: &[Param<'_>],
    returns: Option<&TypeDecl<'_>>,
    body: &[Stmt<'_>],
    line: u32,
) -> Option<(&'static str, u32)> {
    let mut found: Vec<(&'static str, u32)> = Vec::new();
    for (n, p) in params.iter().enumerate() {
        let mut implicit = false;
        if let Some(t) = &p.ty {
            match declared(t, true) {
                Err(e) => found.push(e),
                Ok(set) => {
                    if let Some(d) = &p.default
                        && let Some(what) = default_error(&set, d, p.default_names)
                    {
                        implicit = what == IMPLICIT_NULLABLE;
                        found.push((what, p.line));
                    }
                }
            }
            if !implicit && p.default.is_some() && params[n + 1..].iter().any(|q| q.default.is_none())
            {
                found.push((OPTIONAL_FIRST, p.line));
            }
        }
    }
    if let Some(r) = returns {
        match declared(r, false) {
            Err((what, _)) => found.push((what, line)),
            Ok(set) => returns_error(&set, body, &mut found),
        }
    }
    found.into_iter().min_by_key(|&(_, line)| line)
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
            StmtKind::Return(x) => {
                if t.has(NEVER) {
                    found.push((NEVER_RETURN, s.line));
                } else if t.has(VOID) {
                    if x.is_some() {
                        found.push((VOID_VALUE, s.line));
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

/// What a float with a fraction meets, converted to an int.
pub const FRACTION: &str = "a float with a fraction passed to an int (PHP deprecates)";

/// What NAN meets, converted to a string or a bool.
pub const NAN_TEXT: &str = "NAN converted to text or bool (PHP warns)";

/// What an object with `__toString` meets where a string is declared.
pub const TO_STRING: &str = "an object with __toString where a string is declared";

/// `v` as type `t` takes it, from code in strict mode where `strict`, a string it makes made in
/// block `home`, as [`decide`] decides it.
pub fn convert(
    b: &mut Blocks,
    t: &Declared,
    v: Value,
    strict: bool,
    home: usize,
    other: &dyn Fn(&Blocks, &Declared, Value) -> Other,
) -> Fit {
    match decide(b, t, v, strict, other) {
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
/// both; what PHP deprecates or warns about on the way is refused by name. `other` decides
/// objects, and strings and arrays as callables.
pub fn decide(
    b: &Blocks,
    t: &Declared,
    v: Value,
    strict: bool,
    other: &dyn Fn(&Blocks, &Declared, Value) -> Other,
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
        let as_int = |x: f64| -> Option<Fit> {
            if !x.is_finite() || !INT_RANGE.contains(&x) {
                return None;
            }
            Some(match x.fract() == 0.0 {
                true => Fit::Takes(Value::Int(x as i64)),
                false => Fit::Unrun(FRACTION),
            })
        };
        let to_int = match v {
            Value::Bool(x) => Some(Fit::Takes(Value::Int(x as i64))),
            Value::Float(x) => as_int(x),
            Value::Str(_) => match read {
                Numeric::Int(i) => Some(Fit::Takes(Value::Int(i))),
                Numeric::Float(x) => as_int(x),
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
        if matches!(v, Value::Float(x) if x.is_nan()) {
            return Fit::Unrun(NAN_TEXT);
        }
        return match text_piece(b, v, 0) {
            Ok(Piece::Str(s)) => Fit::Takes(Value::Str(s)),
            Ok(Piece::Text(text)) => Fit::Text(text),
            Err(_) => Fit::Unrun(TO_STRING),
        };
    }
    if t.has(BOOL) && !matches!(v, Value::Bool(_)) {
        if matches!(v, Value::Float(x) if x.is_nan()) {
            return Fit::Unrun(NAN_TEXT);
        }
        return match truthy(b, v, 0) {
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
