// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `crypt()`'s SHA-256 and SHA-512 schemes, `$5$` and `$6$`: whp's own, over RustCrypto's SHA-2.

use sha2::{Digest, Sha256, Sha512};

use super::{failure, to64};

/// The rounds when the salt names none, and the fewest and most it may name.
const ROUNDS_DEFAULT: u64 = 5000;
const ROUNDS_MIN: u64 = 1000;
const ROUNDS_MAX: u64 = 999_999_999;

/// SHA-256's 32 bytes in the order they are written, three at a time, then the last two.
const ORDER_256: [(usize, usize, usize); 10] = [
    (0, 10, 20),
    (21, 1, 11),
    (12, 22, 2),
    (3, 13, 23),
    (24, 4, 14),
    (15, 25, 5),
    (6, 16, 26),
    (27, 7, 17),
    (18, 28, 8),
    (9, 19, 29),
];

/// SHA-512's 64 bytes in the order they are written, three at a time, then the last one.
const ORDER_512: [(usize, usize, usize); 21] = [
    (0, 21, 42),
    (22, 43, 1),
    (44, 2, 23),
    (3, 24, 45),
    (25, 46, 4),
    (47, 5, 26),
    (6, 27, 48),
    (28, 49, 7),
    (50, 8, 29),
    (9, 30, 51),
    (31, 52, 10),
    (53, 11, 32),
    (12, 33, 54),
    (34, 55, 13),
    (56, 14, 35),
    (15, 36, 57),
    (37, 58, 16),
    (59, 17, 38),
    (18, 39, 60),
    (40, 61, 19),
    (62, 20, 41),
];

/// Reads `rounds=` as C's `strtoul` reads a base-10 number: spaces first, a sign, the digits;
/// a value past an unsigned long gives the largest, and a minus sign negates it. Returns the
/// value and where the reading stopped.
fn strtoul(s: &[u8]) -> (u64, usize) {
    let mut i = s
        .iter()
        .take_while(|c| matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r'))
        .count();
    let negative = match s.get(i) {
        Some(b'-') => {
            i += 1;
            true
        }
        Some(b'+') => {
            i += 1;
            false
        }
        _ => false,
    };
    let start = i;
    let mut value: u64 = 0;
    let mut over = false;
    while let Some(d) = s.get(i).filter(|c| c.is_ascii_digit()) {
        match value
            .checked_mul(10)
            .and_then(|v| v.checked_add(u64::from(d - b'0')))
        {
            Some(v) => value = v,
            None => over = true,
        }
        i += 1;
    }
    if i == start {
        return (0, 0);
    }
    let value = if over {
        u64::MAX
    } else if negative {
        value.wrapping_neg()
    } else {
        value
    };
    (value, i)
}

/// `crypt()` with a `$5$` (`wide` false) or `$6$` (`wide` true) salt.
pub(super) fn crypt(password: &[u8], salt: &[u8], wide: bool) -> Vec<u8> {
    let mut rest = &salt[3..];
    let mut rounds = ROUNDS_DEFAULT;
    let mut named = false;
    if let Some(after) = rest.strip_prefix(b"rounds=") {
        let (value, end) = strtoul(after);
        if after.get(end) == Some(&b'$') {
            if !(ROUNDS_MIN..=ROUNDS_MAX).contains(&value) {
                return failure(salt);
            }
            rounds = value;
            named = true;
            rest = &after[end + 1..];
        }
    }
    let end = rest
        .iter()
        .take(16)
        .position(|&c| c == b'$')
        .unwrap_or(rest.len().min(16));
    let salt_bytes = &rest[..end];
    let mut out = if wide {
        b"$6$".to_vec()
    } else {
        b"$5$".to_vec()
    };
    if named {
        out.extend_from_slice(format!("rounds={rounds}$").as_bytes());
    }
    out.extend_from_slice(salt_bytes);
    out.push(b'$');
    if wide {
        let f = rounds_of::<Sha512>(password, salt_bytes, rounds);
        for (a, b, c) in ORDER_512 {
            to64(
                &mut out,
                (u32::from(f[a]) << 16) | (u32::from(f[b]) << 8) | u32::from(f[c]),
                4,
            );
        }
        to64(&mut out, u32::from(f[63]), 2);
    } else {
        let f = rounds_of::<Sha256>(password, salt_bytes, rounds);
        for (a, b, c) in ORDER_256 {
            to64(
                &mut out,
                (u32::from(f[a]) << 16) | (u32::from(f[b]) << 8) | u32::from(f[c]),
                4,
            );
        }
        to64(&mut out, (u32::from(f[31]) << 8) | u32::from(f[30]), 3);
    }
    out
}

/// `bytes` repeated to `len` bytes.
fn stretched(bytes: &[u8], len: usize) -> Vec<u8> {
    bytes.iter().copied().cycle().take(len).collect()
}

fn rounds_of<H: Digest>(password: &[u8], salt: &[u8], rounds: u64) -> Vec<u8> {
    let n = <H as Digest>::output_size();
    let mut b = H::new();
    b.update(password);
    b.update(salt);
    b.update(password);
    let b = b.finalize();

    let mut a = H::new();
    a.update(password);
    a.update(salt);
    a.update(stretched(&b, password.len()));
    let mut bits = password.len();
    while bits > 0 {
        if bits & 1 == 1 {
            a.update(&b[..]);
        } else {
            a.update(password);
        }
        bits >>= 1;
    }
    let a = a.finalize().to_vec();

    let mut dp = H::new();
    for _ in 0..password.len() {
        dp.update(password);
    }
    let p = stretched(&dp.finalize(), password.len());

    let mut ds = H::new();
    for _ in 0..16 + usize::from(a[0]) {
        ds.update(salt);
    }
    let s = stretched(&ds.finalize(), salt.len());

    let mut last = a;
    for i in 0..rounds {
        let mut c = H::new();
        if i & 1 == 1 {
            c.update(&p);
        } else {
            c.update(&last);
        }
        if i % 3 != 0 {
            c.update(&s);
        }
        if i % 7 != 0 {
            c.update(&p);
        }
        if i & 1 == 1 {
            c.update(&last);
        } else {
            c.update(&p);
        }
        last.copy_from_slice(&c.finalize());
    }
    debug_assert_eq!(last.len(), n);
    last
}
