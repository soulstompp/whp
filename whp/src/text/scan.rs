// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `sscanf`'s parser: the values a format reads from a string, and how many conversions it made.

use super::{Failed, is_space};

/// A value a conversion read.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Scanned {
    Int(i64),
    Float(f64),
    Str(Vec<u8>),
}

/// What a format read from a string.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Scan {
    /// One per variable the format assigns, in its order: None where nothing was read for it.
    pub values: Vec<Option<Scanned>>,
    /// The conversions made, `%n` and those whose value is skipped among them: what `sscanf` gives
    /// back with variables.
    pub made: i64,
    /// The string ran out before any conversion was made: `sscanf` gives null, or -1 with
    /// variables.
    pub ended: bool,
}

/// A conversion of the format.
#[derive(Clone, Debug)]
enum Conversion {
    /// Text matched as it is: a run of whitespace matches any run, a byte that byte.
    Space,
    Byte(u8),
    Field {
        /// The variable it assigns, none where its value is skipped.
        slot: Option<usize>,
        width: usize,
        kind: Kind,
    },
}

#[derive(Clone, Debug)]
enum Kind {
    Count,
    Int(u32),
    Unsigned,
    Detect,
    Float,
    Word,
    Chars,
    Set {
        negated: bool,
        bytes: Box<[bool; 256]>,
    },
}

/// The format read, checked as PHP checks it before it reads the string; `vars` is how many
/// variables the call passes, or None where it gives back an array.
fn parse(f: &[u8], vars: Option<usize>) -> Result<(Vec<Conversion>, usize), Failed> {
    let f = &f[..f.iter().position(|&c| c == 0).unwrap_or(f.len())];
    let mut out = Vec::new();
    let (mut in_turn, mut by_number) = (false, false);
    let mut assigned: Vec<usize> = Vec::new();
    let mut next = 0;
    let mut i = 0;
    while i < f.len() {
        let c = f[i];
        if is_space(c) {
            while f.get(i).is_some_and(|&c| is_space(c)) {
                i += 1;
            }
            out.push(Conversion::Space);
            continue;
        }
        i += 1;
        if c != b'%' {
            out.push(Conversion::Byte(c));
            continue;
        }
        if f.get(i) == Some(&b'%') {
            out.push(Conversion::Byte(b'%'));
            i += 1;
            continue;
        }
        let mut skipped = false;
        let mut slot = None;
        if f.get(i) == Some(&b'*') {
            skipped = true;
            i += 1;
        } else {
            let digits = f[i..].iter().take_while(|c| c.is_ascii_digit()).count();
            if digits > 0 && f.get(i + digits) == Some(&b'$') {
                if in_turn {
                    return Err(mixed());
                }
                by_number = true;
                let n = f[i..i + digits].iter().fold(0usize, |n, &d| {
                    n.saturating_mul(10).saturating_add((d - b'0') as usize)
                });
                if n == 0 || vars.is_some_and(|v| n > v) {
                    return Err(Failed::value_error("\"%n$\" argument index out of range"));
                }
                slot = Some(n - 1);
                i += digits + 1;
            }
        }
        if !skipped && slot.is_none() {
            if by_number {
                return Err(mixed());
            }
            in_turn = true;
            if vars.is_some_and(|v| next >= v) {
                return Err(Failed::value_error(
                    "Different numbers of variable names and field specifiers",
                ));
            }
            slot = Some(next);
            next += 1;
        }
        let digits = f[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        let width = f[i..i + digits].iter().fold(0usize, |n, &d| {
            n.saturating_mul(10).saturating_add((d - b'0') as usize)
        });
        i += digits;
        if matches!(f.get(i), Some(b'l' | b'L' | b'h')) {
            i += 1;
        }
        let Some(&c) = f.get(i) else {
            return Err(bad(0));
        };
        i += 1;
        let kind = match c {
            b'n' => Kind::Count,
            b'd' | b'D' => Kind::Int(10),
            b'o' => Kind::Int(8),
            b'x' | b'X' => Kind::Int(16),
            b'i' => Kind::Detect,
            b'u' => Kind::Unsigned,
            b'f' | b'e' | b'E' | b'g' => Kind::Float,
            b's' => Kind::Word,
            b'c' => Kind::Chars,
            b'[' => {
                let negated = f.get(i) == Some(&b'^');
                if negated {
                    i += 1;
                }
                let start = i;
                if f.get(i) == Some(&b']') {
                    i += 1;
                }
                while i < f.len() && f[i] != b']' {
                    i += 1;
                }
                if i >= f.len() {
                    return Err(Failed::value_error("Unmatched [ in format string"));
                }
                let set = &f[start..i];
                i += 1;
                let mut bytes = Box::new([false; 256]);
                let mut k = 0;
                while k < set.len() {
                    if k + 2 < set.len() && set[k + 1] == b'-' {
                        let (a, b) = (set[k].min(set[k + 2]), set[k].max(set[k + 2]));
                        for x in a..=b {
                            bytes[x as usize] = true;
                        }
                        k += 3;
                    } else {
                        bytes[set[k] as usize] = true;
                        k += 1;
                    }
                }
                Kind::Set { negated, bytes }
            }
            c => return Err(bad(c)),
        };
        if let Some(n) = slot {
            if assigned.len() <= n {
                assigned.resize(n + 1, 0);
            }
            assigned[n] += 1;
        }
        out.push(Conversion::Field { slot, width, kind });
    }
    let count = vars.unwrap_or(assigned.len());
    assigned.resize(count.max(assigned.len()), 0);
    for &n in &assigned {
        if n > 1 {
            return Err(Failed::value_error(
                "Variable is assigned by multiple \"%n$\" conversion specifiers",
            ));
        }
        if n == 0 && vars.is_some() {
            return Err(Failed::value_error(
                "Variable is not assigned by any conversion specifiers",
            ));
        }
    }
    Ok((out, count))
}

fn mixed() -> Failed {
    Failed::value_error("cannot mix \"%\" and \"%n$\" conversion specifiers")
}

fn bad(c: u8) -> Failed {
    let mut message = b"Bad scan conversion character \"".to_vec();
    if c != 0 {
        message.push(c);
        message.push(b'"');
    }
    Failed::value_error(message)
}

/// The string `s` read by the format `f`, as `sscanf` reads it; `vars` is how many variables the
/// call passes, or None where it gives back an array.
pub(crate) fn scan(s: &[u8], f: &[u8], vars: Option<usize>) -> Result<Scan, Failed> {
    let (conversions, count) = parse(f, vars)?;
    let s = &s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())];
    let mut values = vec![None; count];
    let mut made = 0;
    let mut ended = false;
    let mut at = 0;
    'reading: for conversion in conversions {
        match conversion {
            Conversion::Space => {
                while s.get(at).is_some_and(|&c| is_space(c)) {
                    at += 1;
                }
            }
            Conversion::Byte(b) => match s.get(at) {
                None => {
                    ended = true;
                    break;
                }
                Some(&c) if c == b => at += 1,
                Some(_) => break,
            },
            Conversion::Field { slot, width, kind } => {
                if let Kind::Count = kind {
                    if let Some(n) = slot {
                        values[n] = Some(Scanned::Int(at as i64));
                    }
                    made += 1;
                    continue;
                }
                if at >= s.len() {
                    ended = true;
                    break;
                }
                if !matches!(kind, Kind::Chars | Kind::Set { .. }) {
                    while s.get(at).is_some_and(|&c| is_space(c)) {
                        at += 1;
                    }
                    if at >= s.len() {
                        ended = true;
                        break;
                    }
                }
                let limit = if width == 0 { usize::MAX } else { width };
                let rest = &s[at..];
                let value = match kind {
                    Kind::Count => unreachable!("counted above"),
                    Kind::Word => {
                        let n = rest
                            .iter()
                            .take_while(|&&c| !is_space(c))
                            .count()
                            .min(limit);
                        at += n;
                        Scanned::Str(rest[..n].to_vec())
                    }
                    Kind::Chars => {
                        let n = rest
                            .iter()
                            .take_while(|&&c| !is_space(c))
                            .count()
                            .min(if width == 0 { 1 } else { width });
                        at += n;
                        Scanned::Str(rest[..n].to_vec())
                    }
                    Kind::Set { negated, bytes } => {
                        let n = rest
                            .iter()
                            .take_while(|&&c| bytes[c as usize] != negated)
                            .count()
                            .min(limit);
                        if n == 0 {
                            break 'reading;
                        }
                        at += n;
                        Scanned::Str(rest[..n].to_vec())
                    }
                    Kind::Int(_) | Kind::Unsigned | Kind::Detect => {
                        match integer(rest, limit, &kind) {
                            Read::Value(v, n) => {
                                at += n;
                                v
                            }
                            Read::Ended => {
                                ended = true;
                                break 'reading;
                            }
                            Read::Mismatch => break 'reading,
                        }
                    }
                    Kind::Float => match float(rest, limit) {
                        Read::Value(v, n) => {
                            at += n;
                            v
                        }
                        Read::Ended => {
                            ended = true;
                            break 'reading;
                        }
                        Read::Mismatch => break 'reading,
                    },
                };
                if let Some(n) = slot {
                    values[n] = Some(value);
                }
                made += 1;
            }
        }
    }
    Ok(Scan {
        values,
        made,
        ended: ended && made == 0,
    })
}

enum Read {
    /// The value, and how many bytes it took.
    Value(Scanned, usize),
    /// The string ran out before a digit.
    Ended,
    Mismatch,
}

/// An integer at the start of `s`, at most `limit` bytes of it.
fn integer(s: &[u8], limit: usize, kind: &Kind) -> Read {
    let s = &s[..s.len().min(limit)];
    let mut i = 0;
    let negative = s.first() == Some(&b'-');
    if matches!(s.first(), Some(b'+' | b'-')) {
        i += 1;
    }
    let mut base = match kind {
        Kind::Int(b) => *b,
        Kind::Unsigned => 10,
        _ => 0,
    };
    let prefix = i == 0
        && s.first() == Some(&b'0')
        && matches!(s.get(1), Some(b'x' | b'X'))
        && s.get(2).is_some_and(u8::is_ascii_hexdigit);
    if base == 0 {
        base = if prefix {
            16
        } else if s.get(i) == Some(&b'0') {
            8
        } else {
            10
        };
    }
    if base == 16 && prefix {
        i = 2;
    }
    let digit = |c: u8| (c as char).to_digit(base);
    let run = s[i..].iter().take_while(|&&c| digit(c).is_some()).count();
    if run == 0 {
        return if i >= s.len() {
            Read::Ended
        } else {
            Read::Mismatch
        };
    }
    let end = i + run;
    let mut magnitude: u64 = 0;
    let mut over = false;
    for &c in &s[i..end] {
        match magnitude
            .checked_mul(base as u64)
            .and_then(|m| m.checked_add(digit(c).expect("a digit") as u64))
        {
            Some(m) => magnitude = m,
            None => over = true,
        }
    }
    let value = if let Kind::Unsigned = kind {
        let u = match (over, negative) {
            (true, _) => u64::MAX,
            (false, true) => magnitude.wrapping_neg(),
            (false, false) => magnitude,
        };
        if u > i64::MAX as u64 {
            Scanned::Str(u.to_string().into_bytes())
        } else {
            Scanned::Int(u as i64)
        }
    } else if negative {
        if over || magnitude > i64::MAX as u64 + 1 {
            Scanned::Int(i64::MIN)
        } else {
            Scanned::Int((magnitude as i64).wrapping_neg())
        }
    } else if over || magnitude > i64::MAX as u64 {
        Scanned::Int(i64::MAX)
    } else {
        Scanned::Int(magnitude as i64)
    };
    Read::Value(value, end)
}

/// A float at the start of `s`, at most `limit` bytes of it.
fn float(s: &[u8], limit: usize) -> Read {
    let s = &s[..s.len().min(limit)];
    let mut i = 0;
    if matches!(s.first(), Some(b'+' | b'-')) {
        i += 1;
    }
    let whole = s[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    i += whole;
    let mut frac = 0;
    if s.get(i) == Some(&b'.') {
        frac = s[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
        i += 1 + frac;
    }
    if whole + frac == 0 {
        return if i >= s.len() {
            Read::Ended
        } else {
            Read::Mismatch
        };
    }
    if matches!(s.get(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        if matches!(s.get(j), Some(b'+' | b'-')) {
            j += 1;
        }
        let exp = s[j..].iter().take_while(|c| c.is_ascii_digit()).count();
        if exp > 0 {
            i = j + exp;
        }
    }
    let x: f64 = std::str::from_utf8(&s[..i])
        .expect("ASCII")
        .parse()
        .expect("a float as Rust reads one");
    Read::Value(Scanned::Float(x), i)
}
