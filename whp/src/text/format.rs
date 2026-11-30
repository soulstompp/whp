// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The `printf` family's formatter: `sprintf`, `vsprintf`, `printf`, `vprintf`, `fprintf` and
//! `vfprintf` each format their values with it and do with the text what they do.

use super::{Arg, E_NOTICE, Failed, MOST, too_long};

/// How a call hands over its values, which decides how PHP reports one missing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Given {
    /// As arguments after `before` others: the format, and the stream before it for `fprintf`.
    Listed { before: usize },
    /// As one array: `vsprintf`, `vprintf`, `vfprintf`.
    Array,
}

/// The bound PHP holds argument numbers, widths and precisions under.
const BOUND: usize = 2_147_483_647;

/// The most digits PHP writes after a float's point, or of its significant digits.
const MOST_DIGITS: usize = 53;

/// The format written with `args`, as PHP writes it. A missing argument is found where the
/// conversion reaches for it, and the conversion is passed over; PHP throws for the furthest one
/// once the format has been read to its end. A warning PHP raises on the way is given instead,
/// the first.
pub(crate) fn format(f: &[u8], args: &[Arg], given: Given) -> Result<Vec<u8>, Failed> {
    let mut raised = Vec::new();
    let out = format_in(f, args, given, MOST, &mut raised);
    match raised.first() {
        Some(&warning) => Err(Failed::warning(warning, false)),
        None => out,
    }
}

/// The format written with `args`, as [`format()`] writes it, a text longer than `room` bytes, the
/// most the request's memory leaves a string, refused as it grows past it. The warnings PHP
/// raises as it writes an argument and runs on are put in `raised`, in order.
pub(crate) fn format_in(
    f: &[u8],
    args: &[Arg],
    given: Given,
    room: usize,
    raised: &mut Vec<&'static str>,
) -> Result<Vec<u8>, Failed> {
    let mut furthest: Option<usize> = None;
    let mut take = |at: usize| -> Option<Arg> {
        let arg = args.get(at).copied();
        if arg.is_none() {
            furthest = furthest.max(Some(at));
        }
        arg
    };
    let mut out = Vec::new();
    let mut next = 0;
    let mut i = 0;
    'format: while i < f.len() {
        if f[i] != b'%' {
            let run = f[i..].iter().take_while(|&&c| c != b'%').count();
            out.extend_from_slice(&f[i..i + run]);
            i += run;
            continue;
        }
        i += 1;
        if f.get(i) == Some(&b'%') {
            out.push(b'%');
            i += 1;
            continue;
        }
        let positional = argnum(f, &mut i)?;
        let mut at = match positional {
            Some(n) => n - 1,
            None => {
                next += 1;
                next - 1
            }
        };
        let mut spec = Spec {
            left: false,
            plus: false,
            pad: b' ',
            width: 0,
            precision: None,
            stated: false,
        };
        loop {
            match f.get(i) {
                Some(b'-') => spec.left = true,
                Some(b'+') => spec.plus = true,
                Some(b' ') => spec.pad = b' ',
                Some(b'0') => spec.pad = b'0',
                Some(b'\'') => {
                    spec.pad = *f.get(i + 1).ok_or_else(no_padding)?;
                    i += 1;
                }
                _ => break,
            }
            i += 1;
        }
        if f.get(i) == Some(&b'*') {
            i += 1;
            let from = star(f, &mut i, positional.is_some(), &mut at, &mut next)?;
            let Some(arg) = take(from) else {
                continue 'format;
            };
            let Arg::Int(n) = arg else {
                return Err(Failed::value_error("Width must be an integer"));
            };
            if n < 0 || n as u64 > BOUND as u64 {
                return Err(Failed::value_error(format!(
                    "Width must be between 0 and {BOUND}"
                )));
            }
            spec.width = n as usize;
        } else {
            spec.width = number(f, &mut i, "Width")?.unwrap_or(0);
        }
        if f.get(i) == Some(&b'.') {
            i += 1;
            if f.get(i) == Some(&b'*') {
                i += 1;
                let from = star(f, &mut i, positional.is_some(), &mut at, &mut next)?;
                let Some(arg) = take(from) else {
                    continue 'format;
                };
                let Arg::Int(n) = arg else {
                    return Err(Failed::value_error("Precision must be an integer"));
                };
                if n < -1 || n > BOUND as i64 {
                    return Err(Failed::value_error(format!(
                        "Precision must be between -1 and {BOUND}"
                    )));
                }
                spec.precision = Some(n);
                spec.stated = true;
            } else {
                let n = number(f, &mut i, "Precision")?;
                spec.stated = n.is_some();
                spec.precision = Some(n.unwrap_or(0) as i64);
            }
        }
        if f.get(i) == Some(&b'l') {
            i += 1;
        }
        let Some(arg) = take(at) else {
            continue;
        };
        let general = matches!(f.get(i), Some(b'g' | b'G' | b'h' | b'H'));
        if spec.precision == Some(-1) && !general {
            return Err(Failed::value_error(
                "Precision -1 is only supported for %g, %G, %h and %H",
            ));
        }
        let Some(&conversion) = f.get(i) else {
            return Err(Failed::value_error(
                "Missing format specifier at end of string",
            ));
        };
        i += 1;
        if spec.width > room {
            return Err(too_wide(spec.width, room));
        }
        convert(&mut out, conversion, &spec, arg, raised)?;
        too_long(out.len(), room)?;
    }
    if let Some(at) = furthest {
        return Err(missing(given, at + 1, args.len()));
    }
    Ok(out)
}

#[derive(Clone, Copy)]
struct Spec {
    left: bool,
    plus: bool,
    pad: u8,
    width: usize,
    /// None where the format gives none; -1 for the shortest form, taken from an argument.
    precision: Option<i64>,
    /// Whether the precision was written as digits or taken by `*`, not a bare `.`.
    stated: bool,
}

fn no_padding() -> Failed {
    Failed::value_error("Missing padding character")
}

fn too_wide(width: usize, room: usize) -> Failed {
    Failed::Refused(format!(
        "a width of {width}, past the {room} bytes the request's memory_limit leaves a string"
    ))
}

fn missing(given: Given, need: usize, have: usize) -> Failed {
    match given {
        Given::Listed { before } => Failed::count_error(format!(
            "{} arguments are required, {} given",
            (need + before) as i32,
            (have + before) as i32
        )),
        Given::Array => Failed::value_error(format!(
            "The arguments array must contain {need} items, {have} given"
        )),
    }
}

/// An argument number, `n$`, where one starts at `i`: read past it. A `$` with no digits before
/// it numbers no argument.
fn argnum(f: &[u8], i: &mut usize) -> Result<Option<usize>, Failed> {
    let digits = f[*i..].iter().take_while(|c| c.is_ascii_digit()).count();
    if f.get(*i + digits) != Some(&b'$') {
        return Ok(None);
    }
    let n = value(&f[*i..*i + digits]);
    if n == 0 || n >= BOUND {
        return Err(Failed::value_error(format!(
            "Argument number specifier must be greater than zero and less than {BOUND}"
        )));
    }
    *i += digits + 1;
    Ok(Some(n))
}

/// The digits at `i` as a number, saturating.
fn value(digits: &[u8]) -> usize {
    digits.iter().fold(0usize, |n, &d| {
        n.saturating_mul(10).saturating_add((d - b'0') as usize)
    })
}

/// A width or a precision written as digits at `i`, where there are any: read past them.
fn number(f: &[u8], i: &mut usize, what: &str) -> Result<Option<usize>, Failed> {
    let digits = f[*i..].iter().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
        return Ok(None);
    }
    let n = value(&f[*i..*i + digits]);
    if n >= BOUND {
        return Err(Failed::value_error(format!(
            "{what} must be between 0 and {BOUND}"
        )));
    }
    *i += digits;
    Ok(Some(n))
}

/// Which argument a `*` takes: the one its own `n$` names, or the next in turn. Where the
/// conversion takes its value in turn, the `*` takes the value's place and the value moves to the
/// next.
fn star(
    f: &[u8],
    i: &mut usize,
    positional: bool,
    at: &mut usize,
    next: &mut usize,
) -> Result<usize, Failed> {
    if let Some(n) = argnum(f, i)? {
        return Ok(n - 1);
    }
    if f.get(*i) == Some(&b'$') {
        return Err(Failed::value_error(format!(
            "Argument number specifier must be greater than zero and less than {BOUND}"
        )));
    }
    let from = if positional { *next } else { *at };
    if !positional {
        *at = *next;
    }
    *next += 1;
    Ok(from)
}

/// One conversion of one argument, written to `out`, what PHP warns of on the way put in
/// `raised`.
fn convert(
    out: &mut Vec<u8>,
    conversion: u8,
    spec: &Spec,
    arg: Arg,
    raised: &mut Vec<&'static str>,
) -> Result<(), Failed> {
    let floating = matches!(
        conversion,
        b'e' | b'E' | b'f' | b'F' | b'g' | b'G' | b'h' | b'H'
    );
    match conversion {
        b'%' => out.push(b'%'),
        b's' => {
            let mut text = Vec::new();
            // NAN and an array are written as their names, with PHP's warning.
            match arg {
                Arg::Float(x, _) if x.is_nan() => {
                    text.extend_from_slice(b"NAN");
                    raised.push("unexpected NAN value was coerced to string");
                }
                Arg::Array { .. } => {
                    text.extend_from_slice(b"Array");
                    raised.push("Array to string conversion");
                }
                arg => arg.text(&mut text)?,
            }
            if let (true, Some(p)) = (spec.stated, spec.precision) {
                text.truncate(p as usize);
            }
            place(out, &text, spec, false, false);
        }
        b'd' => {
            let n = arg.int()?;
            let mut text = Vec::new();
            if n >= 0 && spec.plus {
                text.push(b'+');
            }
            text.extend_from_slice(n.to_string().as_bytes());
            place(out, &text, spec, n < 0 || spec.plus, true);
        }
        b'u' => {
            let n = arg.int()? as u64;
            place(out, n.to_string().as_bytes(), spec, false, true);
        }
        b'x' | b'X' | b'o' | b'b' => {
            let n = arg.int()? as u64;
            let text = match (spec.stated, conversion) {
                (true, _) => String::new(),
                (false, b'x') => format!("{n:x}"),
                (false, b'X') => format!("{n:X}"),
                (false, b'o') => format!("{n:o}"),
                (false, _) => format!("{n:b}"),
            };
            place(out, text.as_bytes(), spec, false, false);
        }
        b'c' => out.push(arg.int()? as u8),
        _ if floating => {
            let x = arg.float()?;
            if let Some(p) = spec.precision
                && p > MOST_DIGITS as i64
            {
                return Err(Failed::Raises {
                    level: E_NOTICE,
                    message: format!(
                        "Requested precision of {p} digits was truncated to PHP maximum of \
                         {MOST_DIGITS} digits"
                    )
                    .into_bytes(),
                    named: true,
                });
            }
            if !x.is_finite() {
                let text: &[u8] = if x.is_nan() {
                    b"NaN"
                } else if x > 0.0 {
                    b"INF"
                } else {
                    b"-INF"
                };
                let bare = Spec { width: 0, ..*spec };
                place(out, text, &bare, x < 0.0 || spec.plus, false);
                return Ok(());
            }
            let general = matches!(conversion, b'g' | b'G' | b'h' | b'H');
            let negative = if general {
                x.is_sign_negative()
            } else {
                x < 0.0
            };
            let upper = matches!(conversion, b'E' | b'G' | b'H');
            let body = match conversion {
                b'f' | b'F' => format!("{:.*}", spec.precision.unwrap_or(6) as usize, x.abs()),
                b'e' | b'E' => {
                    let p = spec.precision.unwrap_or(6) as usize;
                    crate::number::exponent_form(x.abs(), p, upper)
                }
                _ => match spec.precision {
                    Some(-1) => {
                        let mut shown = Vec::new();
                        crate::print::shortest(x.abs(), &mut shown);
                        if !upper {
                            shown
                                .iter_mut()
                                .filter(|c| **c == b'E')
                                .for_each(|c| *c = b'e');
                        }
                        String::from_utf8(shown).expect("digits")
                    }
                    p => {
                        let p = match p {
                            None => 6,
                            Some(0) => 1,
                            Some(p) => p as usize,
                        };
                        crate::number::general_form(x.abs(), p, upper)
                    }
                },
            };
            let mut text = Vec::new();
            if negative {
                text.push(b'-');
            } else if spec.plus {
                text.push(b'+');
            }
            text.extend_from_slice(body.as_bytes());
            place(out, &text, spec, negative || spec.plus, false);
        }
        _ => {
            let mut message = b"Unknown format specifier \"".to_vec();
            if conversion != 0 {
                message.push(conversion);
                message.push(b'"');
            }
            return Err(Failed::value_error(message));
        }
    }
    Ok(())
}

/// A conversion's text placed in its width. Right-aligned with zeros, a signed text puts its sign
/// first: its first byte gives way to the sign, whatever that byte is. Left-aligned, an integer's
/// zeros are spaces.
fn place(out: &mut Vec<u8>, text: &[u8], spec: &Spec, signed: bool, integer: bool) {
    let fill = spec.width.saturating_sub(text.len());
    if spec.left {
        out.extend_from_slice(text);
        let pad = if integer && spec.pad == b'0' {
            b' '
        } else {
            spec.pad
        };
        out.extend(std::iter::repeat_n(pad, fill));
    } else if signed && spec.pad == b'0' {
        let negative = text.first() == Some(&b'-');
        out.push(if negative { b'-' } else { b'+' });
        out.extend(std::iter::repeat_n(b'0', fill));
        out.extend_from_slice(text.get(1..).unwrap_or_default());
    } else {
        out.extend(std::iter::repeat_n(spec.pad, fill));
        out.extend_from_slice(text);
    }
}
