// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Argon2i and Argon2id: RustCrypto's `argon2` crate, and PHP's encoded form around it, whp's
//! own.

use argon2::{Argon2, Block, Params, Version};

use super::{Algo, HashError};

/// The standard base-64 alphabet, which the encoded form writes without padding.
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The bytes of the hash `password_hash` stores.
pub(super) const HASH_LEN: usize = 32;

/// The parameters one hash is made or checked with.
pub(super) struct Setting {
    pub(super) algo: Algo,
    pub(super) version: Version,
    pub(super) memory: u32,
    pub(super) time: u32,
    pub(super) threads: u32,
}

pub(super) fn encode(out: &mut Vec<u8>, bytes: &[u8]) {
    for chunk in bytes.chunks(3) {
        let w = chunk
            .iter()
            .enumerate()
            .fold(0u32, |w, (i, &b)| w | u32::from(b) << (16 - 8 * i));
        for k in 0..=chunk.len() {
            out.push(B64[((w >> (18 - 6 * k)) & 0x3f) as usize]);
        }
    }
}

/// Unpadded standard base-64: a lone character, or bits left over that are not zero, read as
/// nothing.
fn decode(chars: &[u8]) -> Option<Vec<u8>> {
    if chars.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(chars.len() * 3 / 4);
    for chunk in chars.chunks(4) {
        let mut w = 0u32;
        for (k, &c) in chunk.iter().enumerate() {
            let v = B64.iter().position(|&a| a == c)? as u32;
            w |= v << (18 - 6 * k);
        }
        let n = chunk.len() - 1;
        let keep = 24 - 8 * n as u32;
        if n < 3 && w & ((1 << keep) - 1) != 0 {
            return None;
        }
        out.extend((0..n).map(|i| (w >> (16 - 8 * i)) as u8));
    }
    Some(out)
}

/// The hash of `password` under `setting` and `salt`, `len` bytes long. The memory the
/// parameters ask for is reserved first; a host that cannot give it ends the hash.
pub(super) fn raw(
    password: &[u8],
    salt: &[u8],
    setting: &Setting,
    len: usize,
) -> Result<Vec<u8>, HashError> {
    let params = Params::new(setting.memory, setting.time, setting.threads, Some(len))
        .map_err(|e| HashError::Value(e.to_string()))?;
    let algorithm = match setting.algo {
        Algo::Argon2i => argon2::Algorithm::Argon2i,
        _ => argon2::Algorithm::Argon2id,
    };
    let mut blocks: Vec<Block> = Vec::new();
    blocks
        .try_reserve_exact(params.block_count())
        .map_err(|_| HashError::Memory)?;
    blocks.resize(params.block_count(), Block::new());
    let mut out = vec![0; len];
    Argon2::new(algorithm, setting.version, params)
        .hash_password_into_with_memory(password, salt, &mut out, &mut blocks)
        .map_err(|e| HashError::Value(e.to_string()))?;
    Ok(out)
}

/// `password_hash`'s encoded form.
pub(super) fn hash(password: &[u8], salt: &[u8], setting: &Setting) -> Result<Vec<u8>, HashError> {
    let h = raw(password, salt, setting, HASH_LEN)?;
    let mut out = format!(
        "${}$v=19$m={},t={},p={}$",
        setting.algo.name(),
        setting.memory,
        setting.time,
        setting.threads
    )
    .into_bytes();
    encode(&mut out, salt);
    out.push(b'$');
    encode(&mut out, &h);
    Ok(out)
}

/// A decimal number as the encoded form writes one: digits only, no sign, no leading zero,
/// within 32 bits.
fn decimal(s: &[u8]) -> Option<(u32, &[u8])> {
    let n = s.iter().take_while(|c| c.is_ascii_digit()).count();
    if n == 0 || (n > 1 && s[0] == b'0') {
        return None;
    }
    let mut v: u32 = 0;
    for &d in &s[..n] {
        v = v.checked_mul(10)?.checked_add(u32::from(d - b'0'))?;
    }
    Some((v, &s[n..]))
}

/// Reads an encoded hash: `$argon2i` or `$argon2id`, an optional `$v=`, `$m=…,t=…,p=…`, then the
/// salt and the hash. Returns the setting, the salt and the hash.
pub(super) fn parse(hash: &[u8]) -> Option<(Setting, Vec<u8>, Vec<u8>)> {
    let (algo, mut rest) = if let Some(r) = hash.strip_prefix(b"$argon2id") {
        (Algo::Argon2id, r)
    } else {
        (Algo::Argon2i, hash.strip_prefix(b"$argon2i")?)
    };
    let mut version = 0x10;
    if let Some(r) = rest.strip_prefix(b"$v=") {
        let (v, r) = decimal(r)?;
        version = v;
        rest = r;
    }
    let r = rest.strip_prefix(b"$m=")?;
    let (memory, r) = decimal(r)?;
    let r = r.strip_prefix(b",t=")?;
    let (time, r) = decimal(r)?;
    let r = r.strip_prefix(b",p=")?;
    let (threads, r) = decimal(r)?;
    let r = r.strip_prefix(b"$")?;
    let cut = r.iter().position(|&c| c == b'$')?;
    let salt = decode(&r[..cut])?;
    let h = decode(&r[cut + 1..])?;
    let version = Version::try_from(version).ok()?;
    Some((
        Setting {
            algo,
            version,
            memory,
            time,
            threads,
        },
        salt,
        h,
    ))
}

/// Checks a stored Argon2 hash as `password_verify` does: the hash is read to its first NUL.
pub(super) fn verify(password: &[u8], hash: &[u8]) -> bool {
    let hash = super::c_string(hash);
    let Some((setting, salt, h)) = parse(hash) else {
        return false;
    };
    if salt.len() < 8
        || h.len() < 4
        || setting.time < 1
        || setting.threads < 1
        || setting.threads > 0xff_ffff
    {
        return false;
    }
    if u64::from(setting.memory) < 8 * u64::from(setting.threads) {
        return false;
    }
    match raw(password, &salt, &setting, h.len()) {
        Ok(mine) => mine.iter().zip(&h).fold(0, |acc, (a, b)| acc | (a ^ b)) == 0,
        Err(_) => false,
    }
}
