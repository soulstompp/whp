// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! The functions PHP gives every page, as far as whp runs them. A call outside what a function
//! takes here is refused, never answered differently.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::LazyLock;

use crate::Refusal;
use crate::block::Blocks;
use crate::value::{
    ArrayRef, Key, Numeric, Piece, Str, Text, Value, identical, loose_equal, numeric, piece,
    string_fits, to_int, truthy, type_name, whole,
};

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
        _ => return None,
    })
}

/// Whether PHP has a function by this lowercased name that takes a variable by reference, which
/// whp refuses until it has references.
pub fn by_reference(name: &[u8]) -> bool {
    matches!(
        name,
        b"settype"
            | b"sort"
            | b"rsort"
            | b"usort"
            | b"uasort"
            | b"uksort"
            | b"ksort"
            | b"krsort"
            | b"asort"
            | b"arsort"
            | b"natsort"
            | b"natcasesort"
            | b"shuffle"
            | b"array_multisort"
            | b"array_push"
            | b"array_pop"
            | b"array_shift"
            | b"array_unshift"
            | b"array_splice"
            | b"array_walk"
            | b"preg_match"
            | b"preg_match_all"
            | b"end"
            | b"reset"
            | b"next"
            | b"prev"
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
        v => Ok(text(b, piece(v, line)?)),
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

fn count(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "count", line)?;
    Ok(Value::Int(b.len(array_arg(args[0], "count", line)?) as i64))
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
            out.extend_from_slice(&text(b, piece(v, line)?));
            string_fits(out.len(), line)?;
        }
        out
    };
    Ok(Value::Str(b.adopt(out)))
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
            return Err(Refusal::at("str_repeat() with a negative count", line));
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
    Ok(Value::Str(b.adopt(out)))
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
    Ok(Value::Str(b.adopt(out)))
}

fn array_keys(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "array_keys", line)?;
    let a = array_arg(args[0], "array_keys", line)?;
    let keys = b.new_array();
    for (k, _) in b.entries(a) {
        b.push(keys, k.value(), line)?;
    }
    Ok(Value::Array(keys))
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
            identical(b, args[0], v)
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
        return Err(Refusal::at("division by zero", line));
    }
    x.checked_div(y)
        .map(Value::Int)
        .ok_or_else(|| Refusal::at("intdiv() past the int range", line))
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

/// A value as `var_dump` writes it, its later lines indented by `pad`.
fn dump(b: &Blocks, v: Value, pad: usize, out: &mut Vec<u8>) {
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
            out.extend_from_slice(b"array(");
            out.extend_from_slice(Text::of_int(b.len(a) as i64).bytes());
            out.extend_from_slice(b") {\n");
            for (k, e) in b.entries(a) {
                spaces(out, pad + 2);
                out.push(b'[');
                if matches!(k, Key::Str(_)) {
                    out.push(b'"');
                    key_text(b, k, out);
                    out.push(b'"');
                } else {
                    key_text(b, k, out);
                }
                out.extend_from_slice(b"]=>\n");
                spaces(out, pad + 2);
                dump(b, e, pad + 2, out);
            }
            spaces(out, pad);
            out.extend_from_slice(b"}\n");
        }
    }
}

/// A string in single quotes, as `var_export` writes it. One holding a NUL byte, which PHP writes
/// as a concatenation, is refused.
fn quoted(s: &[u8], out: &mut Vec<u8>, line: u32) -> Result<(), Refusal> {
    if s.contains(&0) {
        return Err(Refusal::at(
            "var_export() of a string holding a NUL byte",
            line,
        ));
    }
    out.push(b'\'');
    for &c in s {
        if c == b'\'' || c == b'\\' {
            out.push(b'\\');
        }
        out.push(c);
    }
    out.push(b'\'');
    Ok(())
}

/// A value as `var_export` writes it, its later lines indented by `pad`.
fn export(b: &Blocks, v: Value, pad: usize, out: &mut Vec<u8>, line: u32) -> Result<(), Refusal> {
    match v {
        Value::Null => out.extend_from_slice(b"NULL"),
        Value::Bool(x) => out.extend_from_slice(if x { b"true" } else { b"false" }),
        Value::Int(i) => out.extend_from_slice(Text::of_int(i).bytes()),
        Value::Float(x) => crate::print::export(x, out),
        Value::Str(s) => quoted(b.bytes(s), out, line)?,
        Value::Array(a) => {
            out.extend_from_slice(b"array (\n");
            for (k, e) in b.entries(a) {
                spaces(out, pad + 2);
                match k {
                    Key::Int(i) => out.extend_from_slice(Text::of_int(i).bytes()),
                    Key::Str(s) => quoted(b.bytes(s), out, line)?,
                }
                out.extend_from_slice(b" => ");
                if matches!(e, Value::Array(_)) {
                    out.push(b'\n');
                    spaces(out, pad + 2);
                }
                export(b, e, pad + 2, out, line)?;
                out.extend_from_slice(b",\n");
            }
            spaces(out, pad);
            out.push(b')');
        }
    }
    Ok(())
}

/// A value as `print_r` writes it, an array's lines indented by `pad`.
fn print_r_value(
    b: &Blocks,
    v: Value,
    pad: usize,
    out: &mut Vec<u8>,
    line: u32,
) -> Result<(), Refusal> {
    let Value::Array(a) = v else {
        out.extend_from_slice(&text(b, piece(v, line)?));
        return Ok(());
    };
    out.extend_from_slice(b"Array\n");
    spaces(out, pad);
    out.extend_from_slice(b"(\n");
    for (k, e) in b.entries(a) {
        spaces(out, pad + 4);
        out.push(b'[');
        key_text(b, k, out);
        out.extend_from_slice(b"] => ");
        print_r_value(b, e, pad + 8, out, line)?;
        out.push(b'\n');
    }
    spaces(out, pad);
    out.extend_from_slice(b")\n");
    Ok(())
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
        dump(b, *v, 0, out);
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
    export(b, args[0], 0, &mut text, line)?;
    if returns_text(b, args, line)? {
        return Ok(Value::Str(b.adopt(text)));
    }
    out.extend_from_slice(&text);
    Ok(Value::Null)
}

fn print_r(b: &mut Blocks, args: &[Value], out: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 2, "print_r", line)?;
    let mut text = Vec::new();
    print_r_value(b, args[0], 0, &mut text, line)?;
    if returns_text(b, args, line)? {
        return Ok(Value::Str(b.adopt(text)));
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
        v => Ok(Value::Str(b.concat(&[piece(v, line)?], false, line)?)),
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

fn gettype(_: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "gettype", line)?;
    let name: &'static [u8] = match args[0] {
        Value::Null => b"NULL",
        Value::Bool(_) => b"boolean",
        Value::Int(_) => b"integer",
        Value::Float(_) => b"double",
        Value::Str(_) => b"string",
        Value::Array(_) => b"array",
    };
    Ok(Value::Str(Str::Page(name)))
}

fn get_debug_type(
    _: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "get_debug_type", line)?;
    Ok(Value::Str(Str::Page(type_name(args[0]).as_bytes())))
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
