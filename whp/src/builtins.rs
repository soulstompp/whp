// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! The functions PHP gives every page, as far as whp runs them. A call outside what a function
//! takes here is refused, never answered differently.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::LazyLock;

use crate::Refusal;
use crate::block::{At, Blocks, Move};
use crate::compile::Class;
use crate::parse::ClassKind;
use crate::number::Mode;
use crate::value::{
    ArrayRef, CellRef, Key, Num, Numeric, ObjRef, Piece, STRING_LIMIT, Slot, Str, Text, Value,
    compare, float_to_int, holds_itself, identical, loose_equal, numeric, past_int, text_piece,
    string_fits, to_float, to_int, to_key, truthy, type_name, whole,
};

mod signatures;

/// The classes of what PHP throws for the built-ins' arguments, by name.
const ARGUMENT_COUNT_ERROR: &[u8] = b"ArgumentCountError";
const TYPE_ERROR: &[u8] = b"TypeError";
const VALUE_ERROR: &[u8] = b"ValueError";

pub use signatures::{framed, misfit, param_name};

/// The functions PHP has, by lowercased name, as PHP 8.5.11 lists them (`functions.txt`).
static PHP_FUNCTIONS: LazyLock<HashSet<&'static [u8]>> = LazyLock::new(|| {
    include_str!("functions.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(str::as_bytes)
        .collect()
});

/// Whether PHP has a function by this lowercased name, which a page may not declare again.
pub fn php_has(name: &[u8]) -> bool {
    PHP_FUNCTIONS.contains(name)
}

/// The classes, interfaces and traits PHP has, by lowercased name, as PHP 8.5.11 lists them
/// (`classes.txt`).
static PHP_CLASSES: LazyLock<HashSet<&'static [u8]>> = LazyLock::new(|| {
    include_str!("classes.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(str::as_bytes)
        .collect()
});

/// Whether PHP has a class, an interface or a trait by this lowercased name, which a page may
/// not declare again.
pub fn php_has_class(name: &[u8]) -> bool {
    PHP_CLASSES.contains(name)
}

/// The constants PHP has, by name, as PHP 8.5.13 lists them (`constants.txt`).
static PHP_CONSTANTS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    include_str!("constants.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .collect()
});

/// The name of the constant PHP has by this name, if it has one.
pub fn php_constant(name: &[u8]) -> Option<&'static str> {
    let name = std::str::from_utf8(name).ok()?;
    PHP_CONSTANTS.get(name).copied()
}

/// A built-in: its blocks, its arguments, the bytes it writes to the page, and its line.
pub type Builtin = fn(&mut Blocks, &[Value], &mut Vec<u8>, u32) -> Result<Value, Refusal>;

/// The function PHP calls by this lowercased name, if whp runs it.
pub fn find(name: &[u8]) -> Option<Builtin> {
    Some(match name {
        b"count" => count,
        b"strlen" => strlen,
        b"implode" => implode,
        b"str_repeat" => str_repeat,
        b"htmlspecialchars" => htmlspecialchars,
        b"array_keys" => array_keys,
        b"in_array" => in_array,
        b"is_int" => is_int,
        b"is_string" => is_string,
        b"intdiv" => intdiv,
        b"var_dump" => var_dump,
        b"var_export" => var_export,
        b"print_r" => print_r,
        b"intval" => intval,
        b"strval" => strval,
        b"boolval" => boolval,
        b"is_float" => is_float,
        b"gettype" => gettype,
        b"get_debug_type" => get_debug_type,
        b"abs" => abs,
        b"floor" => floor,
        b"ceil" => ceil,
        b"round" => round,
        b"sqrt" => sqrt,
        b"fdiv" => fdiv,
        b"max" => max,
        b"min" => min,
        b"number_format" => number_format,
        b"sprintf" => sprintf,
        b"printf" => printf,
        b"floatval" => floatval,
        b"is_numeric" => is_numeric,
        b"fmod" => fmod,
        b"array_values" => array_values,
        b"array_key_exists" => array_key_exists,
        b"is_bool" => is_bool,
        b"is_finite" => is_finite,
        b"strcmp" => strcmp,
        b"substr" => substr,
        b"current" => current,
        b"pos" => pos,
        b"key" => key,
        b"str_pad" => str_pad,
        b"array_sum" => array_sum,
        b"trim" => trim,
        b"ltrim" => ltrim,
        b"rtrim" => rtrim,
        b"strtoupper" => strtoupper,
        b"strtolower" => strtolower,
        b"ucfirst" => ucfirst,
        b"lcfirst" => lcfirst,
        b"array_fill" => array_fill,
        b"str_contains" => str_contains,
        b"str_starts_with" => str_starts_with,
        b"str_ends_with" => str_ends_with,
        b"strpos" => strpos,
        b"pi" => pi,
        b"is_array" => is_array,
        b"explode" => explode,
        b"chr" => chr,
        b"ord" => ord,
        b"array_slice" => array_slice,
        b"array_reverse" => array_reverse,
        b"json_encode" => json_encode,
        b"json_last_error" => json_last_error,
        b"json_last_error_msg" => json_last_error_msg,
        b"is_object" => is_object,
        b"is_countable" => is_countable,
        b"is_iterable" => is_iterable,
        b"spl_object_id" => spl_object_id,
        b"spl_object_hash" => spl_object_hash,
        b"gc_status" => gc_status,
        b"gc_enable" => gc_enable,
        b"gc_disable" => gc_disable,
        b"gc_enabled" => gc_enabled,
        b"get_class" => get_class,
        b"array_search" => array_search,
        _ => return None,
    })
}

/// Which arguments of a built-in PHP takes as strings, so that an object with `__toString` is
/// written as its string before the built-in runs.
pub enum Texts {
    None,
    /// The arguments at these positions.
    Args(&'static [usize]),
    /// `implode`'s: its separator, then each element of what it joins.
    Joined,
    /// `sprintf`'s and `printf`'s: the format, then each argument it writes with `%s`.
    Format,
    /// `in_array`'s and `array_search`'s: each element compared with a string, until one is
    /// equal, where the comparison is not strict.
    Search,
}

/// Which arguments the built-in of lowercased `name` takes as strings.
pub fn text_params(name: &[u8]) -> Texts {
    Texts::Args(match name {
        b"strlen" | b"strval" | b"str_repeat" | b"htmlspecialchars" | b"strtoupper"
        | b"strtolower" | b"ucfirst" | b"lcfirst" | b"substr" | b"ord" => &[0],
        b"trim" | b"ltrim" | b"rtrim" | b"str_contains" | b"str_starts_with"
        | b"str_ends_with" | b"strpos" | b"explode" | b"strcmp" => &[0, 1],
        b"str_pad" => &[0, 2],
        b"implode" => return Texts::Joined,
        b"sprintf" | b"printf" => return Texts::Format,
        b"in_array" | b"array_search" => return Texts::Search,
        _ => return Texts::None,
    })
}

/// The conversion of each of a format's specifiers, in order, where each takes the next argument;
/// none where one names its argument by position or takes its width from one.
pub fn format_specs(f: &[u8]) -> Option<Vec<u8>> {
    let mut specs = Vec::new();
    let mut i = 0;
    while i < f.len() {
        if f[i] != b'%' {
            i += 1;
            continue;
        }
        i += 1;
        if f.get(i) == Some(&b'%') {
            i += 1;
            continue;
        }
        let digits = f[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 && f.get(i + digits) == Some(&b'$') {
            return None;
        }
        loop {
            match f.get(i) {
                Some(b'-' | b'+' | b' ' | b'0') => i += 1,
                Some(b'\'') => i += 2,
                _ => break,
            }
        }
        while f.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if f.get(i) == Some(&b'.') {
            i += 1;
            while f.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
        }
        match f.get(i) {
            Some(b'*') | None => return None,
            Some(&c) => specs.push(c),
        }
        i += 1;
    }
    Some(specs)
}

/// A built-in that takes its first argument by reference. Each is handed its arguments, the first
/// a null standing in for that variable.
#[derive(Clone, Copy)]
pub enum ByRef {
    /// It is handed the variable's cell, and writes through it.
    Cell(fn(&mut Blocks, CellRef, &[Value], u32) -> Result<Value, Refusal>),
    /// It is handed the array the variable holds, made writable in the cell's home first. One
    /// that `reorders` numbers its elements again.
    Array {
        run: fn(&mut Blocks, ArrayRef, &[Value], u32) -> Result<Value, Refusal>,
        reorders: bool,
    },
}

/// The function PHP calls by this lowercased name that takes a variable by reference, if whp
/// runs it.
pub fn find_by_ref(name: &[u8]) -> Option<ByRef> {
    Some(match name {
        b"settype" => ByRef::Cell(settype),
        b"array_push" => ByRef::Array {
            run: array_push,
            reorders: false,
        },
        b"array_pop" => ByRef::Array {
            run: array_pop,
            reorders: false,
        },
        b"array_shift" => ByRef::Array {
            run: array_shift,
            reorders: true,
        },
        b"array_unshift" => ByRef::Array {
            run: array_unshift,
            reorders: true,
        },
        b"sort" => ByRef::Array {
            run: sort,
            reorders: true,
        },
        b"rsort" => ByRef::Array {
            run: rsort,
            reorders: true,
        },
        b"asort" => ByRef::Array {
            run: asort,
            reorders: true,
        },
        b"arsort" => ByRef::Array {
            run: arsort,
            reorders: true,
        },
        b"ksort" => ByRef::Array {
            run: ksort,
            reorders: true,
        },
        b"krsort" => ByRef::Array {
            run: krsort,
            reorders: true,
        },
        b"next" => ByRef::Array {
            run: next,
            reorders: false,
        },
        b"prev" => ByRef::Array {
            run: prev,
            reorders: false,
        },
        b"reset" => ByRef::Array {
            run: reset,
            reorders: false,
        },
        b"end" => ByRef::Array {
            run: end,
            reorders: false,
        },
        _ => return None,
    })
}

/// Whether PHP has a function by this lowercased name that takes a variable by reference which
/// whp does not run yet.
pub fn by_reference(name: &[u8]) -> bool {
    matches!(
        name,
        b"usort"
            | b"uasort"
            | b"uksort"
            | b"natsort"
            | b"natcasesort"
            | b"shuffle"
            | b"array_multisort"
            | b"array_splice"
            | b"array_walk"
            | b"preg_match"
            | b"preg_match_all"
    )
}

/// Whether PHP has a function by this lowercased name that waits, which the request hands to
/// its host instead of running.
pub fn waits(name: &[u8]) -> bool {
    matches!(name, b"sleep" | b"usleep")
}

fn arity(args: &[Value], min: usize, max: usize, name: &str, line: u32) -> Result<(), Refusal> {
    if args.len() < min || args.len() > max {
        return Err(Refusal::at(
            format!("{name}() with {} arguments", args.len()),
            line,
        ));
    }
    Ok(())
}

/// A string parameter, as a page outside strict types passes one.
fn string_arg(b: &Blocks, v: Value, line: u32) -> Result<Cow<'_, [u8]>, Refusal> {
    match v {
        Value::Null => Err(Refusal::at("null passed where a string is wanted", line)),
        Value::Array(_) => Err(Refusal::at(
            "an array passed where a string is wanted",
            line,
        )),
        v => Ok(text(b, text_piece(b, v, line)?)),
    }
}

/// A piece's bytes.
fn text(b: &Blocks, p: Piece) -> Cow<'_, [u8]> {
    match p {
        Piece::Str(s) => Cow::Borrowed(b.bytes(s)),
        Piece::Text(t) => Cow::Owned(t.bytes().to_vec()),
    }
}

fn int_arg(b: &Blocks, v: Value, line: u32) -> Result<i64, Refusal> {
    match v {
        Value::Int(i) => Ok(i),
        Value::Bool(x) => Ok(x as i64),
        Value::Float(x) => whole(x, line),
        Value::Str(s) => match numeric(b.bytes(s)) {
            Numeric::Int(i) => Ok(i),
            Numeric::Float(x) => whole(x, line),
            _ => Err(Refusal::at("a string passed where an int is wanted", line)),
        },
        Value::Null => Err(Refusal::at("null passed where an int is wanted", line)),
        Value::Array(_) => Err(Refusal::at("an array passed where an int is wanted", line)),
        Value::Object(_) => Err(Refusal::at(
            "an object passed where an int is wanted, an error PHP throws",
            line,
        )),
    }
}

fn array_arg(v: Value, name: &str, line: u32) -> Result<ArrayRef, Refusal> {
    match v {
        Value::Array(a) => Ok(a),
        _ => Err(Refusal::at(
            format!("{name}() given something other than an array"),
            line,
        )),
    }
}

/// `count($a)`, and `count($a, COUNT_RECURSIVE)`, which counts the elements of the arrays inside
/// too.
fn count(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 2, "count", line)?;
    if let Value::Object(_) = args[0] {
        return Err(Refusal::at(
            "count() of an object, an error PHP throws",
            line,
        ));
    }
    let a = array_arg(args[0], "count", line)?;
    let recursive = match args.get(1) {
        None | Some(Value::Int(0)) => false,
        Some(Value::Int(1)) => true,
        Some(&v) => match int_arg(b, v, line)? {
            0 => false,
            1 => true,
            _ => {
                return Err(Refusal::throws(
                    VALUE_ERROR,
                    "count(): Argument #2 ($mode) must be either COUNT_NORMAL or COUNT_RECURSIVE",
                    line,
                ));
            }
        },
    };
    if !recursive {
        return Ok(Value::Int(b.len(a) as i64));
    }
    Ok(Value::Int(count_within(b, a, line)? as i64))
}

/// What `count($a, COUNT_RECURSIVE)` of arrays nested deeper than PHP counts meets: PHP throws
/// its error for running out of stack there.
const COUNT_TOO_DEEP: &str = "count() of arrays nested deeper than PHP can, an error PHP throws";

/// The most arrays inside one another `count($a, COUNT_RECURSIVE)` counted in every run, read off
/// the oracle (PHP 8.5.11, its default 8 MiB stack): 129,900 around an empty one.
const PHP_COUNTS_ARRAYS: usize = 129_900 + 1;

/// The elements of `a` and of every array inside it, the arrays on the path kept to find one
/// that holds itself. The arrays being counted are kept on a list of the walk's own, never on the
/// thread's stack.
fn count_within(b: &Blocks, a: ArrayRef, line: u32) -> Result<usize, Refusal> {
    let mut path = HashSet::new();
    enter(a, &mut path, "counted", line)?;
    let mut n = b.len(a);
    let mut walk = vec![(a, b.entries(a), 0)];
    while let Some((at, entries, next)) = walk.last_mut() {
        match entries.get(*next).copied() {
            Some((_, v)) => {
                *next += 1;
                if let Value::Array(inner) = v {
                    enter(inner, &mut path, "counted", line)?;
                    if walk.len() + 1 > PHP_COUNTS_ARRAYS {
                        return Err(Refusal::at(COUNT_TOO_DEEP, line));
                    }
                    n += b.len(inner);
                    walk.push((inner, b.entries(inner), 0));
                }
            }
            None => {
                path.remove(at);
                walk.pop();
            }
        }
    }
    Ok(n)
}

fn strlen(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "strlen", line)?;
    Ok(Value::Int(string_arg(b, args[0], line)?.len() as i64))
}

fn implode(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 2, "implode", line)?;
    let out = {
        let (sep, items) = match args {
            [a] => (Cow::Borrowed(&b""[..]), array_arg(*a, "implode", line)?),
            [s, a] => (string_arg(b, *s, line)?, array_arg(*a, "implode", line)?),
            _ => unreachable!(),
        };
        let mut out = Vec::new();
        for (n, (_, v)) in b.entries(items).into_iter().enumerate() {
            if n > 0 {
                out.extend_from_slice(&sep);
            }
            out.extend_from_slice(&text(b, text_piece(b, v, line)?));
            string_fits(out.len(), line)?;
        }
        out
    };
    Ok(Value::Str(b.adopt(b.depth(), out)))
}

fn str_repeat(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 2, "str_repeat", line)?;
    let out = {
        let s = string_arg(b, args[0], line)?;
        let n = int_arg(b, args[1], line)?;
        if n < 0 {
            return Err(Refusal::throws(
                VALUE_ERROR,
                "str_repeat(): Argument #2 ($times) must be greater than or equal to 0",
                line,
            ));
        }
        if s.is_empty() || n == 0 {
            return Ok(Value::Str(Str::Page(b"")));
        }
        let len = usize::try_from(n)
            .ok()
            .and_then(|n| s.len().checked_mul(n))
            .unwrap_or(usize::MAX);
        string_fits(len, line)?;
        let mut out = Vec::with_capacity(len);
        for _ in 0..n {
            out.extend_from_slice(&s);
        }
        out
    };
    Ok(Value::Str(b.adopt(b.depth(), out)))
}

/// How many bytes the character at the start of `s` takes, as PHP reads UTF-8, and whether they
/// are a character. Its lead byte says how many bytes it should have; it takes each byte that
/// follows from 0x80 up, to that many, and stops before a byte below 0x80.
fn utf8_at(s: &[u8]) -> (usize, bool) {
    let len = match s[0] {
        0x00..=0x7f => return (1, true),
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return (1, false),
    };
    let taken = 1 + s[1..]
        .iter()
        .take(len - 1)
        .take_while(|&&b| b >= 0x80)
        .count();
    if taken < len {
        return (taken, false);
    }
    (len, std::str::from_utf8(&s[..len]).is_ok())
}

/// `&`, `"`, `'`, `<` and `>` as entities, and each sequence of bytes that is not a character as
/// U+FFFD: PHP 8's default flags, with UTF-8 as the charset.
fn htmlspecialchars(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "htmlspecialchars", line)?;
    let out = {
        let s = string_arg(b, args[0], line)?;
        let mut out = Vec::with_capacity(s.len());
        let mut at = 0;
        while at < s.len() {
            let (n, character) = utf8_at(&s[at..]);
            match (character, s[at]) {
                (false, _) => out.extend_from_slice("\u{FFFD}".as_bytes()),
                (true, b'&') => out.extend_from_slice(b"&amp;"),
                (true, b'"') => out.extend_from_slice(b"&quot;"),
                (true, b'\'') => out.extend_from_slice(b"&#039;"),
                (true, b'<') => out.extend_from_slice(b"&lt;"),
                (true, b'>') => out.extend_from_slice(b"&gt;"),
                (true, _) => out.extend_from_slice(&s[at..at + n]),
            }
            string_fits(out.len(), line)?;
            at += n;
        }
        out
    };
    Ok(Value::Str(b.adopt(b.depth(), out)))
}

fn array_keys(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_keys", line)?;
    let a = array_arg(args[0], "array_keys", line)?;
    let keys = b.new_array(b.depth());
    for (k, _) in b.entries(a) {
        b.push(keys, k.value(), line)?;
    }
    Ok(Value::Array(keys))
}

/// `array_values($a)`: the values in order, numbered from 0; an element held by reference
/// elsewhere stays that reference, as a copy keeps it. A list PHP holds whole is handed back as
/// it is, its pointer with it; any other array gives a new one, its pointer on the first element.
/// A list PHP may hold either way is refused where its pointer has moved off the first element,
/// which the two answers tell apart.
fn array_values(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_values", line)?;
    let a = array_arg(args[0], "array_values", line)?;
    if b.packed(a) {
        b.share(Value::Array(a));
        return Ok(Value::Array(a));
    }
    let list = b
        .slots(a)
        .iter()
        .enumerate()
        .all(|(i, (k, _))| matches!(*k, Key::Int(j) if j == i as i64));
    if list && !b.pointer_at_first(a) {
        return Err(Refusal::at(
            "array_values() of a list PHP may hand back as it is, its pointer moved",
            line,
        ));
    }
    let n = b.len(a);
    let values = if n == 0 {
        b.new_array(b.depth())
    } else {
        let values = b.copy(b.depth(), a);
        b.reorder(values, &(0..n).collect::<Vec<_>>(), true);
        values
    };
    if list {
        b.held_as(values, a);
    }
    Ok(Value::Array(values))
}

// ---------------------------------------------------------------------------------------------
// The array's pointer

/// `current($a)`: the element the array's pointer is on, or false once it is off the array.
fn current(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    pointed(b, args, "current", line)
}

/// `pos($a)`, which is `current($a)`.
fn pos(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    pointed(b, args, "pos", line)
}

fn pointed(b: &mut Blocks, args: &[Value], name: &str, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, name, line)?;
    let a = array_arg(args[0], name, line)?;
    let on = b.current(a, line)?;
    Ok(element_or_false(b, on))
}

/// `key($a)`: the key of the element the array's pointer is on, or null once it is off the array.
fn key(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "key", line)?;
    let a = array_arg(args[0], "key", line)?;
    Ok(match b.current(a, line)? {
        Some((k, _)) => k.value(),
        None => Value::Null,
    })
}

/// `next($a)`: the pointer moved to the next element, giving it; false once off the array.
fn next(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    moved(b, a, args, Move::Next, "next", line)
}

/// `prev($a)`: the pointer moved to the element before, giving it; false once off the array.
fn prev(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    moved(b, a, args, Move::Prev, "prev", line)
}

/// `reset($a)`: the pointer put on the first element, giving it; false for an empty array.
fn reset(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    moved(b, a, args, Move::First, "reset", line)
}

/// `end($a)`: the pointer put on the last element, giving it; false for an empty array.
fn end(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    moved(b, a, args, Move::Last, "end", line)
}

fn moved(
    b: &mut Blocks,
    a: ArrayRef,
    args: &[Value],
    how: Move,
    name: &str,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, name, line)?;
    let on = b.step(a, how, line)?;
    Ok(element_or_false(b, on))
}

/// The value of the element the pointer is on, with one more holder, or false where it is off
/// the array.
fn element_or_false(b: &mut Blocks, on: Option<(Key, Value)>) -> Value {
    match on {
        Some((_, v)) => {
            b.share(v);
            v
        }
        None => Value::Bool(false),
    }
}

/// `array_key_exists($key, $a)`: whether the array holds the key, read as an index reads it. Null
/// and bool keys are refused, as PHP deprecates or throws for them.
fn array_key_exists(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 2, "array_key_exists", line)?;
    let a = array_arg(args[1], "array_key_exists", line)?;
    if let Value::Bool(_) | Value::Null = args[0] {
        return Err(Refusal::at(
            format!("array_key_exists() given {} as a key", type_name(args[0])),
            line,
        ));
    }
    let k = to_key(b, args[0], line)?;
    Ok(Value::Bool(b.get(a, k).is_some()))
}

/// `strcmp($a, $b)`: the two strings compared byte by byte. At the first byte that differs it
/// gives the first string's byte less the second's; where one string runs out first it gives -1
/// or 1, whatever the lengths, and 0 where they are the same.
fn strcmp(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 2, "strcmp", line)?;
    let x = string_arg(b, args[0], line)?.into_owned();
    let y = string_arg(b, args[1], line)?;
    if let Some((p, q)) = x.iter().zip(y.iter()).find(|(p, q)| p != q) {
        return Ok(Value::Int(*p as i64 - *q as i64));
    }
    Ok(Value::Int(match x.len().cmp(&y.len()) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }))
}

/// `substr($s, $offset, $length)`: the bytes from the offset, counted from the end where it is
/// negative, for the length, or to the end where it is missing or null, or up to that many bytes
/// before the end where it is negative.
fn substr(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 3, "substr", line)?;
    let s = string_arg(b, args[0], line)?.into_owned();
    let len = s.len() as i64;
    let offset = int_arg(b, args[1], line)?;
    let from = if offset < 0 {
        len.saturating_add(offset).max(0)
    } else {
        offset.min(len)
    };
    let to = match args.get(2) {
        None | Some(Value::Null) => len,
        Some(&v) => {
            let n = int_arg(b, v, line)?;
            if n < 0 {
                len.saturating_add(n).max(from)
            } else {
                from.saturating_add(n).min(len)
            }
        }
    };
    let out = s[from as usize..to.max(from) as usize].to_vec();
    Ok(Value::Str(b.adopt(b.depth(), out)))
}

fn in_array(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 3, "in_array", line)?;
    let a = array_arg(args[1], "in_array", line)?;
    let strict = match args.get(2) {
        None => false,
        Some(Value::Null) => return Err(Refusal::at("null passed where a bool is wanted", line)),
        Some(Value::Array(_)) => {
            return Err(Refusal::at("an array passed where a bool is wanted", line));
        }
        Some(v) => truthy(b, *v, line)?,
    };
    for (_, v) in b.entries(a) {
        let found = if strict {
            identical(b, args[0], v, line)?
        } else {
            loose_equal(b, args[0], v, line)?
        };
        if found {
            return Ok(Value::Bool(true));
        }
    }
    Ok(Value::Bool(false))
}

fn is_int(_: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_int", line)?;
    Ok(Value::Bool(matches!(args[0], Value::Int(_))))
}

fn is_string(_: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_string", line)?;
    Ok(Value::Bool(matches!(args[0], Value::Str(_))))
}

fn intdiv(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 2, "intdiv", line)?;
    let (x, y) = (int_arg(b, args[0], line)?, int_arg(b, args[1], line)?);
    if y == 0 {
        return Err(Refusal::throws(
            b"DivisionByZeroError",
            "Division by zero",
            line,
        ));
    }
    x.checked_div(y).map(Value::Int).ok_or_else(|| {
        Refusal::throws(
            b"ArithmeticError",
            "Division of PHP_INT_MIN by -1 is not an integer",
            line,
        )
    })
}

// ---------------------------------------------------------------------------------------------
// The functions that write a value out

fn spaces(out: &mut Vec<u8>, n: usize) {
    out.extend(std::iter::repeat_n(b' ', n));
}

fn key_text(b: &Blocks, k: Key, out: &mut Vec<u8>) {
    match k {
        Key::Int(i) => out.extend_from_slice(Text::of_int(i).bytes()),
        Key::Str(s) => out.extend_from_slice(b.bytes(s)),
    }
}

/// An object's property, by the name its walk gives it: the name without its mark, and the mark,
/// none for a public property, `*` for a protected one, and its class for a private one.
fn unmarked(name: &[u8]) -> (&[u8], Option<&[u8]>) {
    if name.first() == Some(&0)
        && let Some(end) = name[1..].iter().position(|&c| c == 0)
    {
        return (&name[end + 2..], Some(&name[1..end + 1]));
    }
    (name, None)
}

/// A property's key as `var_dump` (`"b":protected`, `"c":"D":private`) or, where `quoted` is
/// false, `print_r` (`b:protected`, `c:D:private`) writes it.
fn prop_label(b: &Blocks, k: Key, quoted: bool, out: &mut Vec<u8>) {
    let Key::Str(s) = k else {
        key_text(b, k, out);
        return;
    };
    let q: &[u8] = if quoted { b"\"" } else { b"" };
    let (name, mark) = unmarked(b.bytes(s));
    out.extend_from_slice(q);
    out.extend_from_slice(name);
    out.extend_from_slice(q);
    match mark {
        None => {}
        Some(b"*") => out.extend_from_slice(b":protected"),
        Some(class) => {
            out.push(b':');
            out.extend_from_slice(q);
            out.extend_from_slice(class);
            out.extend_from_slice(q);
            out.extend_from_slice(b":private");
        }
    }
}

/// The array `a`, entered by a walk that keeps the arrays on its path: one already on it holds
/// itself, which the walk refuses as `what`.
fn enter(a: ArrayRef, path: &mut HashSet<ArrayRef>, what: &str, line: u32) -> Result<(), Refusal> {
    if !path.insert(a) {
        return Err(holds_itself(what, line));
    }
    Ok(())
}

/// The arrays and objects a printer's walk is inside: an array met again holds itself, which is
/// refused; an object met again is written as `*RECURSION*`.
#[derive(Default)]
struct Inside {
    arrays: HashSet<ArrayRef>,
    objects: HashSet<ObjRef>,
}

impl Inside {
    /// Leaves what a printer's walk was inside.
    fn leave(&mut self, of: Of) {
        match of {
            Of::Array(a) => self.arrays.remove(&a),
            Of::Object(o) => self.objects.remove(&o),
        };
    }
}

/// An array or an object a printer's walk is inside.
#[derive(Clone, Copy)]
enum Of {
    Array(ArrayRef),
    Object(ObjRef),
}

/// An array or an object a printer is writing, entry by entry: its entries, the next to write,
/// and the indentation of its lines.
struct Writing<E> {
    of: Of,
    entries: Vec<(Key, E)>,
    next: usize,
    pad: usize,
}

impl<E: Copy> Writing<E> {
    /// The next entry to write, if any is left.
    fn take(&mut self) -> Option<(Key, E)> {
        let e = self.entries.get(self.next).copied();
        self.next += 1;
        e
    }
}

/// What `var_dump` of a value nested deeper than PHP prints meets: past that depth PHP writes a
/// message in place of what lies inside, at a depth that moves from run to run.
const DUMP_TOO_DEEP: &str = "var_dump() of values nested deeper than PHP prints whole";

/// The most arrays and objects inside one another `var_dump` writes whole in every run, read off
/// the oracle (PHP 8.5.11, its default 8 MiB stack): a chain of 51,950 objects each holding the
/// next.
const PHP_DUMPS: usize = 51_950;

/// What `print_r` and `var_export` of a value whose text grows past what PHP can hold meet: PHP
/// stops with its fatal error for running past `memory_limit`.
const PRINT_R_TOO_LONG: &str = "print_r() of a value whose text runs past PHP's memory_limit";
const EXPORT_TOO_LONG: &str = "var_export() of a value whose text runs past PHP's memory_limit";

/// The longest text `print_r` or `var_export` builds before it is refused: a quarter of PHP's
/// `memory_limit`. PHP builds the whole text in its memory, and where it fails depends on what
/// else the page holds as well as on the text's length; this is below every failure read off
/// the oracle.
const TEXT_LIMIT: usize = STRING_LIMIT / 4;

/// Whether writing `v` as `var_dump` writes it enters more than `limit` arrays and objects inside
/// one another. An object met again inside itself is not entered, and an array met again inside
/// itself is not entered again.
fn nested_past(b: &Blocks, v: Value, limit: usize) -> bool {
    let mut inside = Inside::default();
    let mut walk: Vec<Writing<Value>> = Vec::new();
    let mut next = Some(v);
    loop {
        if let Some(v) = next.take() {
            let entered = match v {
                Value::Array(a) if inside.arrays.insert(a) => Some(Writing {
                    of: Of::Array(a),
                    entries: b.entries(a),
                    next: 0,
                    pad: 0,
                }),
                Value::Object(o) if inside.objects.insert(o) => Some(Writing {
                    of: Of::Object(o),
                    entries: b
                        .object_props(o)
                        .into_iter()
                        .map(|(k, s)| (k, b.deref(s)))
                        .collect(),
                    next: 0,
                    pad: 0,
                }),
                _ => None,
            };
            if let Some(w) = entered {
                walk.push(w);
                if walk.len() > limit {
                    return true;
                }
            }
        }
        let Some(top) = walk.last_mut() else {
            return false;
        };
        match top.take() {
            Some((_, e)) => next = Some(e),
            None => {
                let done = walk.pop().expect("a walk");
                inside.leave(done.of);
            }
        }
    }
}

/// What a printer meets inside the value it prints: an object whose `__debugInfo` PHP calls as
/// it prints, which whp calls only for the value it is given.
const DEBUG_INSIDE: &str =
    "an object with __debugInfo inside what var_dump or print_r prints";

/// The properties a printer shows of object `o`: those `__debugInfo` gave, `debug`, where it
/// has one.
fn shown_props(
    b: &Blocks,
    o: ObjRef,
    debug: Option<ArrayRef>,
    line: u32,
) -> Result<Option<ArrayRef>, Refusal> {
    match debug {
        Some(d) => Ok(Some(d)),
        None if b.debugs(o) => Err(Refusal::at(DEBUG_INSIDE, line)),
        None => Ok(None),
    }
}

/// A value as `var_dump` writes it, an object shown by what its `__debugInfo` gave, `debug`,
/// where it has one. An element or a property held by reference from more than one place is
/// marked `&`. The arrays and objects being written are kept on a list of the walk's own, never
/// on the thread's stack.
pub(crate) fn dump(
    b: &Blocks,
    v: Value,
    debug: Option<ArrayRef>,
    out: &mut Vec<u8>,
    line: u32,
) -> Result<(), Refusal> {
    if nested_past(b, v, PHP_DUMPS) {
        return Err(Refusal::at(DUMP_TOO_DEEP, line));
    }
    let mut inside = Inside::default();
    let mut walk: Vec<Writing<Result<Slot, &'static [u8]>>> = Vec::new();
    dump_one(b, v, debug, 0, out, &mut inside, &mut walk, line)?;
    while let Some(top) = walk.last_mut() {
        match top.take() {
            Some((k, s)) => {
                let pad = top.pad;
                spaces(out, pad + 2);
                out.push(b'[');
                match (top.of, k) {
                    (Of::Object(_), Key::Str(_)) => prop_label(b, k, true, out),
                    (_, Key::Str(_)) => {
                        out.push(b'"');
                        key_text(b, k, out);
                        out.push(b'"');
                    }
                    _ => key_text(b, k, out),
                }
                out.extend_from_slice(b"]=>\n");
                spaces(out, pad + 2);
                // A typed property not yet written shows its type.
                let s = match s {
                    Ok(s) => s,
                    Err(shown) => {
                        out.extend_from_slice(b"uninitialized(");
                        out.extend_from_slice(shown);
                        out.extend_from_slice(b")\n");
                        continue;
                    }
                };
                if let Slot::Ref(c) = s
                    && b.holders(c) > 1
                {
                    out.push(b'&');
                }
                dump_one(b, b.deref(s), None, pad + 2, out, &mut inside, &mut walk, line)?;
            }
            None => {
                let done = walk.pop().expect("a walk");
                spaces(out, done.pad);
                out.extend_from_slice(b"}\n");
                inside.leave(done.of);
            }
        }
    }
    Ok(())
}

/// Writes `v` as `var_dump` writes it, its later lines indented by `pad`: all of it, or, for an
/// array or an object, its first line, with the array or object put on `walk` to write what it
/// holds and its closing brace. An object is shown by what its `__debugInfo` gave, `debug`,
/// where it has one.
#[allow(clippy::too_many_arguments)]
fn dump_one(
    b: &Blocks,
    v: Value,
    debug: Option<ArrayRef>,
    pad: usize,
    out: &mut Vec<u8>,
    inside: &mut Inside,
    walk: &mut Vec<Writing<Result<Slot, &'static [u8]>>>,
    line: u32,
) -> Result<(), Refusal> {
    match v {
        Value::Null => out.extend_from_slice(b"NULL\n"),
        Value::Bool(x) => out.extend_from_slice(if x { b"bool(true)\n" } else { b"bool(false)\n" }),
        Value::Int(i) => {
            out.extend_from_slice(b"int(");
            out.extend_from_slice(Text::of_int(i).bytes());
            out.extend_from_slice(b")\n");
        }
        Value::Float(x) => {
            out.extend_from_slice(b"float(");
            crate::print::shortest(x, out);
            out.extend_from_slice(b")\n");
        }
        Value::Str(s) => {
            let s = b.bytes(s);
            out.extend_from_slice(b"string(");
            out.extend_from_slice(Text::of_int(s.len() as i64).bytes());
            out.extend_from_slice(b") \"");
            out.extend_from_slice(s);
            out.extend_from_slice(b"\"\n");
        }
        Value::Array(a) => {
            enter(a, &mut inside.arrays, "printed", line)?;
            out.extend_from_slice(b"array(");
            out.extend_from_slice(Text::of_int(b.len(a) as i64).bytes());
            out.extend_from_slice(b") {\n");
            walk.push(Writing {
                of: Of::Array(a),
                entries: b.slots(a).into_iter().map(|(k, s)| (k, Ok(s))).collect(),
                next: 0,
                pad,
            });
        }
        Value::Object(o) if is_enum(b, o) => {
            out.extend_from_slice(b"enum(");
            out.extend_from_slice(&b.class_of(o).name);
            out.extend_from_slice(b"::");
            out.extend_from_slice(case_name(b, o));
            out.extend_from_slice(b")\n");
        }
        Value::Object(o) => {
            if inside.objects.contains(&o) {
                out.extend_from_slice(b"*RECURSION*\n");
                return Ok(());
            }
            let shown = shown_props(b, o, debug, line)?;
            inside.objects.insert(o);
            out.extend_from_slice(b"object(");
            out.extend_from_slice(&b.class_of(o).name);
            out.extend_from_slice(b")#");
            out.extend_from_slice(Text::of_int(b.shown_id(o, line)?).bytes());
            out.extend_from_slice(b" (");
            let len = shown.map_or_else(|| b.object_len(o), |d| b.len(d));
            out.extend_from_slice(Text::of_int(len as i64).bytes());
            out.extend_from_slice(b") {\n");
            let entries = match shown {
                Some(d) => b.slots(d).into_iter().map(|(k, s)| (k, Ok(s))).collect(),
                None => b.dumped_props(o),
            };
            walk.push(Writing {
                of: Of::Object(o),
                entries,
                next: 0,
                pad,
            });
        }
    }
    Ok(())
}

/// Whether an object is an enum's case.
pub(crate) fn is_enum(b: &Blocks, o: ObjRef) -> bool {
    b.class_of(o).kin.kind == crate::parse::ClassKind::Enum
}

/// The name of an enum's case.
pub(crate) fn case_name(b: &Blocks, o: ObjRef) -> &[u8] {
    match b.object_props(o).first() {
        Some(&(_, Slot::Val(Value::Str(s)))) => b.bytes(s),
        _ => b"",
    }
}

/// A string in single quotes, as `var_export` writes it. A NUL byte is written as `"\0"` between
/// the quoted pieces around it, joined by ` . `.
fn quoted(s: &[u8], out: &mut Vec<u8>) {
    for (n, piece) in s.split(|&c| c == 0).enumerate() {
        if n > 0 {
            out.extend_from_slice(b" . \"\\0\" . ");
        }
        out.push(b'\'');
        for &c in piece {
            if c == b'\'' || c == b'\\' {
                out.push(b'\\');
            }
            out.push(c);
        }
        out.push(b'\'');
    }
}

/// A value as `var_export` writes it. An object is written as a call of its class's
/// `__set_state` with an array of its properties, a `stdClass` as that array cast to an object.
/// An object met again inside itself is refused, as PHP warns there. A text that grows past
/// [`TEXT_LIMIT`] is refused. The arrays and objects being written are kept on a list of the
/// walk's own, never on the thread's stack.
fn export(b: &Blocks, v: Value, out: &mut Vec<u8>, line: u32) -> Result<(), Refusal> {
    let mut inside = Inside::default();
    let mut walk: Vec<Writing<Value>> = Vec::new();
    export_one(b, v, 0, out, &mut inside, &mut walk, line)?;
    while let Some(top) = walk.last_mut() {
        if out.len() > TEXT_LIMIT {
            return Err(Refusal::at(EXPORT_TOO_LONG, line));
        }
        match top.take() {
            Some((k, e)) => {
                let pad = top.pad;
                match top.of {
                    Of::Object(_) => {
                        spaces(out, pad + 3);
                        let mut name = Vec::new();
                        key_text(b, k, &mut name);
                        quoted(unmarked(&name).0, out);
                    }
                    Of::Array(_) => {
                        spaces(out, pad + 2);
                        match k {
                            Key::Int(i) => out.extend_from_slice(Text::of_int(i).bytes()),
                            Key::Str(s) => quoted(b.bytes(s), out),
                        }
                    }
                }
                out.extend_from_slice(b" => ");
                // An array or an object written as an element or a property starts on a line
                // of its own.
                if matches!(e, Value::Array(_) | Value::Object(_)) {
                    out.push(b'\n');
                    spaces(out, pad + 2);
                }
                if !export_one(b, e, pad + 2, out, &mut inside, &mut walk, line)? {
                    out.extend_from_slice(b",\n");
                }
            }
            None => {
                let done = walk.pop().expect("a walk");
                spaces(out, done.pad);
                match done.of {
                    Of::Object(o) if *b.class_of(o).key != *b"stdclass" => {
                        out.extend_from_slice(b"))")
                    }
                    _ => out.push(b')'),
                }
                inside.leave(done.of);
                if !walk.is_empty() {
                    out.extend_from_slice(b",\n");
                }
            }
        }
    }
    if out.len() > TEXT_LIMIT {
        return Err(Refusal::at(EXPORT_TOO_LONG, line));
    }
    Ok(())
}

/// Writes `v` as `var_export` writes it, its later lines indented by `pad`: all of it, or, for
/// an array or an object, its first line, with the array or object put on `walk` to write what
/// it holds and its closing parenthesis. Gives back whether it put one there.
fn export_one(
    b: &Blocks,
    v: Value,
    pad: usize,
    out: &mut Vec<u8>,
    inside: &mut Inside,
    walk: &mut Vec<Writing<Value>>,
    line: u32,
) -> Result<bool, Refusal> {
    match v {
        Value::Null => out.extend_from_slice(b"NULL"),
        Value::Bool(x) => out.extend_from_slice(if x { b"true" } else { b"false" }),
        // The least integer is written as an expression that reads back as an integer; a key
        // keeps its plain digits.
        Value::Int(i64::MIN) => out.extend_from_slice(b"-9223372036854775807-1"),
        Value::Int(i) => out.extend_from_slice(Text::of_int(i).bytes()),
        Value::Float(x) => crate::print::export(x, out),
        Value::Str(s) => quoted(b.bytes(s), out),
        Value::Object(o) if is_enum(b, o) => {
            out.push(b'\\');
            out.extend_from_slice(&b.class_of(o).name);
            out.extend_from_slice(b"::");
            out.extend_from_slice(case_name(b, o));
        }
        Value::Object(o) => {
            if inside.objects.contains(&o) {
                return Err(Refusal::at(
                    "var_export() of an object that holds itself, a warning PHP prints",
                    line,
                ));
            }
            inside.objects.insert(o);
            let class = b.class_of(o);
            if *class.key == *b"stdclass" {
                out.extend_from_slice(b"(object) array(\n");
            } else {
                out.push(b'\\');
                out.extend_from_slice(&class.name);
                out.extend_from_slice(b"::__set_state(array(\n");
            }
            walk.push(Writing {
                of: Of::Object(o),
                entries: b
                    .object_props(o)
                    .into_iter()
                    .map(|(k, s)| (k, b.deref(s)))
                    .collect(),
                next: 0,
                pad,
            });
            return Ok(true);
        }
        Value::Array(a) => {
            enter(a, &mut inside.arrays, "printed", line)?;
            out.extend_from_slice(b"array (\n");
            walk.push(Writing {
                of: Of::Array(a),
                entries: b.entries(a),
                next: 0,
                pad,
            });
            return Ok(true);
        }
    }
    Ok(false)
}

/// A value as `print_r` writes it. A text that grows past [`TEXT_LIMIT`] is refused. The arrays
/// and objects being written are kept on a list of the walk's own, never on the thread's stack.
fn print_r_text(
    b: &Blocks,
    v: Value,
    debug: Option<ArrayRef>,
    out: &mut Vec<u8>,
    line: u32,
) -> Result<(), Refusal> {
    let mut inside = Inside::default();
    let mut walk: Vec<Writing<Value>> = Vec::new();
    print_r_one(b, v, debug, 0, out, &mut inside, &mut walk, line)?;
    while let Some(top) = walk.last_mut() {
        if out.len() > TEXT_LIMIT {
            return Err(Refusal::at(PRINT_R_TOO_LONG, line));
        }
        match top.take() {
            Some((k, e)) => {
                let pad = top.pad;
                spaces(out, pad + 4);
                out.push(b'[');
                match top.of {
                    Of::Object(_) => prop_label(b, k, false, out),
                    Of::Array(_) => key_text(b, k, out),
                }
                out.extend_from_slice(b"] => ");
                if !print_r_one(b, e, None, pad + 8, out, &mut inside, &mut walk, line)? {
                    out.push(b'\n');
                }
            }
            None => {
                let done = walk.pop().expect("a walk");
                spaces(out, done.pad);
                out.extend_from_slice(b")\n");
                inside.leave(done.of);
                if !walk.is_empty() {
                    out.push(b'\n');
                }
            }
        }
    }
    if out.len() > TEXT_LIMIT {
        return Err(Refusal::at(PRINT_R_TOO_LONG, line));
    }
    Ok(())
}

/// Writes `v` as `print_r` writes it, an array's lines indented by `pad`: all of it, or, for an
/// array or an object, its opening lines, with the array or object put on `walk` to write what
/// it holds and its closing line; an object shown by what its `__debugInfo` gave, `debug`, where
/// it has one. Gives back whether it put one there.
#[allow(clippy::too_many_arguments)]
fn print_r_one(
    b: &Blocks,
    v: Value,
    debug: Option<ArrayRef>,
    pad: usize,
    out: &mut Vec<u8>,
    inside: &mut Inside,
    walk: &mut Vec<Writing<Value>>,
    line: u32,
) -> Result<bool, Refusal> {
    let (of, entries) = match v {
        Value::Array(a) => {
            enter(a, &mut inside.arrays, "printed", line)?;
            out.extend_from_slice(b"Array\n");
            (Of::Array(a), b.entries(a))
        }
        Value::Object(o) => {
            out.extend_from_slice(&b.class_of(o).name);
            match b.class_of(o).kin.backing {
                _ if !is_enum(b, o) => out.extend_from_slice(b" Object\n"),
                None => out.extend_from_slice(b" Enum\n"),
                Some(crate::compile::Backing::Int) => out.extend_from_slice(b" Enum:int\n"),
                Some(crate::compile::Backing::Str) => out.extend_from_slice(b" Enum:string\n"),
            }
            if inside.objects.contains(&o) {
                out.extend_from_slice(b" *RECURSION*");
                return Ok(false);
            }
            let shown = shown_props(b, o, debug, line)?;
            inside.objects.insert(o);
            let entries = match shown {
                Some(d) => b.entries(d),
                None => b
                    .object_props(o)
                    .into_iter()
                    .map(|(k, s)| (k, b.deref(s)))
                    .collect(),
            };
            (Of::Object(o), entries)
        }
        v => {
            out.extend_from_slice(&text(b, text_piece(b, v, line)?));
            return Ok(false);
        }
    };
    spaces(out, pad);
    out.extend_from_slice(b"(\n");
    walk.push(Writing {
        of,
        entries,
        next: 0,
        pad,
    });
    Ok(true)
}

/// Whether a function that can give its text back was asked to.
fn returns_text(b: &Blocks, args: &[Value], line: u32) -> Result<bool, Refusal> {
    match args.get(1) {
        None => Ok(false),
        Some(v) => truthy(b, *v, line),
    }
}

fn var_dump(
    b: &mut Blocks,
    args: &[Value],
    out: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    if args.is_empty() {
        return Err(Refusal::at("var_dump() with 0 arguments", line));
    }
    for v in args {
        dump(b, *v, None, out, line)?;
    }
    Ok(Value::Null)
}

fn var_export(
    b: &mut Blocks,
    args: &[Value],
    out: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 2, "var_export", line)?;
    let mut text = Vec::new();
    export(b, args[0], &mut text, line)?;
    if returns_text(b, args, line)? {
        return Ok(Value::Str(b.adopt(b.depth(), text)));
    }
    out.extend_from_slice(&text);
    Ok(Value::Null)
}

fn print_r(b: &mut Blocks, args: &[Value], out: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 2, "print_r", line)?;
    let mut text = Vec::new();
    print_r_text(b, args[0], b.debug_of(0), &mut text, line)?;
    if returns_text(b, args, line)? {
        return Ok(Value::Str(b.adopt(b.depth(), text)));
    }
    out.extend_from_slice(&text);
    Ok(Value::Bool(true))
}

// ---------------------------------------------------------------------------------------------
// Conversions

/// `intval($v, $base)`: a string read in a base, as the oracle answered; anything else as `(int)`.
fn intval(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 2, "intval", line)?;
    let base = match args.get(1) {
        None => 10,
        Some(v) => int_arg(b, *v, line)?,
    };
    let Value::Str(s) = args[0] else {
        return Ok(Value::Int(to_int(b, args[0], line)?));
    };
    if base == 10 {
        return Ok(Value::Int(to_int(b, args[0], line)?));
    }
    if base != 0 && !(2..=36).contains(&base) {
        return Err(Refusal::at("intval() with a base PHP refuses", line));
    }
    let s = b.bytes(s);
    let mut i = s.iter().take_while(|c| c.is_ascii_whitespace()).count();
    let negative = s.get(i) == Some(&b'-');
    if matches!(s.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    let prefix = |p: u8| {
        s.get(i) == Some(&b'0') && s.get(i + 1).is_some_and(|c| c.to_ascii_lowercase() == p)
    };
    let base = match base {
        0 if prefix(b'x') => {
            i += 2;
            16
        }
        0 if prefix(b'b') => {
            i += 2;
            2
        }
        0 | 8 if prefix(b'o') => {
            return Err(Refusal::at("intval() of a 0o prefix", line));
        }
        0 if s.get(i) == Some(&b'0') => 8,
        0 => 10,
        16 if prefix(b'x') => {
            i += 2;
            16
        }
        2 if prefix(b'b') => return Err(Refusal::at("intval() of a 0b prefix in base 2", line)),
        n => n as u32,
    };
    let mut n: i64 = 0;
    let mut over = false;
    for c in &s[i..] {
        let Some(d) = (*c as char).to_digit(base) else {
            break;
        };
        match n
            .checked_mul(base as i64)
            .and_then(|n| n.checked_add(d as i64))
        {
            Some(m) => n = m,
            None => over = true,
        }
    }
    Ok(Value::Int(match (over, negative) {
        (true, false) => i64::MAX,
        (true, true) => i64::MIN,
        (false, false) => n,
        (false, true) => -n,
    }))
}

fn strval(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "strval", line)?;
    match args[0] {
        Value::Str(_) => Ok(args[0]),
        v => Ok(Value::Str(b.concat(
            b.depth(),
            &[text_piece(b, v, line)?],
            false,
            line,
        )?)),
    }
}

fn boolval(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "boolval", line)?;
    Ok(Value::Bool(truthy(b, args[0], line)?))
}

fn is_float(_: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_float", line)?;
    Ok(Value::Bool(matches!(args[0], Value::Float(_))))
}

fn is_bool(_: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_bool", line)?;
    Ok(Value::Bool(matches!(args[0], Value::Bool(_))))
}

/// `is_finite($x)`: whether the number, read as a float, is neither infinite nor NAN.
fn is_finite(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_finite", line)?;
    Ok(Value::Bool(
        float_arg(b, args[0], "is_finite", line)?.is_finite(),
    ))
}

fn gettype(_: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "gettype", line)?;
    let name: &'static [u8] = match args[0] {
        Value::Null => b"NULL",
        Value::Bool(_) => b"boolean",
        Value::Int(_) => b"integer",
        Value::Float(_) => b"double",
        Value::Str(_) => b"string",
        Value::Array(_) => b"array",
        Value::Object(_) => b"object",
    };
    Ok(Value::Str(Str::Page(name)))
}

fn get_debug_type(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "get_debug_type", line)?;
    // An object is named by its class.
    if let Value::Object(o) = args[0] {
        return Ok(Value::Str(Str::Page(&b.class_of(o).name)));
    }
    Ok(Value::Str(Str::Page(type_name(args[0]).as_bytes())))
}

// ---------------------------------------------------------------------------------------------
// The number functions

/// An `int|float` parameter: a bool as an int, a numeric string as its number. Null, an array or
/// a string that is not numeric is refused, as PHP deprecates or throws for each.
fn number_arg(b: &Blocks, v: Value, name: &str, line: u32) -> Result<Num, Refusal> {
    match v {
        Value::Int(i) => Ok(Num::Int(i)),
        Value::Float(x) => Ok(Num::Float(x)),
        Value::Bool(x) => Ok(Num::Int(x as i64)),
        Value::Str(s) => match numeric(b.bytes(s)) {
            Numeric::Int(i) => Ok(Num::Int(i)),
            Numeric::Float(x) => Ok(Num::Float(x)),
            _ => Err(Refusal::at(
                format!("{name}() given a string that is not a number"),
                line,
            )),
        },
        _ => Err(Refusal::at(
            format!("{name}() given {}", type_name(v)),
            line,
        )),
    }
}

fn float_arg(b: &Blocks, v: Value, name: &str, line: u32) -> Result<f64, Refusal> {
    Ok(number_arg(b, v, name, line)?.float())
}

fn abs(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "abs", line)?;
    Ok(match number_arg(b, args[0], "abs", line)? {
        Num::Int(i) => i
            .checked_abs()
            .map_or(Value::Float((i as f64).abs()), Value::Int),
        Num::Float(x) => Value::Float(x.abs()),
    })
}

fn floor(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "floor", line)?;
    Ok(Value::Float(float_arg(b, args[0], "floor", line)?.floor()))
}

fn ceil(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "ceil", line)?;
    Ok(Value::Float(float_arg(b, args[0], "ceil", line)?.ceil()))
}

/// `floatval`: the value as `(float)` makes it, a string's leading number among it.
fn floatval(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "floatval", line)?;
    Ok(Value::Float(to_float(b, args[0], line)?))
}

/// `is_numeric`: an int, a float, or a numeric string.
fn is_numeric(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_numeric", line)?;
    Ok(Value::Bool(match args[0] {
        Value::Int(_) | Value::Float(_) => true,
        Value::Str(s) => matches!(numeric(b.bytes(s)), Numeric::Int(_) | Numeric::Float(_)),
        _ => false,
    }))
}

/// `fmod`: the remainder of two floats, with the sign of the first.
fn fmod(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 2, "fmod", line)?;
    let (x, y) = (
        float_arg(b, args[0], "fmod", line)?,
        float_arg(b, args[1], "fmod", line)?,
    );
    Ok(Value::Float(x % y))
}

fn sqrt(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "sqrt", line)?;
    Ok(Value::Float(float_arg(b, args[0], "sqrt", line)?.sqrt()))
}

fn fdiv(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 2, "fdiv", line)?;
    let (x, y) = (
        float_arg(b, args[0], "fdiv", line)?,
        float_arg(b, args[1], "fdiv", line)?,
    );
    Ok(Value::Float(x / y))
}

/// Where `round`'s rule has not been read off PHP: the number shifted to its place reaches 2^51.
const PAST_THE_RULE: &str =
    "rounding a number whose digits at that place reach 2^51, which whp has not read off PHP";

fn round(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 3, "round", line)?;
    let x = float_arg(b, args[0], "round", line)?;
    let places = match args.get(1) {
        None => 0,
        Some(v) => int_arg(b, *v, line)?,
    };
    let mode = match args.get(2) {
        None => Mode::Up,
        Some(Value::Int(n)) if !(1..=8).contains(n) => {
            return Err(Refusal::throws(
                VALUE_ERROR,
                "round(): Argument #3 ($mode) must be a valid rounding mode (RoundingMode::*)",
                line,
            ));
        }
        Some(Value::Int(n)) => Mode::of(*n)
            .ok_or_else(|| Refusal::at("round() with a mode whp does not round by", line))?,
        Some(_) => {
            return Err(Refusal::at(
                "round() with a mode that is not one of PHP_ROUND_HALF_*",
                line,
            ));
        }
    };
    crate::number::round(x, places, mode)
        .map(Value::Float)
        .ok_or_else(|| Refusal::at(PAST_THE_RULE, line))
}

/// `max` and `min`: of their arguments, or of one array's values, by `<=>`, the first of equal
/// values kept.
fn extreme(
    b: &mut Blocks,
    args: &[Value],
    name: &str,
    keep: i64,
    line: u32,
) -> Result<Value, Refusal> {
    let values: Vec<Value> = match args {
        [] => return Err(Refusal::at(format!("{name}() with 0 arguments"), line)),
        [Value::Array(a)] => b.entries(*a).into_iter().map(|(_, v)| v).collect(),
        [v] => {
            return Err(Refusal::at(
                format!("{name}() given one {}", type_name(*v)),
                line,
            ));
        }
        _ => args.to_vec(),
    };
    let Some(&first) = values.first() else {
        return Err(Refusal::throws(
            VALUE_ERROR,
            format!("{name}(): Argument #1 ($value) must contain at least one element"),
            line,
        ));
    };
    if values
        .iter()
        .any(|v| matches!(v, Value::Float(x) if x.is_nan()))
    {
        return Err(Refusal::at(
            format!(
                "{name}() of NAN, which PHP answers one way on its command line and another on its server"
            ),
            line,
        ));
    }
    let unordered = || {
        Refusal::at(
            format!("{name}() of values that have no order, which PHP answers by its own algorithm"),
            line,
        )
    };
    // As PHP runs it: `max()` takes a later value unless it is at most the one kept, `min()`
    // unless the one kept is less. As OPcache works it out while it compiles, where it may:
    // either takes a later value only where it is greater, or less.
    let fold = b.take_fold();
    let mut best = first;
    let mut folded = first;
    for &v in &values[1..] {
        // Where two values have no order, PHP's answer depends on the order it compares them in.
        let takes = match keep {
            1 => compare(b, v, best, line)?.ok_or_else(unordered)? as i64 == 1,
            _ => compare(b, best, v, line)?.ok_or_else(unordered)? as i64 != -1,
        };
        if takes {
            best = v;
        }
        if fold {
            let takes = match keep {
                1 => compare(b, folded, v, line)?.ok_or_else(unordered)? as i64 == -1,
                _ => compare(b, v, folded, line)?.ok_or_else(unordered)? as i64 == -1,
            };
            if takes {
                folded = v;
            }
        }
    }
    if fold && !identical(b, best, folded, line)? {
        return Err(Refusal::at(crate::opcache::FOLDED, line));
    }
    // The result is one more holder of the value it is.
    b.share(best);
    Ok(best)
}

fn max(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    extreme(b, args, "max", 1, line)
}

fn min(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    extreme(b, args, "min", -1, line)
}

fn number_format(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 4, "number_format", line)?;
    let x = float_arg(b, args[0], "number_format", line)?;
    let decimals = match args.get(1) {
        None => 0,
        Some(v) => int_arg(b, *v, line)?,
    };
    let point = match args.get(2) {
        None => b".".to_vec(),
        Some(v) => string_arg(b, *v, line)?.into_owned(),
    };
    let thousands = match args.get(3) {
        None => b",".to_vec(),
        Some(v) => string_arg(b, *v, line)?.into_owned(),
    };
    let mut out = Vec::new();
    crate::number::number_format(x, decimals, &point, &thousands, &mut out)
        .ok_or_else(|| Refusal::at(PAST_THE_RULE, line))?;
    Ok(Value::Str(b.adopt(b.depth(), out)))
}

/// What `sprintf` and `printf` write: the format with each conversion replaced by its argument.
fn formatted(b: &Blocks, args: &[Value], name: &str, line: u32) -> Result<Vec<u8>, Refusal> {
    let refuse = |what: &str| Refusal::at(format!("{name}() {what}"), line);
    let Some(&format) = args.first() else {
        return Err(refuse("with 0 arguments"));
    };
    let fmt = string_arg(b, format, line)?.into_owned();
    // PHP counts the arguments the format takes before it writes any of it.
    if let Some(specs) = format_specs(&fmt)
        && args.len() < specs.len() + 1
    {
        return Err(Refusal::throws(
            ARGUMENT_COUNT_ERROR,
            format!("{} arguments are required, {} given", specs.len() + 1, args.len()),
            line,
        ));
    }
    let mut out = Vec::new();
    let mut next = 1;
    let mut i = 0;
    while i < fmt.len() {
        if fmt[i] != b'%' {
            out.push(fmt[i]);
            i += 1;
            continue;
        }
        i += 1;
        if fmt.get(i) == Some(&b'%') {
            out.push(b'%');
            i += 1;
            continue;
        }
        let digits = |i: &mut usize| {
            let mut n: usize = 0;
            let start = *i;
            while *i < fmt.len() && fmt[*i].is_ascii_digit() {
                n = n
                    .saturating_mul(10)
                    .saturating_add((fmt[*i] - b'0') as usize);
                *i += 1;
            }
            (*i > start).then_some(n)
        };
        let mut j = i;
        let position = match digits(&mut j) {
            Some(n) if fmt.get(j) == Some(&b'$') => {
                if n == 0 {
                    return Err(refuse("with an argument number of 0"));
                }
                i = j + 1;
                Some(n)
            }
            _ => None,
        };
        let (mut left, mut plus, mut pad) = (false, false, b' ');
        loop {
            match fmt.get(i) {
                Some(b'-') => left = true,
                Some(b'+') => plus = true,
                Some(b'0') => pad = b'0',
                Some(b' ') => pad = b' ',
                Some(b'\'') => {
                    pad = *fmt
                        .get(i + 1)
                        .ok_or_else(|| refuse("with a format that ends after '"))?;
                    i += 1;
                }
                _ => break,
            }
            i += 1;
        }
        let width = digits(&mut i).unwrap_or(0);
        let precision = if fmt.get(i) == Some(&b'.') {
            i += 1;
            Some(digits(&mut i).unwrap_or(0))
        } else {
            None
        };
        let Some(&spec) = fmt.get(i) else {
            return Err(refuse("with a format that ends in a conversion"));
        };
        i += 1;
        let arg = match position {
            Some(n) => args.get(n),
            None => {
                next += 1;
                args.get(next - 1)
            }
        };
        let Some(&arg) = arg else {
            return Err(refuse("with too few arguments"));
        };
        let int_of = |v: Value| -> Result<i64, Refusal> {
            match v {
                Value::Float(x) => float_to_int(x, line),
                Value::Array(_) => Err(refuse("given an array for a number")),
                v => to_int(b, v, line),
            }
        };
        let float_of = |v: Value| -> Result<f64, Refusal> {
            let x = match v {
                Value::Array(_) => return Err(refuse("given an array for a number")),
                v => to_float(b, v, line)?,
            };
            if !x.is_finite() {
                return Err(refuse("given INF or NAN for a number"));
            }
            if precision.is_some_and(|p| p > 53) {
                return Err(refuse(
                    "with a precision past 53, which PHP gives a notice for",
                ));
            }
            Ok(x)
        };
        // The text of the conversion, and whether it is a number that a sign or zeros may lead.
        let (negative, body, number): (bool, Vec<u8>, bool) = match spec {
            b'd' => {
                let n = int_of(arg)?;
                (n < 0, n.unsigned_abs().to_string().into_bytes(), true)
            }
            b'u' => (false, (int_of(arg)? as u64).to_string().into_bytes(), true),
            b'f' | b'F' => {
                let x = float_of(arg)?;
                (
                    x < 0.0,
                    format!("{:.*}", precision.unwrap_or(6), x.abs()).into_bytes(),
                    true,
                )
            }
            b'e' | b'E' => {
                let x = float_of(arg)?;
                let body = crate::number::exponent_form(x, precision.unwrap_or(6), spec == b'E');
                (x < 0.0, body.into_bytes(), true)
            }
            b'g' | b'G' => {
                let x = float_of(arg)?;
                let body = crate::number::general_form(x, precision.unwrap_or(6), spec == b'G');
                (x < 0.0, body.into_bytes(), true)
            }
            b's' => {
                let mut s = text(b, text_piece(b, arg, line)?).into_owned();
                if let Some(p) = precision {
                    s.truncate(p);
                }
                (false, s, false)
            }
            b'x' => (
                false,
                format!("{:x}", int_of(arg)? as u64).into_bytes(),
                false,
            ),
            b'X' => (
                false,
                format!("{:X}", int_of(arg)? as u64).into_bytes(),
                false,
            ),
            b'o' => (
                false,
                format!("{:o}", int_of(arg)? as u64).into_bytes(),
                false,
            ),
            b'b' => (
                false,
                format!("{:b}", int_of(arg)? as u64).into_bytes(),
                false,
            ),
            b'c' => (false, vec![int_of(arg)? as u8], false),
            _ => return Err(refuse("with a conversion whp does not have")),
        };
        let sign: &[u8] = match (number, negative, plus) {
            (true, true, _) => b"-",
            (true, false, true) if spec != b'u' => b"+",
            _ => b"",
        };
        let len = sign.len() + body.len();
        let fill = width.saturating_sub(len);
        if left {
            out.extend_from_slice(sign);
            out.extend_from_slice(&body);
            out.extend(std::iter::repeat_n(
                if pad == b'0' { b' ' } else { pad },
                fill,
            ));
        } else if pad == b'0' && number {
            out.extend_from_slice(sign);
            out.extend(std::iter::repeat_n(b'0', fill));
            out.extend_from_slice(&body);
        } else {
            out.extend(std::iter::repeat_n(pad, fill));
            out.extend_from_slice(sign);
            out.extend_from_slice(&body);
        }
        string_fits(out.len(), line)?;
    }
    Ok(out)
}

fn sprintf(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    let text = formatted(b, args, "sprintf", line)?;
    Ok(Value::Str(b.adopt(b.depth(), text)))
}

fn printf(b: &mut Blocks, args: &[Value], out: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    let text = formatted(b, args, "printf", line)?;
    out.extend_from_slice(&text);
    Ok(Value::Int(text.len() as i64))
}

/// `settype($v, $type)`: the variable converted as the cast to that type converts it, in place,
/// giving true. The type is named in any case.
fn settype(b: &mut Blocks, c: CellRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 2, "settype", line)?;
    let ty = string_arg(b, args[1], line)?.to_ascii_lowercase();
    let home = b.cell_home(c);
    let v = b.cell_value(c);
    let new = match &ty[..] {
        b"bool" | b"boolean" => Value::Bool(truthy(b, v, line)?),
        b"int" | b"integer" => Value::Int(to_int(b, v, line)?),
        b"float" | b"double" => Value::Float(to_float(b, v, line)?),
        b"null" => Value::Null,
        b"string" => match v {
            Value::Str(_) => return Ok(Value::Bool(true)),
            v => Value::Str(b.concat(home, &[text_piece(b, v, line)?], false, line)?),
        },
        b"array" => match v {
            Value::Array(_) => return Ok(Value::Bool(true)),
            Value::Null => Value::Array(b.new_array(home)),
            v => {
                let a = b.new_array(home);
                b.push(a, v, line)?;
                Value::Array(a)
            }
        },
        b"object" => match v {
            Value::Object(_) => return Ok(Value::Bool(true)),
            Value::Array(a) => Value::Object(b.array_to_object(a, home, line)?),
            Value::Null => {
                Value::Object(b.new_object(&crate::compile::STD_CLASS, Vec::new(), home))
            }
            v => {
                let o = b.new_object(&crate::compile::STD_CLASS, Vec::new(), home);
                b.write(At::Prop(o, Str::Page(b"scalar")), v, line)?;
                Value::Object(o)
            }
        },
        b"resource" => {
            return Err(Refusal::throws(
                VALUE_ERROR,
                "Cannot convert to resource type",
                line,
            ));
        }
        _ => {
            return Err(Refusal::throws(
                VALUE_ERROR,
                "settype(): Argument #2 ($type) must be a valid type",
                line,
            ));
        }
    };
    let old = b.hold_cell(c, new);
    b.release(old);
    Ok(Value::Bool(true))
}

/// `array_push($a, ...$values)`: the values appended, giving the new count.
fn array_push(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    for &v in &args[1..] {
        b.share(v);
        b.push(a, v, line)?;
    }
    Ok(Value::Int(b.len(a) as i64))
}

/// `array_pop($a)`: the last element taken off and given back; null where there is none.
fn array_pop(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_pop", line)?;
    let s = b.pop(a);
    Ok(taken(b, s))
}

/// `array_shift($a)`: the first element taken off and given back, the int keys numbered again
/// from 0; null where there is none.
fn array_shift(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_shift", line)?;
    let s = b.shift(a);
    Ok(taken(b, s))
}

/// `array_unshift($a, ...$values)`: the values put first, the int keys numbered again from 0,
/// giving the new count.
fn array_unshift(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    b.unshift(a, &args[1..], line)?;
    Ok(Value::Int(b.len(a) as i64))
}

// ---------------------------------------------------------------------------------------------
// The sorts

/// What `sort`, `rsort`, `asort`, `arsort`, `ksort` and `krsort` refuse where PHP's answer would
/// depend on its own way of sorting rather than on the values alone.
const OWN_ALGORITHM: &str = "sorting values PHP orders by its own algorithm";

/// The flags whp sorts by: `SORT_REGULAR` and `SORT_STRING`.
const SORT_REGULAR: i64 = 0;
const SORT_STRING: i64 = 2;

/// How one of the six sorts reads and leaves its array.
struct Sorting {
    name: &'static str,
    /// The keys are sorted, not the values.
    by_key: bool,
    /// Largest first.
    reverse: bool,
    /// The keys are numbered again from 0, as `sort` and `rsort` leave them.
    renumber: bool,
}

/// `sort($a, $flags)`: the values smallest first, numbered again from 0.
fn sort(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    sorted(
        b,
        a,
        args,
        line,
        Sorting {
            name: "sort",
            by_key: false,
            reverse: false,
            renumber: true,
        },
    )
}

/// `rsort($a, $flags)`: the values largest first, numbered again from 0.
fn rsort(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    sorted(
        b,
        a,
        args,
        line,
        Sorting {
            name: "rsort",
            by_key: false,
            reverse: true,
            renumber: true,
        },
    )
}

/// `asort($a, $flags)`: the values smallest first, each with its key.
fn asort(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    sorted(
        b,
        a,
        args,
        line,
        Sorting {
            name: "asort",
            by_key: false,
            reverse: false,
            renumber: false,
        },
    )
}

/// `arsort($a, $flags)`: the values largest first, each with its key.
fn arsort(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    sorted(
        b,
        a,
        args,
        line,
        Sorting {
            name: "arsort",
            by_key: false,
            reverse: true,
            renumber: false,
        },
    )
}

/// `ksort($a, $flags)`: the keys smallest first.
fn ksort(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    sorted(
        b,
        a,
        args,
        line,
        Sorting {
            name: "ksort",
            by_key: true,
            reverse: false,
            renumber: false,
        },
    )
}

/// `krsort($a, $flags)`: the keys largest first.
fn krsort(b: &mut Blocks, a: ArrayRef, args: &[Value], line: u32) -> Result<Value, Refusal> {
    sorted(
        b,
        a,
        args,
        line,
        Sorting {
            name: "krsort",
            by_key: true,
            reverse: true,
            renumber: false,
        },
    )
}

/// The six sorts: the array's elements put in order by their values (or keys), giving true.
/// Elements that compare equal keep the order they had, the reversed sorts too. Under
/// `SORT_REGULAR` they compare as `<=>` compares them, and only where the things sorted are all of
/// one kind (`one_kind`); under `SORT_STRING`, as their text, byte by byte. An array of fewer than
/// two elements is never compared.
fn sorted(
    b: &mut Blocks,
    a: ArrayRef,
    args: &[Value],
    line: u32,
    how: Sorting,
) -> Result<Value, Refusal> {
    arity(args, 1, 2, how.name, line)?;
    let flag = match args.get(1) {
        None => SORT_REGULAR,
        Some(&Value::Int(f)) if f == SORT_REGULAR || f == SORT_STRING => f,
        Some(_) => return Err(Refusal::at("a sort flag whp does not run", line)),
    };
    let things: Vec<Value> = b
        .slots(a)
        .into_iter()
        .map(|(k, s)| if how.by_key { k.value() } else { b.deref(s) })
        .collect();
    let mut order: Vec<usize> = (0..things.len()).collect();
    let turn = |o: Ordering| if how.reverse { o.reverse() } else { o };
    if things.len() > 1 {
        if flag == SORT_STRING {
            let texts = things
                .iter()
                .map(|&v| match v {
                    Value::Array(_) => Err(Refusal::at(OWN_ALGORITHM, line)),
                    v => Ok(text(b, text_piece(b, v, line)?).into_owned()),
                })
                .collect::<Result<Vec<_>, _>>()?;
            order.sort_by(|&i, &j| turn(texts[i].cmp(&texts[j])));
        } else {
            if !one_kind(b, &things, how.by_key) {
                return Err(Refusal::at(OWN_ALGORITHM, line));
            }
            let mut failed = None;
            order.sort_by(|&i, &j| match compare(b, things[i], things[j], line) {
                Ok(Some(o)) => turn(o),
                Ok(None) => {
                    failed.get_or_insert_with(|| Refusal::at(OWN_ALGORITHM, line));
                    Ordering::Equal
                }
                Err(e) => {
                    failed.get_or_insert(e);
                    Ordering::Equal
                }
            });
            if let Some(e) = failed {
                return Err(e);
            }
        }
    }
    b.reorder(a, &order, how.renumber);
    Ok(Value::Bool(true))
}

/// The ints a float holds exactly, every one of them: from -2^53 to 2^53.
const EXACT_IN_A_FLOAT: i64 = 1 << 53;

/// Whether the things a sort compares under `SORT_REGULAR` are all of one kind, where `<=>` puts
/// them in one order whatever order they come in:
/// - numbers and numeric strings, each read as its number, all finite, where no float is among
///   them or every int is one a float holds exactly. Two different strings written past PHP's
///   int range are left out, since PHP compares those as text where they read as one float, and
///   so is one such string that reads as a float an int can equal, since PHP puts it beyond every
///   int whatever it reads as;
/// - strings, none of them numeric;
/// - bools;
/// - nulls.
///
/// Keys are all ints, or all strings of one of those kinds.
fn one_kind(b: &Blocks, things: &[Value], by_key: bool) -> bool {
    #[derive(PartialEq, Clone, Copy)]
    enum Kind {
        Number,
        Text,
        Bool,
        Null,
    }
    let mut kind = None;
    let mut float = false;
    let mut inexact = false;
    let mut seen_past_int: Option<&[u8]> = None;
    for &v in things {
        let (k, n) = match v {
            Value::Null => (Kind::Null, None),
            Value::Bool(_) => (Kind::Bool, None),
            Value::Int(i) => (Kind::Number, Some(Num::Int(i))),
            Value::Float(x) => (Kind::Number, Some(Num::Float(x))),
            Value::Str(s) => {
                let bytes = b.bytes(s);
                match numeric(bytes) {
                    Numeric::Int(i) => (Kind::Number, Some(Num::Int(i))),
                    Numeric::Float(x) => {
                        if past_int(bytes, x) {
                            if x.abs() <= EXACT_IN_A_FLOAT as f64 {
                                return false;
                            }
                            match seen_past_int {
                                Some(p) if p != bytes => return false,
                                _ => seen_past_int = Some(bytes),
                            }
                        }
                        (Kind::Number, Some(Num::Float(x)))
                    }
                    _ => (Kind::Text, None),
                }
            }
            Value::Array(_) | Value::Object(_) => return false,
        };
        if *kind.get_or_insert(k) != k {
            return false;
        }
        match n {
            Some(Num::Float(x)) if !x.is_finite() => return false,
            Some(Num::Float(_)) => float = true,
            Some(Num::Int(i)) if !(-EXACT_IN_A_FLOAT..=EXACT_IN_A_FLOAT).contains(&i) => {
                inexact = true
            }
            _ => {}
        }
    }
    if float && inexact {
        return false;
    }
    !by_key
        || things.iter().all(|v| matches!(v, Value::Int(_)))
        || things.iter().all(|v| matches!(v, Value::Str(_)))
}

/// The value of a slot taken out of an array, with one holder: the caller's. A reference it held
/// is let go.
fn taken(b: &mut Blocks, s: Option<Slot>) -> Value {
    match s {
        None => Value::Null,
        Some(Slot::Val(v)) => v,
        Some(Slot::Ref(c)) => {
            let v = b.cell_value(c);
            b.share(v);
            b.release_cell(c);
            v
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The string functions

/// A bool parameter: anything but null or an array, read as `(bool)` reads it.
fn bool_arg(b: &Blocks, v: Value, name: &str, line: u32) -> Result<bool, Refusal> {
    match v {
        Value::Null => Err(Refusal::at(
            format!("{name}() given null for a bool, which PHP deprecates"),
            line,
        )),
        Value::Array(_) => Err(Refusal::at(
            format!("{name}() given an array for a bool, which PHP throws for"),
            line,
        )),
        v => truthy(b, v, line),
    }
}

/// A new string of the request's innermost block.
fn made(b: &mut Blocks, out: Vec<u8>) -> Value {
    Value::Str(b.adopt(b.depth(), out))
}

/// `str_pad($s, $length, $pad, $type)`: the string filled out to the length with the pad string,
/// repeated and cut at the byte: on the right, on the left (0), or on both sides (2), the left
/// taking the smaller half. A length no longer than the string gives it unchanged.
fn str_pad(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 4, "str_pad", line)?;
    let s = string_arg(b, args[0], line)?.into_owned();
    let length = int_arg(b, args[1], line)?;
    let pad = match args.get(2) {
        None => b" ".to_vec(),
        Some(&v) => string_arg(b, v, line)?.into_owned(),
    };
    let kind = match args.get(3) {
        None => 1,
        Some(&v) => int_arg(b, v, line)?,
    };
    // A string as long as the length is given back before the pad is looked at.
    let Ok(length) = usize::try_from(length) else {
        return Ok(made(b, s));
    };
    if length <= s.len() {
        return Ok(made(b, s));
    }
    if pad.is_empty() {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "str_pad(): Argument #3 ($pad_string) must not be empty",
            line,
        ));
    }
    if !(0..=2).contains(&kind) {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "str_pad(): Argument #4 ($pad_type) must be STR_PAD_LEFT, STR_PAD_RIGHT, or STR_PAD_BOTH",
            line,
        ));
    }
    string_fits(length, line)?;
    let fill = length - s.len();
    let left = match kind {
        0 => fill,
        1 => 0,
        _ => fill / 2,
    };
    let mut out = Vec::with_capacity(length);
    out.extend(pad.iter().cycle().take(left));
    out.extend_from_slice(&s);
    out.extend(pad.iter().cycle().take(fill - left));
    Ok(made(b, out))
}

/// The characters `trim` and its kin strip where they are given none: space, `\n`, `\r`, `\t`,
/// `\v` and NUL.
const TRIMMED: &[u8] = b" \n\r\t\x0b\0";

/// The bytes a character list names: each byte, and each `a..z` as the bytes from the one to the
/// other. A `..` that is no such range, which PHP warns about, is refused.
fn trim_set(list: &[u8], name: &str, line: u32) -> Result<[bool; 256], Refusal> {
    let mut set = [false; 256];
    let mut i = 0;
    while i < list.len() {
        let c = list[i];
        if i + 3 < list.len() && &list[i + 1..i + 3] == b".." && list[i + 3] >= c {
            for x in c..=list[i + 3] {
                set[x as usize] = true;
            }
            i += 4;
            continue;
        }
        if list[i..].starts_with(b"..") {
            return Err(Refusal::at(
                format!("{name}() with a '..' that is no range, which PHP warns about"),
                line,
            ));
        }
        set[c as usize] = true;
        i += 1;
    }
    Ok(set)
}

/// `trim`, `ltrim` and `rtrim`: the string with the characters of the list stripped from its
/// start, its end, or both.
fn trimmed(
    b: &mut Blocks,
    args: &[Value],
    name: &str,
    (start, end): (bool, bool),
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 2, name, line)?;
    let s = string_arg(b, args[0], line)?.into_owned();
    let set = match args.get(1) {
        None => trim_set(TRIMMED, name, line)?,
        Some(&v) => trim_set(&string_arg(b, v, line)?, name, line)?,
    };
    let mut from = 0;
    let mut to = s.len();
    if start {
        while from < to && set[s[from] as usize] {
            from += 1;
        }
    }
    if end {
        while to > from && set[s[to - 1] as usize] {
            to -= 1;
        }
    }
    Ok(made(b, s[from..to].to_vec()))
}

fn trim(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    trimmed(b, args, "trim", (true, true), line)
}

fn ltrim(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    trimmed(b, args, "ltrim", (true, false), line)
}

fn rtrim(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    trimmed(b, args, "rtrim", (false, true), line)
}

/// A string function of one string that changes its ASCII letters, whatever the locale.
fn one_string(
    b: &mut Blocks,
    args: &[Value],
    name: &str,
    change: fn(&mut [u8]),
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, name, line)?;
    let mut s = string_arg(b, args[0], line)?.into_owned();
    change(&mut s);
    Ok(made(b, s))
}

fn strtoupper(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    one_string(b, args, "strtoupper", |s| s.make_ascii_uppercase(), line)
}

fn strtolower(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    one_string(b, args, "strtolower", |s| s.make_ascii_lowercase(), line)
}

fn ucfirst(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    one_string(
        b,
        args,
        "ucfirst",
        |s| {
            if let Some(c) = s.first_mut() {
                c.make_ascii_uppercase();
            }
        },
        line,
    )
}

fn lcfirst(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    one_string(
        b,
        args,
        "lcfirst",
        |s| {
            if let Some(c) = s.first_mut() {
                c.make_ascii_lowercase();
            }
        },
        line,
    )
}

/// A function of a haystack and a needle that gives a bool: the bytes compared as they are.
fn haystack(
    b: &mut Blocks,
    args: &[Value],
    name: &str,
    found: fn(&[u8], &[u8]) -> bool,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 2, name, line)?;
    let h = string_arg(b, args[0], line)?.into_owned();
    let n = string_arg(b, args[1], line)?;
    Ok(Value::Bool(found(&h, &n)))
}

fn str_contains(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    haystack(
        b,
        args,
        "str_contains",
        |h, n| n.is_empty() || h.windows(n.len()).any(|w| w == n),
        line,
    )
}

fn str_starts_with(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    haystack(b, args, "str_starts_with", |h, n| h.starts_with(n), line)
}

fn str_ends_with(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    haystack(b, args, "str_ends_with", |h, n| h.ends_with(n), line)
}

/// `explode($separator, $s, $limit)`: the pieces of the string between the separators, taken
/// from the left. A positive limit keeps that many, the last holding the rest; 0 counts as 1; a
/// negative one drops that many from the end, and gives none where the separator is not found.
fn explode(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 3, "explode", line)?;
    let sep = string_arg(b, args[0], line)?.into_owned();
    let s = string_arg(b, args[1], line)?.into_owned();
    let limit = match args.get(2) {
        None => i64::MAX,
        Some(&v) => int_arg(b, v, line)?,
    };
    if sep.is_empty() {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "explode(): Argument #1 ($separator) must not be empty",
            line,
        ));
    }
    let mut cuts = Vec::new();
    let mut at = 0;
    while at + sep.len() <= s.len() {
        if s[at..].starts_with(&sep) {
            cuts.push(at);
            at += sep.len();
        } else {
            at += 1;
        }
    }
    let mut pieces = Vec::with_capacity(cuts.len() + 1);
    let mut from = 0;
    for &c in &cuts {
        pieces.push(&s[from..c]);
        from = c + sep.len();
    }
    pieces.push(&s[from..]);
    let keep = if limit > 0 {
        if pieces.len() as u64 > limit as u64 {
            let rest = match limit as usize {
                1 => 0,
                l => cuts[l - 2] + sep.len(),
            };
            pieces.truncate(limit as usize - 1);
            pieces.push(&s[rest..]);
        }
        pieces.len()
    } else if limit == 0 {
        if pieces.len() > 1 {
            pieces = vec![&s[..]];
        }
        1
    } else if cuts.is_empty() {
        0
    } else {
        pieces
            .len()
            .saturating_sub(usize::try_from(limit.unsigned_abs()).unwrap_or(usize::MAX))
    };
    let list = b.new_array(b.depth());
    for p in &pieces[..keep] {
        let v = made(b, p.to_vec());
        b.push(list, v, line)?;
    }
    Ok(Value::Array(list))
}

/// `strpos($haystack, $needle, $offset)`: where the needle first starts at or after the offset,
/// counted from the end where it is negative, or false. An offset outside the haystack, which PHP
/// throws for, is refused.
fn strpos(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 3, "strpos", line)?;
    let h = string_arg(b, args[0], line)?.into_owned();
    let n = string_arg(b, args[1], line)?.into_owned();
    let offset = match args.get(2) {
        None => 0,
        Some(&v) => int_arg(b, v, line)?,
    };
    let len = h.len() as i64;
    let from = if offset < 0 { len + offset } else { offset };
    if !(0..=len).contains(&from) {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "strpos(): Argument #3 ($offset) must be contained in argument #1 ($haystack)",
            line,
        ));
    }
    let found = (from as usize..=h.len()).find(|&i| h[i..].starts_with(&n));
    Ok(found.map_or(Value::Bool(false), |i| Value::Int(i as i64)))
}

/// `chr($n)`: the byte `$n`. One outside 0 to 255, which PHP 8.5 deprecates, is refused.
fn chr(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "chr", line)?;
    let n = int_arg(b, args[0], line)?;
    let Ok(c) = u8::try_from(n) else {
        return Err(Refusal::at(
            "chr() of a value outside 0 to 255, which PHP 8.5 deprecates",
            line,
        ));
    };
    Ok(Value::Str(crate::value::byte(c)))
}

/// `ord($s)`: the byte of a one-byte string. Any other string, which PHP 8.5 deprecates, is
/// refused.
fn ord(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "ord", line)?;
    match string_arg(b, args[0], line)?[..] {
        [c] => Ok(Value::Int(c as i64)),
        _ => Err(Refusal::at(
            "ord() of a string that is not one byte long, which PHP 8.5 deprecates",
            line,
        )),
    }
}

// ---------------------------------------------------------------------------------------------
// The number and array functions

fn pi(_: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 0, 0, "pi", line)?;
    Ok(Value::Float(std::f64::consts::PI))
}

fn is_array(_: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_array", line)?;
    Ok(Value::Bool(matches!(args[0], Value::Array(_))))
}

/// `array_sum($a)`: the values added as `+` adds them, from int 0: bools and null as 0 or 1,
/// numeric strings as their numbers, an int sum past the int range as a float. A string that is
/// no number or an array, which PHP warns about, is refused.
fn array_sum(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_sum", line)?;
    let a = array_arg(args[0], "array_sum", line)?;
    let mut sum = Num::Int(0);
    for (_, v) in b.entries(a) {
        let n = match v {
            Value::Null => Num::Int(0),
            Value::Bool(x) => Num::Int(x as i64),
            Value::Int(i) => Num::Int(i),
            Value::Float(x) => Num::Float(x),
            Value::Str(s) => match numeric(b.bytes(s)) {
                Numeric::Int(i) => Num::Int(i),
                Numeric::Float(x) => Num::Float(x),
                _ => {
                    return Err(Refusal::at(
                        "array_sum() of a string that is not a number, which PHP warns about",
                        line,
                    ));
                }
            },
            Value::Array(_) => {
                return Err(Refusal::at(
                    "array_sum() of an array inside, which PHP warns about",
                    line,
                ));
            }
            Value::Object(_) => {
                return Err(Refusal::at(
                    "array_sum() of an object inside, which PHP warns about",
                    line,
                ));
            }
        };
        sum = match (sum, n) {
            (Num::Int(x), Num::Int(y)) => x
                .checked_add(y)
                .map_or(Num::Float(x as f64 + y as f64), Num::Int),
            (x, y) => Num::Float(x.float() + y.float()),
        };
    }
    Ok(sum.value())
}

/// `array_fill($start, $count, $value)`: the value under `$count` int keys counted up from
/// `$start`.
fn array_fill(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 3, 3, "array_fill", line)?;
    let start = int_arg(b, args[0], line)?;
    let count = int_arg(b, args[1], line)?;
    if count < 0 {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "array_fill(): Argument #2 ($count) must be greater than or equal to 0",
            line,
        ));
    }
    if count > i32::MAX as i64 {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "array_fill(): Argument #2 ($count) is too large",
            line,
        ));
    }
    if count as u64 > crate::value::ARRAY_LIMIT as u64 {
        return Err(Refusal::at(
            "array_fill() with a count past what PHP holds in one array",
            line,
        ));
    }
    if count > 0 && start.checked_add(count - 1).is_none() {
        return Err(crate::block::full_array(line));
    }
    let a = b.new_array(b.depth());
    for i in 0..count {
        b.share(args[2]);
        b.set(a, Key::Int(start + i), args[2], line)?;
    }
    Ok(Value::Array(a))
}

/// A new array of the elements of `a` at these positions, in this order: string keys kept, int
/// keys kept where `keep_ints` and otherwise numbered from 0. An element held by reference
/// elsewhere stays that reference, as a copy keeps it.
fn picked(
    b: &mut Blocks,
    a: ArrayRef,
    positions: impl Iterator<Item = usize>,
    keep_ints: bool,
    line: u32,
) -> Result<ArrayRef, Refusal> {
    let slots = b.slots(a);
    let new = b.new_array(b.depth());
    let mut ints = 0;
    for i in positions {
        let (k, s) = slots[i];
        let k = match k {
            Key::Int(_) if !keep_ints => {
                ints += 1;
                Key::Int(ints - 1)
            }
            k => k,
        };
        match s {
            Slot::Ref(c) if b.holders(c) > 1 => {
                b.share_cell(c);
                b.bind(At::Elem(new, k), c, line)?;
            }
            s => {
                let v = b.deref(s);
                b.share(v);
                b.set(new, k, v, line)?;
            }
        }
    }
    Ok(new)
}

/// `array_slice($a, $offset, $length, $preserve_keys)`: the elements from the offset, counted
/// from the end where it is negative, for the length, or to the end where it is missing or null,
/// or up to that many before the end where it is negative. String keys are kept; int keys are
/// numbered from 0 unless `$preserve_keys`.
fn array_slice(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 4, "array_slice", line)?;
    let a = array_arg(args[0], "array_slice", line)?;
    let offset = int_arg(b, args[1], line)?;
    let length = match args.get(2) {
        None | Some(Value::Null) => None,
        Some(&v) => Some(int_arg(b, v, line)?),
    };
    let keep = match args.get(3) {
        None => false,
        Some(&v) => bool_arg(b, v, "array_slice", line)?,
    };
    let n = b.len(a) as i64;
    let from = if offset < 0 {
        n.saturating_add(offset).max(0)
    } else {
        offset.min(n)
    };
    let to = match length {
        None => n,
        Some(l) if l < 0 => n.saturating_add(l).max(from),
        Some(l) => from.saturating_add(l).min(n),
    };
    let new = picked(b, a, from as usize..to as usize, keep, line)?;
    Ok(Value::Array(new))
}

/// `array_reverse($a, $preserve_keys)`: the elements last first. String keys are kept; int keys
/// are numbered from 0 unless `$preserve_keys`.
fn array_reverse(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 2, "array_reverse", line)?;
    let a = array_arg(args[0], "array_reverse", line)?;
    let keep = match args.get(1) {
        None => false,
        Some(&v) => bool_arg(b, v, "array_reverse", line)?,
    };
    let new = picked(b, a, (0..b.len(a)).rev(), keep, line)?;
    Ok(Value::Array(new))
}

// ---------------------------------------------------------------------------------------------
// json_encode

const JSON_HEX_TAG: i64 = 1;
const JSON_HEX_AMP: i64 = 2;
const JSON_HEX_APOS: i64 = 4;
const JSON_HEX_QUOT: i64 = 8;
const JSON_FORCE_OBJECT: i64 = 16;
const JSON_NUMERIC_CHECK: i64 = 32;
const JSON_UNESCAPED_SLASHES: i64 = 64;
const JSON_PRETTY_PRINT: i64 = 128;
const JSON_UNESCAPED_UNICODE: i64 = 256;
const JSON_PARTIAL_OUTPUT_ON_ERROR: i64 = 512;
const JSON_PRESERVE_ZERO_FRACTION: i64 = 1024;
const JSON_UNESCAPED_LINE_TERMINATORS: i64 = 2048;
const JSON_INVALID_UTF8_IGNORE: i64 = 1048576;
const JSON_INVALID_UTF8_SUBSTITUTE: i64 = 2097152;
const JSON_THROW_ON_ERROR: i64 = 4194304;

/// The flags whp encodes by: all of the above.
const JSON_FLAGS: i64 = JSON_HEX_TAG
    | JSON_HEX_AMP
    | JSON_HEX_APOS
    | JSON_HEX_QUOT
    | JSON_FORCE_OBJECT
    | JSON_NUMERIC_CHECK
    | JSON_UNESCAPED_SLASHES
    | JSON_PRETTY_PRINT
    | JSON_UNESCAPED_UNICODE
    | JSON_PARTIAL_OUTPUT_ON_ERROR
    | JSON_PRESERVE_ZERO_FRACTION
    | JSON_UNESCAPED_LINE_TERMINATORS
    | JSON_INVALID_UTF8_IGNORE
    | JSON_INVALID_UTF8_SUBSTITUTE
    | JSON_THROW_ON_ERROR;

/// The errors `json_encode` leaves, as `json_last_error` numbers them.
const JSON_ERROR_DEPTH: i64 = 1;
const JSON_ERROR_UTF8: i64 = 5;
const JSON_ERROR_INF_OR_NAN: i64 = 7;

/// One `json_encode`: its flags, the deepest array it may enter, the error it met, the text, and
/// the most arrays it was inside at once.
struct Json {
    flags: i64,
    depth: i64,
    error: Option<i64>,
    out: Vec<u8>,
    deepest: usize,
}

impl Json {
    fn has(&self, flag: i64) -> bool {
        self.flags & flag != 0
    }

    /// An error met. A second error of another kind, whose number PHP picks by a rule whp has not
    /// read off it, is refused.
    fn met(&mut self, e: i64, line: u32) -> Result<(), Refusal> {
        match self.error {
            Some(k) if k != e => Err(Refusal::at(
                "json_encode() of a value with errors of two kinds",
                line,
            )),
            _ => {
                self.error = Some(e);
                Ok(())
            }
        }
    }

    fn indent(&mut self, level: usize) {
        if self.has(JSON_PRETTY_PRINT) {
            self.out.push(b'\n');
            spaces(&mut self.out, level * 4);
        }
    }

    fn float(&mut self, x: f64, line: u32) -> Result<(), Refusal> {
        if !x.is_finite() {
            self.met(JSON_ERROR_INF_OR_NAN, line)?;
            self.out.push(b'0');
            return Ok(());
        }
        let start = self.out.len();
        if self.has(JSON_PRESERVE_ZERO_FRACTION) {
            crate::print::export(x, &mut self.out);
        } else {
            crate::print::shortest(x, &mut self.out);
        }
        for c in &mut self.out[start..] {
            if *c == b'E' {
                *c = b'e';
            }
        }
        Ok(())
    }

    /// A string in double quotes, escaped as the flags ask. One that is not UTF-8 gives false
    /// where the flags neither drop nor replace what is not a character.
    fn string(&mut self, s: &[u8]) -> bool {
        let start = self.out.len();
        self.out.push(b'"');
        let mut at = 0;
        while at < s.len() {
            let (n, character) = utf8_at(&s[at..]);
            let bytes = &s[at..at + n];
            at += n;
            if !character {
                if self.has(JSON_INVALID_UTF8_IGNORE) {
                    continue;
                }
                if !self.has(JSON_INVALID_UTF8_SUBSTITUTE) {
                    self.out.truncate(start);
                    return false;
                }
                if self.has(JSON_UNESCAPED_UNICODE) {
                    self.out.extend_from_slice("\u{FFFD}".as_bytes());
                } else {
                    self.out.extend_from_slice(b"\\ufffd");
                }
                continue;
            }
            if n > 1 {
                let c = std::str::from_utf8(bytes)
                    .ok()
                    .and_then(|t| t.chars().next())
                    .map_or(0xfffd, |c| c as u32);
                let line_end = c == 0x2028 || c == 0x2029;
                if self.has(JSON_UNESCAPED_UNICODE)
                    && (!line_end || self.has(JSON_UNESCAPED_LINE_TERMINATORS))
                {
                    self.out.extend_from_slice(bytes);
                } else {
                    let mut units = [0u16; 2];
                    let ch = char::from_u32(c).unwrap_or('\u{FFFD}');
                    for u in ch.encode_utf16(&mut units) {
                        self.out
                            .extend_from_slice(format!("\\u{:04x}", u).as_bytes());
                    }
                }
                continue;
            }
            let c = bytes[0];
            let flags = self.flags;
            let hex = |flag: i64| flags & flag != 0;
            match c {
                b'"' if hex(JSON_HEX_QUOT) => self.out.extend_from_slice(b"\\u0022"),
                b'"' => self.out.extend_from_slice(b"\\\""),
                b'\\' => self.out.extend_from_slice(b"\\\\"),
                b'/' if !hex(JSON_UNESCAPED_SLASHES) => self.out.extend_from_slice(b"\\/"),
                0x08 => self.out.extend_from_slice(b"\\b"),
                0x0c => self.out.extend_from_slice(b"\\f"),
                b'\n' => self.out.extend_from_slice(b"\\n"),
                b'\r' => self.out.extend_from_slice(b"\\r"),
                b'\t' => self.out.extend_from_slice(b"\\t"),
                0..0x20 => self
                    .out
                    .extend_from_slice(format!("\\u{:04x}", c).as_bytes()),
                b'<' if hex(JSON_HEX_TAG) => self.out.extend_from_slice(b"\\u003C"),
                b'>' if hex(JSON_HEX_TAG) => self.out.extend_from_slice(b"\\u003E"),
                b'&' if hex(JSON_HEX_AMP) => self.out.extend_from_slice(b"\\u0026"),
                b'\'' if hex(JSON_HEX_APOS) => self.out.extend_from_slice(b"\\u0027"),
                c => self.out.push(c),
            }
        }
        self.out.push(b'"');
        true
    }

    /// `v` as JSON text. The arrays being written are kept on a list of the walk's own, never on
    /// the thread's stack.
    fn value(
        &mut self,
        b: &Blocks,
        v: Value,
        path: &mut HashSet<ArrayRef>,
        line: u32,
    ) -> Result<(), Refusal> {
        let mut walk: Vec<Encoding> = Vec::new();
        self.value_one(b, v, 0, path, &mut walk, line)?;
        while let Some(top) = walk.last_mut() {
            let n = top.next;
            match top.entries.get(n).copied() {
                Some((k, e)) => {
                    top.next += 1;
                    let (list, level) = (top.list, top.level);
                    if n > 0 {
                        self.out.push(b',');
                    }
                    self.indent(level + 1);
                    if !list {
                        let written = match k {
                            Key::Int(i) => {
                                self.out.push(b'"');
                                self.out.extend_from_slice(Text::of_int(i).bytes());
                                self.out.push(b'"');
                                true
                            }
                            Key::Str(s) => self.string(b.bytes(s)),
                        };
                        if !written {
                            return Err(Refusal::at(
                                "json_encode() of a key that is not UTF-8",
                                line,
                            ));
                        }
                        self.out.push(b':');
                        if self.has(JSON_PRETTY_PRINT) {
                            self.out.push(b' ');
                        }
                    }
                    self.value_one(b, e, level + 1, path, &mut walk, line)?;
                }
                None => {
                    let done = walk.pop().expect("a walk");
                    if !done.entries.is_empty() {
                        self.indent(done.level);
                    }
                    self.out.push(done.close);
                    path.remove(&done.a);
                }
            }
        }
        Ok(())
    }

    /// Writes `v` at `level`: all of it, or, for an array, its opening bracket, with the array
    /// put on `walk` to write its entries and its closing bracket.
    fn value_one(
        &mut self,
        b: &Blocks,
        v: Value,
        level: usize,
        path: &mut HashSet<ArrayRef>,
        walk: &mut Vec<Encoding>,
        line: u32,
    ) -> Result<(), Refusal> {
        match v {
            Value::Null => self.out.extend_from_slice(b"null"),
            Value::Bool(x) => self
                .out
                .extend_from_slice(if x { b"true" } else { b"false" }),
            Value::Int(i) => self.out.extend_from_slice(Text::of_int(i).bytes()),
            Value::Float(x) => self.float(x, line)?,
            Value::Object(_) => return Err(Refusal::at("json_encode() of an object", line)),
            Value::Str(s) => {
                let s = b.bytes(s);
                if self.has(JSON_NUMERIC_CHECK) {
                    match numeric(s) {
                        Numeric::Int(i) => {
                            self.out.extend_from_slice(Text::of_int(i).bytes());
                            return Ok(());
                        }
                        Numeric::Float(x) if x.is_finite() => return self.float(x, line),
                        _ => {}
                    }
                }
                if !self.string(s) {
                    self.met(JSON_ERROR_UTF8, line)?;
                    self.out.extend_from_slice(b"null");
                }
            }
            Value::Array(a) => {
                enter(a, path, "encoded by json_encode()", line)?;
                if level as i64 + 1 > self.depth {
                    self.met(JSON_ERROR_DEPTH, line)?;
                }
                let entries = b.entries(a);
                let list = !self.has(JSON_FORCE_OBJECT)
                    && entries
                        .iter()
                        .enumerate()
                        .all(|(i, (k, _))| matches!(*k, Key::Int(j) if j == i as i64));
                let (open, close) = if list { (b'[', b']') } else { (b'{', b'}') };
                self.out.push(open);
                walk.push(Encoding {
                    a,
                    entries,
                    next: 0,
                    list,
                    close,
                    level,
                });
                self.deepest = self.deepest.max(walk.len());
            }
        }
        Ok(())
    }
}

/// An array `json_encode` is writing: its entries, the next to write, whether it is written as a
/// list, its closing bracket, and its level.
struct Encoding {
    a: ArrayRef,
    entries: Vec<(Key, Value)>,
    next: usize,
    list: bool,
    close: u8,
    level: usize,
}

/// What `json_encode` of arrays nested deeper than PHP encodes meets, where PHP's answer moves
/// from run to run: its text where it gives back what it got so far, or false where nothing else
/// already makes it false.
const JSON_TOO_DEEP: &str = "json_encode() of arrays nested deeper than PHP can";

/// The most arrays inside one another `json_encode` wrote in every run, read off the oracle (PHP
/// 8.5.13, its default 8 MiB stack): 22,550 around an empty one. Past it PHP stops with
/// "Maximum stack depth exceeded", whatever depth it was given.
const PHP_ENCODES_ARRAYS: usize = 22_550 + 1;

/// `json_encode($v, $flags, $depth)`: the value as JSON text, or false where it meets an error
/// and `JSON_PARTIAL_OUTPUT_ON_ERROR` is not given; `json_last_error` then gives the error, and 0
/// after a call that met none; with `JSON_THROW_ON_ERROR`, the error is thrown as a
/// `JsonException` instead. A flag whp does not encode by is refused.
fn json_encode(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 3, "json_encode", line)?;
    let flags = match args.get(1) {
        None => 0,
        Some(&v) => int_arg(b, v, line)?,
    };
    let depth = match args.get(2) {
        None => 512,
        Some(&v) => int_arg(b, v, line)?,
    };
    if i32::try_from(depth).is_err() {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "json_encode(): Argument #3 ($depth) must be between -2147483648 and 2147483647",
            line,
        ));
    }
    if flags & !JSON_FLAGS != 0 {
        return Err(Refusal::at(
            "json_encode() with a flag whp does not encode by",
            line,
        ));
    }
    let mut j = Json {
        flags,
        depth,
        error: None,
        out: Vec::new(),
        deepest: 0,
    };
    j.value(b, args[0], &mut HashSet::new(), line)?;
    // Past PHP's depth its answer moves from run to run, unless a depth error makes it false.
    if j.deepest > PHP_ENCODES_ARRAYS
        && (flags & JSON_PARTIAL_OUTPUT_ON_ERROR != 0 || j.error != Some(JSON_ERROR_DEPTH))
    {
        return Err(Refusal::at(JSON_TOO_DEEP, line));
    }
    string_fits(j.out.len(), line)?;
    let partial = flags & JSON_PARTIAL_OUTPUT_ON_ERROR != 0;
    // Asked to throw, and not to give back what it wrote, it leaves the last error as it was.
    if flags & JSON_THROW_ON_ERROR != 0 && !partial {
        return match j.error {
            Some(e) => Err(Refusal::throws(b"JsonException", json_message(e), line).with_code(e)),
            None => Ok(made(b, j.out)),
        };
    }
    b.set_json_error(j.error.unwrap_or(0));
    if j.error.is_some() && !partial {
        return Ok(Value::Bool(false));
    }
    Ok(made(b, j.out))
}

fn json_last_error(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 0, 0, "json_last_error", line)?;
    Ok(Value::Int(b.json_error()))
}

fn json_last_error_msg(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 0, 0, "json_last_error_msg", line)?;
    Ok(Value::Str(Str::Page(json_message(b.json_error()))))
}

/// The message of a `json_encode` error, by its number.
fn json_message(e: i64) -> &'static [u8] {
    match e {
        JSON_ERROR_DEPTH => b"Maximum stack depth exceeded",
        JSON_ERROR_UTF8 => b"Malformed UTF-8 characters, possibly incorrectly encoded",
        JSON_ERROR_INF_OR_NAN => b"Inf and NaN cannot be JSON encoded",
        _ => b"No error",
    }
}

// ---------------------------------------------------------------------------------------------
// Objects

pub use crate::family::Classes;

/// What a built-in that may name a class by a string finds classes through: the class a
/// lowercased name names, where the request has declared it or it is `stdClass`; the class whose
/// code calls it; and the classes the request has declared, in the order declared.
pub struct ClassesAt<'a> {
    pub find: Classes<'a>,
    pub scope: Option<&'static Class>,
    pub declared: &'a [&'static Class],
}

/// A built-in that may name a class by a string: its blocks, the classes, its arguments and its
/// line.
pub type ClassBuiltin = fn(&mut Blocks, &ClassesAt<'_>, &[Value], u32) -> Result<Value, Refusal>;

/// The classes PHP has declared when a page begins, in its order (`declared.txt`).
static PHP_DECLARED: LazyLock<Vec<&'static [u8]>> = LazyLock::new(|| {
    include_str!("declared.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(str::as_bytes)
        .collect()
});

/// Whether one of PHP's own lowercased names is a class, rather than an interface or a trait.
fn php_class(key: &[u8]) -> bool {
    PHP_DECLARED.iter().any(|c| c.eq_ignore_ascii_case(key))
}

/// The function PHP calls by this lowercased name that may name a class by a string, if whp runs
/// it.
pub fn find_by_class(name: &[u8]) -> Option<ClassBuiltin> {
    Some(match name {
        b"property_exists" => property_exists,
        b"method_exists" => method_exists,
        b"get_class_methods" => get_class_methods,
        b"get_object_vars" => get_object_vars,
        b"get_parent_class" => get_parent_class,
        b"is_a" => is_a,
        b"is_subclass_of" => is_subclass_of,
        b"class_parents" => class_parents,
        b"class_implements" => class_implements,
        b"class_uses" => class_uses,
        b"class_exists" => class_exists,
        b"interface_exists" => interface_exists,
        b"enum_exists" => enum_exists,
        b"trait_exists" => trait_exists,
        b"get_declared_classes" => get_declared_classes,
        _ => return None,
    })
}

/// An object argument, or what PHP throws for anything else.
fn object_arg(v: Value, name: &str, line: u32) -> Result<ObjRef, Refusal> {
    match v {
        Value::Object(o) => Ok(o),
        _ => Err(Refusal::at(
            format!("{name}() given something other than an object, an error PHP throws"),
            line,
        )),
    }
}

/// The class an argument names: an object's, or the one a string names, a leading `\` and the
/// case of its letters left aside; none where no class has that name. One of PHP's own that whp
/// does not have is refused, and so is an argument neither an object nor a string, as PHP throws
/// for it.
fn class_arg(
    b: &Blocks,
    classes: Classes<'_>,
    v: Value,
    name: &str,
    line: u32,
) -> Result<Option<&'static Class>, Refusal> {
    match v {
        Value::Object(o) => Ok(Some(b.class_of(o))),
        Value::Str(s) => {
            let written = b.bytes(s);
            let key = written
                .strip_prefix(b"\\")
                .unwrap_or(written)
                .to_ascii_lowercase();
            if let Some(c) = classes(&key) {
                return Ok(Some(c));
            }
            if php_has_class(&key) {
                return Err(Refusal::at(
                    format!(
                        "the class {}, which whp does not have",
                        String::from_utf8_lossy(&key)
                    ),
                    line,
                ));
            }
            Ok(None)
        }
        _ => Err(Refusal::at(
            format!(
                "{name}() given something other than an object or a class name, an error PHP throws"
            ),
            line,
        )),
    }
}

/// Whether `v` is an array, or an object whose class implements the interface of PHP's
/// lowercased `key` names.
fn array_or(b: &Blocks, v: Value, key: &[u8]) -> bool {
    match v {
        Value::Array(_) => true,
        Value::Object(o) => b.class_of(o).kin.interfaces.iter().any(|(k, _)| **k == *key),
        _ => false,
    }
}

/// `is_countable($v)`: an array, or a `Countable` object.
fn is_countable(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_countable", line)?;
    Ok(Value::Bool(array_or(b, args[0], b"countable")))
}

/// `is_iterable($v)`: an array, or a `Traversable` object.
fn is_iterable(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_iterable", line)?;
    Ok(Value::Bool(array_or(b, args[0], b"traversable")))
}

/// `is_object($v)`.
fn is_object(_: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_object", line)?;
    Ok(Value::Bool(matches!(args[0], Value::Object(_))))
}

/// `spl_object_id($o)`: the object's id.
fn spl_object_id(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "spl_object_id", line)?;
    let o = object_arg(args[0], "spl_object_id", line)?;
    Ok(Value::Int(b.shown_id(o, line)?))
}

/// `spl_object_hash($o)`: the object's id in sixteen hex digits, then sixteen zeros, as PHP
/// writes it.
fn spl_object_hash(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "spl_object_hash", line)?;
    let o = object_arg(args[0], "spl_object_hash", line)?;
    let hash = format!("{:016x}{:016x}", b.shown_id(o, line)?, 0);
    Ok(made(b, hash.into_bytes()))
}

/// `gc_status()`: PHP's collector's counts and times.
fn gc_status(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 0, 0, "gc_status", line)?;
    b.gc_status(line)
}

/// `gc_enable()`: PHP collects cycles on its own again.
fn gc_enable(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 0, 0, "gc_enable", line)?;
    b.gc_set_enabled(true);
    Ok(Value::Null)
}

/// `gc_disable()`: PHP no longer collects cycles on its own, and still counts its roots.
fn gc_disable(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 0, 0, "gc_disable", line)?;
    b.gc_set_enabled(false);
    Ok(Value::Null)
}

/// `gc_enabled()`: whether PHP collects cycles on its own.
fn gc_enabled(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 0, 0, "gc_enabled", line)?;
    Ok(Value::Bool(b.gc_enabled()))
}

/// `get_class($o)`: the name of the object's class, as declared. With no argument, PHP
/// deprecates it in a method and throws outside one, so both are refused.
fn get_class(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    if args.is_empty() {
        return Err(Refusal::at(
            if b.has_var(b.depth(), b"this") {
                "get_class() with no argument, a deprecation PHP prints"
            } else {
                "get_class() with no argument outside a class, an error PHP throws"
            },
            line,
        ));
    }
    arity(args, 1, 1, "get_class", line)?;
    let o = object_arg(args[0], "get_class", line)?;
    Ok(Value::Str(Str::Page(&b.class_of(o).name)))
}

/// `get_object_vars($o)`: the properties the calling code may reach, by name, in the object's
/// order.
fn get_object_vars(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "get_object_vars", line)?;
    let o = object_arg(args[0], "get_object_vars", line)?;
    let class = b.class_of(o);
    let reached = |i: usize| {
        crate::family::find_prop(at.find, at.scope, class, &class.props[i])
            == crate::family::Prop::Declared(i)
    };
    Ok(Value::Array(b.reached_to_array(o, &reached, b.depth(), line)?))
}

/// `property_exists($object_or_class, $name)`: whether the class declares the property or inherits
/// one not private, static or not, set on the object or not, or the object has one made by that
/// name; false for a name no class has.
fn property_exists(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 2, "property_exists", line)?;
    let class = class_arg(b, at.find, args[0], "property_exists", line)?;
    let name = string_arg(b, args[1], line)?;
    let Some(class) = class else {
        return Ok(Value::Bool(false));
    };
    let made = match args[0] {
        Value::Object(o) => b.has_made_prop(o, &name),
        _ => false,
    };
    let declared = class.declared(&name).is_some()
        || crate::family::static_of(at.find, class, &name).is_some_and(|(decl, i)| {
            std::ptr::eq(decl, class) || decl.statics[i].vis != crate::parse::Visibility::Private
        });
    Ok(Value::Bool(declared || made))
}

/// `method_exists($object_or_class, $name)`: whether the class has the method, its own or
/// inherited, its name read without regard to case; false for a name no class has.
fn method_exists(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 2, "method_exists", line)?;
    let class = class_arg(b, at.find, args[0], "method_exists", line)?;
    let name = string_arg(b, args[1], line)?.to_ascii_lowercase();
    Ok(Value::Bool(
        class.is_some_and(|c| c.method(&name).is_some()),
    ))
}

/// `get_class_methods($object_or_class)`: the names of the class's methods the calling code may
/// call, as declared, its own in the order declared, then those it inherits. A name no class has
/// PHP throws for, so it is refused.
fn get_class_methods(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "get_class_methods", line)?;
    let Some(class) = class_arg(b, at.find, args[0], "get_class_methods", line)? else {
        return Err(no_class("get_class_methods", line));
    };
    let names = b.new_array(b.depth());
    // The methods PHP gives every enum, and every backed one, follow those it declares itself,
    // before those its traits give it.
    let given: &[&'static [u8]] = match (class.kin.kind, class.kin.backing) {
        (ClassKind::Enum, Some(_)) => &[b"cases", b"from", b"tryFrom"],
        (ClassKind::Enum, None) => &[b"cases"],
        _ => &[],
    };
    for (n, m) in class.table.iter().enumerate() {
        if n == class.kin.own_methods as usize {
            for &name in given {
                b.push(names, Value::Str(Str::Page(name)), line)?;
            }
        }
        let found = crate::family::find_method(at.find, at.scope, class, &m.key);
        if matches!(found, crate::family::Method::Found(f) if f.at == m.at) {
            b.push(names, Value::Str(Str::Page(&m.name)), line)?;
        }
    }
    if class.table.len() <= class.kin.own_methods as usize {
        for &name in given {
            b.push(names, Value::Str(Str::Page(name)), line)?;
        }
    }
    Ok(Value::Array(names))
}

/// The class an argument a family's built-in takes names: as [`class_arg`] finds it, a name no
/// class has thrown for as PHP throws, under `name`.
fn family_arg(
    b: &Blocks,
    at: &ClassesAt<'_>,
    v: Value,
    name: &str,
    line: u32,
) -> Result<&'static Class, Refusal> {
    class_arg(b, at.find, v, name, line)?.ok_or_else(|| no_class(name, line))
}

/// What PHP throws where a built-in that takes an object or a class's name is given a name no
/// class has.
fn no_class(name: &str, line: u32) -> Refusal {
    Refusal::throws(
        TYPE_ERROR,
        format!("{name}(): Argument #1 ($object_or_class) must be an object or a valid class name, string given"),
        line,
    )
}

/// `get_parent_class($object_or_class)`: the name of the class's parent, as declared, or false.
/// With no argument PHP deprecates it.
fn get_parent_class(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    if args.is_empty() {
        return Err(Refusal::at(
            "get_parent_class() with no argument, a deprecation PHP prints",
            line,
        ));
    }
    arity(args, 1, 1, "get_parent_class", line)?;
    let class = family_arg(b, at, args[0], "get_parent_class", line)?;
    Ok(match crate::family::parent_of(at.find, class) {
        Some(p) => Value::Str(Str::Page(&p.name)),
        None => Value::Bool(false),
    })
}

/// The class named by the second argument of `is_a` or `is_subclass_of`, by its lowercased name:
/// any string is taken as a name, whether a class has it or not.
fn named_key(b: &Blocks, v: Value, name: &str, line: u32) -> Result<Vec<u8>, Refusal> {
    let Value::Str(s) = v else {
        return Err(Refusal::at(
            format!("{name}() given a class name that is not a string, an error PHP throws"),
            line,
        ));
    };
    let written = b.bytes(s);
    Ok(written
        .strip_prefix(b"\\")
        .unwrap_or(written)
        .to_ascii_lowercase())
}

/// The class `is_a` or `is_subclass_of` asks about: an object's, or, where `strings`, the one a
/// string names; none for a string otherwise, or a name no class has.
fn asked(
    b: &Blocks,
    at: &ClassesAt<'_>,
    v: Value,
    strings: bool,
    name: &str,
    line: u32,
) -> Result<Option<&'static Class>, Refusal> {
    match v {
        Value::Object(o) => Ok(Some(b.class_of(o))),
        Value::Str(_) if strings => class_arg(b, at.find, v, name, line),
        _ => Ok(None),
    }
}

/// Whether a third argument of `is_a` or `is_subclass_of`, given, is true.
fn flag(b: &Blocks, args: &[Value], default: bool, line: u32) -> Result<bool, Refusal> {
    match args.get(2) {
        None => Ok(default),
        Some(Value::Bool(x)) => Ok(*x),
        Some(v) => truthy(b, *v, line),
    }
}

/// `is_a($value, $class, $allow_string = false)`: whether the value is an object of the class,
/// or of one that extends it; a string is asked about only where allowed.
fn is_a(b: &mut Blocks, at: &ClassesAt<'_>, args: &[Value], line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 3, "is_a", line)?;
    let key = named_key(b, args[1], "is_a", line)?;
    let strings = flag(b, args, false, line)?;
    let class = asked(b, at, args[0], strings, "is_a", line)?;
    Ok(Value::Bool(
        class.is_some_and(|c| crate::family::is_a(at.find, c, &key)),
    ))
}

/// `is_subclass_of($value, $class, $allow_string = true)`: whether the value's class extends
/// the class, at any distance, and is not that class itself.
fn is_subclass_of(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 3, "is_subclass_of", line)?;
    let key = named_key(b, args[1], "is_subclass_of", line)?;
    let strings = flag(b, args, true, line)?;
    let class = asked(b, at, args[0], strings, "is_subclass_of", line)?;
    Ok(Value::Bool(class.is_some_and(|c| {
        *c.key != *key && crate::family::is_a(at.find, c, &key)
    })))
}

/// `class_parents($object_or_class)`: the class's parents, nearest first, each keyed by its
/// name. A name no class has PHP warns for.
fn class_parents(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 2, "class_parents", line)?;
    let Some(class) = class_arg(b, at.find, args[0], "class_parents", line)? else {
        return Err(Refusal::at(
            "class_parents() given a name no class has, a warning PHP prints",
            line,
        ));
    };
    let a = b.new_array(b.depth());
    let mut p = crate::family::parent_of(at.find, class);
    while let Some(c) = p {
        let name = Value::Str(Str::Page(&c.name));
        b.set(a, Key::Str(Str::Page(&c.name)), name, line)?;
        p = crate::family::parent_of(at.find, c);
    }
    Ok(Value::Array(a))
}

/// The lowercased name `class_exists` and its kin are asked about: a string, its leading `\`
/// left aside.
fn asked_name(b: &Blocks, args: &[Value], name: &str, line: u32) -> Result<Vec<u8>, Refusal> {
    arity(args, 1, 2, name, line)?;
    let Value::Str(s) = args[0] else {
        return Err(Refusal::at(
            format!("{name}() given something other than a string, an error PHP throws"),
            line,
        ));
    };
    let written = b.bytes(s);
    Ok(written
        .strip_prefix(b"\\")
        .unwrap_or(written)
        .to_ascii_lowercase())
}

/// `class_exists($name)`: whether a class of that name is declared, the request's or PHP's own.
fn class_exists(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    let key = asked_name(b, args, "class_exists", line)?;
    let declared = (at.find)(&key)
        .is_some_and(|c| matches!(c.kin.kind, ClassKind::Class | ClassKind::Enum));
    Ok(Value::Bool(declared || php_class(&key)))
}

/// `enum_exists($name)`: whether an enum of the request's of that name is declared; one of PHP's
/// own names is refused, as whp does not know which of them are enums.
fn enum_exists(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    let key = asked_name(b, args, "enum_exists", line)?;
    if let Some(c) = (at.find)(&key) {
        return Ok(Value::Bool(c.kin.kind == ClassKind::Enum));
    }
    if php_has_class(&key) {
        return Err(Refusal::at("enum_exists() of one of PHP's own", line));
    }
    Ok(Value::Bool(false))
}

/// `interface_exists($name)`: whether an interface of the request's of that name is declared, or
/// is one of PHP's own whp runs; any other of PHP's own names is refused, as whp does not know
/// which of them are interfaces.
fn interface_exists(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    let key = asked_name(b, args, "interface_exists", line)?;
    if crate::interfaces::own(&key).is_some() {
        return Ok(Value::Bool(true));
    }
    if php_has_class(&key) && !php_class(&key) {
        return Err(Refusal::at("interface_exists() of one of PHP's own", line));
    }
    let declared = (at.find)(&key).is_some_and(|c| c.kin.kind == ClassKind::Interface);
    Ok(Value::Bool(declared))
}

/// `trait_exists($name)`: as [`interface_exists`], for traits.
fn trait_exists(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    let key = asked_name(b, args, "trait_exists", line)?;
    if php_has_class(&key) && !php_class(&key) {
        return Err(Refusal::at("trait_exists() of one of PHP's own", line));
    }
    let declared = (at.find)(&key).is_some_and(|c| c.kin.kind == ClassKind::Trait);
    Ok(Value::Bool(declared))
}

/// The class `class_implements` or `class_uses` asks about: an object's, or the one a string
/// names. A name no class has PHP warns for.
fn listed_class(
    b: &Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    name: &str,
    line: u32,
) -> Result<&'static Class, Refusal> {
    arity(args, 1, 2, name, line)?;
    if !matches!(args[0], Value::Object(_) | Value::Str(_)) {
        return Err(Refusal::at(
            format!("{name}() given something other than an object or a string, an error PHP throws"),
            line,
        ));
    }
    class_arg(b, at.find, args[0], name, line)?.ok_or_else(|| {
        Refusal::at(
            format!("{name}() given a name no class has, a warning PHP prints"),
            line,
        )
    })
}

/// An array of `names`, each keyed by itself.
fn named_list(
    b: &mut Blocks,
    names: impl Iterator<Item = &'static [u8]>,
    line: u32,
) -> Result<Value, Refusal> {
    let a = b.new_array(b.depth());
    for n in names {
        b.set(a, Key::Str(Str::Page(n)), Value::Str(Str::Page(n)), line)?;
    }
    Ok(Value::Array(a))
}

/// `class_implements($object_or_class)`: every interface the class implements, those it
/// inherits among them, each keyed by its name.
fn class_implements(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    let class = listed_class(b, at, args, "class_implements", line)?;
    named_list(b, class.kin.interfaces.iter().map(|(_, n)| &**n), line)
}

/// `class_uses($object_or_class)`: the traits the class uses itself, each keyed by its name.
fn class_uses(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    let class = listed_class(b, at, args, "class_uses", line)?;
    named_list(b, class.kin.traits.iter().map(|n| &**n), line)
}

/// `get_declared_classes()`: PHP's own classes, in its order, then the request's, in the order
/// declared.
fn get_declared_classes(
    b: &mut Blocks,
    at: &ClassesAt<'_>,
    args: &[Value],
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 0, 0, "get_declared_classes", line)?;
    let a = b.new_array(b.depth());
    for c in PHP_DECLARED.iter() {
        b.push(a, Value::Str(Str::Page(c)), line)?;
    }
    for c in at.declared.iter().filter(|c| c.kin.kind == ClassKind::Class) {
        b.push(a, Value::Str(Str::Page(&c.name)), line)?;
    }
    Ok(Value::Array(a))
}

/// `array_search($needle, $haystack, $strict)`: the key of the first element equal to the
/// needle, by `==` or, where strict, `===`; false where there is none.
fn array_search(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 3, "array_search", line)?;
    let a = array_arg(args[1], "array_search", line)?;
    let strict = match args.get(2) {
        None => false,
        Some(Value::Null) => return Err(Refusal::at("null passed where a bool is wanted", line)),
        Some(Value::Array(_)) => {
            return Err(Refusal::at("an array passed where a bool is wanted", line));
        }
        Some(v) => truthy(b, *v, line)?,
    };
    for (k, v) in b.entries(a) {
        let found = if strict {
            identical(b, args[0], v, line)?
        } else {
            loose_equal(b, args[0], v, line)?
        };
        if found {
            return Ok(k.value());
        }
    }
    Ok(Value::Bool(false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_and_substitutes() {
        let mut b = Blocks::new();
        let v = htmlspecialchars(
            &mut b,
            &[Value::Str(Str::Page(b"<a href='x'>&\xff"))],
            &mut Vec::new(),
            0,
        )
        .unwrap();
        let Value::Str(s) = v else { panic!() };
        assert_eq!(
            b.bytes(s),
            "&lt;a href=&#039;x&#039;&gt;&amp;\u{FFFD}".as_bytes()
        );
    }
}
