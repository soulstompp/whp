// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `crypt()`'s Blowfish schemes, `$2a$`, `$2b$`, `$2x$` and `$2y$`: RustCrypto's Blowfish, with
//! bcrypt's setup and rounds, the key each prefix reads and the setting around it whp's own.

use blowfish::Blowfish;

use super::{BCRYPT64, failure};

/// The prefixes `crypt()` reads as Blowfish, by the letter after `$2`.
fn known(letter: u8) -> bool {
    matches!(letter, b'a' | b'b' | b'x' | b'y')
}

/// A character's value in bcrypt's alphabet.
fn value(c: u8) -> Option<u32> {
    BCRYPT64.iter().position(|&a| a == c).map(|v| v as u32)
}

/// bcrypt's base-64, most significant bits first, over `bytes`, as many characters as the bits
/// fill.
fn encode(out: &mut Vec<u8>, bytes: &[u8]) {
    for chunk in bytes.chunks(3) {
        let w = chunk
            .iter()
            .enumerate()
            .fold(0u32, |w, (i, &b)| w | u32::from(b) << (16 - 8 * i));
        for k in 0..=chunk.len() {
            out.push(BCRYPT64[((w >> (18 - 6 * k)) & 0x3f) as usize]);
        }
    }
}

/// The salt's sixteen bytes from its 22 characters; the last character gives two bits.
fn decode_salt(chars: &[u8]) -> Option<[u8; 16]> {
    let mut bits: u128 = 0;
    for &c in &chars[..21] {
        bits = (bits << 6) | u128::from(value(c)?);
    }
    bits = (bits << 2) | u128::from(value(chars[21])? >> 4);
    Some(bits.to_be_bytes())
}

/// The key the setup reads and the key the rounds read, each eighteen words, from the
/// password's bytes and the NUL that ends them, cycled.
///
/// `$2x$` widens each byte as a signed one before it joins its word. `$2a$` reads them as `$2y$`
/// and `$2b$` do, except where a byte with its top bit set stands after the first of its word and
/// widening would change no word: there the setup's first word has bit 16 flipped.
fn keys(password: &[u8], letter: u8) -> ([u8; 72], [u8; 72]) {
    let mut bytes: Vec<u8> = password.iter().copied().take(72).collect();
    if bytes.len() < 72 {
        bytes.push(0);
    }
    let mut at = 0;
    let mut plain = [0u32; 18];
    let mut widened = [0u32; 18];
    let mut high = false;
    for (p, w) in plain.iter_mut().zip(widened.iter_mut()) {
        for k in 0..4 {
            let b = bytes[at];
            *p = (*p << 8) | u32::from(b);
            *w = (*w << 8) | (b as i8 as i32 as u32);
            high |= k > 0 && b >= 0x80;
            at = (at + 1) % bytes.len();
        }
    }
    let words = if letter == b'x' { widened } else { plain };
    let mut setup = words;
    if letter == b'a' && high && plain == widened {
        setup[0] ^= 0x1_0000;
    }
    (as_bytes(&setup), as_bytes(&words))
}

fn as_bytes(words: &[u32; 18]) -> [u8; 72] {
    let mut out = [0u8; 72];
    for (o, w) in out.chunks_mut(4).zip(words) {
        o.copy_from_slice(&w.to_be_bytes());
    }
    out
}

/// bcrypt's expensive setup, `2^cost` rounds of it, then its 24 bytes of
/// `OrpheanBeholderScryDoubt` encrypted 64 times.
fn bcrypt(cost: u32, salt: &[u8; 16], setup: &[u8], key: &[u8]) -> [u8; 24] {
    let mut state = Blowfish::bc_init_state();
    state.salted_expand_key(salt, setup);
    for _ in 0..1u64 << cost {
        state.bc_expand_key(key);
        state.bc_expand_key(salt);
    }
    let mut out = [0u8; 24];
    for (o, c) in out.chunks_mut(8).zip(b"OrpheanBeholderScryDoubt".chunks(8)) {
        let mut lr = [
            u32::from_be_bytes([c[0], c[1], c[2], c[3]]),
            u32::from_be_bytes([c[4], c[5], c[6], c[7]]),
        ];
        for _ in 0..64 {
            lr = state.bc_encrypt(lr);
        }
        o[..4].copy_from_slice(&lr[0].to_be_bytes());
        o[4..].copy_from_slice(&lr[1].to_be_bytes());
    }
    out
}

/// `crypt()` with a `$2` salt: a known letter, `$`, a two-digit cost from 04 to 31, `$` and 22
/// characters of bcrypt's alphabet; what follows is not read.
pub(super) fn crypt(password: &[u8], salt: &[u8]) -> Vec<u8> {
    let ok = salt.len() >= 29
        && known(salt[2])
        && salt[3] == b'$'
        && salt[4].is_ascii_digit()
        && salt[5].is_ascii_digit()
        && salt[6] == b'$';
    if !ok {
        return failure(salt);
    }
    let cost = u32::from(salt[4] - b'0') * 10 + u32::from(salt[5] - b'0');
    if !(4..=31).contains(&cost) {
        return failure(salt);
    }
    let Some(raw) = decode_salt(&salt[7..29]) else {
        return failure(salt);
    };
    let (setup, key) = keys(password, salt[2]);
    let hash = bcrypt(cost, &raw, &setup, &key);
    let mut out = salt[..7].to_vec();
    encode(&mut out, &raw);
    encode(&mut out, &hash[..23]);
    out
}
