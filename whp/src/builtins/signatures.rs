// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The parameters of the built-ins whp has, as `signatures.txt` holds them (generated off PHP
//! 8.5's reflection and the built-in census), and what PHP does with a built-in's arguments
//! before it runs: too few or too many is an `ArgumentCountError`, and each argument is taken
//! into its parameter's type in the mode of the calling code, through the type table, or thrown
//! for.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::Refusal;
use crate::block::Blocks;
use crate::types::{self, Decided, Declared, Other};
use crate::value::{Value, stringable};

/// How PHP checks a parameter, as the census reads it.
#[derive(Clone, PartialEq, Eq)]
enum Check {
    /// Anything is taken.
    Mixed,
    /// Taken into this type by the type table, in the call's mode.
    Table(Declared),
    /// Taken only where its kind is in this type, in either mode.
    Exact(Declared),
    /// The built-in's own check, with its own words.
    Own,
}

/// A built-in's parameter: its name, the type PHP's reflection gives it, and how PHP checks it.
struct Param {
    name: &'static str,
    reflected: Option<Declared>,
    check: Check,
    /// What it takes where a call passes it nothing but passes one after it by name.
    default: Left,
}

/// What a built-in's parameter takes where a call passes it nothing but passes a parameter after
/// it by name: its default, none where PHP's reflection knows none, or one whp does not hold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Left {
    Null,
    Bool(bool),
    Int(i64),
    Str(&'static [u8]),
    Unknown,
    Unheld,
}

/// A built-in's parameters, how many must be given, and whether the last takes any number.
struct Signature {
    required: usize,
    variadic: bool,
    params: Vec<Param>,
}

/// The table of `signatures.txt`: each built-in's signature, and the counts of arguments with
/// which a call of it leaves no frame in PHP's trace.
struct Table {
    signatures: HashMap<&'static [u8], Signature>,
    frameless: Vec<(&'static [u8], usize)>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    let mut t = Table {
        signatures: HashMap::new(),
        frameless: Vec::new(),
    };
    for line in include_str!("../signatures.txt").lines() {
        let f: Vec<&'static str> = line.split('\t').collect();
        match f[..] {
            ["f", name, required, variadic, _] => {
                t.signatures.insert(
                    name.as_bytes(),
                    Signature {
                        required: required.parse().expect("a count"),
                        variadic: variadic == "1",
                        params: Vec::new(),
                    },
                );
            }
            [
                "p",
                name,
                _,
                param,
                reflected,
                checked,
                form,
                optional,
                _,
                _,
                default,
            ] => {
                let typed = |s: &str| (s != "-").then(|| parse(s));
                let check = match form {
                    "mixed" => Check::Mixed,
                    "table" => Check::Table(parse(checked)),
                    "exact" => Check::Exact(parse(checked)),
                    _ => Check::Own,
                };
                let s = t
                    .signatures
                    .get_mut(name.as_bytes())
                    .expect("its function first");
                s.params.push(Param {
                    name: param,
                    reflected: typed(reflected),
                    check,
                    default: match optional {
                        "1" => default_of(default),
                        _ => Left::Unknown,
                    },
                });
            }
            ["x", name, argc] => {
                t.frameless
                    .push((name.as_bytes(), argc.parse().expect("a count")));
            }
            _ => {}
        }
    }
    t
});

/// A type as `signatures.txt` writes it, PHP's way: kinds and class names joined by `|`, `?T` for
/// T or null.
fn parse(text: &str) -> Declared {
    let mut d = Declared::default();
    let text = match text.strip_prefix('?') {
        Some(rest) => {
            d.kinds |= types::NULL;
            rest
        }
        None => text,
    };
    for name in text.split('|') {
        d.kinds |= match name {
            "int" => types::INT,
            "float" => types::FLOAT,
            "string" => types::STRING,
            "bool" => types::BOOL,
            "false" => types::FALSE,
            "true" => types::TRUE,
            "null" => types::NULL,
            "array" => types::ARRAY,
            "object" => types::OBJECT,
            "callable" => types::CALLABLE,
            "mixed" => types::MIXED,
            "void" => types::VOID,
            "never" => types::NEVER,
            class => {
                let shown: Box<[u8]> = class.as_bytes().into();
                let key = shown.to_ascii_lowercase().into_boxed_slice();
                d.classes.push((shown, key));
                0
            }
        };
    }
    d
}

fn signature(name: &[u8]) -> Option<&'static Signature> {
    TABLE.signatures.get(name)
}

/// The parameter of signature `s` that position `n` binds to: the last where it is variadic.
fn param(s: &Signature, n: usize) -> Option<&Param> {
    match s.params.get(n) {
        Some(p) => Some(p),
        None if s.variadic => s.params.last(),
        None => None,
    }
}

/// The parameters of the built-in of lowercased `name`, whose signature whp holds: each one's
/// name and whether it must be given, and whether the last takes any number.
pub fn params(name: &[u8]) -> Option<(Vec<(&'static str, bool)>, bool)> {
    let s = signature(name)?;
    let list = s
        .params
        .iter()
        .enumerate()
        .map(|(n, p)| (p.name, n < s.required))
        .collect();
    Some((list, s.variadic))
}

/// The name of a parameter of the built-in of lowercased `name`, at position `n`.
pub fn param_name(name: &[u8], n: usize) -> Option<&'static str> {
    param(signature(name)?, n).map(|p| p.name)
}

/// Where an argument passed by the name `param` goes in a call of the built-in of lowercased
/// `name`, whose signature whp holds: to the parameter of that name, a variadic one taking no
/// name; or none, with whether the built-in is variadic, which PHP says takes no unknown name.
pub fn named(name: &[u8], param: &[u8]) -> Option<Result<usize, bool>> {
    let s = signature(name)?;
    let last = s.params.len().wrapping_sub(1);
    Some(
        match s.params.iter().position(|p| p.name.as_bytes() == param) {
            Some(n) if !(s.variadic && n == last) => Ok(n),
            _ => Err(s.variadic),
        },
    )
}

/// What the parameter at position `n` of the built-in of lowercased `name` takes where a call
/// passes it nothing but passes a parameter after it by name.
pub fn left(name: &[u8], n: usize) -> Left {
    signature(name)
        .and_then(|s| s.params.get(n))
        .map_or(Left::Unheld, |p| p.default)
}

/// Whether the built-in of lowercased `name` must be given its parameter at position `n`.
pub fn required(name: &[u8], n: usize) -> bool {
    signature(name).is_some_and(|s| n < s.required)
}

/// A default as `signatures.txt` writes it: PHP's `var_export` of it, as a JSON string, or `-`
/// where reflection knows none.
fn default_of(text: &str) -> Left {
    let Some(inner) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) else {
        return Left::Unknown;
    };
    // The JSON string's escapes.
    let mut code = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            code.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => code.push('\n'),
            Some('r') => code.push('\r'),
            Some('t') => code.push('\t'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    Some(c) => code.push(c),
                    None => return Left::Unheld,
                }
            }
            Some(c @ ('"' | '\\' | '/')) => code.push(c),
            _ => return Left::Unheld,
        }
    }
    match code.as_str() {
        "NULL" => return Left::Null,
        "true" => return Left::Bool(true),
        "false" => return Left::Bool(false),
        _ => {}
    }
    if let Ok(n) = code.parse::<i64>() {
        return Left::Int(n);
    }
    // Strings: quoted pieces joined by ` . `, as `var_export` writes a NUL byte.
    let mut bytes = Vec::new();
    for piece in code.split(" . ") {
        if piece == "\"\\0\"" {
            bytes.push(0);
            continue;
        }
        let Some(body) = piece.strip_prefix('\'').and_then(|p| p.strip_suffix('\'')) else {
            return Left::Unheld;
        };
        let mut it = body.bytes();
        while let Some(b) = it.next() {
            match b {
                b'\\' => match it.next() {
                    Some(e @ (b'\\' | b'\'')) => bytes.push(e),
                    Some(e) => bytes.extend_from_slice(&[b'\\', e]),
                    None => bytes.push(b'\\'),
                },
                b => bytes.push(b),
            }
        }
    }
    Left::Str(Box::leak(bytes.into_boxed_slice()))
}

/// Whether PHP's trace shows the built-in's own call when it throws, called with `argc`
/// arguments: PHP runs a few calls as an instruction of its own, with no call in the trace.
pub fn framed(name: &[u8], argc: usize) -> bool {
    !TABLE.frameless.iter().any(|&(n, c)| n == name && c == argc)
        && !(argc == 1 && CASTS.contains(&name))
}

/// The built-ins PHP compiles, given one argument, as a cast, which its trace shows no call for
/// when the cast warns or throws (read off the oracle, each under a throwing error handler).
/// Their parameters take any value, so the census of what the built-ins throw finds none of
/// them.
const CASTS: [&[u8]; 5] = [b"boolval", b"doubleval", b"floatval", b"intval", b"strval"];

/// The built-ins PHP runs as a call made by an instruction of its own, by count of arguments:
/// the instruction reads each variable passed to it on the call's line, after the other
/// arguments, and a call that warned of one not set shows no frame of its own (read off the
/// oracle, each variable on a line after the call's).
const READS_ITS_VARIABLES: [(&[u8], usize); 26] = [
    (b"class_exists", 1),
    (b"class_exists", 2),
    (b"dechex", 1),
    (b"implode", 1),
    (b"implode", 2),
    (b"in_array", 2),
    (b"in_array", 3),
    (b"is_numeric", 1),
    (b"max", 2),
    (b"min", 2),
    (b"preg_match", 2),
    (b"preg_replace", 3),
    (b"property_exists", 2),
    (b"str_contains", 2),
    (b"str_replace", 3),
    (b"str_starts_with", 2),
    (b"strpos", 2),
    (b"strpos", 3),
    (b"strstr", 2),
    (b"strstr", 3),
    (b"strtr", 2),
    (b"strtr", 3),
    (b"substr", 2),
    (b"substr", 3),
    (b"trim", 1),
    (b"trim", 2),
];

/// Whether PHP makes a call of the built-in lowercased `name` with `argc` arguments an
/// instruction that reads the variables passed to it itself: none where it is no such call,
/// whether it answers alone where it is, on the line its last argument leaves, rather than
/// running as a call on the call's own line.
pub fn own_instruction(name: &[u8], argc: usize) -> Option<bool> {
    const ALONE: [&[u8]; 4] = [b"strval", b"intval", b"floatval", b"boolval"];
    if !framed(name, argc) || (argc == 1 && ALONE.contains(&name)) {
        return Some(true);
    }
    READS_ITS_VARIABLES
        .iter()
        .any(|&(n, c)| n == name && c == argc)
        .then_some(false)
}

/// What null passed to a scalar parameter of a built-in meets, outside strict types, where whp
/// does not hold the value PHP takes it as or the place its deprecation falls.
pub const NULL_SCALAR: &str = "null passed to a built-in's scalar parameter (PHP deprecates)";

/// The value null passed to a parameter of type `t`, scalar and not nullable, is taken as outside
/// strict types: none for a type with a kind beside int, float, string and bool, or more than int
/// and float of them.
fn null_taken(t: &Declared) -> Option<Value> {
    use types::{BOOL, FLOAT, INT, STRING};
    if t.names_classes() {
        return None;
    }
    Some(match t.kinds {
        INT => Value::Int(0),
        FLOAT => Value::Float(0.0),
        STRING => Value::Str(crate::value::Str::Page(b"")),
        BOOL => Value::Bool(false),
        k if k == INT | FLOAT => Value::Int(0),
        _ => return None,
    })
}

/// What `in_array`'s `$strict` of another kind than bool meets under strict types: PHP checks it
/// only where the array searched is not written in place.
pub const IN_ARRAY_STRICT: &str = "in_array()'s $strict of another type under strict types, which PHP checks only for an array not written in place";

/// What a number given to `defined()` meets under strict types: PHP answers false for one written
/// in place, by a shortcut of its own.
pub const DEFINED_STRICT: &str =
    "defined() given a number under strict types, which PHP answers by a shortcut of its own";

/// What a built-in's arguments meet before it runs.
pub enum Bound {
    /// Each is taken: those at these positions as these values, the rest as they are. Where
    /// `body`, the built-in itself meets the argument at its position, which PHP warns about,
    /// deprecates or reads its own way, and no argument after it is checked. `said` holds the
    /// deprecations PHP raises taking them, in order, each with its argument's position.
    Taken {
        converted: Vec<(usize, Decided)>,
        body: Option<usize>,
        said: Vec<(usize, Vec<u8>)>,
    },
    /// PHP throws, at the argument of this position (0 for their count).
    Throws(usize, Refusal),
    /// PHP throws for the argument of position `at`, which the built-in checks once it has taken
    /// the others: after the deprecations it raised taking them, `said` as in
    /// [`Bound::Taken`].
    ThrowsAfter {
        at: usize,
        thrown: Refusal,
        said: Vec<(usize, Vec<u8>)>,
    },
    /// PHP prints a warning or a deprecation for an argument, or answers by a shortcut of its
    /// own: refused by name.
    Speaks(Refusal),
}

/// What PHP does with `args` given to the built-in of lowercased `name` from code in strict mode
/// where `strict`, before it runs: their count checked, then each taken into its parameter's
/// type in order. `other` says whether an object is of a class a type names. None where whp
/// holds no signature of it. What PHP throws for after a deprecation it raised taking an earlier
/// argument is refused by name.
pub fn bind(
    b: &Blocks,
    name: &[u8],
    args: &[Value],
    strict: bool,
    other: &dyn Fn(&Blocks, &Declared, Value) -> Other,
    line: u32,
) -> Option<Bound> {
    let mut said = Vec::new();
    let bound = taking(b, name, args, strict, other, &mut said, line)?;
    Some(match bound {
        Bound::Taken {
            converted, body, ..
        } => Bound::Taken {
            converted,
            body,
            said,
        },
        Bound::Throws(..) if !said.is_empty() => Bound::Speaks(Refusal::at(NULL_SCALAR, line)),
        Bound::ThrowsAfter { at, thrown, .. } => Bound::ThrowsAfter { at, thrown, said },
        bound => bound,
    })
}

/// [`bind`]'s work, each deprecation PHP raises taking an argument written to `said`.
fn taking(
    b: &Blocks,
    name: &[u8],
    args: &[Value],
    strict: bool,
    other: &dyn Fn(&Blocks, &Declared, Value) -> Other,
    said: &mut Vec<(usize, Vec<u8>)>,
    line: u32,
) -> Option<Bound> {
    let s = signature(name)?;
    let shown = String::from_utf8_lossy(name);
    let given = args.len();
    let most = s.params.len();
    // `mt_rand` and `rand` take no bounds or both.
    if matches!(name, b"mt_rand" | b"rand") && (given == 1 || given > 2) {
        let m = format!("{shown}() expects exactly 2 arguments, {given} given");
        return Some(Bound::Throws(
            0,
            Refusal::throws(ARGUMENT_COUNT_ERROR, m, line),
        ));
    }
    if given < s.required || (!s.variadic && given > most) {
        let (how, n) = match (given < s.required, s.required == most && !s.variadic) {
            (_, true) => ("exactly", s.required),
            (true, false) => ("at least", s.required),
            (false, false) => ("at most", most),
        };
        let plural = if n == 1 { "" } else { "s" };
        let m = format!("{shown}() expects {how} {n} argument{plural}, {given} given");
        return Some(Bound::Throws(
            0,
            Refusal::throws(ARGUMENT_COUNT_ERROR, m, line),
        ));
    }
    if matches!(name, b"implode" | b"join") {
        // A null separator is deprecated, and taken as an empty string, before the array is.
        if let [Value::Null, arr] = *args
            && !strict
        {
            let m = format!(
                "{shown}(): Passing null to parameter #1 ($separator) of type array|string is deprecated"
            );
            said.push((0, m.into_bytes()));
            let thrown = |m: String| Bound::ThrowsAfter {
                at: 1,
                thrown: Refusal::throws(TYPE_ERROR, m, line),
                said: Vec::new(),
            };
            return Some(match arr {
                Value::Array(_) => Bound::Taken {
                    converted: vec![(0, Decided::Takes(Value::Str(crate::value::Str::Page(b""))))],
                    body: None,
                    said: Vec::new(),
                },
                Value::Null => thrown(format!(
                    "{shown}(): If argument #1 ($separator) is of type string, argument #2 ($array) must be of type array, null given"
                )),
                v => thrown(format!(
                    "{shown}(): Argument #2 ($array) must be of type ?array, {} given",
                    String::from_utf8_lossy(&types::given(b, v))
                )),
            });
        }
        return Some(match imploded(b, name, args, line) {
            Some((n, r)) => Bound::Throws(n, r),
            None => Bound::Taken {
                converted: Vec::new(),
                body: None,
                said: Vec::new(),
            },
        });
    }
    let mut converted = Vec::new();
    let mut last = None;
    for (n, &v) in args.iter().enumerate() {
        let p = param(s, n).expect("a parameter for each argument");
        if strict && name == b"defined" && matches!(v, Value::Int(_) | Value::Float(_)) {
            return Some(Bound::Speaks(Refusal::at(DEFINED_STRICT, line)));
        }
        if strict && name == b"in_array" && n == 2 && !matches!(v, Value::Bool(_)) {
            return Some(Bound::Speaks(Refusal::at(IN_ARRAY_STRICT, line)));
        }
        let at = n + 1;
        // PHP's errors name no variadic parameter.
        let named = match s.variadic && n + 1 >= most {
            true => String::new(),
            false => format!(" (${})", p.name),
        };
        let wrong = |t: &Declared| {
            let m = format!(
                "{shown}(): Argument #{at}{named} must be of type {}, {} given",
                String::from_utf8_lossy(&t.shown()),
                String::from_utf8_lossy(&types::given(b, v))
            );
            Bound::Throws(n, Refusal::throws(TYPE_ERROR, m, line))
        };
        let body = || {
            Some(Bound::Taken {
                converted: Vec::new(),
                body: Some(n),
                said: Vec::new(),
            })
        };
        // The first argument of these the built-in checks itself, once it has taken the rest.
        if n == 0
            && let Some(t) = checked_last(name)
        {
            if !matches!(
                types::decide(b, &parse(t), v, true, other, line),
                Decided::Kept
            ) {
                last = Some(wrong(&parse(t)));
            }
            continue;
        }
        let across = across(name, n, given);
        match across.as_ref().unwrap_or(&p.check) {
            Check::Mixed => {
                // One argument alone is the array whose greatest or least value is wanted.
                if matches!(name, b"max" | b"min") && given == 1 && !matches!(v, Value::Array(_)) {
                    return Some(wrong(&parse("array")));
                }
            }
            Check::Own => match own(b, name, p, n, v, line) {
                Own::Takes => {}
                Own::Body => return with(converted, body()),
                Own::Throws(r) => return Some(Bound::Throws(n, r)),
            },
            Check::Exact(t) => {
                if !matches!(types::decide(b, t, v, true, other, line), Decided::Kept) {
                    return Some(wrong(t));
                }
            }
            Check::Table(t) => {
                // A kind its reflected type takes and its check does not, the built-in reads.
                if across.is_none()
                    && p.reflected.as_ref().is_some_and(|r| {
                        !matches!(types::decide(b, r, v, true, other, line), Decided::Refused)
                    })
                    && matches!(types::decide(b, t, v, true, other, line), Decided::Refused)
                {
                    return with(converted, body());
                }
                let scalar = types::INT | types::FLOAT | types::STRING | types::BOOL;
                let null = matches!(v, Value::Null) && !t.has(types::NULL);
                if null && !strict && t.kinds & scalar != 0 {
                    // PHP's type and name in its words, where they are the parameter's own.
                    let own = across.is_none()
                        && !named.is_empty()
                        && p.reflected.as_ref().is_none_or(|r| r.kinds == t.kinds);
                    let Some(taken) = null_taken(t).filter(|_| own) else {
                        return Some(Bound::Speaks(Refusal::at(NULL_SCALAR, line)));
                    };
                    let m = format!(
                        "{shown}(): Passing null to parameter #{at}{named} of type {} is deprecated",
                        String::from_utf8_lossy(&t.shown())
                    );
                    said.push((n, m.into_bytes()));
                    converted.push((n, Decided::Takes(taken)));
                    continue;
                }
                match types::decide(b, t, v, strict, other, line) {
                    Decided::Kept => {}
                    Decided::Refused => return Some(wrong(t)),
                    Decided::Unrun(what) => return Some(Bound::Speaks(Refusal::at(what, line))),
                    d => converted.push((n, d)),
                }
            }
        }
    }
    if let Some(Bound::Throws(at, thrown)) = last {
        return Some(Bound::ThrowsAfter {
            at,
            thrown,
            said: Vec::new(),
        });
    }
    Some(Bound::Taken {
        converted,
        body: None,
        said: Vec::new(),
    })
}

/// The type of the first argument of the built-in of lowercased `name` where the built-in checks
/// that argument itself once it has taken the others, as PHP's errors name it.
fn checked_last(name: &[u8]) -> Option<&'static str> {
    match name {
        b"count" | b"sizeof" => Some("Countable|array"),
        b"method_exists" | b"property_exists" | b"class_implements" | b"class_parents"
        | b"class_uses" => Some("object|string"),
        _ => None,
    }
}

/// How PHP checks the parameter at position `n` of the built-in of lowercased `name`, given
/// `given` arguments, where the census does not read it off its cells: where that hangs on another
/// argument and the census, which fills the others one way, reads it as the built-in's own, or
/// never reaches it; or where the built-in's own check takes only a string in either mode, in the
/// type table's words. Checked by the type table as the type it takes there, or taken only as it
/// is, the built-in checking the rest. None for every other parameter.
fn across(name: &[u8], n: usize, given: usize) -> Option<Check> {
    let table = |t: &str| Some(Check::Table(parse(t)));
    match (name, n) {
        (b"str_replace" | b"str_ireplace", 1) => table("array|string"),
        // An array of replacements takes an array of patterns, which the built-in checks.
        (b"preg_replace" | b"preg_filter", 1) => table("array|string"),
        (b"hash_equals", 0 | 1) => Some(Check::Exact(parse("string"))),
        // `strtr($string, $replace_pairs)`, or `strtr($string, $from, $to)`.
        (b"strtr", 0) => table("string"),
        (b"strtr", 1) if given == 2 => Some(Check::Exact(parse("array"))),
        (b"strtr", 1 | 2) => table("string"),
        (b"substr_replace", 2) => table("array|int"),
        (b"substr_replace", 3) => table("array|int|null"),
        _ => None,
    }
}

/// `bound` with the conversions made before it, of the arguments ahead of the one the built-in
/// reads itself.
fn with(converted: Vec<(usize, Decided)>, bound: Option<Bound>) -> Option<Bound> {
    match bound {
        Some(Bound::Taken { body, said, .. }) => Some(Bound::Taken {
            converted,
            body,
            said,
        }),
        b => b,
    }
}

/// How a parameter the built-in checks its own way meets its argument.
enum Own {
    Takes,
    /// The built-in reads it: PHP warns, deprecates or looks the class up first.
    Body,
    Throws(Refusal),
}

/// The own checks of `array_key_exists`'s key (and `key_exists`'s) and of an object or a class's
/// name.
fn own(b: &Blocks, name: &[u8], p: &Param, n: usize, v: Value, line: u32) -> Own {
    use Value as V;
    let shown = String::from_utf8_lossy(name);
    match name {
        b"array_key_exists" => match v {
            V::Array(_) | V::Object(_) => {
                let m = format!(
                    "Cannot access offset of type {} on array",
                    String::from_utf8_lossy(&types::given(b, v))
                );
                Own::Throws(Refusal::throws(TYPE_ERROR, m, line))
            }
            V::Null | V::Float(_) => Own::Body,
            _ => Own::Takes,
        },
        // `array_key_exists`'s other name, a call of its own, whose error says so.
        b"key_exists" => match v {
            V::Array(_) | V::Object(_) => Own::Throws(Refusal::throws(
                TYPE_ERROR,
                "key_exists(): Argument #1 ($key) must be a valid array offset type",
                line,
            )),
            V::Null | V::Float(_) => Own::Body,
            _ => Own::Takes,
        },
        // `get_class_methods` and `get_parent_class`: an object, or a string naming a class.
        _ => match v {
            V::Object(_) => Own::Takes,
            V::Str(_) => Own::Body,
            _ => {
                let what = types::given(b, v);
                let m = format!(
                    "{shown}(): Argument #{} (${}) must be an object or a valid class name, {} given",
                    n + 1,
                    p.name,
                    String::from_utf8_lossy(&what)
                );
                Own::Throws(Refusal::throws(TYPE_ERROR, m, line))
            }
        },
    }
}

/// `implode`'s checks, and those of `join`, its other name: one argument must be the array; of
/// two, the separator is a string, or an array where the other is not one.
fn imploded(b: &Blocks, name: &[u8], args: &[Value], line: u32) -> Option<(usize, Refusal)> {
    let shown = String::from_utf8_lossy(name);
    let one = || {
        format!(
            "{shown}(): If argument #1 ($separator) is of type string, argument #2 ($array) must be of type array, null given"
        )
    };
    let thrown = |n: usize, m: String| Some((n, Refusal::throws(TYPE_ERROR, m, line)));
    let given = |v: Value| String::from_utf8_lossy(&types::given(b, v)).into_owned();
    match *args {
        [Value::Array(_)] => None,
        [_] => thrown(0, one()),
        [Value::Array(_), Value::Array(_)] => thrown(
            0,
            format!("{shown}(): Argument #1 ($separator) must be of type string, array given"),
        ),
        [Value::Array(_), _] => None,
        [sep, arr] => {
            match sep {
                Value::Null => return None,
                Value::Float(x) if x.is_nan() => return None,
                Value::Object(o) if stringable(b, o) => return None,
                Value::Object(_) => {
                    let m = format!(
                        "{shown}(): Argument #1 ($separator) must be of type string, {} given",
                        given(sep)
                    );
                    return thrown(0, m);
                }
                _ => {}
            }
            match arr {
                Value::Array(_) => None,
                Value::Null => thrown(1, one()),
                v => thrown(
                    1,
                    format!(
                        "{shown}(): Argument #2 ($array) must be of type ?array, {} given",
                        given(v)
                    ),
                ),
            }
        }
        _ => None,
    }
}

/// What PHP throws before the built-in of lowercased `name` runs, given `args` from code outside
/// strict types, and the position of the argument it throws at (0 for their count). None where
/// it throws nothing before the built-in reads an argument itself.
pub fn misfit(b: &Blocks, name: &[u8], args: &[Value], line: u32) -> Option<(usize, Refusal)> {
    let classes = |b: &Blocks, t: &Declared, v: Value| -> Other {
        match v {
            Value::Object(o) => {
                let c = b.class_of(o);
                let named =
                    |k: &[u8]| *c.key == *k || c.kin.interfaces.iter().any(|(i, _)| **i == *k);
                match t.classes.iter().any(|(_, k)| named(k)) {
                    true => Other::Yes,
                    false => Other::No,
                }
            }
            _ => Other::No,
        }
    };
    // Only asked here: the call itself raises what its arguments meet.
    let noted = b.noted_len();
    let bound = bind(b, name, args, false, &classes, line);
    b.unnote(noted);
    match bound? {
        Bound::Throws(n, r) => Some((n, r)),
        // Thrown once every argument is taken.
        Bound::ThrowsAfter { thrown, .. } => Some((args.len(), thrown)),
        _ => None,
    }
}

const ARGUMENT_COUNT_ERROR: &[u8] = b"ArgumentCountError";
const TYPE_ERROR: &[u8] = b"TypeError";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_read_as_reflection_writes_them() {
        assert_eq!(left(b"trim", 1), Left::Str(b" \n\r\t\x0b\0"));
        assert_eq!(left(b"explode", 2), Left::Int(i64::MAX));
        assert_eq!(left(b"number_format", 2), Left::Str(b"."));
        assert_eq!(left(b"htmlspecialchars", 2), Left::Null);
        assert_eq!(left(b"in_array", 2), Left::Bool(false));
        assert_eq!(left(b"array_keys", 1), Left::Unknown);
        assert_eq!(left(b"round", 2), Left::Unheld);
        assert_eq!(named(b"str_pad", b"pad_type"), Some(Ok(3)));
        assert_eq!(named(b"sprintf", b"values"), Some(Err(true)));
        assert_eq!(named(b"strlen", b"str"), Some(Err(false)));
    }
}
