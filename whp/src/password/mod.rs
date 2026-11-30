// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's password hashing and `crypt()`, each giving PHP's bytes.
//!
//! [`hash`] is `password_hash` as a function of the password, the algorithm, the options and a
//! salt, so that a fixed salt gives a fixed answer; [`draw_salt`] draws the salt PHP draws, from
//! the operating system's randomness. [`verify`], [`info`] and [`needs_rehash`] read every form
//! PHP reads, and [`crypt`] gives every scheme PHP's `crypt()` gives, its failures as data.
//!
//! Blowfish, Argon2, MD5 and SHA-2 are RustCrypto's crates; DES, bcrypt's setup over Blowfish,
//! and every scheme's setting and encoding are whp's own.
//!
//! The `password_*` and `crypt` functions are built on it in their own step; nothing here is
//! wired in yet.

#![allow(dead_code)]

mod argon;
mod blowfish;
mod des;
mod md5;
mod sha;

#[cfg(test)]
mod census;

/// `crypt()`'s alphabet, `.` and `/`, the digits, then the letters.
const CRYPT64: &[u8; 64] = b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// bcrypt's alphabet, `.` and `/`, the letters, then the digits.
const BCRYPT64: &[u8; 64] = b"./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// A character's value in `crypt()`'s alphabet.
fn crypt64_value(c: u8) -> Option<u32> {
    CRYPT64.iter().position(|&a| a == c).map(|v| v as u32)
}

/// `n` characters of `crypt()`'s alphabet from `w`, least significant six bits first.
fn to64(out: &mut Vec<u8>, mut w: u32, n: usize) {
    for _ in 0..n {
        out.push(CRYPT64[(w & 0x3f) as usize]);
        w >>= 6;
    }
}

/// What `crypt()` gives for a salt it cannot read: `*0`, or `*1` where the salt starts `*0`.
fn failure(salt: &[u8]) -> Vec<u8> {
    if salt.starts_with(b"*0") {
        b"*1".to_vec()
    } else {
        b"*0".to_vec()
    }
}

/// The most of a salt `crypt()` reads, `CRYPT_SALT_LENGTH`.
pub(crate) const SALT_MAX: usize = 123;

/// The bytes before the first NUL, as C reads a string.
fn c_string(s: &[u8]) -> &[u8] {
    &s[..s.iter().position(|&b| b == 0).unwrap_or(s.len())]
}

/// `crypt($string, $salt)`.
pub(crate) fn crypt(password: &[u8], salt: &[u8]) -> Vec<u8> {
    let password = c_string(password);
    let salt = c_string(salt);
    let salt = &salt[..salt.len().min(SALT_MAX)];
    if salt.starts_with(b"$1$") {
        md5::crypt(password, salt)
    } else if salt.len() >= 4 && salt.starts_with(b"$2") && salt[3] == b'$' {
        blowfish::crypt(password, salt)
    } else if salt.starts_with(b"$5$") {
        sha::crypt(password, salt, false)
    } else if salt.starts_with(b"$6$") {
        sha::crypt(password, salt, true)
    } else if salt.starts_with(b"_") {
        des::extended(password, salt)
    } else {
        des::standard(password, salt)
    }
}

/// One of `password_algos()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Algo {
    Bcrypt,
    Argon2i,
    Argon2id,
}

impl Algo {
    /// `PASSWORD_DEFAULT`.
    pub(crate) const DEFAULT: Algo = Algo::Bcrypt;

    /// `password_algos()`, in its order.
    pub(crate) const ALL: [Algo; 3] = [Algo::Bcrypt, Algo::Argon2i, Algo::Argon2id];

    /// The identifier, `PASSWORD_*`'s value and `password_get_info`'s `algo`.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Algo::Bcrypt => "2y",
            Algo::Argon2i => "argon2i",
            Algo::Argon2id => "argon2id",
        }
    }

    /// `password_get_info`'s `algoName`.
    pub(crate) fn long_name(self) -> &'static str {
        match self {
            Algo::Bcrypt => "bcrypt",
            Algo::Argon2i => "argon2i",
            Algo::Argon2id => "argon2id",
        }
    }

    /// The algorithm a string names.
    pub(crate) fn from_name(name: &[u8]) -> Option<Algo> {
        Algo::ALL.into_iter().find(|a| a.name().as_bytes() == name)
    }

    /// The algorithm an integer names, as the constants' old values did; 0 is the default.
    pub(crate) fn from_int(n: i64) -> Option<Algo> {
        match n {
            0 | 1 => Some(Algo::Bcrypt),
            2 => Some(Algo::Argon2i),
            3 => Some(Algo::Argon2id),
            _ => None,
        }
    }
}

/// `PASSWORD_BCRYPT_DEFAULT_COST`.
pub(crate) const BCRYPT_DEFAULT_COST: i64 = 12;
/// `PASSWORD_ARGON2_DEFAULT_MEMORY_COST`.
pub(crate) const ARGON2_DEFAULT_MEMORY_COST: i64 = 65536;
/// `PASSWORD_ARGON2_DEFAULT_TIME_COST`.
pub(crate) const ARGON2_DEFAULT_TIME_COST: i64 = 4;
/// `PASSWORD_ARGON2_DEFAULT_THREADS`.
pub(crate) const ARGON2_DEFAULT_THREADS: i64 = 1;
/// `PASSWORD_ARGON2_PROVIDER`.
pub(crate) const ARGON2_PROVIDER: &str = "standard";

/// The warning `password_hash` gives for a `salt` option, which it ignores.
pub(crate) const SALT_IGNORED: &str =
    "The \"salt\" option has been ignored, since providing a custom salt is no longer supported";

/// The `ValueError` for an algorithm `password_hash` does not know, after its function's name.
pub(crate) const UNKNOWN_ALGO: &str =
    "Argument #2 ($algo) must be a valid password hashing algorithm";

/// The options `password_hash` and `password_needs_rehash` read, each already an integer; an
/// option not given is `None`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Options {
    pub(crate) cost: Option<i64>,
    pub(crate) memory_cost: Option<i64>,
    pub(crate) time_cost: Option<i64>,
    pub(crate) threads: Option<i64>,
}

impl Options {
    fn cost(&self) -> i64 {
        self.cost.unwrap_or(BCRYPT_DEFAULT_COST)
    }
    fn memory_cost(&self) -> i64 {
        self.memory_cost.unwrap_or(ARGON2_DEFAULT_MEMORY_COST)
    }
    fn time_cost(&self) -> i64 {
        self.time_cost.unwrap_or(ARGON2_DEFAULT_TIME_COST)
    }
    fn threads(&self) -> i64 {
        self.threads.unwrap_or(ARGON2_DEFAULT_THREADS)
    }
}

/// Why `password_hash` gives no hash.
#[derive(Debug)]
pub(crate) enum HashError {
    /// A `ValueError`, with PHP's message.
    Value(String),
    /// The host could not give the memory Argon2's options ask for.
    Memory,
    /// The operating system gave no randomness for the salt.
    Random(getrandom::Error),
}

/// The salt's length in characters.
fn salt_len(algo: Algo) -> usize {
    if algo == Algo::Bcrypt { 22 } else { 16 }
}

/// The salt `password_hash` draws: base-64 of the operating system's random bytes, `+` written
/// `.`, cut to the algorithm's length.
pub(crate) fn draw_salt(algo: Algo) -> Result<Vec<u8>, getrandom::Error> {
    let n = salt_len(algo);
    let mut raw = vec![0u8; n * 3 / 4 + 1];
    getrandom::fill(&mut raw)?;
    let mut out = Vec::new();
    argon::encode(&mut out, &raw);
    out.truncate(n);
    out.iter_mut()
        .filter(|c| **c == b'+')
        .for_each(|c| *c = b'.');
    Ok(out)
}

/// `password_hash($password, $algo, $options)` with a salt drawn by [`draw_salt`].
pub(crate) fn hash_drawn(
    password: &[u8],
    algo: Algo,
    options: &Options,
) -> Result<Vec<u8>, HashError> {
    let salt = draw_salt(algo).map_err(HashError::Random)?;
    hash(password, algo, options, &salt)
}

/// `password_hash($password, $algo, $options)` with the salt given, as many characters as
/// [`draw_salt`] gives.
pub(crate) fn hash(
    password: &[u8],
    algo: Algo,
    options: &Options,
    salt: &[u8],
) -> Result<Vec<u8>, HashError> {
    match algo {
        Algo::Bcrypt => {
            if password.contains(&0) {
                return Err(HashError::Value(
                    "Bcrypt password must not contain null character".into(),
                ));
            }
            let cost = options.cost();
            if !(4..=31).contains(&cost) {
                return Err(HashError::Value(format!(
                    "Invalid bcrypt cost parameter specified: {cost}"
                )));
            }
            let mut setting = format!("$2y${cost:02}$").into_bytes();
            setting.extend_from_slice(salt);
            Ok(blowfish::crypt(password, &setting))
        }
        Algo::Argon2i | Algo::Argon2id => {
            let memory = options.memory_cost();
            if !(8..=0xffff_ffff).contains(&memory) {
                return Err(HashError::Value(
                    "Memory cost is outside of allowed memory range".into(),
                ));
            }
            let time = options.time_cost();
            if !(1..=0xffff_ffff).contains(&time) {
                return Err(HashError::Value(
                    "Time cost is outside of allowed time range".into(),
                ));
            }
            let threads = options.threads();
            if !(1..=0xff_ffff).contains(&threads) {
                return Err(HashError::Value("Invalid number of threads".into()));
            }
            if memory < 8 * threads {
                return Err(HashError::Value("Memory cost is too small".into()));
            }
            let setting = argon::Setting {
                algo,
                version: argon2::Version::V0x13,
                memory: memory as u32,
                time: time as u32,
                threads: threads as u32,
            };
            argon::hash(password, salt, &setting)
        }
    }
}

/// What `password_get_info` reads of a hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Info {
    /// Not a hash `password_hash` makes: `algo` null, `algoName` `unknown`, no options.
    Unknown,
    /// `$2y$`, sixty bytes, with a cost from 04 to 31.
    Bcrypt { cost: i64 },
    /// `$argon2i$` or `$argon2id$`, with the options read from it, each left at its default
    /// from the first that does not read.
    Argon2 {
        algo: Algo,
        memory_cost: i64,
        time_cost: i64,
        threads: i64,
    },
}

impl Info {
    /// The algorithm, `None` for `Unknown`.
    pub(crate) fn algo(&self) -> Option<Algo> {
        match self {
            Info::Unknown => None,
            Info::Bcrypt { .. } => Some(Algo::Bcrypt),
            Info::Argon2 { algo, .. } => Some(*algo),
        }
    }
}

/// An integer as C's `scanf` reads `%ld`: spaces first, a sign, one digit at least; a value past
/// 64 bits gives the nearest end. Returns the value and the rest.
fn scan_long(s: &[u8]) -> Option<(i64, &[u8])> {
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
    let n = s[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    if n == 0 {
        return None;
    }
    let mut v: i128 = 0;
    for &d in &s[i..i + n] {
        v = (v * 10 + i128::from(d - b'0')).min(i128::from(u64::MAX) + 1);
    }
    let v = if negative { -v } else { v };
    let v = v.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64;
    Some((v, &s[i + n..]))
}

/// The memory, time and threads an Argon2 hash names after its algorithm, as `scanf` reads
/// `v=%d$m=%ld,t=%ld,p=%ld`: each read in turn until one does not, the rest left as given.
fn scan_argon(rest: &[u8], mut found: [i64; 3]) -> [i64; 3] {
    let mut r = rest;
    for (i, tag) in [&b"v="[..], b"$m=", b",t=", b",p="].into_iter().enumerate() {
        let Some((v, after)) = r.strip_prefix(tag).and_then(scan_long) else {
            break;
        };
        if i > 0 {
            found[i - 1] = v;
        }
        r = after;
    }
    found
}

/// `password_get_info($hash)`.
pub(crate) fn info(hash: &[u8]) -> Info {
    if hash.len() == 60
        && hash.starts_with(b"$2y$")
        && hash[4].is_ascii_digit()
        && hash[5].is_ascii_digit()
        && hash[6] == b'$'
    {
        let cost = i64::from(hash[4] - b'0') * 10 + i64::from(hash[5] - b'0');
        if (4..=31).contains(&cost) {
            return Info::Bcrypt { cost };
        }
        return Info::Unknown;
    }
    let (algo, rest) = if let Some(r) = hash.strip_prefix(b"$argon2id$") {
        (Algo::Argon2id, r)
    } else if let Some(r) = hash.strip_prefix(b"$argon2i$") {
        (Algo::Argon2i, r)
    } else {
        return Info::Unknown;
    };
    let found = scan_argon(
        rest,
        [
            ARGON2_DEFAULT_MEMORY_COST,
            ARGON2_DEFAULT_TIME_COST,
            ARGON2_DEFAULT_THREADS,
        ],
    );
    Info::Argon2 {
        algo,
        memory_cost: found[0],
        time_cost: found[1],
        threads: found[2],
    }
}

/// `password_needs_rehash($hash, $algo, $options)`; an algorithm PHP does not know is `None`,
/// and never needs a rehash.
pub(crate) fn needs_rehash(hash: &[u8], algo: Option<Algo>, options: &Options) -> bool {
    let Some(algo) = algo else { return false };
    let found = info(hash);
    if found.algo() != Some(algo) {
        return true;
    }
    match found {
        Info::Bcrypt { cost } => cost != options.cost(),
        Info::Argon2 { algo, .. } => {
            // Read again, each value 0 until it reads.
            let skip = if algo == Algo::Argon2id { 10 } else { 9 };
            let [m, t, p] = scan_argon(&hash[skip..], [0; 3]);
            m != options.memory_cost() || t != options.time_cost() || p != options.threads()
        }
        Info::Unknown => true,
    }
}

/// `password_verify($password, $hash)`.
pub(crate) fn verify(password: &[u8], hash: &[u8]) -> bool {
    if matches!(info(hash), Info::Argon2 { .. }) {
        return argon::verify(password, hash);
    }
    let mine = crypt(password, hash);
    mine.len() == hash.len() && mine.iter().zip(hash).fold(0, |acc, (a, b)| acc | (a ^ b)) == 0
}
