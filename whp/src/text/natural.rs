// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `strnatcmp` and `strnatcasecmp`: strings compared as a person orders them, runs of digits as
//! numbers.

use std::cmp::Ordering;

use super::is_space;

/// `strnatcmp($a, $b)`, or `strnatcasecmp` where `fold`: -1, 0 or 1.
pub(crate) fn compare(a: &[u8], b: &[u8], fold: bool) -> i64 {
    order(a, b, fold) as i64
}

fn order(a: &[u8], b: &[u8], fold: bool) -> Ordering {
    if a.is_empty() || b.is_empty() {
        return a.len().cmp(&b.len());
    }
    let start = |s: &[u8]| {
        let mut i = 0;
        while s.get(i) == Some(&b'0') && s.get(i + 1).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        i
    };
    let (mut i, mut j) = (start(a), start(b));
    loop {
        match (i >= a.len(), j >= b.len()) {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Less,
            (false, true) => return Ordering::Greater,
            _ => {}
        }
        while a.get(i).is_some_and(|&c| is_space(c)) {
            i += 1;
        }
        while b.get(j).is_some_and(|&c| is_space(c)) {
            j += 1;
        }
        let mut x = a.get(i).copied().unwrap_or(0);
        let mut y = b.get(j).copied().unwrap_or(0);
        if x.is_ascii_digit() && y.is_ascii_digit() {
            let o = if x == b'0' || y == b'0' {
                left_aligned(&a[i..], &b[j..])
            } else {
                right_aligned(&a[i..], &b[j..])
            };
            if o != Ordering::Equal {
                return o;
            }
            // Two equal runs: what follows each is compared as it is, whitespace and all.
            i += a[i..].iter().take_while(|c| c.is_ascii_digit()).count();
            j += b[j..].iter().take_while(|c| c.is_ascii_digit()).count();
            x = a.get(i).copied().unwrap_or(0);
            y = b.get(j).copied().unwrap_or(0);
        }
        let (x, y) = if fold {
            (x.to_ascii_uppercase(), y.to_ascii_uppercase())
        } else {
            (x, y)
        };
        if x != y {
            return x.cmp(&y);
        }
        i += 1;
        j += 1;
    }
}

/// Two runs of digits as whole numbers: the longer is the larger, and of two as long, the first
/// digit that differs decides.
fn right_aligned(a: &[u8], b: &[u8]) -> Ordering {
    let mut bias = Ordering::Equal;
    let mut k = 0;
    loop {
        let x = a.get(k).filter(|c| c.is_ascii_digit());
        let y = b.get(k).filter(|c| c.is_ascii_digit());
        match (x, y) {
            (None, None) => return bias,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => {
                if bias == Ordering::Equal {
                    bias = x.cmp(y);
                }
            }
        }
        k += 1;
    }
}

/// Two runs of digits as fractions: the first digit that differs decides, and a run that ends
/// first is the smaller.
fn left_aligned(a: &[u8], b: &[u8]) -> Ordering {
    let mut k = 0;
    loop {
        let x = a.get(k).filter(|c| c.is_ascii_digit());
        let y = b.get(k).filter(|c| c.is_ascii_digit());
        match (x, y) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x != y => return x.cmp(y),
            _ => {}
        }
        k += 1;
    }
}
