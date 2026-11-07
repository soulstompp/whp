// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! Values, as a request holds them. A string or an array names where it lies: in the page, for a
//! literal, or in one of the request's blocks ([`Blocks`]). A value holds no reference into a
//! block, so it is read through the blocks.
//!
//! An array is shared between its holders and copied before a holder writes to it, so each holder
//! sees an array of its own, as PHP's arrays behave. Its count of holders covers a variable, an
//! element of another array, a slot of the operand stack, or a loop walking it. A count too high
//! costs a copy and never an answer; a count too low would let one holder's write reach another.

use std::cmp::Ordering;
use std::io::Write as _;

use crate::Refusal;
use crate::block::Blocks;

/// PHP's default `memory_limit`, 128M, in bytes: PHP holds no string this long or longer under it.
pub const STRING_LIMIT: usize = 134_217_728;

/// The most elements one array holds under PHP 8.5's default `memory_limit`.
pub const ARRAY_LIMIT: usize = 4_194_304;

/// Refuses a string of `len` bytes, which PHP could not hold under its `memory_limit` either.
pub fn string_fits(len: usize, line: u32) -> Result<(), Refusal> {
    if len >= STRING_LIMIT {
        return Err(Refusal::at(
            "a string longer than PHP's memory_limit holds",
            line,
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Str(Str),
    Array(ArrayRef),
}

/// Where a string's bytes lie.
#[derive(Clone, Copy, Debug)]
pub enum Str {
    /// In a page, kept as long as the process.
    Page(&'static [u8]),
    /// In a block.
    Made(Span),
}

/// A string in a block: the block's depth, the call that made the block, the place in it, and
/// the bytes from `at`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub block: u32,
    pub call: u32,
    pub place: u32,
    pub at: u32,
    pub len: u32,
}

impl Str {
    pub fn len(self) -> usize {
        match self {
            Str::Page(b) => b.len(),
            Str::Made(s) => s.len as usize,
        }
    }
}

/// An array in a block: the block's depth, the call that made the block, and its slot there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayRef {
    pub block: u32,
    pub call: u32,
    pub slot: u32,
}

#[derive(Clone, Copy, Debug)]
pub enum Key {
    Int(i64),
    Str(Str),
}

impl Key {
    pub fn value(self) -> Value {
        match self {
            Key::Int(i) => Value::Int(i),
            Key::Str(s) => Value::Str(s),
        }
    }
}

/// A value as text, as `echo` writes it and a concatenation joins it: a string, or an int, written
/// where it goes.
#[derive(Clone, Copy, Debug)]
pub enum Piece {
    Str(Str),
    Int(i64),
}

/// An int in decimal, written into `buf`.
pub fn int_text(i: i64, buf: &mut [u8; 20]) -> &[u8] {
    let mut w = &mut buf[..];
    let _ = write!(w, "{i}");
    let n = 20 - w.len();
    &buf[..n]
}

/// Every byte as a string of one byte, which a string offset reads.
static BYTES: [u8; 256] = {
    let mut b = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        b[i] = i as u8;
        i += 1;
    }
    b
};

/// The string of one byte.
pub fn byte(b: u8) -> Str {
    Str::Page(&BYTES[b as usize..b as usize + 1])
}

// ---------------------------------------------------------------------------------------------
// Conversions

pub fn truthy(b: &Blocks, v: Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(x) => x,
        Value::Int(i) => i != 0,
        Value::Str(s) => {
            let s = b.bytes(s);
            !(s.is_empty() || s == b"0")
        }
        Value::Array(a) => b.len(a) > 0,
    }
}

pub fn type_name(v: Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Int(_) => "int",
        Value::Str(_) => "string",
        Value::Array(_) => "array",
    }
}

/// A value as text: what `echo` prints.
pub fn piece(v: Value, line: u32) -> Result<Piece, Refusal> {
    Ok(match v {
        Value::Null | Value::Bool(false) => Piece::Str(Str::Page(b"")),
        Value::Bool(true) => Piece::Str(Str::Page(b"1")),
        Value::Int(i) => Piece::Int(i),
        Value::Str(s) => Piece::Str(s),
        Value::Array(_) => return Err(Refusal::at("an array written as text", line)),
    })
}

/// How a string reads as a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Numeric {
    Int(i64),
    /// Numeric, but a float: whp does not hold floats yet.
    Float,
    /// A number followed by other text.
    Leading,
    No,
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// A numeric string, as the manual defines one: whitespace, a sign, digits with an optional
/// fraction and exponent, whitespace.
pub fn numeric(s: &[u8]) -> Numeric {
    let mut i = s.iter().take_while(|&&b| is_ws(b)).count();
    let start = i;
    if matches!(s.get(i), Some(b'+') | Some(b'-')) {
        i += 1;
    }
    let int_digits = s[i..].iter().take_while(|b| b.is_ascii_digit()).count();
    i += int_digits;
    let mut float = false;
    let mut frac_digits = 0;
    if s.get(i) == Some(&b'.') {
        frac_digits = s[i + 1..].iter().take_while(|b| b.is_ascii_digit()).count();
        if int_digits + frac_digits > 0 {
            float = true;
            i += 1 + frac_digits;
        }
    }
    if int_digits + frac_digits == 0 {
        return Numeric::No;
    }
    if matches!(s.get(i), Some(b'e') | Some(b'E')) {
        let mut j = i + 1;
        if matches!(s.get(j), Some(b'+') | Some(b'-')) {
            j += 1;
        }
        let exp = s[j..].iter().take_while(|b| b.is_ascii_digit()).count();
        if exp > 0 {
            float = true;
            i = j + exp;
        }
    }
    let number_end = i;
    i += s[i..].iter().take_while(|&&b| is_ws(b)).count();
    if i < s.len() {
        return Numeric::Leading;
    }
    if float {
        return Numeric::Float;
    }
    match std::str::from_utf8(&s[start..number_end])
        .ok()
        .and_then(|t| t.parse::<i64>().ok())
    {
        Some(n) => Numeric::Int(n),
        None => Numeric::Float,
    }
}

/// A value as an int operand of arithmetic.
pub fn to_int_operand(b: &Blocks, v: Value, line: u32) -> Result<i64, Refusal> {
    match v {
        Value::Null => Ok(0),
        Value::Bool(x) => Ok(x as i64),
        Value::Int(i) => Ok(i),
        Value::Str(s) => match numeric(b.bytes(s)) {
            Numeric::Int(i) => Ok(i),
            Numeric::Float => Err(Refusal::at("floats", line)),
            Numeric::Leading => Err(Refusal::at("a string that only starts with a number", line)),
            Numeric::No => Err(Refusal::at("arithmetic on a non-numeric string", line)),
        },
        Value::Array(_) => Err(Refusal::at("arithmetic on an array", line)),
    }
}

/// A value used as an array key.
pub fn to_key(b: &Blocks, v: Value, line: u32) -> Result<Key, Refusal> {
    match v {
        Value::Int(i) => Ok(Key::Int(i)),
        Value::Bool(x) => Ok(Key::Int(x as i64)),
        Value::Str(s) => Ok(match int_key(b.bytes(s)) {
            Some(n) => Key::Int(n),
            None => Key::Str(s),
        }),
        Value::Null => Err(Refusal::at("null as an array key", line)),
        Value::Array(_) => Err(Refusal::at("an array as an array key", line)),
    }
}

/// The int a string key becomes: a whole decimal int, written the one way PHP writes it.
pub fn int_key(s: &[u8]) -> Option<i64> {
    let digits = s.strip_prefix(b"-").unwrap_or(s);
    let canonical = !digits.is_empty()
        && digits.iter().all(u8::is_ascii_digit)
        && (digits == b"0" && s.len() == 1 || digits[0] != b'0');
    if !canonical {
        return None;
    }
    std::str::from_utf8(s).ok()?.parse::<i64>().ok()
}

// ---------------------------------------------------------------------------------------------
// Comparison, as the manual's comparison table sets it out

/// `a <=> b`, or none where two arrays cannot be compared.
pub fn compare(b: &Blocks, x: Value, y: Value, line: u32) -> Result<Option<Ordering>, Refusal> {
    use Value::*;
    Ok(Some(match (x, y) {
        (Null, Str(s)) => compare_strings(b"", b.bytes(s), line)?,
        (Str(s), Null) => compare_strings(b.bytes(s), b"", line)?,
        (Bool(_) | Null, _) | (_, Bool(_) | Null) => truthy(b, x).cmp(&truthy(b, y)),
        (Int(i), Int(j)) => i.cmp(&j),
        (Int(i), Str(s)) => {
            let s = b.bytes(s);
            match numeric(s) {
                Numeric::Int(j) => i.cmp(&j),
                Numeric::Float => return Err(Refusal::at("comparing with a float", line)),
                _ => i.to_string().as_bytes().cmp(s),
            }
        }
        (Str(s), Int(j)) => {
            let s = b.bytes(s);
            match numeric(s) {
                Numeric::Int(i) => i.cmp(&j),
                Numeric::Float => return Err(Refusal::at("comparing with a float", line)),
                _ => s.cmp(j.to_string().as_bytes()),
            }
        }
        (Str(s), Str(t)) => compare_strings(b.bytes(s), b.bytes(t), line)?,
        (Array(p), Array(q)) => return compare_arrays(b, p, q, line),
        (Array(_), _) => Ordering::Greater,
        (_, Array(_)) => Ordering::Less,
    }))
}

fn compare_strings(x: &[u8], y: &[u8], line: u32) -> Result<Ordering, Refusal> {
    match (numeric(x), numeric(y)) {
        (Numeric::Int(a), Numeric::Int(b)) => Ok(a.cmp(&b)),
        (Numeric::Int(_) | Numeric::Float, Numeric::Int(_) | Numeric::Float) => {
            Err(Refusal::at("comparing numeric strings as floats", line))
        }
        _ => Ok(x.cmp(y)),
    }
}

fn compare_arrays(
    b: &Blocks,
    x: ArrayRef,
    y: ArrayRef,
    line: u32,
) -> Result<Option<Ordering>, Refusal> {
    match b.len(x).cmp(&b.len(y)) {
        Ordering::Equal => {}
        o => return Ok(Some(o)),
    }
    for (k, v) in b.entries(x) {
        let Some(w) = b.get(y, k) else {
            return Ok(None);
        };
        match compare(b, v, w, line)? {
            Some(Ordering::Equal) => {}
            other => return Ok(other),
        }
    }
    Ok(Some(Ordering::Equal))
}

/// `a == b`.
pub fn loose_equal(b: &Blocks, x: Value, y: Value, line: u32) -> Result<bool, Refusal> {
    Ok(compare(b, x, y, line)? == Some(Ordering::Equal))
}

/// `a === b`: the same type and the same value; arrays hold the same pairs in the same order.
pub fn identical(b: &Blocks, x: Value, y: Value) -> bool {
    use Value::*;
    match (x, y) {
        (Null, Null) => true,
        (Bool(p), Bool(q)) => p == q,
        (Int(p), Int(q)) => p == q,
        (Str(p), Str(q)) => b.bytes(p) == b.bytes(q),
        (Array(p), Array(q)) => {
            let (ex, ey) = (b.entries(p), b.entries(q));
            ex.len() == ey.len()
                && ex.iter().zip(&ey).all(|((kx, vx), (ky, vy))| {
                    let same_key = match (kx, ky) {
                        (Key::Int(i), Key::Int(j)) => i == j,
                        (Key::Str(s), Key::Str(t)) => b.bytes(*s) == b.bytes(*t),
                        _ => false,
                    };
                    same_key && identical(b, *vx, *vy)
                })
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_strings() {
        assert_eq!(numeric(b" 7"), Numeric::Int(7));
        assert_eq!(numeric(b"7 "), Numeric::Int(7));
        assert_eq!(numeric(b"1e1"), Numeric::Float);
        assert_eq!(numeric(b"9a"), Numeric::Leading);
        assert_eq!(numeric(b"abc"), Numeric::No);
        assert_eq!(numeric(b""), Numeric::No);
    }

    #[test]
    fn only_canonical_int_strings_become_int_keys() {
        assert_eq!(int_key(b"8"), Some(8));
        assert_eq!(int_key(b"-5"), Some(-5));
        assert_eq!(int_key(b"0"), Some(0));
        assert_eq!(int_key(b"08"), None);
        assert_eq!(int_key(b"-0"), None);
        assert_eq!(int_key(b""), None);
    }

    #[test]
    fn a_copy_is_written_apart() {
        let mut b = Blocks::new();
        let a = b.new_array();
        b.push(a, Value::Int(1), 0).unwrap();
        let c = b.copy(a);
        b.push(c, Value::Int(2), 0).unwrap();
        assert_eq!((b.len(a), b.len(c)), (1, 2));
    }

    #[test]
    fn the_next_key_follows_the_largest_int_key() {
        let mut b = Blocks::new();
        let a = b.new_array();
        b.set(a, Key::Int(-5), Value::Null, 0).unwrap();
        b.push(a, Value::Null, 0).unwrap();
        assert!(b.get(a, Key::Int(-4)).is_some());
    }

    #[test]
    fn ints_are_written_in_decimal() {
        for i in [0, -1, 42, i64::MIN, i64::MAX] {
            assert_eq!(int_text(i, &mut [0; 20]), i.to_string().as_bytes());
        }
    }
}
