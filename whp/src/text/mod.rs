// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The functions that format and parse text, as PHP gives them, over bytes and plain arguments.
//!
//! [`format::format`] is the `printf` family's formatter, which `sprintf`, `vsprintf`, `printf`,
//! `vprintf`, `fprintf` and `vfprintf` share; [`scan::scan`] is `sscanf`'s parser;
//! [`csv::parse`] is `str_getcsv` and [`csv::line`] the line `fputcsv` writes;
//! [`version::compare`] is `version_compare`; [`natural::compare`] is `strnatcmp` and
//! `strnatcasecmp`; [`codes`] holds `base64_encode`, `base64_decode`, `bin2hex`, `hex2bin` and
//! `str_rot13`. Each takes its arguments already turned into an [`Arg`] (an object into the string
//! or the number PHP takes of it, or left an object, which is refused where it is reached) and
//! gives back its answer, or what PHP throws or raises as a [`Failed`]. Writing to a stream,
//! taking variables by reference and naming the function in a message are the caller's.
//!
//! `sprintf` and `printf` are wired on the formatter; the other built-ins are wired in their
//! waves.

#![allow(dead_code)]

pub(crate) mod codes;
pub(crate) mod csv;
pub(crate) mod format;
pub(crate) mod natural;
pub(crate) mod scan;
pub(crate) mod version;

#[cfg(test)]
mod census;

/// The longest string whp holds.
pub(crate) const MOST: usize = u32::MAX as usize;

pub(crate) const ARGUMENT_COUNT_ERROR: &[u8] = b"ArgumentCountError";
pub(crate) const VALUE_ERROR: &[u8] = b"ValueError";

/// The levels PHP raises a message at.
pub(crate) const E_WARNING: i64 = 2;
pub(crate) const E_NOTICE: i64 = 8;

/// What a call gives instead of its answer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Failed {
    /// PHP throws: the class, by name, and the message.
    Throws(&'static [u8], Vec<u8>),
    /// PHP raises a warning or a notice at `level` and runs on. Its text follows the function's
    /// name and `(): ` where `named`.
    Raises {
        level: i64,
        message: Vec<u8>,
        named: bool,
    },
    /// What PHP does here, whp does not: a fatal error, or a string past whp's ceiling.
    Refused(String),
}

impl Failed {
    pub(crate) fn value_error(message: impl Into<Vec<u8>>) -> Failed {
        Failed::Throws(VALUE_ERROR, message.into())
    }

    pub(crate) fn count_error(message: impl Into<Vec<u8>>) -> Failed {
        Failed::Throws(ARGUMENT_COUNT_ERROR, message.into())
    }

    fn warning(message: impl Into<Vec<u8>>, named: bool) -> Failed {
        Failed::Raises {
            level: E_WARNING,
            message: message.into(),
            named,
        }
    }
}

/// An argument as the caller hands it over: a scalar, or an array, which only says whether it
/// holds anything.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Arg<'a> {
    Null,
    Bool(bool),
    Int(i64),
    /// A float, and the `precision` it is written as text at.
    Float(f64, i64),
    Str(&'a [u8]),
    Array {
        empty: bool,
    },
    /// An object the caller has not turned into a string or a number: whether its class has
    /// `__toString`.
    Object {
        stringable: bool,
    },
}

impl Arg<'_> {
    /// The argument as a string, written to `out`, as PHP converts it.
    pub(crate) fn text(self, out: &mut Vec<u8>) -> Result<(), Failed> {
        match self {
            Arg::Null | Arg::Bool(false) => {}
            Arg::Bool(true) => out.push(b'1'),
            Arg::Int(n) => out.extend_from_slice(n.to_string().as_bytes()),
            Arg::Float(x, _) if x.is_nan() => {
                return Err(Failed::warning(
                    "unexpected NAN value was coerced to string",
                    false,
                ));
            }
            Arg::Float(x, precision) => crate::print::at_precision(x, precision, out),
            Arg::Str(s) => out.extend_from_slice(s),
            Arg::Array { .. } => return Err(Failed::warning("Array to string conversion", false)),
            Arg::Object { stringable: true } => {
                return Err(Failed::Refused(
                    crate::value::UNCALLED_TO_STRING.to_string(),
                ));
            }
            Arg::Object { stringable: false } => {
                return Err(object_as("a string", "an error PHP throws"));
            }
        }
        Ok(())
    }

    /// The argument as an int, as PHP converts it.
    pub(crate) fn int(self) -> Result<i64, Failed> {
        Ok(match self {
            Arg::Null | Arg::Bool(false) => 0,
            Arg::Bool(true) => 1,
            Arg::Int(n) => n,
            Arg::Float(x, _) => float_to_int(x)?,
            Arg::Str(s) => match leading(s) {
                None => 0,
                Some(Number::Int(n)) => n,
                Some(Number::Float(x)) if x.is_infinite() => 0,
                Some(Number::Float(x)) => x as i64,
            },
            Arg::Array { empty } => !empty as i64,
            Arg::Object { .. } => return Err(object_as("an int", "a warning PHP prints")),
        })
    }

    /// The argument as a float, as PHP converts it.
    pub(crate) fn float(self) -> Result<f64, Failed> {
        Ok(match self {
            Arg::Null | Arg::Bool(false) => 0.0,
            Arg::Bool(true) => 1.0,
            Arg::Int(n) => n as f64,
            Arg::Float(x, _) => x,
            Arg::Str(s) => match leading(s) {
                None => 0.0,
                Some(Number::Int(0)) if s.trim_ascii_start().starts_with(b"-") => -0.0,
                Some(Number::Int(n)) => n as f64,
                Some(Number::Float(x)) => x,
            },
            Arg::Array { empty } => !empty as i64 as f64,
            Arg::Object { .. } => return Err(object_as("a float", "a warning PHP prints")),
        })
    }
}

/// An object converted to a scalar the caller has not converted it to, refused in the words of
/// [`crate::value::object_as`].
fn object_as(to: &str, how: &str) -> Failed {
    Failed::Refused(format!("an object converted to {to}, {how}"))
}

/// The floats that truncate to an int: from -2^63 up to, not including, 2^63.
const INT_RANGE: std::ops::Range<f64> = (i64::MIN as f64)..-(i64::MIN as f64);

/// A float as an int: truncated where it is in range, and otherwise PHP's warning.
fn float_to_int(x: f64) -> Result<i64, Failed> {
    if INT_RANGE.contains(&x) {
        return Ok(x as i64);
    }
    let mut shown = Vec::new();
    crate::print::shortest(x, &mut shown);
    let mut message = b"The float ".to_vec();
    message.extend_from_slice(&shown);
    message.extend_from_slice(b" is not representable as an int, cast occurred");
    Err(Failed::warning(message, false))
}

enum Number {
    Int(i64),
    Float(f64),
}

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// The number a string starts with, after its whitespace: an int, or a float where it has a
/// fraction or an exponent or will not fit an int.
fn leading(s: &[u8]) -> Option<Number> {
    let mut i = s.iter().take_while(|&&b| is_space(b)).count();
    let start = i;
    if matches!(s.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    let whole = s[i..].iter().take_while(|b| b.is_ascii_digit()).count();
    i += whole;
    let mut float = false;
    if s.get(i) == Some(&b'.') {
        let frac = s[i + 1..].iter().take_while(|b| b.is_ascii_digit()).count();
        if whole + frac > 0 {
            float = true;
            i += 1 + frac;
        }
    }
    if i == start || !s[start..i].iter().any(u8::is_ascii_digit) {
        return None;
    }
    if matches!(s.get(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        if matches!(s.get(j), Some(b'+' | b'-')) {
            j += 1;
        }
        let digits = s[j..].iter().take_while(|b| b.is_ascii_digit()).count();
        if digits > 0 {
            float = true;
            i = j + digits;
        }
    }
    let text = std::str::from_utf8(&s[start..i]).ok()?;
    match (float, text.parse::<i64>()) {
        (false, Ok(n)) => Some(Number::Int(n)),
        _ => text.parse::<f64>().ok().map(Number::Float),
    }
}

/// Whether a string of `len` bytes is past `room`, the most the request's memory leaves one.
fn too_long(len: usize, room: usize) -> Result<(), Failed> {
    if len > room {
        return Err(Failed::Refused(format!(
            "a string of {len} bytes, past the {room} bytes the request's memory_limit leaves one"
        )));
    }
    Ok(())
}
