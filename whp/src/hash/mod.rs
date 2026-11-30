// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Every hash algorithm PHP's `hash_algos()` lists, in its order, each giving PHP's digest.
//!
//! An algorithm runs one-shot ([`digest`]) or incrementally: a [`Hasher`] is started, given its
//! input in any number of pieces, and finished, giving the digest as raw bytes. [`Hmac`] keys any
//! algorithm PHP allows it for. The cryptographic hashes are RustCrypto's crates; the checksums,
//! the non-cryptographic hashes, HAVAL and Tiger's four-pass form are whp's own.
//!
//! The `hash*` functions are built on it in their own step; nothing here is wired in yet.

#![allow(dead_code)]

mod haval;
mod kept;
mod murmur;
mod small;
mod tiger4;
mod xxh;

#[cfg(test)]
mod census;

pub(crate) use kept::{Field, Given, Unread, magic};

use sha2::Digest;
use sha2::digest::common::hazmat::SerializableState;

/// One algorithm of `hash_algos()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Algo {
    Md2,
    Md4,
    Md5,
    Sha1,
    Sha224,
    Sha256,
    Sha384,
    Sha512_224,
    Sha512_256,
    Sha512,
    Sha3_224,
    Sha3_256,
    Sha3_384,
    Sha3_512,
    Ripemd128,
    Ripemd160,
    Ripemd256,
    Ripemd320,
    Whirlpool,
    Tiger128_3,
    Tiger160_3,
    Tiger192_3,
    Tiger128_4,
    Tiger160_4,
    Tiger192_4,
    Snefru,
    Snefru256,
    Gost,
    GostCrypto,
    Adler32,
    Crc32,
    Crc32b,
    Crc32c,
    Fnv132,
    Fnv1a32,
    Fnv164,
    Fnv1a64,
    Joaat,
    Murmur3a,
    Murmur3c,
    Murmur3f,
    Xxh32,
    Xxh64,
    Xxh3,
    Xxh128,
    Haval128_3,
    Haval160_3,
    Haval192_3,
    Haval224_3,
    Haval256_3,
    Haval128_4,
    Haval160_4,
    Haval192_4,
    Haval224_4,
    Haval256_4,
    Haval128_5,
    Haval160_5,
    Haval192_5,
    Haval224_5,
    Haval256_5,
}

/// What PHP reports of an algorithm: its name, digest length, block length, and whether it is
/// cryptographic (in `hash_hmac_algos()`).
struct Info {
    name: &'static str,
    digest: usize,
    block: usize,
    crypto: bool,
}

const fn info(name: &'static str, digest: usize, block: usize, crypto: bool) -> Info {
    Info {
        name,
        digest,
        block,
        crypto,
    }
}

/// Indexed by `Algo as usize`, in `hash_algos()`' order.
const INFO: [Info; 60] = [
    info("md2", 16, 16, true),
    info("md4", 16, 64, true),
    info("md5", 16, 64, true),
    info("sha1", 20, 64, true),
    info("sha224", 28, 64, true),
    info("sha256", 32, 64, true),
    info("sha384", 48, 128, true),
    info("sha512/224", 28, 128, true),
    info("sha512/256", 32, 128, true),
    info("sha512", 64, 128, true),
    info("sha3-224", 28, 144, true),
    info("sha3-256", 32, 136, true),
    info("sha3-384", 48, 104, true),
    info("sha3-512", 64, 72, true),
    info("ripemd128", 16, 64, true),
    info("ripemd160", 20, 64, true),
    info("ripemd256", 32, 64, true),
    info("ripemd320", 40, 64, true),
    info("whirlpool", 64, 64, true),
    info("tiger128,3", 16, 64, true),
    info("tiger160,3", 20, 64, true),
    info("tiger192,3", 24, 64, true),
    info("tiger128,4", 16, 64, true),
    info("tiger160,4", 20, 64, true),
    info("tiger192,4", 24, 64, true),
    info("snefru", 32, 32, true),
    info("snefru256", 32, 32, true),
    info("gost", 32, 32, true),
    info("gost-crypto", 32, 32, true),
    info("adler32", 4, 4, false),
    info("crc32", 4, 4, false),
    info("crc32b", 4, 4, false),
    info("crc32c", 4, 4, false),
    info("fnv132", 4, 4, false),
    info("fnv1a32", 4, 4, false),
    info("fnv164", 8, 4, false),
    info("fnv1a64", 8, 4, false),
    info("joaat", 4, 4, false),
    info("murmur3a", 4, 4, false),
    info("murmur3c", 16, 16, false),
    info("murmur3f", 16, 16, false),
    info("xxh32", 4, 16, false),
    info("xxh64", 8, 32, false),
    info("xxh3", 8, 64, false),
    info("xxh128", 16, 64, false),
    info("haval128,3", 16, 128, true),
    info("haval160,3", 20, 128, true),
    info("haval192,3", 24, 128, true),
    info("haval224,3", 28, 128, true),
    info("haval256,3", 32, 128, true),
    info("haval128,4", 16, 128, true),
    info("haval160,4", 20, 128, true),
    info("haval192,4", 24, 128, true),
    info("haval224,4", 28, 128, true),
    info("haval256,4", 32, 128, true),
    info("haval128,5", 16, 128, true),
    info("haval160,5", 20, 128, true),
    info("haval192,5", 24, 128, true),
    info("haval224,5", 28, 128, true),
    info("haval256,5", 32, 128, true),
];

impl Algo {
    /// Every algorithm, in `hash_algos()`' order.
    pub(crate) const ALL: [Algo; 60] = {
        use Algo::*;
        [
            Md2, Md4, Md5, Sha1, Sha224, Sha256, Sha384, Sha512_224, Sha512_256, Sha512, Sha3_224,
            Sha3_256, Sha3_384, Sha3_512, Ripemd128, Ripemd160, Ripemd256, Ripemd320, Whirlpool,
            Tiger128_3, Tiger160_3, Tiger192_3, Tiger128_4, Tiger160_4, Tiger192_4, Snefru,
            Snefru256, Gost, GostCrypto, Adler32, Crc32, Crc32b, Crc32c, Fnv132, Fnv1a32, Fnv164,
            Fnv1a64, Joaat, Murmur3a, Murmur3c, Murmur3f, Xxh32, Xxh64, Xxh3, Xxh128, Haval128_3,
            Haval160_3, Haval192_3, Haval224_3, Haval256_3, Haval128_4, Haval160_4, Haval192_4,
            Haval224_4, Haval256_4, Haval128_5, Haval160_5, Haval192_5, Haval224_5, Haval256_5,
        ]
    };

    fn info(self) -> &'static Info {
        &INFO[self as usize]
    }

    /// The name `hash_algos()` gives it.
    pub(crate) fn name(self) -> &'static str {
        self.info().name
    }

    /// The algorithm a name names, as PHP reads it: ASCII letters in either case, nothing else
    /// around it.
    pub(crate) fn find(name: &[u8]) -> Option<Algo> {
        Algo::ALL
            .into_iter()
            .find(|a| a.name().as_bytes().eq_ignore_ascii_case(name))
    }

    /// The digest's length in bytes.
    pub(crate) fn digest_len(self) -> usize {
        self.info().digest
    }

    /// The block's length in bytes, which HMAC pads its key to.
    pub(crate) fn block_len(self) -> usize {
        self.info().block
    }

    /// Whether PHP lists it in `hash_hmac_algos()`: HMAC, HKDF and PBKDF2 take only these.
    pub(crate) fn cryptographic(self) -> bool {
        self.info().crypto
    }

    /// Whether whp holds it: Snefru's tables are not yet in whp.
    pub(crate) fn built(self) -> bool {
        !matches!(self, Algo::Snefru | Algo::Snefru256)
    }
}

/// The options PHP's `hash()` and `hash_init()` take: `seed` for `murmur3*` and `xxh*`, `secret`
/// for `xxh3` and `xxh128`. Every other algorithm ignores both.
#[derive(Clone, Debug, Default)]
pub(crate) struct Options {
    /// The `seed` key, when it is given.
    pub(crate) seed: Option<i64>,
    /// The `secret` key, when it is given.
    pub(crate) secret: Option<Vec<u8>>,
}

/// Why an algorithm did not start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// An algorithm whp does not yet hold.
    Unbuilt(Algo),
    /// HMAC asked of an algorithm that is not cryptographic.
    NotCryptographic(Algo),
    /// PHP throws an `Error` with this message.
    Thrown(String),
    /// PHP's one-shot `hash()` never ends: on more than [`ONE_SHOT_MAX`] bytes, where its options
    /// throw.
    NeverEnds,
}

/// A warning PHP prints as it starts an algorithm, and runs on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Warning(pub(crate) String);

/// A RustCrypto hash, boxed behind one interface.
trait Crate: Send + Sync {
    fn update(&mut self, data: &[u8]);
    fn finish(self: Box<Self>) -> Vec<u8>;
    fn boxed(&self) -> Box<dyn Crate>;
    /// Its state as the crate serializes it: the core's, then the buffer's length and bytes.
    fn saved(&self) -> Vec<u8>;
}

impl<T: Digest + Clone + Send + Sync + SerializableState + 'static> Crate for T {
    fn update(&mut self, data: &[u8]) {
        Digest::update(self, data);
    }
    fn finish(self: Box<Self>) -> Vec<u8> {
        (*self).finalize().to_vec()
    }
    fn boxed(&self) -> Box<dyn Crate> {
        Box::new(self.clone())
    }
    fn saved(&self) -> Vec<u8> {
        SerializableState::serialize(self).to_vec()
    }
}

/// A RustCrypto hash of type `T` read back from the bytes [`Crate::saved`] gives, if they are its.
fn loaded<T: Digest + Clone + Send + Sync + SerializableState + 'static>(
    bytes: &[u8],
) -> Option<State> {
    let state = sha2::digest::common::hazmat::SerializedState::<T>::try_from(bytes).ok()?;
    T::deserialize(&state)
        .ok()
        .map(|t| State::Crate(Box::new(t)))
}

impl Clone for Box<dyn Crate> {
    fn clone(&self) -> Self {
        self.boxed()
    }
}

#[derive(Clone)]
enum State {
    Crate(Box<dyn Crate>),
    Tiger4(Box<tiger4::Tiger4>),
    Haval(Box<haval::Haval>),
    Small(small::Small),
    Murmur(murmur::Murmur),
    Xxh32(xxh::Xxh32),
    Xxh64(xxh::Xxh64),
    Xxh3(Box<xxh::Xxh3>),
}

/// An algorithm's incremental state: started, given its input in pieces, finished.
#[derive(Clone)]
pub(crate) struct Hasher {
    algo: Algo,
    state: State,
    /// What PHP's own buffer holds beside it, which its `HashContext` serializes.
    kept: kept::Kept,
    /// Whether it was read back with a count of blocks near the most its crate counts, which
    /// each piece of input is then held below.
    high: bool,
}

fn boxed<T: Digest + Clone + Send + Sync + SerializableState + 'static>() -> State {
    State::Crate(Box::new(T::new()))
}

impl Hasher {
    /// Starts `algo` under `options`, with the warning PHP prints as it starts, if any.
    pub(crate) fn new(algo: Algo, options: &Options) -> Result<(Hasher, Option<Warning>), Failure> {
        use Algo::*;
        let seed = options.seed.unwrap_or(0);
        let mut warning = None;
        let state = match algo {
            Md2 => boxed::<md2::Md2>(),
            Md4 => boxed::<md4::Md4>(),
            Md5 => boxed::<md5::Md5>(),
            Sha1 => boxed::<sha1::Sha1>(),
            Sha224 => boxed::<sha2::Sha224>(),
            Sha256 => boxed::<sha2::Sha256>(),
            Sha384 => boxed::<sha2::Sha384>(),
            Sha512_224 => boxed::<sha2::Sha512_224>(),
            Sha512_256 => boxed::<sha2::Sha512_256>(),
            Sha512 => boxed::<sha2::Sha512>(),
            Sha3_224 => boxed::<sha3::Sha3_224>(),
            Sha3_256 => boxed::<sha3::Sha3_256>(),
            Sha3_384 => boxed::<sha3::Sha3_384>(),
            Sha3_512 => boxed::<sha3::Sha3_512>(),
            Ripemd128 => boxed::<ripemd::Ripemd128>(),
            Ripemd160 => boxed::<ripemd::Ripemd160>(),
            Ripemd256 => boxed::<ripemd::Ripemd256>(),
            Ripemd320 => boxed::<ripemd::Ripemd320>(),
            Whirlpool => boxed::<whirlpool::Whirlpool>(),
            Tiger128_3 | Tiger160_3 | Tiger192_3 => boxed::<tiger::Tiger>(),
            Tiger128_4 | Tiger160_4 | Tiger192_4 => State::Tiger4(Box::default()),
            Snefru | Snefru256 => return Err(Failure::Unbuilt(algo)),
            Gost => boxed::<gost94::Gost94Test>(),
            GostCrypto => boxed::<gost94::Gost94CryptoPro>(),
            Adler32 => State::Small(small::Small::adler32()),
            Crc32 => State::Small(small::Small::crc32()),
            Crc32b => State::Small(small::Small::crc32b()),
            Crc32c => State::Small(small::Small::crc32c()),
            Fnv132 => State::Small(small::Small::fnv132()),
            Fnv1a32 => State::Small(small::Small::fnv1a32()),
            Fnv164 => State::Small(small::Small::fnv164()),
            Fnv1a64 => State::Small(small::Small::fnv1a64()),
            Joaat => State::Small(small::Small::joaat()),
            Murmur3a => State::Murmur(murmur::Murmur::x86_32(seed as u32)),
            Murmur3c => State::Murmur(murmur::Murmur::x86_128(seed as u32)),
            Murmur3f => State::Murmur(murmur::Murmur::x64_128(seed as u64)),
            Xxh32 => State::Xxh32(xxh::Xxh32::new(seed as u32)),
            Xxh64 => State::Xxh64(xxh::Xxh64::new(seed as u64)),
            Xxh3 | Xxh128 => {
                let wide = algo == Xxh128;
                let name = algo.name();
                let started = match &options.secret {
                    Some(_) if options.seed.is_some() => {
                        return Err(Failure::Thrown(format!(
                            "{name}: Only one of seed or secret is to be passed for initialization"
                        )));
                    }
                    Some(secret) if secret.len() < xxh::SECRET_MIN => {
                        return Err(Failure::Thrown(format!(
                            "{name}: Secret length must be >= {} bytes, {} bytes passed",
                            xxh::SECRET_MIN,
                            secret.len()
                        )));
                    }
                    Some(secret) => {
                        let kept = if secret.len() > xxh::SECRET_MAX {
                            warning = Some(Warning(format!(
                                "{name}: Secret content exceeding {} bytes discarded",
                                xxh::SECRET_MAX
                            )));
                            &secret[..xxh::SECRET_MAX]
                        } else {
                            &secret[..]
                        };
                        xxh::Xxh3::with_secret(wide, kept)
                    }
                    None => xxh::Xxh3::with_seed(wide, seed as u64),
                };
                State::Xxh3(Box::new(started))
            }
            Haval128_3 | Haval160_3 | Haval192_3 | Haval224_3 | Haval256_3 | Haval128_4
            | Haval160_4 | Haval192_4 | Haval224_4 | Haval256_4 | Haval128_5 | Haval160_5
            | Haval192_5 | Haval224_5 | Haval256_5 => {
                let passes = match algo as usize - Haval128_3 as usize {
                    0..5 => 3,
                    5..10 => 4,
                    _ => 5,
                };
                State::Haval(Box::new(haval::Haval::new(passes, algo.digest_len())))
            }
        };
        let kept = kept::Kept::new(algo);
        let high = false;
        Ok((
            Hasher {
                algo,
                state,
                kept,
                high,
            },
            warning,
        ))
    }

    /// The algorithm it runs.
    pub(crate) fn algo(&self) -> Algo {
        self.algo
    }

    /// Takes the next piece of the input.
    pub(crate) fn update(&mut self, data: &[u8]) {
        self.kept.absorb(data);
        match &mut self.state {
            State::Crate(h) => h.update(data),
            State::Tiger4(h) => h.update(data),
            State::Haval(h) => h.update(data),
            State::Small(h) => h.update(data),
            State::Murmur(h) => h.update(data),
            State::Xxh32(h) => h.update(data),
            State::Xxh64(h) => h.update(data),
            State::Xxh3(h) => h.update(data),
        }
        if self.high {
            self.hold_blocks();
        }
    }

    /// The digest of everything it was given, as raw bytes.
    pub(crate) fn finish(self) -> Vec<u8> {
        let mut out = match self.state {
            State::Crate(h) => h.finish(),
            State::Tiger4(h) => h.finish(),
            State::Haval(h) => h.finish(),
            State::Small(h) => h.finish(),
            State::Murmur(h) => h.finish(),
            State::Xxh32(h) => h.finish(),
            State::Xxh64(h) => h.finish(),
            State::Xxh3(h) => h.finish(),
        };
        out.truncate(self.algo.digest_len());
        out
    }
}

/// The longest input on which PHP's one-shot `hash()` throws what its options throw.
pub(crate) const ONE_SHOT_MAX: usize = 256;

/// `algo`'s digest of `data` under `options`, with the warning PHP prints, if any.
pub(crate) fn digest(
    algo: Algo,
    data: &[u8],
    options: &Options,
) -> Result<(Vec<u8>, Option<Warning>), Failure> {
    let (mut h, warning) = match Hasher::new(algo, options) {
        Err(Failure::Thrown(_)) if data.len() > ONE_SHOT_MAX => return Err(Failure::NeverEnds),
        started => started?,
    };
    h.update(data);
    Ok((h.finish(), warning))
}

/// HMAC over a cryptographic algorithm (RFC 2104), incremental like [`Hasher`].
#[derive(Clone)]
pub(crate) struct Hmac {
    inner: Hasher,
    outer: Hasher,
}

impl Hmac {
    /// Starts HMAC over `algo` keyed with `key`.
    pub(crate) fn new(algo: Algo, key: &[u8]) -> Result<Hmac, Failure> {
        if !algo.cryptographic() {
            return Err(Failure::NotCryptographic(algo));
        }
        let plain = Options::default();
        let block = algo.block_len();
        let mut padded = if key.len() > block {
            digest(algo, key, &plain)?.0
        } else {
            key.to_vec()
        };
        padded.resize(block, 0);
        let (mut inner, _) = Hasher::new(algo, &plain)?;
        let (mut outer, _) = Hasher::new(algo, &plain)?;
        inner.update(&padded.iter().map(|b| b ^ 0x36).collect::<Vec<u8>>());
        outer.update(&padded.iter().map(|b| b ^ 0x5c).collect::<Vec<u8>>());
        Ok(Hmac { inner, outer })
    }

    /// Takes the next piece of the message.
    pub(crate) fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }

    /// The HMAC of everything it was given, as raw bytes.
    pub(crate) fn finish(self) -> Vec<u8> {
        let mut outer = self.outer;
        outer.update(&self.inner.finish());
        outer.finish()
    }
}

/// HMAC over `algo` of `data` keyed with `key`.
pub(crate) fn hmac(algo: Algo, key: &[u8], data: &[u8]) -> Result<Vec<u8>, Failure> {
    let mut h = Hmac::new(algo, key)?;
    h.update(data);
    Ok(h.finish())
}
