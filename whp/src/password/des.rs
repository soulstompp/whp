// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `crypt()`'s two DES schemes: the standard one (a two-character salt) and the extended one
//! (`_`, four characters of count and four of salt). DES itself is whp's own, from FIPS 46-3; the
//! salt swaps bits of the expansion, which no block cipher crate offers.

use super::{CRYPT64, crypt64_value, failure};

const IP: [u8; 64] = [
    58, 50, 42, 34, 26, 18, 10, 2, 60, 52, 44, 36, 28, 20, 12, 4, 62, 54, 46, 38, 30, 22, 14, 6,
    64, 56, 48, 40, 32, 24, 16, 8, 57, 49, 41, 33, 25, 17, 9, 1, 59, 51, 43, 35, 27, 19, 11, 3, 61,
    53, 45, 37, 29, 21, 13, 5, 63, 55, 47, 39, 31, 23, 15, 7,
];

const FP: [u8; 64] = [
    40, 8, 48, 16, 56, 24, 64, 32, 39, 7, 47, 15, 55, 23, 63, 31, 38, 6, 46, 14, 54, 22, 62, 30,
    37, 5, 45, 13, 53, 21, 61, 29, 36, 4, 44, 12, 52, 20, 60, 28, 35, 3, 43, 11, 51, 19, 59, 27,
    34, 2, 42, 10, 50, 18, 58, 26, 33, 1, 41, 9, 49, 17, 57, 25,
];

const E: [u8; 48] = [
    32, 1, 2, 3, 4, 5, 4, 5, 6, 7, 8, 9, 8, 9, 10, 11, 12, 13, 12, 13, 14, 15, 16, 17, 16, 17, 18,
    19, 20, 21, 20, 21, 22, 23, 24, 25, 24, 25, 26, 27, 28, 29, 28, 29, 30, 31, 32, 1,
];

const P: [u8; 32] = [
    16, 7, 20, 21, 29, 12, 28, 17, 1, 15, 23, 26, 5, 18, 31, 10, 2, 8, 24, 14, 32, 27, 3, 9, 19,
    13, 30, 6, 22, 11, 4, 25,
];

const PC1: [u8; 56] = [
    57, 49, 41, 33, 25, 17, 9, 1, 58, 50, 42, 34, 26, 18, 10, 2, 59, 51, 43, 35, 27, 19, 11, 3, 60,
    52, 44, 36, 63, 55, 47, 39, 31, 23, 15, 7, 62, 54, 46, 38, 30, 22, 14, 6, 61, 53, 45, 37, 29,
    21, 13, 5, 28, 20, 12, 4,
];

const PC2: [u8; 48] = [
    14, 17, 11, 24, 1, 5, 3, 28, 15, 6, 21, 10, 23, 19, 12, 4, 26, 8, 16, 7, 27, 20, 13, 2, 41, 52,
    31, 37, 47, 55, 30, 40, 51, 45, 33, 48, 44, 49, 39, 56, 34, 53, 46, 42, 50, 36, 29, 32,
];

const SHIFTS: [u8; 16] = [1, 1, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1];

const S: [[u8; 64]; 8] = [
    [
        14, 4, 13, 1, 2, 15, 11, 8, 3, 10, 6, 12, 5, 9, 0, 7, 0, 15, 7, 4, 14, 2, 13, 1, 10, 6, 12,
        11, 9, 5, 3, 8, 4, 1, 14, 8, 13, 6, 2, 11, 15, 12, 9, 7, 3, 10, 5, 0, 15, 12, 8, 2, 4, 9,
        1, 7, 5, 11, 3, 14, 10, 0, 6, 13,
    ],
    [
        15, 1, 8, 14, 6, 11, 3, 4, 9, 7, 2, 13, 12, 0, 5, 10, 3, 13, 4, 7, 15, 2, 8, 14, 12, 0, 1,
        10, 6, 9, 11, 5, 0, 14, 7, 11, 10, 4, 13, 1, 5, 8, 12, 6, 9, 3, 2, 15, 13, 8, 10, 1, 3, 15,
        4, 2, 11, 6, 7, 12, 0, 5, 14, 9,
    ],
    [
        10, 0, 9, 14, 6, 3, 15, 5, 1, 13, 12, 7, 11, 4, 2, 8, 13, 7, 0, 9, 3, 4, 6, 10, 2, 8, 5,
        14, 12, 11, 15, 1, 13, 6, 4, 9, 8, 15, 3, 0, 11, 1, 2, 12, 5, 10, 14, 7, 1, 10, 13, 0, 6,
        9, 8, 7, 4, 15, 14, 3, 11, 5, 2, 12,
    ],
    [
        7, 13, 14, 3, 0, 6, 9, 10, 1, 2, 8, 5, 11, 12, 4, 15, 13, 8, 11, 5, 6, 15, 0, 3, 4, 7, 2,
        12, 1, 10, 14, 9, 10, 6, 9, 0, 12, 11, 7, 13, 15, 1, 3, 14, 5, 2, 8, 4, 3, 15, 0, 6, 10, 1,
        13, 8, 9, 4, 5, 11, 12, 7, 2, 14,
    ],
    [
        2, 12, 4, 1, 7, 10, 11, 6, 8, 5, 3, 15, 13, 0, 14, 9, 14, 11, 2, 12, 4, 7, 13, 1, 5, 0, 15,
        10, 3, 9, 8, 6, 4, 2, 1, 11, 10, 13, 7, 8, 15, 9, 12, 5, 6, 3, 0, 14, 11, 8, 12, 7, 1, 14,
        2, 13, 6, 15, 0, 9, 10, 4, 5, 3,
    ],
    [
        12, 1, 10, 15, 9, 2, 6, 8, 0, 13, 3, 4, 14, 7, 5, 11, 10, 15, 4, 2, 7, 12, 9, 5, 6, 1, 13,
        14, 0, 11, 3, 8, 9, 14, 15, 5, 2, 8, 12, 3, 7, 0, 4, 10, 1, 13, 11, 6, 4, 3, 2, 12, 9, 5,
        15, 10, 11, 14, 1, 7, 6, 0, 8, 13,
    ],
    [
        4, 11, 2, 14, 15, 0, 8, 13, 3, 12, 9, 7, 5, 10, 6, 1, 13, 0, 11, 7, 4, 9, 1, 10, 14, 3, 5,
        12, 2, 15, 8, 6, 1, 4, 11, 13, 12, 3, 7, 14, 10, 15, 6, 8, 0, 5, 9, 2, 6, 11, 13, 8, 1, 4,
        10, 7, 9, 5, 0, 15, 14, 2, 3, 12,
    ],
    [
        13, 2, 8, 4, 6, 15, 11, 1, 10, 9, 3, 14, 5, 0, 12, 7, 1, 15, 13, 8, 10, 3, 7, 4, 12, 5, 6,
        11, 0, 14, 9, 2, 7, 11, 4, 1, 9, 12, 14, 2, 0, 6, 10, 13, 15, 3, 5, 8, 2, 1, 14, 7, 4, 10,
        8, 13, 15, 12, 9, 0, 3, 5, 6, 11,
    ],
];

/// Picks `table`'s bits out of `input`, `width` bits wide, numbered from 1 at the most
/// significant end, as FIPS 46-3 numbers them.
fn permute(input: u64, width: u32, table: &[u8]) -> u64 {
    table.iter().fold(0, |out, &bit| {
        (out << 1) | ((input >> (width - u32::from(bit))) & 1)
    })
}

/// The permutations a block goes through, each laid out by the input byte it reads, and each
/// substitution box joined with the permutation after it.
struct Tables {
    ip: Vec<[u64; 256]>,
    fp: Vec<[u64; 256]>,
    e: Vec<[u64; 256]>,
    sp: [[u64; 64]; 8],
}

fn tables() -> &'static Tables {
    static TABLES: std::sync::OnceLock<Tables> = std::sync::OnceLock::new();
    TABLES.get_or_init(|| {
        let bytes = |table: &[u8], width: u32| -> Vec<[u64; 256]> {
            (0..width / 8)
                .map(|j| {
                    std::array::from_fn(|v| {
                        permute((v as u64) << (width - 8 * (j + 1)), width, table)
                    })
                })
                .collect()
        };
        let sp = std::array::from_fn(|i| {
            std::array::from_fn(|six| {
                let row = ((six >> 4) & 2) | (six & 1);
                let col = (six >> 1) & 0xf;
                permute(u64::from(S[i][row * 16 + col]) << (28 - 4 * i), 32, &P)
            })
        });
        Tables {
            ip: bytes(&IP, 64),
            fp: bytes(&FP, 64),
            e: bytes(&E, 32),
            sp,
        }
    })
}

/// A permutation read through its tables, one input byte at a time.
fn by_bytes(table: &[[u64; 256]], input: u64, width: u32) -> u64 {
    table.iter().enumerate().fold(0, |out, (j, t)| {
        out | t[((input >> (width - 8 * (j as u32 + 1))) & 0xff) as usize]
    })
}

/// A DES key's sixteen round keys, each 48 bits.
pub(super) struct Schedule([u64; 16]);

impl Schedule {
    pub(super) fn new(key: u64) -> Schedule {
        let both = permute(key, 64, &PC1);
        let mut c = both >> 28;
        let mut d = both & 0x0fff_ffff;
        let mut keys = [0; 16];
        for (round, &shift) in keys.iter_mut().zip(SHIFTS.iter()) {
            c = ((c << shift) | (c >> (28 - shift))) & 0x0fff_ffff;
            d = ((d << shift) | (d >> (28 - shift))) & 0x0fff_ffff;
            *round = permute((c << 28) | d, 56, &PC2);
        }
        Schedule(keys)
    }

    /// Encrypts `block` `count` times over, the salt's bits swapping each set bit's place in
    /// the expansion's first half with the place 24 after it.
    pub(super) fn encrypt(&self, block: u64, salt: u32, count: u32) -> u64 {
        let t = tables();
        let swap: u64 = (0..24)
            .filter(|i| salt >> i & 1 == 1)
            .map(|i| 1u64 << (23 - i))
            .sum();
        let mut b = block;
        for _ in 0..count {
            let x = by_bytes(&t.ip, b, 64);
            let mut l = x >> 32;
            let mut r = x & 0xffff_ffff;
            for k in &self.0 {
                let mut e = by_bytes(&t.e, r, 32);
                let s = ((e >> 24) ^ e) & swap;
                e ^= (s | (s << 24)) ^ k;
                let f = (0..8).fold(0u64, |acc, i| {
                    acc | t.sp[i][((e >> (42 - 6 * i)) & 0x3f) as usize]
                });
                (l, r) = (r, l ^ f);
            }
            b = by_bytes(&t.fp, (r << 32) | l, 64);
        }
        b
    }
}

/// Eight bytes of a password as a key: each byte's low seven bits, moved up past the parity bit.
fn key_of(bytes: &[u8]) -> u64 {
    (0..8).fold(0, |k, i| {
        (k << 8) | u64::from(bytes.get(i).map_or(0, |b| b << 1))
    })
}

/// The 64-bit result as eleven characters, six bits each from the top, the last padded.
fn encode(out: &mut Vec<u8>, block: u64) {
    let wide = u128::from(block) << 2;
    out.extend((0..11).map(|k| CRYPT64[((wide >> (60 - 6 * k)) & 0x3f) as usize]));
}

/// `crypt()` with a standard DES salt: its first two characters, each from the alphabet.
pub(super) fn standard(password: &[u8], salt: &[u8]) -> Vec<u8> {
    let (Some(a), Some(b)) = (
        salt.first().and_then(|&c| crypt64_value(c)),
        salt.get(1).and_then(|&c| crypt64_value(c)),
    ) else {
        return failure(salt);
    };
    let block = Schedule::new(key_of(password)).encrypt(0, a | (b << 6), 25);
    let mut out = salt[..2].to_vec();
    encode(&mut out, block);
    out
}

/// `crypt()` with an extended DES salt: `_`, four characters of count and four of salt, each
/// read least significant first.
pub(super) fn extended(password: &[u8], salt: &[u8]) -> Vec<u8> {
    let Some(setting) = salt.get(1..9) else {
        return failure(salt);
    };
    let mut values = [0u32; 8];
    for (v, &c) in values.iter_mut().zip(setting) {
        match crypt64_value(c) {
            Some(x) => *v = x,
            None => return failure(salt),
        }
    }
    let read = |vs: &[u32]| vs.iter().rev().fold(0, |acc, v| (acc << 6) | v);
    let count = read(&values[..4]);
    let bits = read(&values[4..]);
    if count == 0 {
        return failure(salt);
    }
    let mut key = key_of(password);
    for chunk in password.chunks(8).skip(1) {
        key = Schedule::new(key).encrypt(key, 0, 1) ^ key_of(chunk);
    }
    let block = Schedule::new(key).encrypt(0, bits, count);
    let mut out = salt[..9].to_vec();
    encode(&mut out, block);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_row_of_each_box_is_a_permutation() {
        for b in &S {
            for row in b.chunks(16) {
                let mut seen = [false; 16];
                row.iter().for_each(|&v| seen[v as usize] = true);
                assert!(seen.iter().all(|&s| s));
            }
        }
    }

    #[test]
    fn the_standard_known_answer() {
        let k = Schedule::new(0x1334_5779_9bbc_dff1);
        assert_eq!(
            k.encrypt(0x0123_4567_89ab_cdef, 0, 1),
            0x85e8_1354_0f0a_b405
        );
    }
}
