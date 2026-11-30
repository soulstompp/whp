// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Values, as a request holds them. A string or an array names where it lies: in the page, for a
//! literal, or in one of the request's blocks ([`Blocks`]). A value holds no reference into a
//! block, so it is read through the blocks.
//!
//! An array is shared between its holders and copied before a holder writes to it, so each holder
//! sees an array of its own, as PHP's arrays behave. Its count of holders covers a variable, an
//! element of another array, an object's property, a slot of the operand stack, or a loop walking
//! it, and is exact: an array kept by a count too high keeps the objects it holds.
//!
//! An object is a handle: every holder of one names the same object, in the request's table of
//! objects, and a write through any of them is seen by all.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::io::Write as _;

use crate::Refusal;
use crate::block::{Blocks, E_DEPRECATED, E_WARNING};

#[derive(Clone, Copy, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Str),
    Array(ArrayRef),
    Object(ObjRef),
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ArrayRef {
    pub block: u32,
    pub call: u32,
    pub slot: u32,
}

/// A reference, named by its place in the request's table of cells and the generation it was
/// made in: a cell freed and made again has a new generation, so an old name of it never reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellRef {
    pub index: u32,
    pub generation: u32,
}

/// An object, named by its place in the request's table of objects and the generation it was
/// made in, as a cell is named. Its id is its place plus one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ObjRef {
    pub index: u32,
    pub generation: u32,
}

/// What a variable and an array's element hold: a value of their own, or a reference they share
/// with its other holders. The operand stack holds values only.
#[derive(Clone, Copy, Debug)]
pub enum Slot {
    Val(Value),
    Ref(CellRef),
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

/// A value as text, as `echo` writes it and a concatenation joins it: a string, or the digits of a
/// number, written where they go.
#[derive(Clone, Debug)]
pub enum Piece {
    Str(Str),
    Text(Text),
}

/// A number's digits as echo writes them: held in place where they are this short, as an int's
/// always are and a float's are at every precision up to twenty-four digits.
const SHORT: usize = 32;

/// A number's digits as echo writes them.
#[derive(Clone, Debug)]
pub enum Text {
    Short { buf: [u8; SHORT], len: u8 },
    Long(Box<[u8]>),
}

impl Text {
    pub fn of_int(i: i64) -> Text {
        let mut buf = [0; SHORT];
        let mut w = &mut buf[..];
        let _ = write!(w, "{i}");
        let len = (SHORT - w.len()) as u8;
        Text::Short { buf, len }
    }

    /// A float's digits at a precision setting holding `precision`.
    pub fn of_float(x: f64, precision: i64) -> Text {
        let mut out = Vec::with_capacity(SHORT);
        crate::print::at_precision(x, precision, &mut out);
        if out.len() > SHORT {
            return Text::Long(out.into_boxed_slice());
        }
        let mut buf = [0; SHORT];
        buf[..out.len()].copy_from_slice(&out);
        Text::Short {
            buf,
            len: out.len() as u8,
        }
    }

    pub fn bytes(&self) -> &[u8] {
        match self {
            Text::Short { buf, len } => &buf[..*len as usize],
            Text::Long(b) => b,
        }
    }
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

/// What PHP 8.5 warns of NAN taken as a bool and as a string.
const NAN_BOOL: &str = "unexpected NAN value was coerced to bool";
const NAN_STRING: &str = "unexpected NAN value was coerced to string";

/// What PHP 8.5 warns of NAN made an array, an object or null by a cast or `settype()`.
pub fn nan_made(b: &Blocks, v: Value, what: &str, line: u32) {
    if matches!(v, Value::Float(x) if x.is_nan()) {
        b.note(
            E_WARNING,
            format!("unexpected NAN value was coerced to {what}"),
            line,
        );
    }
}

/// What PHP warns of an array taken as a string.
pub const ARRAY_TO_STRING: &str = "Array to string conversion";

/// A value as a condition. NAN is true, with PHP 8.5's warning.
pub fn truthy(b: &Blocks, v: Value, line: u32) -> Result<bool, Refusal> {
    if matches!(v, Value::Float(x) if x.is_nan()) {
        b.note(E_WARNING, NAN_BOOL, line);
    }
    Ok(truth(b, v))
}

/// A value as a bool, as a comparison takes it, with no word.
fn truth(b: &Blocks, v: Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(x) => x,
        Value::Int(i) => i != 0,
        Value::Float(x) => x != 0.0,
        Value::Str(s) => {
            let s = b.bytes(s);
            !(s.is_empty() || s == b"0")
        }
        Value::Array(a) => b.len(a) > 0,
        Value::Object(_) => true,
    }
}

fn nan_as(what: &str, line: u32) -> Refusal {
    Refusal::at(format!("NAN as {what}, which PHP warns about"), line)
}

pub fn type_name(v: Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Int(_) => "int",
        Value::Float(_) => "float",
        Value::Str(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// What an object with `__toString` meets where whp does not call it: written as text, or
/// compared with a string.
pub const UNCALLED_TO_STRING: &str = "an object with __toString where whp does not call it";

/// Whether object `o`'s class has `__toString`, and so implements `Stringable`.
pub fn stringable(b: &Blocks, o: ObjRef) -> bool {
    b.class_of(o)
        .kin
        .interfaces
        .iter()
        .any(|(k, _)| **k == *b"stringable")
}

/// A value as text: what `echo` prints, NAN and an array with PHP's warning. An object with
/// `__toString` is refused here; the machine calls it where it can before.
pub fn text_piece(b: &Blocks, v: Value, line: u32) -> Result<Piece, Refusal> {
    match v {
        Value::Object(o) if stringable(b, o) => Err(Refusal::at(UNCALLED_TO_STRING, line)),
        Value::Float(x) if x.is_nan() => {
            b.note(E_WARNING, NAN_STRING, line);
            Ok(Piece::Str(Str::Page(b"NAN")))
        }
        Value::Array(_) => {
            b.note(E_WARNING, ARRAY_TO_STRING, line);
            Ok(Piece::Str(Str::Page(b"Array")))
        }
        v => piece(v, b.precision, line),
    }
}

/// A value as text, as [`text_piece`] writes it, for a value that is no object of a class with
/// `__toString`, NAN or an array, a float at `precision`.
fn piece(v: Value, precision: i64, line: u32) -> Result<Piece, Refusal> {
    Ok(match v {
        Value::Null | Value::Bool(false) => Piece::Str(Str::Page(b"")),
        Value::Bool(true) => Piece::Str(Str::Page(b"1")),
        Value::Int(i) => Piece::Text(Text::of_int(i)),
        Value::Float(x) if x.is_nan() => return Err(nan_as("text", line)),
        Value::Float(x) => Piece::Text(Text::of_float(x, precision)),
        Value::Str(s) => Piece::Str(s),
        Value::Array(_) => return Err(Refusal::at("an array written as text", line)),
        Value::Object(_) => return Err(object_as("a string", "an error PHP throws", line)),
    })
}

/// How a string reads as a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Numeric {
    Int(i64),
    Float(f64),
    /// A number followed by other text.
    Leading,
    No,
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// The number at the start of `s`, after its whitespace, and where it ends: an int, or a float
/// where it has a fraction or an exponent or will not fit an int.
fn leading(s: &[u8]) -> Option<(Num, usize)> {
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
        return None;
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
    let text = std::str::from_utf8(&s[start..i]).ok()?;
    let n = match (float, text.parse::<i64>()) {
        (false, Ok(n)) => Num::Int(n),
        _ => Num::Float(text.parse::<f64>().ok()?),
    };
    Some((n, i))
}

/// A numeric string, as the manual defines one: whitespace, a sign, digits with an optional
/// fraction and exponent, whitespace.
pub fn numeric(s: &[u8]) -> Numeric {
    let Some((n, end)) = leading(s) else {
        return Numeric::No;
    };
    if end + s[end..].iter().take_while(|&&b| is_ws(b)).count() < s.len() {
        return Numeric::Leading;
    }
    match n {
        Num::Int(i) => Numeric::Int(i),
        Num::Float(x) => Numeric::Float(x),
    }
}

/// The int a string starts with where other text follows it: none where it starts with no
/// number, or with one written as a float or past the int range.
pub fn leading_int(s: &[u8]) -> Option<i64> {
    match (numeric(s), leading(s)) {
        (Numeric::Leading, Some((Num::Int(i), _))) => Some(i),
        _ => None,
    }
}

/// A number, as arithmetic takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    Int(i64),
    Float(f64),
}

impl Num {
    pub fn float(self) -> f64 {
        match self {
            Num::Int(i) => i as f64,
            Num::Float(x) => x,
        }
    }

    pub fn value(self) -> Value {
        match self {
            Num::Int(i) => Value::Int(i),
            Num::Float(x) => Value::Float(x),
        }
    }
}

/// A value as an operand of arithmetic.
pub fn to_number(b: &Blocks, v: Value, line: u32) -> Result<Num, Refusal> {
    match v {
        Value::Null => Ok(Num::Int(0)),
        Value::Bool(x) => Ok(Num::Int(x as i64)),
        Value::Int(i) => Ok(Num::Int(i)),
        Value::Float(x) => Ok(Num::Float(x)),
        Value::Str(s) => match numeric(b.bytes(s)) {
            Numeric::Int(i) => Ok(Num::Int(i)),
            Numeric::Float(x) => Ok(Num::Float(x)),
            Numeric::Leading => {
                b.note(E_WARNING, NON_NUMERIC, line);
                Ok(leading(b.bytes(s)).expect("a leading number").0)
            }
            Numeric::No => Err(Refusal::at("arithmetic on a non-numeric string", line)),
        },
        Value::Array(_) => Err(Refusal::at("arithmetic on an array", line)),
        Value::Object(_) => Err(Refusal::at(
            "arithmetic on an object, an error PHP throws",
            line,
        )),
    }
}

/// The floats that truncate to an int: from -2^63 up to, not including, 2^63.
pub const INT_RANGE: std::ops::Range<f64> = (i64::MIN as f64)..-(i64::MIN as f64);

/// A float as an int, where PHP converts it without a word: a whole number in range.
pub fn whole(x: f64, line: u32) -> Result<i64, Refusal> {
    if x.is_finite() && x.fract() == 0.0 && INT_RANGE.contains(&x) {
        Ok(x as i64)
    } else if x.is_finite() && INT_RANGE.contains(&x) {
        Err(Refusal::at(
            "a float with a fraction where an int is wanted, which PHP deprecates",
            line,
        ))
    } else {
        Err(Refusal::at(
            "a float that is no int where an int is wanted, which PHP warns about or deprecates",
            line,
        ))
    }
}

/// What PHP warns of a string that only starts with a number, taken as one.
pub const NON_NUMERIC: &str = "A non-numeric value encountered";

/// A float as PHP's messages write it: the fewest digits that read back.
fn float_shown(x: f64) -> Vec<u8> {
    let mut out = Vec::new();
    crate::print::shortest(x, &mut out);
    out
}

/// The int PHP casts a float to that is no int: its whole part wrapped into the int range, 0
/// for NAN and the infinities.
fn wrapped(x: f64) -> i64 {
    if !x.is_finite() {
        return 0;
    }
    let span = 18_446_744_073_709_551_616.0_f64;
    let mut m = x.trunc() % span;
    if m < 0.0 {
        m += span;
    }
    (m as u64) as i64
}

/// The warning PHP raises for a float that is no int, cast to one.
fn not_representable(x: f64) -> Vec<u8> {
    [
        &b"The float "[..],
        &float_shown(x),
        b" is not representable as an int, cast occurred",
    ]
    .concat()
}

/// `x` as an int where PHP converts it implicitly, an operand of `%` or a bitwise operator, an
/// array key or a function's int parameter: a whole number in range as it is; one with a
/// fraction truncated, with PHP's deprecation; one out of range wrapped, with its warning; NAN
/// 0, with both.
pub fn implicit_int(b: &Blocks, x: f64, line: u32) -> i64 {
    if x.is_finite() && INT_RANGE.contains(&x) {
        if x.fract() != 0.0 {
            let text = [
                &b"Implicit conversion from float "[..],
                &float_shown(x),
                b" to int loses precision",
            ]
            .concat();
            b.note(E_DEPRECATED, text, line);
        }
        return x as i64;
    }
    b.note(E_WARNING, not_representable(x), line);
    if x.is_nan() {
        b.note(
            E_DEPRECATED,
            "Implicit conversion from float NAN to int loses precision",
            line,
        );
    }
    wrapped(x)
}

/// A numeric string `s` that reads as the float `x`, as an int where PHP converts it
/// implicitly: a whole number in range as it is, any other truncated to the int range, with
/// PHP's deprecation naming the string.
pub fn implicit_int_of_text(b: &Blocks, s: &[u8], x: f64, line: u32) -> i64 {
    if !(x.is_finite() && x.fract() == 0.0 && INT_RANGE.contains(&x)) {
        let text = [
            &b"Implicit conversion from float-string \""[..],
            s,
            b"\" to int loses precision",
        ]
        .concat();
        b.note(E_DEPRECATED, text, line);
    }
    x as i64
}

/// A float, or the numeric string `text` that reads as it, as a function's int parameter takes
/// it: one in the int range as [`implicit_int`] and [`implicit_int_of_text`] take it; any other
/// refused, as PHP throws for it.
pub fn int_param(b: &Blocks, x: f64, text: Option<&[u8]>, line: u32) -> Result<i64, Refusal> {
    if !(x.is_finite() && INT_RANGE.contains(&x)) {
        return whole(x, line);
    }
    Ok(match text {
        Some(s) => implicit_int_of_text(b, s, x, line),
        None => implicit_int(b, x, line),
    })
}

/// A value as an int operand: of `%`, of the bitwise operators. A string that only starts with
/// a number is taken as that number, with PHP's warning.
pub fn to_int_operand(b: &Blocks, v: Value, line: u32) -> Result<i64, Refusal> {
    let text = match v {
        Value::Str(s) => Some(b.bytes(s)),
        _ => None,
    };
    Ok(match (to_number(b, v, line)?, text) {
        (Num::Int(i), _) => i,
        (Num::Float(x), Some(s)) => implicit_int_of_text(b, s, x, line),
        (Num::Float(x), None) => implicit_int(b, x, line),
    })
}

/// `(int)`: a float truncated, a string's leading number, saturating, or 0 where it reads as an
/// infinity, anything else as PHP casts it.
pub fn to_int(b: &Blocks, v: Value, line: u32) -> Result<i64, Refusal> {
    Ok(match v {
        Value::Null => 0,
        Value::Bool(x) => x as i64,
        Value::Int(i) => i,
        Value::Float(x) => float_to_int(b, x, line),
        Value::Str(s) => match leading(b.bytes(s)) {
            None => 0,
            Some((Num::Int(i), _)) => i,
            Some((Num::Float(x), _)) if !x.is_finite() => 0,
            Some((Num::Float(x), _)) => x as i64,
        },
        Value::Array(a) => (b.len(a) > 0) as i64,
        Value::Object(o) => {
            b.note(crate::block::E_WARNING, not_converted(b, o, "int"), line);
            1
        }
    })
}

/// A float cast to an int: truncated; out of range wrapped, NAN and the infinities 0, each with
/// PHP 8.5's warning.
pub fn float_to_int(b: &Blocks, x: f64, line: u32) -> i64 {
    if x.is_finite() && INT_RANGE.contains(&x) {
        x as i64
    } else {
        b.note(E_WARNING, not_representable(x), line);
        wrapped(x)
    }
}

/// `(float)`: a string's leading number, a zero written with a minus as -0.0, anything else as
/// PHP casts it: an object as 1, with PHP's warning.
pub fn to_float(b: &Blocks, v: Value, line: u32) -> Result<f64, Refusal> {
    Ok(match v {
        Value::Null => 0.0,
        Value::Bool(x) => x as i64 as f64,
        Value::Int(i) => i as f64,
        Value::Float(x) => x,
        Value::Str(s) => {
            let s = b.bytes(s);
            match leading(s) {
                None => 0.0,
                Some((Num::Int(0), _)) if s.iter().find(|&&c| !is_ws(c)) == Some(&b'-') => -0.0,
                Some((n, _)) => n.float(),
            }
        }
        Value::Array(a) => (b.len(a) > 0) as i64 as f64,
        Value::Object(o) => {
            b.note(crate::block::E_WARNING, not_converted(b, o, "float"), line);
            1.0
        }
    })
}

/// An object converted to a scalar it has no conversion to: what PHP says there, `how`.
pub fn object_as(to: &str, how: &str, line: u32) -> Refusal {
    Refusal::at(format!("an object converted to {to}, {how}"), line)
}

/// What PHP 8.5 deprecates of null as an array key.
pub const NULL_KEY: &str =
    "Using null as an array offset is deprecated, use an empty string instead";

/// What PHP says of object `o` taken as an `int` or a `float`, which it has no conversion to.
pub fn not_converted(b: &Blocks, o: ObjRef, to: &str) -> Vec<u8> {
    let class = &b.class_of(o).name;
    let mut m = b"Object of class ".to_vec();
    m.extend_from_slice(class.split(|&c| c == 0).next().unwrap_or(class));
    m.extend_from_slice(b" could not be converted to ");
    m.extend_from_slice(to.as_bytes());
    m
}

/// A value used as an array key: a float as an int, null as the empty string, each with what
/// PHP raises on the way.
pub fn to_key(b: &Blocks, v: Value, line: u32) -> Result<Key, Refusal> {
    match v {
        Value::Int(i) => Ok(Key::Int(i)),
        Value::Bool(x) => Ok(Key::Int(x as i64)),
        Value::Float(x) => Ok(Key::Int(implicit_int(b, x, line))),
        Value::Str(s) => Ok(match int_key(b.bytes(s)) {
            Some(n) => Key::Int(n),
            None => Key::Str(s),
        }),
        Value::Null => {
            b.note(E_DEPRECATED, NULL_KEY, line);
            Ok(Key::Str(Str::Page(b"")))
        }
        Value::Array(_) => Err(Refusal::at("an array as an array key", line)),
        Value::Object(_) => Err(Refusal::at(
            "an object as an array key, an error PHP throws",
            line,
        )),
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

/// Two numbers: two ints as ints, anything else as two floats; none where NAN is either.
fn number_order(a: Num, b: Num) -> Option<Ordering> {
    match (a, b) {
        (Num::Int(x), Num::Int(y)) => Some(x.cmp(&y)),
        _ => a.float().partial_cmp(&b.float()),
    }
}

/// A number written as text, a float at `precision`, to compare with a string that is not
/// numeric.
fn number_text(n: Num, precision: i64, line: u32) -> Result<Text, Refusal> {
    match n {
        Num::Int(i) => Ok(Text::of_int(i)),
        Num::Float(x) if x.is_nan() => Err(nan_as("text", line)),
        Num::Float(x) => Ok(Text::of_float(x, precision)),
    }
}

/// A number against a string: as two numbers where the string is numeric, else as two strings,
/// the number written at the request's precision.
fn number_and_string(b: &Blocks, n: Num, s: &[u8], line: u32) -> Result<Option<Ordering>, Refusal> {
    Ok(match numeric(s) {
        Numeric::Int(i) => number_order(n, Num::Int(i)),
        Numeric::Float(x) => number_order(n, Num::Float(x)),
        _ => Some(number_text(n, b.precision, line)?.bytes().cmp(s)),
    })
}

/// What a walk that meets an array holding itself refuses, as PHP prints `*RECURSION*`, warns or
/// throws there: "printed", "counted" or "compared".
pub fn holds_itself(what: &str, line: u32) -> Refusal {
    Refusal::at(format!("an array that holds itself, {what}"), line)
}

/// The level of the notice PHP raises comparing an object with a number.
const E_NOTICE: i64 = 8;

/// What a comparison nested deeper than PHP compares meets: PHP throws its error for running out
/// of stack there.
pub const COMPARING_TOO_DEEP: &str = "a comparison nested deeper than PHP can, an error PHP throws";

/// The deepest comparisons PHP made in every run, read off the oracle (PHP 8.5.11, its default
/// 8 MiB stack): `==` of two arrays of arrays, 34,640 deep around an empty one; `==` of two
/// chains of 37,100 objects each holding the next; `===` of two arrays of arrays, 64,950 deep
/// around an empty one.
const PHP_COMPARES_ARRAYS: u64 = 34_640 + 1;
const PHP_COMPARES_OBJECTS: u64 = 37_100;
const PHP_IDENTICAL_ARRAYS: u64 = 64_950 + 1;

/// The stack a comparison may use, in the units the weights below are counted in, so that each
/// shape above fits exactly and one more of it does not: a pair of arrays, and a pair of objects.
const COMPARE_BUDGET: u64 = PHP_COMPARES_ARRAYS * PHP_COMPARES_OBJECTS;
const COMPARE_ARRAYS: u64 = COMPARE_BUDGET / PHP_COMPARES_ARRAYS;
const COMPARE_OBJECTS: u64 = COMPARE_BUDGET / PHP_COMPARES_OBJECTS;

/// What a comparison has entered: the arrays on its left side, each with how often it is there,
/// the objects on its left side, and the stack PHP's comparison would have used.
#[derive(Default)]
struct Path {
    arrays: HashMap<ArrayRef, u32>,
    left: HashSet<ObjRef>,
    used: u64,
}

impl Path {
    fn has(&self, a: ArrayRef) -> bool {
        self.arrays.get(&a).is_some_and(|&n| n > 0)
    }

    fn enter(&mut self, a: ArrayRef) {
        *self.arrays.entry(a).or_insert(0) += 1;
    }

    fn leave(&mut self, a: ArrayRef) {
        if let Some(n) = self.arrays.get_mut(&a) {
            *n -= 1;
        }
    }
}

/// Two arrays or two objects a comparison is inside, compared pair by pair: the left one's
/// entries, the next to compare, and for objects the right one's properties by their names.
enum Comparing {
    Arrays {
        x: ArrayRef,
        y: ArrayRef,
        entries: Vec<(Key, Value)>,
        next: usize,
    },
    Objects {
        p: ObjRef,
        xs: Vec<(Key, Slot)>,
        right: HashMap<Vec<u8>, Slot>,
        next: usize,
    },
}

/// `a <=> b`, or none where they have no order: NAN on either side, two arrays that cannot be
/// compared, or two objects of different classes or with different properties. An array met
/// again on the way holds itself, and so does an object met again on the left side. The pairs
/// still being compared are kept on a list of the comparison's own, never on the thread's stack.
pub fn compare(b: &Blocks, x: Value, y: Value, line: u32) -> Result<Option<Ordering>, Refusal> {
    let mut path = Path::default();
    let mut inside: Vec<Comparing> = Vec::new();
    let mut found = compare_on(b, x, y, line, &mut path, &mut inside)?;
    loop {
        let Some(top) = inside.last_mut() else {
            return Ok(found.expect("a comparison's answer"));
        };
        let answer = match found.take() {
            Some(Some(Ordering::Equal)) | None => match top {
                Comparing::Arrays {
                    y, entries, next, ..
                } => match entries.get(*next).copied() {
                    Some((k, v)) => {
                        *next += 1;
                        match b.get(*y, k) {
                            Some(w) => {
                                found = compare_on(b, v, w, line, &mut path, &mut inside)?;
                                continue;
                            }
                            None => None,
                        }
                    }
                    None => Some(Ordering::Equal),
                },
                Comparing::Objects {
                    xs, right, next, ..
                } => match xs.get(*next).copied() {
                    Some((k, s)) => {
                        *next += 1;
                        let name = match k {
                            Key::Str(s) => b.bytes(s).to_vec(),
                            Key::Int(i) => Text::of_int(i).bytes().to_vec(),
                        };
                        match right.get(&name).copied() {
                            Some(t) => {
                                found = compare_on(
                                    b,
                                    b.deref(s),
                                    b.deref(t),
                                    line,
                                    &mut path,
                                    &mut inside,
                                )?;
                                continue;
                            }
                            None => None,
                        }
                    }
                    None => Some(Ordering::Equal),
                },
            },
            Some(other) => other,
        };
        match inside.pop().expect("a pair being compared") {
            Comparing::Arrays { x, .. } => {
                path.leave(x);
                path.used -= COMPARE_ARRAYS;
            }
            Comparing::Objects { p, .. } => {
                path.left.remove(&p);
                path.used -= COMPARE_OBJECTS;
            }
        }
        found = Some(answer);
    }
}

/// What PHP throws where a comparison meets again an array or an object it is inside on its left
/// side.
fn nesting_too_deep(line: u32) -> Refusal {
    Refusal::throws(
        b"Error",
        "Nesting level too deep - recursive dependency?",
        line,
    )
}

/// One step of `compare`: the answer for `x` and `y` where it needs no pair inside them, or none
/// where they are two arrays or two objects now entered, on `inside`.
fn compare_on(
    b: &Blocks,
    x: Value,
    y: Value,
    line: u32,
    path: &mut Path,
    inside: &mut Vec<Comparing>,
) -> Result<Option<Option<Ordering>>, Refusal> {
    use Value::*;
    let number = |v: Value| match v {
        Int(i) => Some(Num::Int(i)),
        Float(f) => Some(Num::Float(f)),
        _ => None,
    };
    let is_enum = |o: ObjRef| b.class_of(o).kin.kind == crate::parse::ClassKind::Enum;
    let answers = |o: ObjRef| b.class_of(o).kin.answers;
    Ok(Some(match (x, y) {
        // An enum's case is equal only to itself, and has no order against anything else but a
        // bool or null, which compare with it as true.
        (Object(p), Object(q)) if is_enum(p) || is_enum(q) => {
            (p == q).then_some(std::cmp::Ordering::Equal)
        }
        (Object(o), w) | (w, Object(o)) if is_enum(o) && !matches!(w, Bool(_) | Null) => None,
        // So is an object whose class answers for its members, which PHP's own such classes
        // give no order.
        (Object(p), Object(q)) if answers(p) || answers(q) => {
            (p == q).then_some(std::cmp::Ordering::Equal)
        }
        (Object(o), w) | (w, Object(o)) if answers(o) && !matches!(w, Bool(_) | Null) => None,
        // Any other object compares with a number as 1 of the number's kind, with PHP's notice.
        (Object(o), w @ (Int(_) | Float(_))) | (w @ (Int(_) | Float(_)), Object(o)) => {
            let (one, to) = match w {
                Int(_) => (Num::Int(1), "int"),
                _ => (Num::Float(1.0), "float"),
            };
            b.note(E_NOTICE, not_converted(b, o, to), line);
            let n = number(w).expect("a number");
            match x {
                Object(_) => number_order(one, n),
                _ => number_order(n, one),
            }
        }
        (Object(p), Object(q)) => return compare_objects(b, p, q, line, path, inside),
        (Null, Str(s)) => compare_strings(b"", b.bytes(s)),
        (Str(s), Null) => compare_strings(b.bytes(s), b""),
        (Bool(_) | Null, _) | (_, Bool(_) | Null) => Some(truth(b, x).cmp(&truth(b, y))),
        // An object with `__toString` compares with a string as its string, which the machine
        // calls for where it can before.
        (Object(o), Str(_)) | (Str(_), Object(o)) if stringable(b, o) => {
            return Err(Refusal::at(UNCALLED_TO_STRING, line));
        }
        // Any other object has no conversion to a string or an array, and stands above both.
        (Object(_), Str(_) | Array(_)) => Some(Ordering::Greater),
        (Str(_) | Array(_), Object(_)) => Some(Ordering::Less),
        (Int(_) | Float(_), Int(_) | Float(_)) => {
            number_order(number(x).expect("a number"), number(y).expect("a number"))
        }
        (Int(_) | Float(_), Str(s)) => {
            number_and_string(b, number(x).expect("a number"), b.bytes(s), line)?
        }
        (Str(s), Int(_) | Float(_)) => {
            number_and_string(b, number(y).expect("a number"), b.bytes(s), line)?
                .map(Ordering::reverse)
        }
        (Str(s), Str(t)) => compare_strings(b.bytes(s), b.bytes(t)),
        (Array(p), Array(q)) => return compare_arrays(b, p, q, line, path, inside),
        (Array(_), _) => Some(Ordering::Greater),
        (_, Array(_)) => Some(Ordering::Less),
    }))
}

/// Two objects: the same one is equal to itself; objects of different classes have no order.
/// Of one class, the one with fewer properties is less; with as many, they compare property by
/// property in the left one's order, each found in the right one by its name, and have no order
/// where a name is not there. An object met again on the left side holds itself, which PHP
/// throws for; and where either has a declared property unset, PHP's answer depends on its own
/// way of keeping properties, so both are refused.
fn compare_objects(
    b: &Blocks,
    p: ObjRef,
    q: ObjRef,
    line: u32,
    path: &mut Path,
    inside: &mut Vec<Comparing>,
) -> Result<Option<Option<Ordering>>, Refusal> {
    if p == q {
        return Ok(Some(Some(Ordering::Equal)));
    }
    if b.class_of(p).key != b.class_of(q).key {
        return Ok(Some(None));
    }
    // Two values a trace hid PHP compares by the values, which whp does not keep.
    if *b.class_of(p).key == *b"sensitiveparametervalue" {
        return Err(Refusal::at(
            "a comparison of two SensitiveParameterValue objects, whose values whp does not keep",
            line,
        ));
    }
    // Two closures have no order; two first-class callables of the same function, bound alike,
    // are equal.
    if b.closure(p).is_some() {
        return Ok(Some(b.closures_alike(p, q).then_some(Ordering::Equal)));
    }
    // The state of an object of the base's classes is no part of what PHP compares.
    if (b.has_state(p) || b.has_state(q)) && !crate::plugin::is_base(b.class_of(p)) {
        return Err(Refusal::at(
            "a comparison of objects of a plugin's class, which PHP answers by the class's own way of comparing",
            line,
        ));
    }
    if path.left.contains(&p) {
        return Err(nesting_too_deep(line));
    }
    if b.declared_unset(p) || b.declared_unset(q) {
        return Err(Refusal::at(
            "a comparison of objects with a declared property unset, which PHP answers by its own algorithm",
            line,
        ));
    }
    let (xs, ys) = (b.object_props(p), b.object_props(q));
    match xs.len().cmp(&ys.len()) {
        Ordering::Equal => {}
        o => return Ok(Some(Some(o))),
    }
    let name = |k: Key| match k {
        Key::Str(s) => b.bytes(s).to_vec(),
        Key::Int(i) => Text::of_int(i).bytes().to_vec(),
    };
    let right: HashMap<Vec<u8>, Slot> = ys.into_iter().map(|(k, s)| (name(k), s)).collect();
    path.used += COMPARE_OBJECTS;
    if path.used > COMPARE_BUDGET {
        return Err(Refusal::at(COMPARING_TOO_DEEP, line));
    }
    path.left.insert(p);
    inside.push(Comparing::Objects {
        p,
        xs,
        right,
        next: 0,
    });
    Ok(None)
}

/// Whether a numeric string that reads as a float is one PHP marks as written past the int
/// range: a whole number too big for an int, twenty or more digits before its point or exponent
/// (leading zeros not counted), or a number too big for a float.
pub fn past_int(s: &[u8], x: f64) -> bool {
    let t = &s[s.iter().take_while(|&&c| is_ws(c)).count()..];
    let t = t.strip_prefix(b"+").or(t.strip_prefix(b"-")).unwrap_or(t);
    let digits = t.iter().take_while(|c| c.is_ascii_digit()).count();
    let zeros = t.iter().take_while(|&&c| c == b'0').count();
    let whole = !matches!(t.get(digits), Some(b'.' | b'e' | b'E'));
    whole || digits - zeros >= 20 || x.is_infinite()
}

/// Two strings: as two numbers where both are numeric, otherwise byte by byte. A string written
/// past the int range stands beyond every int on its side of zero, and two such strings on the
/// same side that read as the same float go byte by byte.
fn compare_strings(x: &[u8], y: &[u8]) -> Option<Ordering> {
    let read = |s: &[u8]| match numeric(s) {
        Numeric::Int(i) => Some((Num::Int(i), false)),
        Numeric::Float(f) => Some((Num::Float(f), past_int(s, f))),
        _ => None,
    };
    let beyond = |f: f64| {
        if f.is_sign_negative() {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    };
    match (read(x), read(y)) {
        (Some((Num::Int(_), _)), Some((Num::Float(c), true))) => Some(beyond(c).reverse()),
        (Some((Num::Float(a), true)), Some((Num::Int(_), _))) => Some(beyond(a)),
        (Some((Num::Float(a), true)), Some((Num::Float(c), true)))
            if a == c && a.is_sign_negative() == c.is_sign_negative() =>
        {
            Some(x.cmp(y))
        }
        (Some((a, _)), Some((c, _))) => number_order(a, c),
        _ => Some(x.cmp(y)),
    }
}

fn compare_arrays(
    b: &Blocks,
    x: ArrayRef,
    y: ArrayRef,
    line: u32,
    path: &mut Path,
    inside: &mut Vec<Comparing>,
) -> Result<Option<Option<Ordering>>, Refusal> {
    // The same array is equal to itself; one met again on the left side holds itself, which PHP
    // throws for before it counts.
    if x == y {
        return Ok(Some(Some(Ordering::Equal)));
    }
    if path.has(x) {
        return Err(nesting_too_deep(line));
    }
    match b.len(x).cmp(&b.len(y)) {
        Ordering::Equal => {}
        o => return Ok(Some(Some(o))),
    }
    path.used += COMPARE_ARRAYS;
    if path.used > COMPARE_BUDGET {
        return Err(Refusal::at(COMPARING_TOO_DEEP, line));
    }
    path.enter(x);
    inside.push(Comparing::Arrays {
        x,
        y,
        entries: b.entries(x),
        next: 0,
    });
    Ok(None)
}

/// `a == b`.
pub fn loose_equal(b: &Blocks, x: Value, y: Value, line: u32) -> Result<bool, Refusal> {
    Ok(compare(b, x, y, line)? == Some(Ordering::Equal))
}

/// `a <=> b` as PHP gives it: 1 where they have no order.
pub fn spaceship(b: &Blocks, x: Value, y: Value, line: u32) -> Result<i64, Refusal> {
    Ok(match compare(b, x, y, line)? {
        Some(Ordering::Less) => -1,
        Some(Ordering::Equal) => 0,
        _ => 1,
    })
}

/// Two arrays `===` is inside, compared entry by entry in order: the left one, and the entries of
/// each.
struct Identical {
    p: ArrayRef,
    ex: Vec<(Key, Value)>,
    ey: Vec<(Key, Value)>,
    next: usize,
}

/// `a === b`: the same type and the same value; arrays hold the same pairs in the same order, and
/// two objects are the same object. The arrays still being compared are kept on a list of the
/// comparison's own, never on the thread's stack.
pub fn identical(b: &Blocks, x: Value, y: Value, line: u32) -> Result<bool, Refusal> {
    let mut path = Path::default();
    let mut inside: Vec<Identical> = Vec::new();
    let mut found = identical_on(b, x, y, line, &mut path, &mut inside)?;
    loop {
        let Some(top) = inside.last_mut() else {
            return Ok(found.expect("a comparison's answer"));
        };
        let same = match found.take() {
            Some(false) => false,
            _ => match (top.ex.get(top.next).copied(), top.ey.get(top.next).copied()) {
                (Some((kx, vx)), Some((ky, vy))) => {
                    top.next += 1;
                    let same_key = match (kx, ky) {
                        (Key::Int(i), Key::Int(j)) => i == j,
                        (Key::Str(s), Key::Str(t)) => b.bytes(s) == b.bytes(t),
                        _ => false,
                    };
                    if same_key {
                        found = identical_on(b, vx, vy, line, &mut path, &mut inside)?;
                        continue;
                    }
                    false
                }
                _ => true,
            },
        };
        let done = inside.pop().expect("a pair being compared");
        path.leave(done.p);
        path.used -= 1;
        found = Some(same);
    }
}

/// One step of `identical`: the answer for `x` and `y` where it needs no pair inside them, or
/// none where they are two arrays now entered, on `inside`.
fn identical_on(
    b: &Blocks,
    x: Value,
    y: Value,
    line: u32,
    path: &mut Path,
    inside: &mut Vec<Identical>,
) -> Result<Option<bool>, Refusal> {
    use Value::*;
    Ok(Some(match (x, y) {
        (Object(p), Object(q)) => p == q,
        (Null, Null) => true,
        (Bool(p), Bool(q)) => p == q,
        (Int(p), Int(q)) => p == q,
        (Float(p), Float(q)) => p == q,
        (Str(p), Str(q)) => b.bytes(p) == b.bytes(q),
        // As `==`: the same array is identical to itself, and one met again on the left side
        // holds itself.
        (Array(p), Array(q)) if p == q => true,
        (Array(p), Array(_)) if path.has(p) => return Err(nesting_too_deep(line)),
        (Array(p), Array(q)) => {
            let (ex, ey) = (b.entries(p), b.entries(q));
            if ex.len() != ey.len() {
                return Ok(Some(false));
            }
            path.used += 1;
            if path.used > PHP_IDENTICAL_ARRAYS {
                return Err(Refusal::at(COMPARING_TOO_DEEP, line));
            }
            path.enter(p);
            inside.push(Identical { p, ex, ey, next: 0 });
            return Ok(None);
        }
        _ => false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_strings() {
        assert_eq!(numeric(b" 7"), Numeric::Int(7));
        assert_eq!(numeric(b"7 "), Numeric::Int(7));
        assert_eq!(numeric(b"1e1"), Numeric::Float(10.0));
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
        let a = b.new_array(crate::block::Home::REQUEST);
        b.push(a, Value::Int(1), 0).unwrap();
        let c = b.copy(crate::block::Home::REQUEST, a);
        b.push(c, Value::Int(2), 0).unwrap();
        assert_eq!((b.len(a), b.len(c)), (1, 2));
    }

    #[test]
    fn the_next_key_follows_the_largest_int_key() {
        let mut b = Blocks::new();
        let a = b.new_array(crate::block::Home::REQUEST);
        b.set(a, Key::Int(-5), Value::Null, 0).unwrap();
        b.push(a, Value::Null, 0).unwrap();
        assert!(b.get(a, Key::Int(-4)).is_some());
    }

    #[test]
    fn ints_are_written_in_decimal() {
        for i in [0, -1, 42, i64::MIN, i64::MAX] {
            assert_eq!(Text::of_int(i).bytes(), i.to_string().as_bytes());
        }
    }

    #[test]
    fn numeric_strings_read_as_doubles() {
        assert_eq!(numeric(b"1.5"), Numeric::Float(1.5));
        assert_eq!(numeric(b" .5"), Numeric::Float(0.5));
        assert_eq!(numeric(b"1e1000"), Numeric::Float(f64::INFINITY));
        assert_eq!(
            numeric(b"9223372036854775808"),
            Numeric::Float(9223372036854775808.0)
        );
        assert_eq!(numeric(b"1_000"), Numeric::Leading);
    }

    #[test]
    fn strings_past_the_int_range_compare_as_php_compares_them() {
        use Ordering::*;
        let cases: [(&[u8], &[u8], Ordering); 10] = [
            (b"9223372036854775808", b"9223372036854775809", Less),
            (b"9223372036854775808", b"+9223372036854775808", Greater),
            (b"9223372036854775808", b"9.2233720368547758e18", Equal),
            (b"9223372036854775807", b"9223372036854775808", Less),
            (b"9223372036854775808.0", b"9223372036854775807", Equal),
            (b"1", b"100000000000000000000e-20", Less),
            (b"1.0", b"100000000000000000000e-20", Equal),
            (b"0", b"-100000000000000000000e-400", Greater),
            (b"1e400", b"1.0e400", Greater),
            (b"+1e400", b"-1e400", Greater),
        ];
        for (x, y, o) in cases {
            assert_eq!(compare_strings(x, y), Some(o));
            assert_eq!(compare_strings(y, x), Some(o.reverse()));
        }
    }
}
