// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `version_compare`: two version strings compared part by part, the special forms in their
//! order.

use std::cmp::Ordering;

use super::Failed;

/// One part of a version.
enum Part<'a> {
    Number(&'a [u8]),
    Form(&'a [u8]),
}

/// The version's parts. Its first byte is kept as it is. After it, `_`, `-` and `+` read as `.`;
/// a `.` comes between a digit and what is not a digit or a `.`, either way round, the byte kept;
/// any other byte that is not a letter or a digit reads as `.`; and a `.` never follows a `.`. A
/// `.` at the end ends the last part.
fn parts(v: &[u8]) -> Vec<Vec<u8>> {
    let Some((&first, rest)) = v.split_first() else {
        return vec![Vec::new()];
    };
    if first == b'#' {
        return v.split(|&c| c == b'.').map(<[u8]>::to_vec).collect();
    }
    let digit = |c: u8| c.is_ascii_digit();
    let other = |c: u8| !c.is_ascii_digit() && c != b'.';
    let mut canonical = vec![first];
    let mut prev = first;
    for &c in rest {
        let last = canonical.last().copied();
        let dot = |canonical: &mut Vec<u8>| {
            if last != Some(b'.') {
                canonical.push(b'.');
            }
        };
        if matches!(c, b'_' | b'-' | b'+') {
            dot(&mut canonical);
        } else if (other(prev) && digit(c)) || (digit(prev) && other(c)) {
            dot(&mut canonical);
            canonical.push(c);
        } else if !c.is_ascii_alphanumeric() {
            dot(&mut canonical);
        } else {
            canonical.push(c);
        }
        prev = c;
    }
    let mut parts: Vec<Vec<u8>> = canonical
        .split(|&c| c == b'.')
        .map(<[u8]>::to_vec)
        .collect();
    if parts.len() > 1 && parts.last().is_some_and(Vec::is_empty) {
        parts.pop();
    }
    parts
}

fn part(p: &[u8]) -> Part<'_> {
    if p.first().is_some_and(u8::is_ascii_digit) {
        Part::Number(p)
    } else {
        Part::Form(p)
    }
}

/// A special form's place in the order: any other string, `dev`, `alpha` or `a`, `beta` or `b`,
/// `RC` or `rc`, `#`, `pl` or `p`.
fn rank(form: &[u8]) -> u8 {
    const FORMS: [(&[u8], u8); 10] = [
        (b"dev", 1),
        (b"alpha", 2),
        (b"a", 2),
        (b"beta", 3),
        (b"b", 3),
        (b"RC", 4),
        (b"rc", 4),
        (b"#", 5),
        (b"pl", 6),
        (b"p", 6),
    ];
    FORMS
        .iter()
        .find(|(name, _)| form.starts_with(name))
        .map_or(0, |&(_, r)| r)
}

fn number(digits: &[u8]) -> i64 {
    let run = digits.iter().take_while(|c| c.is_ascii_digit()).count();
    digits[..run].iter().fold(0i64, |n, &d| {
        n.saturating_mul(10).saturating_add((d - b'0') as i64)
    })
}

fn compare_parts(a: &[u8], b: &[u8]) -> Ordering {
    match (part(a), part(b)) {
        (Part::Number(x), Part::Number(y)) => number(x).cmp(&number(y)),
        (Part::Form(x), Part::Form(y)) => rank(x).cmp(&rank(y)),
        (Part::Number(_), Part::Form(y)) => rank(b"#").cmp(&rank(y)),
        (Part::Form(x), Part::Number(_)) => rank(x).cmp(&rank(b"#")),
    }
}

/// Whether PHP orders a version against others inconsistently, against itself among them: one
/// that reads as nothing but `.`, or one starting with `#` that ends in `.`.
fn unordered(v: &[u8]) -> bool {
    let p = parts(v);
    if v.first() == Some(&b'#') {
        return v.ends_with(b".");
    }
    p.iter().all(Vec::is_empty)
}

/// `version_compare($a, $b)`: -1, 0 or 1.
pub(crate) fn compare(a: &[u8], b: &[u8]) -> Result<i64, Failed> {
    let cut = |s: &[u8]| s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())].to_vec();
    let (a, b) = (cut(a), cut(b));
    match (a.is_empty(), b.is_empty()) {
        (true, true) => return Ok(0),
        (true, false) => return Ok(-1),
        (false, true) => return Ok(1),
        _ => {}
    }
    if unordered(&a) || unordered(&b) {
        return Err(Failed::Refused(
            "a version of nothing but separators, or one starting with # that ends in a dot, \
             which PHP orders inconsistently, against itself among others"
                .to_string(),
        ));
    }
    let (pa, pb) = (parts(&a), parts(&b));
    for k in 0..pa.len().max(pb.len()) {
        let o = match (pa.get(k), pb.get(k)) {
            (Some(x), Some(y)) => compare_parts(x, y),
            (Some(x), None) => match part(x) {
                Part::Number(_) => Ordering::Greater,
                Part::Form(_) => compare_parts(x, b"#"),
            },
            (None, Some(y)) => match part(y) {
                Part::Number(_) => Ordering::Less,
                Part::Form(_) => compare_parts(b"#", y),
            },
            (None, None) => Ordering::Equal,
        };
        if o != Ordering::Equal {
            return Ok(o as i64);
        }
    }
    Ok(0)
}

/// `version_compare($a, $b, $operator)`.
pub(crate) fn compare_with(a: &[u8], b: &[u8], operator: &[u8]) -> Result<bool, Failed> {
    let c = compare(a, b)?;
    Ok(match operator {
        b"<" | b"lt" => c < 0,
        b"<=" | b"le" => c <= 0,
        b">" | b"gt" => c > 0,
        b">=" | b"ge" => c >= 0,
        b"==" | b"=" | b"eq" => c == 0,
        b"!=" | b"<>" | b"ne" => c != 0,
        _ => {
            return Err(Failed::value_error(
                "version_compare(): Argument #3 ($operator) must be a valid comparison operator",
            ));
        }
    })
}
