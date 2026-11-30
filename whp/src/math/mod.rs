// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's math functions, each giving PHP's own bits: the trigonometric and hyperbolic families and
//! their inverses, the exponentials and logarithms, `hypot`, `fpow` and `pow`'s float path, the
//! angle conversions, the float tests, and the conversions between bases.
//!
//! A function takes its parameters as PHP's signature types them, after the call has coerced its
//! arguments. What PHP throws comes back as a [`Thrown`], and a deprecation PHP raises and runs on
//! past as a [`Noted`] answer's note. `abs`, `ceil`, `floor`, `intdiv`, `fdiv`, `fmod`, `sqrt`,
//! `round`, `is_finite` and `pi` are the built-ins' own; `tests/math/` holds PHP's answers for
//! every function here and for those.
//!
//! `**`, `**=` and `pow()` give [`pow`]'s answers; the built-ins of `builtins/math.rs` call the
//! rest.

#![allow(dead_code)]

#[cfg(test)]
mod census;

use std::borrow::Cow;

use crate::value::Num;

/// A throwable PHP throws for a call: its class and message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Thrown {
    pub class: &'static [u8],
    pub message: Cow<'static, str>,
}

impl Thrown {
    fn value_error(message: impl Into<Cow<'static, str>>) -> Self {
        Thrown {
            class: VALUE_ERROR,
            message: message.into(),
        }
    }
}

const VALUE_ERROR: &[u8] = b"ValueError";

/// An answer and the deprecation PHP raised on the way to it, if any.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Noted<T> {
    pub value: T,
    pub deprecated: Option<&'static str>,
}

/// The deprecation a conversion from a base raises when it skipped a character.
pub(crate) const INVALID_CHARACTERS: &str =
    "Invalid characters passed for attempted conversion, these have been ignored";

/// The deprecation `pow` and `**` raise for a zero base and a negative exponent.
pub(crate) const ZERO_TO_NEGATIVE: &str = "Power of base 0 and negative exponent is deprecated";

// ---------------------------------------------------------------------------------------------
// The trigonometric and hyperbolic families

pub(crate) fn sin(x: f64) -> f64 {
    x.sin()
}

pub(crate) fn cos(x: f64) -> f64 {
    x.cos()
}

pub(crate) fn tan(x: f64) -> f64 {
    x.tan()
}

pub(crate) fn asin(x: f64) -> f64 {
    x.asin()
}

pub(crate) fn acos(x: f64) -> f64 {
    x.acos()
}

pub(crate) fn atan(x: f64) -> f64 {
    x.atan()
}

pub(crate) fn atan2(y: f64, x: f64) -> f64 {
    y.atan2(x)
}

pub(crate) fn sinh(x: f64) -> f64 {
    x.sinh()
}

pub(crate) fn cosh(x: f64) -> f64 {
    x.cosh()
}

pub(crate) fn tanh(x: f64) -> f64 {
    x.tanh()
}

pub(crate) fn asinh(x: f64) -> f64 {
    x.asinh()
}

pub(crate) fn acosh(x: f64) -> f64 {
    x.acosh()
}

pub(crate) fn atanh(x: f64) -> f64 {
    let a = x.abs();
    if a > 1.0 {
        return OUTSIDE;
    }
    let r = if a < TINY {
        a
    } else if a < 0.5 {
        let t = a + a;
        0.5 * (t + t * a / (1.0 - a)).ln_1p()
    } else {
        0.5 * ((a + a) / (1.0 - a)).ln_1p()
    };
    r.copysign(x)
}

/// Below it `atanh` gives its argument as it is.
const TINY: f64 = 3.725290298461914e-9;

/// The NAN PHP gives for an argument outside `atanh`'s domain, its sign bit set.
const OUTSIDE: f64 = f64::from_bits(0xfff8_0000_0000_0000);

// ---------------------------------------------------------------------------------------------
// The exponentials and logarithms

pub(crate) fn exp(x: f64) -> f64 {
    x.exp()
}

pub(crate) fn expm1(x: f64) -> f64 {
    x.exp_m1()
}

/// `log($num, $base)`: the natural logarithm where no base is given.
pub(crate) fn log(x: f64, base: Option<f64>) -> Result<f64, Thrown> {
    let Some(base) = base else {
        return Ok(x.ln());
    };
    if base <= 0.0 {
        return Err(Thrown::value_error(
            "log(): Argument #2 ($base) must be greater than 0",
        ));
    }
    Ok(match base {
        1.0 => f64::NAN,
        2.0 => x.log2(),
        10.0 => x.log10(),
        _ => x.ln() / base.ln(),
    })
}

pub(crate) fn log10(x: f64) -> f64 {
    x.log10()
}

pub(crate) fn log1p(x: f64) -> f64 {
    x.ln_1p()
}

pub(crate) fn hypot(x: f64, y: f64) -> f64 {
    x.hypot(y)
}

/// `fpow`: the power in floats, as IEEE 754 defines `pow`, with no deprecation.
pub(crate) fn fpow(x: f64, y: f64) -> f64 {
    x.powf(y)
}

/// `pow` and `**`: an int to a whole exponent by squaring, as an int while each product fits; the
/// rest in floats; a zero base to a negative exponent is deprecated.
pub(crate) fn pow(x: Num, y: Num) -> Noted<Num> {
    let deprecated = (x.float() == 0.0 && y.float() < 0.0).then_some(ZERO_TO_NEGATIVE);
    let value = match (x, y) {
        (Num::Int(p), Num::Int(q)) if q >= 0 => int_pow(p, q.unsigned_abs()),
        _ => Num::Float(fpow(x.float(), y.float())),
    };
    Noted { value, deprecated }
}

/// An int to a whole exponent by repeated squaring: the product so far and the square, each an
/// int while it fits; once one would not, the rest of the power in floats.
fn int_pow(p: i64, q: u64) -> Num {
    let (mut product, mut square, mut left) = (1i64, p, q);
    while left > 0 {
        if left % 2 == 1 {
            match product.checked_mul(square) {
                Some(n) => product = n,
                None => {
                    let s = square as f64;
                    return Num::Float(product as f64 * s * fpow(s, (left - 1) as f64));
                }
            }
        }
        left /= 2;
        if left == 0 {
            break;
        }
        match square.checked_mul(square) {
            Some(n) => square = n,
            None => {
                let s = square as f64;
                return Num::Float(product as f64 * fpow(s * s, left as f64));
            }
        }
    }
    Num::Int(product)
}

// ---------------------------------------------------------------------------------------------
// Angles and the float tests

pub(crate) fn deg2rad(x: f64) -> f64 {
    x / 180.0 * std::f64::consts::PI
}

pub(crate) fn rad2deg(x: f64) -> f64 {
    x / std::f64::consts::PI * 180.0
}

pub(crate) fn is_nan(x: f64) -> bool {
    x.is_nan()
}

pub(crate) fn is_infinite(x: f64) -> bool {
    x.is_infinite()
}

// ---------------------------------------------------------------------------------------------
// The bases

/// The digits of every base from 2 to 36.
const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// The whitespace PHP trims from either end of a number in a base.
fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// A digit's value in any base to 36, either case.
fn digit(c: u8) -> Option<u32> {
    (c as char).to_digit(36)
}

/// A string read in a base, as `bindec`, `hexdec`, `octdec` and `base_convert` read it: either
/// end's whitespace dropped, then `0b`, `0o` or `0x` in base 2, 8 or 16, then every digit of the
/// base, any other character skipped with a deprecation. An int while the number fits, a float
/// from the digit that would carry it past.
fn from_base(s: &[u8], base: u32) -> Noted<Num> {
    let start = s.iter().position(|&c| !is_space(c)).unwrap_or(s.len());
    let end = s
        .iter()
        .rposition(|&c| !is_space(c))
        .map_or(start, |e| e + 1);
    let mut s = &s[start..end];
    let prefix = match base {
        2 => Some(b'b'),
        8 => Some(b'o'),
        16 => Some(b'x'),
        _ => None,
    };
    if let (Some(p), [b'0', c, rest @ ..]) = (prefix, s)
        && c.to_ascii_lowercase() == p
    {
        s = rest;
    }
    let mut int: i64 = 0;
    let mut float: Option<f64> = None;
    let mut skipped = false;
    for &c in s {
        let Some(d) = digit(c).filter(|&d| d < base) else {
            skipped = true;
            continue;
        };
        match float {
            Some(ref mut f) => *f = *f * f64::from(base) + f64::from(d),
            None => match int
                .checked_mul(i64::from(base))
                .and_then(|n| n.checked_add(i64::from(d)))
            {
                Some(n) => int = n,
                None => float = Some(int as f64 * f64::from(base) + f64::from(d)),
            },
        }
    }
    Noted {
        value: float.map_or(Num::Int(int), Num::Float),
        deprecated: skipped.then_some(INVALID_CHARACTERS),
    }
}

pub(crate) fn bindec(s: &[u8]) -> Noted<Num> {
    from_base(s, 2)
}

pub(crate) fn hexdec(s: &[u8]) -> Noted<Num> {
    from_base(s, 16)
}

pub(crate) fn octdec(s: &[u8]) -> Noted<Num> {
    from_base(s, 8)
}

/// An int written in a power-of-two base, its bits read as unsigned.
fn to_base_bits(n: i64, base: u64) -> Vec<u8> {
    to_base_unsigned(n as u64, base)
}

fn to_base_unsigned(mut n: u64, base: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        out.push(DIGITS[(n % base) as usize]);
        n /= base;
        if n == 0 {
            break;
        }
    }
    out.reverse();
    out
}

pub(crate) fn decbin(n: i64) -> Vec<u8> {
    to_base_bits(n, 2)
}

pub(crate) fn dechex(n: i64) -> Vec<u8> {
    to_base_bits(n, 16)
}

pub(crate) fn decoct(n: i64) -> Vec<u8> {
    to_base_bits(n, 8)
}

/// A float written in a base, digit by digit from the bottom in floats.
fn float_to_base(mut x: f64, base: u32) -> Vec<u8> {
    let b = f64::from(base);
    let mut out = Vec::new();
    loop {
        out.push(DIGITS[(x % b) as usize]);
        x /= b;
        if x.abs() < 1.0 {
            break;
        }
    }
    out.reverse();
    out
}

/// `base_convert`: the number a string is in one base, written in another. A deprecation for a
/// skipped character is raised before an infinite number throws.
pub(crate) fn base_convert(s: &[u8], from: i64, to: i64) -> Noted<Result<Vec<u8>, Thrown>> {
    let thrown = |t| Noted {
        value: Err(t),
        deprecated: None,
    };
    let base = |b: i64| u32::try_from(b).ok().filter(|b| (2..=36).contains(b));
    let Some(from) = base(from) else {
        return thrown(Thrown::value_error(
            "base_convert(): Argument #2 ($from_base) must be between 2 and 36 (inclusive)",
        ));
    };
    let Some(to) = base(to) else {
        return thrown(Thrown::value_error(
            "base_convert(): Argument #3 ($to_base) must be between 2 and 36 (inclusive)",
        ));
    };
    let n = from_base(s, from);
    let value = match n.value {
        Num::Int(i) => Ok(to_base_unsigned(i as u64, u64::from(to))),
        Num::Float(x) if x.is_infinite() => Err(Thrown::value_error(format!(
            "An infinite value cannot be converted to base {to}"
        ))),
        Num::Float(x) => Ok(float_to_base(x, to)),
    };
    Noted {
        value,
        deprecated: n.deprecated,
    }
}
