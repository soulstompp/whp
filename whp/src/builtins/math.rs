// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The math functions and the random ones: each over the module that computes it
//! ([`crate::math`], [`crate::random`]), its arguments already taken into their parameters' types
//! by the signature table. The seeded draws are the request's own Mt19937's; the unseeded ones,
//! `random_bytes` and `random_int`, the operating system's.

use super::*;

use crate::math::{self as m, Noted, Thrown};
use crate::random::{Failure, RAND_MAX, Randomizer, Secure};

/// The function PHP calls by this lowercased name, if it is one of the math and random
/// functions whp runs.
pub fn find(name: &[u8]) -> Option<Builtin> {
    Some(match name {
        b"acos" => acos,
        b"acosh" => acosh,
        b"asin" => asin,
        b"asinh" => asinh,
        b"atan" => atan,
        b"atanh" => atanh,
        b"cos" => cos,
        b"cosh" => cosh,
        b"sin" => sin,
        b"sinh" => sinh,
        b"tan" => tan,
        b"tanh" => tanh,
        b"exp" => exp,
        b"expm1" => expm1,
        b"log10" => log10,
        b"log1p" => log1p,
        b"deg2rad" => deg2rad,
        b"rad2deg" => rad2deg,
        b"is_nan" => is_nan,
        b"is_infinite" => is_infinite,
        b"atan2" => atan2,
        b"hypot" => hypot,
        b"fpow" => fpow,
        b"log" => log,
        b"pow" => pow,
        b"bindec" => bindec,
        b"hexdec" => hexdec,
        b"octdec" => octdec,
        b"decbin" => decbin,
        b"dechex" => dechex,
        b"decoct" => decoct,
        b"base_convert" => base_convert,
        b"getrandmax" => getrandmax,
        b"mt_getrandmax" => getrandmax,
        b"mt_rand" => mt_rand,
        b"rand" => rand,
        b"mt_srand" => mt_srand,
        b"srand" => srand,
        b"random_bytes" => random_bytes,
        b"random_int" => random_int,
        b"str_shuffle" => str_shuffle,
        b"array_rand" => array_rand,
        b"lcg_value" => lcg_value,
        _ => return None,
    })
}

/// `shuffle(&$array)`: the elements in the order the request's Mt19937 draws, numbered from 0.
pub fn shuffle(b: &mut Blocks, a: ArrayRef, _: &[Value], line: u32) -> Result<Value, Refusal> {
    let mut order: Vec<usize> = (0..b.len(a)).collect();
    b.random()
        .shuffle(&mut order)
        .map_err(|f| failed(f, line))?;
    b.reorder(a, &order, true);
    Ok(Value::Bool(true))
}

/// The float an argument the signature table took as a float holds.
fn float(b: &Blocks, args: &[Value], n: usize, name: &str, line: u32) -> Result<f64, Refusal> {
    float_arg(b, args[n], name, line)
}

/// What PHP throws for a call: its class and message.
fn thrown(t: Thrown, line: u32) -> Refusal {
    Refusal::throws(t.class, t.message.into_owned(), line)
}

/// What a draw meets where its engine gives no output.
fn failed(f: Failure, line: u32) -> Refusal {
    Refusal::at(
        match f {
            Failure::Os => "a draw the operating system gave no randomness for",
            Failure::Empty | Failure::Rejected => "a draw its engine could not make",
        },
        line,
    )
}

/// A number a function gives, refused where PHP deprecated something on the way to it.
fn noted(n: Noted<Num>, name: &str, line: u32) -> Result<Value, Refusal> {
    match n.deprecated {
        Some(_) => Err(deprecated(name, line)),
        None => Ok(n.value.value()),
    }
}

/// What a call meets where PHP prints a deprecation for its argument and runs on.
fn deprecated(name: &str, line: u32) -> Refusal {
    Refusal::at(
        format!("{name}() given characters outside its base, which PHP deprecates"),
        line,
    )
}

macro_rules! unary {
    ($($name:ident),*) => {$(
        fn $name(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
            arity(args, 1, 1, stringify!($name), line)?;
            Ok(Value::Float(m::$name(float(b, args, 0, stringify!($name), line)?)))
        }
    )*};
}

unary!(
    acos, acosh, asin, asinh, atan, atanh, cos, cosh, sin, sinh, tan, tanh, exp, expm1, log10,
    log1p, deg2rad, rad2deg
);

macro_rules! binary {
    ($($name:ident),*) => {$(
        fn $name(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
            arity(args, 2, 2, stringify!($name), line)?;
            let x = float(b, args, 0, stringify!($name), line)?;
            let y = float(b, args, 1, stringify!($name), line)?;
            Ok(Value::Float(m::$name(x, y)))
        }
    )*};
}

binary!(atan2, hypot, fpow);

fn is_nan(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_nan", line)?;
    Ok(Value::Bool(m::is_nan(float(b, args, 0, "is_nan", line)?)))
}

fn is_infinite(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "is_infinite", line)?;
    Ok(Value::Bool(m::is_infinite(float(
        b,
        args,
        0,
        "is_infinite",
        line,
    )?)))
}

/// `log($num, $base)`.
fn log(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 2, "log", line)?;
    let x = float(b, args, 0, "log", line)?;
    let base = match args.get(1) {
        None => None,
        Some(_) => Some(float(b, args, 1, "log", line)?),
    };
    m::log(x, base)
        .map(Value::Float)
        .map_err(|t| thrown(t, line))
}

/// `pow($num, $exponent)`: as `**`.
fn pow(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 2, 2, "pow", line)?;
    crate::run::power(b, args[0], args[1], line)
}

/// A string argument's bytes.
fn bytes_of(b: &Blocks, v: Value, line: u32) -> Result<Vec<u8>, Refusal> {
    Ok(string_arg(b, v, line)?.into_owned())
}

fn bindec(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "bindec", line)?;
    noted(m::bindec(&bytes_of(b, args[0], line)?), "bindec", line)
}

fn hexdec(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "hexdec", line)?;
    noted(m::hexdec(&bytes_of(b, args[0], line)?), "hexdec", line)
}

fn octdec(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "octdec", line)?;
    noted(m::octdec(&bytes_of(b, args[0], line)?), "octdec", line)
}

fn decbin(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "decbin", line)?;
    let s = m::decbin(int_arg(b, args[0], line)?);
    Ok(made(b, s))
}

fn dechex(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "dechex", line)?;
    let s = m::dechex(int_arg(b, args[0], line)?);
    Ok(made(b, s))
}

fn decoct(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    arity(args, 1, 1, "decoct", line)?;
    let s = m::decoct(int_arg(b, args[0], line)?);
    Ok(made(b, s))
}

/// `base_convert($num, $from_base, $to_base)`.
fn base_convert(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 3, 3, "base_convert", line)?;
    let s = bytes_of(b, args[0], line)?;
    let (from, to) = (int_arg(b, args[1], line)?, int_arg(b, args[2], line)?);
    let n = m::base_convert(&s, from, to);
    if n.deprecated.is_some() {
        return Err(deprecated("base_convert", line));
    }
    let s = n.value.map_err(|t| thrown(t, line))?;
    Ok(made(b, s))
}

// ---------------------------------------------------------------------------------------------
// Random

fn getrandmax(
    _: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 0, 0, "getrandmax", line)?;
    Ok(Value::Int(RAND_MAX))
}

/// The two bounds of `mt_rand` and `rand`, none where they are given none.
fn bounds(
    b: &Blocks,
    args: &[Value],
    name: &str,
    line: u32,
) -> Result<Option<(i64, i64)>, Refusal> {
    match args {
        [] => Ok(None),
        [min, max] => Ok(Some((int_arg(b, *min, line)?, int_arg(b, *max, line)?))),
        _ => Err(Refusal::throws(
            b"ArgumentCountError",
            format!("{name}() expects exactly 2 arguments, {} given", args.len()),
            line,
        )),
    }
}

/// `mt_rand()`, or `mt_rand($min, $max)`.
fn mt_rand(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    let drawn = match bounds(b, args, "mt_rand", line)? {
        None => b.random().mt_rand(),
        Some((min, max)) if max < min => {
            return Err(Refusal::throws(
                VALUE_ERROR,
                "mt_rand(): Argument #2 ($max) must be greater than or equal to argument #1 ($min)",
                line,
            ));
        }
        Some((min, max)) => b.random().mt_rand_range(min, max),
    };
    drawn.map(Value::Int).map_err(|f| failed(f, line))
}

/// `rand()`, or `rand($min, $max)`, its bounds either way round.
fn rand(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    let drawn = match bounds(b, args, "rand", line)? {
        None => b.random().mt_rand(),
        Some((min, max)) => b.random().rand_range(min, max),
    };
    drawn.map(Value::Int).map_err(|f| failed(f, line))
}

/// `mt_srand($seed, $mode)` and `srand`: the request's Mt19937 seeded again, from the
/// operating system where the seed is null. A mode but `MT_RAND_PHP` seeds the standard engine.
fn seeded(b: &mut Blocks, args: &[Value], name: &str, line: u32) -> Result<Value, Refusal> {
    arity(args, 0, 2, name, line)?;
    let seed = match args.first() {
        None | Some(Value::Null) => None,
        Some(&v) => Some(int_arg(b, v, line)?),
    };
    let mode = match args.get(1) {
        None => 0,
        Some(&v) => int_arg(b, v, line)?,
    };
    if mode == 1 {
        return Err(Refusal::at(
            format!("{name}() in the mode MT_RAND_PHP, which PHP deprecates"),
            line,
        ));
    }
    match b.random().seed(seed, 0) {
        Ok(_) => Ok(Value::Null),
        Err(f) => Err(failed(f, line)),
    }
}

fn mt_srand(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    seeded(b, args, "mt_srand", line)
}

fn srand(b: &mut Blocks, args: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    seeded(b, args, "srand", line)
}

/// `random_bytes($length)`: from the operating system.
fn random_bytes(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "random_bytes", line)?;
    let n = int_arg(b, args[0], line)?;
    if n < 1 {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "random_bytes(): Argument #1 ($length) must be greater than 0",
            line,
        ));
    }
    b.string_made_fits(usize::try_from(n).unwrap_or(usize::MAX))
        .map_err(|o| o.refusal(line))?;
    let bytes = Randomizer {
        engine: &mut Secure,
    }
    .get_bytes(n as usize)
    .map_err(|f| failed(f, line))?;
    Ok(made(b, bytes))
}

/// `random_int($min, $max)`: from the operating system.
fn random_int(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 2, 2, "random_int", line)?;
    let (min, max) = (int_arg(b, args[0], line)?, int_arg(b, args[1], line)?);
    if min > max {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "random_int(): Argument #1 ($min) must be less than or equal to argument #2 ($max)",
            line,
        ));
    }
    Randomizer {
        engine: &mut Secure,
    }
    .get_int(min, max)
    .map(Value::Int)
    .map_err(|f| failed(f, line))
}

/// `str_shuffle($string)`: its bytes in the order the request's Mt19937 draws.
fn str_shuffle(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 1, "str_shuffle", line)?;
    let mut s = bytes_of(b, args[0], line)?;
    b.random().shuffle(&mut s).map_err(|f| failed(f, line))?;
    Ok(made(b, s))
}

/// What a draw of one key meets on an array an element was removed from, whose empty places
/// PHP's draw counts and whp does not hold as PHP does.
const RAND_OVER_EMPTY_PLACES: &str = "array_rand() of one key from an array an element was removed from, whose empty places whp does not hold as PHP does";

/// `array_rand($array, $num)`: one key, or `$num` keys in the array's order, drawn by the
/// request's Mt19937.
fn array_rand(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    arity(args, 1, 2, "array_rand", line)?;
    let a = array_arg(args[0], "array_rand", line)?;
    let num = match args.get(1) {
        None => 1,
        Some(&v) => int_arg(b, v, line)?,
    };
    let n = b.len(a);
    if n == 0 {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "array_rand(): Argument #1 ($array) must not be empty",
            line,
        ));
    }
    if num < 1 || num as u64 > n as u64 {
        return Err(Refusal::throws(
            VALUE_ERROR,
            "array_rand(): Argument #2 ($num) must be between 1 and the number of elements in argument #1 ($array)",
            line,
        ));
    }
    // One key is drawn over the places PHP holds the elements in, the empty ones among them.
    let places = match num == 1 && b.removed(a) {
        true => b
            .places(a)
            .ok_or_else(|| Refusal::at(RAND_OVER_EMPTY_PLACES, line))?,
        false => vec![true; n],
    };
    let picked = b
        .random()
        .pick_keys(&places, num as usize)
        .map_err(|f| failed(f, line))?;
    let keys: Vec<Key> = b.slots(a).into_iter().map(|(k, _)| k).collect();
    if num == 1 {
        return Ok(keys[picked[0]].value());
    }
    let out = b.new_array(b.current_block());
    for i in picked {
        b.push(out, keys[i].value(), line)?;
    }
    Ok(Value::Array(out))
}

/// `uniqid($prefix, $more_entropy)`: the prefix, then the time in seconds and microseconds in
/// hex, then with more entropy a float drawn below 10.
/// The request waits a microsecond after it, as PHP does with more entropy or without
/// (`builtins::waits`).
pub fn uniqid(b: &mut Blocks, args: &[Value], line: u32) -> Result<Value, Refusal> {
    arity(args, 0, 2, "uniqid", line)?;
    let mut out = match args.first() {
        None => Vec::new(),
        Some(&v) => bytes_of(b, v, line)?,
    };
    let entropy = match args.get(1) {
        None => false,
        Some(&v) => bool_arg(b, v, "uniqid", line)?,
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    out.extend(format!("{:08x}{:05x}", now.as_secs(), now.subsec_micros()).bytes());
    if entropy {
        let x = b.lcg().map_err(|f| failed(f, line))?.value();
        out.extend(format!("{:.8}", x * 10.0).bytes());
    }
    Ok(made(b, out))
}

/// `lcg_value()`, deprecated whole.
fn lcg_value(_: &mut Blocks, _: &[Value], _: &mut Vec<u8>, line: u32) -> Result<Value, Refusal> {
    Err(Refusal::at("lcg_value(), which PHP deprecates", line))
}
