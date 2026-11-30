// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `base64_encode`, `base64_decode`, `bin2hex`, `hex2bin` and `str_rot13`.

use super::{Failed, too_long};

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `base64_encode`.
pub(crate) fn base64_encode(s: &[u8]) -> Result<Vec<u8>, Failed> {
    too_long(s.len().div_ceil(3).saturating_mul(4), super::MOST)?;
    let mut out = Vec::with_capacity(s.len().div_ceil(3) * 4);
    for chunk in s.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (k, &b)| n | (b as u32) << (16 - 8 * k));
        for k in 0..4 {
            if k <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * k) & 63) as usize]);
            } else {
                out.push(b'=');
            }
        }
    }
    Ok(out)
}

fn sextet(c: u8) -> Option<u32> {
    ALPHABET.iter().position(|&a| a == c).map(|p| p as u32)
}

/// `base64_decode`: None where it gives false.
pub(crate) fn base64_decode(s: &[u8], strict: bool) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut bits = 0u32;
    let mut held = 0;
    let mut padding = 0;
    for &c in s {
        if c == b'=' {
            padding += 1;
            continue;
        }
        let Some(v) = sextet(c) else {
            if strict && !matches!(c, b' ' | b'\t' | b'\r' | b'\n') {
                return None;
            }
            continue;
        };
        if padding > 0 && strict {
            return None;
        }
        bits = bits << 6 | v;
        held += 1;
        if held == 4 {
            out.extend_from_slice(&[(bits >> 16) as u8, (bits >> 8) as u8, bits as u8]);
            bits = 0;
            held = 0;
        }
    }
    match held {
        0 => {}
        1 if strict => return None,
        1 => {}
        2 => {
            if strict && padding != 0 && padding != 2 {
                return None;
            }
            out.push((bits >> 4) as u8);
        }
        _ => {
            if strict && padding != 0 && padding != 1 {
                return None;
            }
            out.extend_from_slice(&[(bits >> 10) as u8, (bits >> 2) as u8]);
        }
    }
    if strict && held == 0 && padding > 0 {
        return None;
    }
    Some(out)
}

const HEX: &[u8; 16] = b"0123456789abcdef";

/// `bin2hex`.
pub(crate) fn bin2hex(s: &[u8]) -> Result<Vec<u8>, Failed> {
    too_long(s.len().saturating_mul(2), super::MOST)?;
    Ok(s.iter()
        .flat_map(|&b| [HEX[(b >> 4) as usize], HEX[(b & 15) as usize]])
        .collect())
}

/// `hex2bin`; where it gives false, the warning PHP raises.
pub(crate) fn hex2bin(s: &[u8]) -> Result<Vec<u8>, Failed> {
    if !s.len().is_multiple_of(2) {
        return Err(Failed::warning(
            "Hexadecimal input string must have an even length",
            true,
        ));
    }
    let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    s.chunks(2)
        .map(|p| match (digit(p[0]), digit(p[1])) {
            (Some(h), Some(l)) => Ok(h << 4 | l),
            _ => Err(Failed::warning(
                "Input string must be hexadecimal string",
                true,
            )),
        })
        .collect()
}

/// `str_rot13`.
pub(crate) fn rot13(s: &[u8]) -> Vec<u8> {
    s.iter()
        .map(|&c| match c {
            b'a'..=b'z' => (c - b'a' + 13) % 26 + b'a',
            b'A'..=b'Z' => (c - b'A' + 13) % 26 + b'A',
            _ => c,
        })
        .collect()
}
