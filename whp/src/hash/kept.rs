// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What PHP's `HashContext` serializes of each algorithm's state, and how it reads one back: the
//! fields in PHP's order, each an int of 32 bits, one of 64 written as two (its low half first),
//! or a string of bytes; the bytes PHP's own buffer holds past the input's end; and the checks PHP
//! makes of a state read back, with the codes its exception names.

use super::*;

/// One element of the state's array, as `__serialize()` writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Int(i64),
    Bytes(Vec<u8>),
}

/// An element of a state's array as `__unserialize()` is given it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Given<'a> {
    Int(i64),
    Bytes(&'a [u8]),
    /// Any other value.
    Other,
}

/// Why `__unserialize()` takes no state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unread {
    /// PHP throws, naming this code.
    Code(i64),
    /// PHP takes it, and whp does not hold what it would hold: what whp refuses it as.
    Refused(&'static str),
}

/// PHP's code for a state whose fields read and which its own checks then refuse.
const INVALID: i64 = -2000;

/// What whp refuses a state read back as where its length is not whole bytes.
const PART_BYTES: &str =
    "a HashContext read back whose length counts part of a byte, which whp does not hold";

/// What whp refuses a state read back as where its fields disagree in a way PHP never writes.
const UNEVEN: &str =
    "a HashContext read back whose length and buffer disagree, which whp does not hold";

/// What whp refuses a state read back as for an algorithm it does not hold.
const UNBUILT: &str = "a HashContext read back for an algorithm whp does not hold yet";

/// The magic number PHP writes beside an algorithm's state, none for one it does not serialize.
pub(crate) fn magic(a: Algo) -> Option<i64> {
    use Algo::*;
    match a {
        Xxh3 | Xxh128 => None,
        Sha3_224 | Sha3_256 | Sha3_384 | Sha3_512 => Some(100),
        _ => Some(2),
    }
}

/// How one field reads: an int of 32 bits, one of 64 as two elements, or `n` bytes; each with its
/// place in PHP's own record, which the code PHP names for it gives.
#[derive(Clone, Copy)]
enum Slot {
    Int(i64),
    Wide(i64),
    Bytes(usize, i64),
}

fn ints(n: usize, from: i64) -> impl Iterator<Item = Slot> {
    (0..n as i64).map(move |i| Slot::Int(from + 4 * i))
}

fn wides(n: usize, from: i64) -> impl Iterator<Item = Slot> {
    (0..n as i64).map(move |i| Slot::Wide(from + 8 * i))
}

/// The fields of an algorithm's state, in PHP's order.
fn slots(a: Algo) -> Vec<Slot> {
    use Algo::*;
    use Slot::{Bytes, Int};
    let mut s: Vec<Slot> = Vec::new();
    match a {
        Md2 => s.extend([Bytes(48, 0), Bytes(16, 48), Bytes(16, 64), Int(80)]),
        Md4 | Ripemd128 => {
            s.extend(ints(6, 0));
            s.push(Bytes(64, 24));
        }
        Md5 => {
            s.extend(ints(6, 0));
            s.push(Bytes(64, 24));
            s.extend(ints(16, 88));
        }
        Sha1 | Ripemd160 => {
            s.extend(ints(7, 0));
            s.push(Bytes(64, 28));
        }
        Sha224 | Sha256 | Ripemd256 => {
            s.extend(ints(10, 0));
            s.push(Bytes(64, 40));
        }
        Ripemd320 => {
            s.extend(ints(12, 0));
            s.push(Bytes(64, 48));
        }
        Sha384 | Sha512_224 | Sha512_256 | Sha512 => {
            s.extend(wides(10, 0));
            s.push(Bytes(128, 80));
        }
        Sha3_224 | Sha3_256 | Sha3_384 | Sha3_512 => s.extend([Bytes(200, 0), Int(204)]),
        Whirlpool => {
            s.extend(wides(8, 0));
            s.extend([Bytes(32, 64), Int(96), Int(100), Bytes(64, 104)]);
        }
        Tiger128_3 | Tiger160_3 | Tiger192_3 | Tiger128_4 | Tiger160_4 | Tiger192_4 => {
            s.extend(wides(4, 0));
            s.extend([Bytes(64, 32), Int(96)]);
        }
        Snefru | Snefru256 | Gost | GostCrypto => {
            s.extend(ints(19, 0));
            s.push(Bytes(32, 73));
        }
        Adler32 | Crc32 | Crc32b | Crc32c | Fnv132 | Fnv1a32 | Joaat => s.push(Int(0)),
        Fnv164 | Fnv1a64 => s.extend(wides(1, 0)),
        Murmur3a => s.extend(ints(3, 0)),
        Murmur3c => s.extend(ints(9, 0)),
        Murmur3f => {
            s.extend(wides(4, 0));
            s.push(Int(32));
        }
        Xxh32 => s.extend(ints(12, 0)),
        Xxh64 => {
            s.extend(wides(9, 0));
            s.extend([Int(72), Int(76), Slot::Wide(80)]);
        }
        Xxh3 | Xxh128 => {}
        Haval128_3 | Haval160_3 | Haval192_3 | Haval224_3 | Haval256_3 | Haval128_4
        | Haval160_4 | Haval192_4 | Haval224_4 | Haval256_4 | Haval128_5 | Haval160_5
        | Haval192_5 | Haval224_5 | Haval256_5 => {
            s.extend(ints(10, 0));
            s.push(Bytes(128, 40));
        }
    }
    s
}

/// The fields as the state's array writes them, from the ints (a 64-bit one whole) and the strings,
/// each in order.
fn lay(slots: &[Slot], ws: &[u64], bs: &[Vec<u8>]) -> Vec<Field> {
    let (mut w, mut b) = (ws.iter(), bs.iter());
    let mut out = Vec::new();
    let int = |v: u64| Field::Int(i64::from(v as u32 as i32));
    for s in slots {
        match s {
            Slot::Int(_) => out.push(int(*w.next().expect("a field's int"))),
            Slot::Wide(_) => {
                let v = *w.next().expect("a field's int");
                out.push(int(v));
                out.push(int(v >> 32));
            }
            Slot::Bytes(..) => out.push(Field::Bytes(b.next().expect("a field's bytes").clone())),
        }
    }
    out
}

/// The fields of a state's array read as `slots` reads them: the ints (each to its width, a
/// 64-bit one whole) and the strings, each in order; or the code PHP names for the first that
/// does not read.
fn read<'a>(
    slots: &[Slot],
    at: &dyn Fn(usize) -> Option<Given<'a>>,
) -> Result<(Vec<u64>, Vec<Vec<u8>>), Unread> {
    let (mut ws, mut bs) = (Vec::new(), Vec::new());
    let int = |i: usize, place: i64| match at(i) {
        Some(Given::Int(v)) => Ok(u64::from(v as u32)),
        _ => Err(Unread::Code(-1000 - place)),
    };
    let mut i = 0;
    for s in slots {
        match *s {
            Slot::Int(place) => {
                ws.push(int(i, place)?);
                i += 1;
            }
            Slot::Wide(place) => {
                let lo = int(i, place)?;
                let hi = int(i + 1, place)?;
                ws.push(lo | (hi << 32));
                i += 2;
            }
            Slot::Bytes(n, place) => {
                match at(i) {
                    Some(Given::Bytes(b)) if b.len() == n => bs.push(b.to_vec()),
                    _ => return Err(Unread::Code(-1000 - place)),
                }
                i += 1;
            }
        }
    }
    Ok((ws, bs))
}

// ---------------------------------------------------------------------------------------------
// PHP's own buffers

/// How PHP's own buffer takes the input, for an algorithm whose hash is a RustCrypto crate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Style {
    /// A block that completes the buffer is copied into it first, even into an empty buffer.
    Filled,
    /// Into an empty buffer, whole blocks are taken from the input itself, and only what is left
    /// is copied.
    Direct,
    /// As `Direct`, the buffer set to 0 once its block is taken.
    Emptied,
    /// Byte by byte, the place after the last byte written set to 0.
    Cleared,
}

fn style(a: Algo) -> Option<(Style, usize)> {
    use Algo::*;
    Some(match a {
        Md4 | Sha1 | Sha224 | Sha256 | Ripemd128 | Ripemd160 | Ripemd256 | Ripemd320 => {
            (Style::Filled, 64)
        }
        Sha384 | Sha512_224 | Sha512_256 | Sha512 => (Style::Filled, 128),
        Md5 => (Style::Direct, 64),
        Md2 => (Style::Direct, 16),
        Tiger128_3 | Tiger160_3 | Tiger192_3 => (Style::Emptied, 64),
        Gost | GostCrypto => (Style::Emptied, 32),
        Whirlpool => (Style::Cleared, 64),
        _ => return None,
    })
}

/// What PHP's own buffer holds beside a RustCrypto hash, the bytes past the input's end among
/// them, and the words PHP keeps for MD5 and never writes.
#[derive(Clone)]
pub(super) struct Kept {
    style: Option<Style>,
    image: Vec<u8>,
    pos: usize,
    spare: Vec<u64>,
}

impl Kept {
    pub(super) fn new(a: Algo) -> Kept {
        let (style, len) = match style(a) {
            Some((s, n)) => (Some(s), n),
            None => (None, 0),
        };
        let spare = if a == Algo::Md5 {
            vec![0; 16]
        } else {
            Vec::new()
        };
        Kept {
            style,
            image: vec![0; len],
            pos: 0,
            spare,
        }
    }

    /// Takes the next piece of the input into the buffer, as PHP's own code does.
    pub(super) fn absorb(&mut self, data: &[u8]) {
        let Some(style) = self.style else {
            return;
        };
        let b = self.image.len();
        let pos = self.pos;
        match style {
            Style::Filled | Style::Direct | Style::Emptied => {
                if pos + data.len() < b {
                    self.image[pos..pos + data.len()].copy_from_slice(data);
                    self.pos += data.len();
                    return;
                }
                let mut rest = data;
                if pos > 0 || style == Style::Filled {
                    self.image[pos..].copy_from_slice(&rest[..b - pos]);
                    rest = &rest[b - pos..];
                    if style == Style::Emptied {
                        self.image.fill(0);
                    }
                }
                let tail = rest.len() % b;
                self.image[..tail].copy_from_slice(&rest[rest.len() - tail..]);
                self.pos = tail;
            }
            Style::Cleared => {
                if data.is_empty() {
                    return;
                }
                let first = data.len().saturating_sub(b);
                for (k, &x) in data[first..].iter().enumerate() {
                    self.image[(pos + first + k) % b] = x;
                }
                self.pos = (pos + data.len()) % b;
                self.image[self.pos] = 0;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The crates' states

fn words32(b: &[u8]) -> Vec<u64> {
    b.as_chunks::<4>()
        .0
        .iter()
        .map(|c| u64::from(u32::from_le_bytes(*c)))
        .collect()
}

fn words64(b: &[u8]) -> Vec<u64> {
    b.as_chunks::<8>()
        .0
        .iter()
        .map(|c| u64::from_le_bytes(*c))
        .collect()
}

fn bytes32(ws: &[u64]) -> Vec<u8> {
    ws.iter().flat_map(|w| (*w as u32).to_le_bytes()).collect()
}

fn bytes64(ws: &[u64]) -> Vec<u8> {
    ws.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// The lanes PHP's own Keccak keeps complemented.
const COMPLEMENTED: [usize; 6] = [1, 2, 8, 12, 17, 20];

fn complement(state: &mut [u8]) {
    for lane in COMPLEMENTED {
        for b in &mut state[8 * lane..8 * lane + 8] {
            *b = !*b;
        }
    }
}

/// A RustCrypto hash of `algo` read back from the bytes its crate serializes.
fn load(algo: Algo, bytes: &[u8]) -> Option<State> {
    use Algo::*;
    match algo {
        Md2 => loaded::<md2::Md2>(bytes),
        Md4 => loaded::<md4::Md4>(bytes),
        Md5 => loaded::<md5::Md5>(bytes),
        Sha1 => loaded::<sha1::Sha1>(bytes),
        Sha224 => loaded::<sha2::Sha224>(bytes),
        Sha256 => loaded::<sha2::Sha256>(bytes),
        Sha384 => loaded::<sha2::Sha384>(bytes),
        Sha512_224 => loaded::<sha2::Sha512_224>(bytes),
        Sha512_256 => loaded::<sha2::Sha512_256>(bytes),
        Sha512 => loaded::<sha2::Sha512>(bytes),
        Sha3_224 => loaded::<sha3::Sha3_224>(bytes),
        Sha3_256 => loaded::<sha3::Sha3_256>(bytes),
        Sha3_384 => loaded::<sha3::Sha3_384>(bytes),
        Sha3_512 => loaded::<sha3::Sha3_512>(bytes),
        Ripemd128 => loaded::<ripemd::Ripemd128>(bytes),
        Ripemd160 => loaded::<ripemd::Ripemd160>(bytes),
        Ripemd256 => loaded::<ripemd::Ripemd256>(bytes),
        Ripemd320 => loaded::<ripemd::Ripemd320>(bytes),
        Whirlpool => loaded::<whirlpool::Whirlpool>(bytes),
        Tiger128_3 | Tiger160_3 | Tiger192_3 => loaded::<tiger::Tiger>(bytes),
        Gost => loaded::<gost94::Gost94Test>(bytes),
        GostCrypto => loaded::<gost94::Gost94CryptoPro>(bytes),
        _ => None,
    }
}

/// A crate's serialized state: its core's, then the buffer's length and its bytes, a block's
/// length in all.
fn wrapped(core: &[u8], image: &[u8], pos: usize) -> Vec<u8> {
    let mut out = core.to_vec();
    out.push(pos as u8);
    out.extend_from_slice(&image[..pos]);
    out.resize(core.len() + image.len(), 0);
    out
}

impl Hasher {
    /// The state as `HashContext::__serialize()` writes it, or none for an algorithm PHP does
    /// not serialize.
    pub(crate) fn save(&self) -> Option<Vec<Field>> {
        let (ws, bs) = self.fields()?;
        Some(lay(&slots(self.algo), &ws, &bs))
    }

    /// The state's ints and strings, each in PHP's order.
    fn fields(&self) -> Option<(Vec<u64>, Vec<Vec<u8>>)> {
        use Algo::*;
        let k = &self.kept;
        Some(match &self.state {
            State::Crate(c) => {
                let s = c.saved();
                if let Sha3_224 | Sha3_256 | Sha3_384 | Sha3_512 = self.algo {
                    let mut state = s[..200].to_vec();
                    complement(&mut state);
                    return Some((vec![u64::from(s[200])], vec![state]));
                }
                let bl = k.image.len();
                let core = &s[..s.len() - bl];
                let pos = u64::from(s[s.len() - bl]);
                let image = k.image.clone();
                match self.algo {
                    Md5 => {
                        let total = u64_at(core, 16).wrapping_mul(64).wrapping_add(pos);
                        let mut ws = vec![total & 0x1fff_ffff, (total >> 29) & 0xffff_ffff];
                        ws.extend(words32(&core[..16]));
                        ws.extend(&k.spare);
                        (ws, vec![image])
                    }
                    Md2 => (
                        vec![pos],
                        vec![core[..48].to_vec(), core[48..64].to_vec(), image],
                    ),
                    Sha384 | Sha512_224 | Sha512_256 | Sha512 => {
                        let blocks =
                            u128::from_le_bytes(core[64..80].try_into().expect("16 bytes"));
                        let bits = blocks.wrapping_mul(1024).wrapping_add(u128::from(pos) * 8);
                        let mut ws = words64(&core[..64]);
                        ws.extend([bits as u64, (bits >> 64) as u64]);
                        (ws, vec![image])
                    }
                    Whirlpool => {
                        let blocks = u128::from(u64_at(core, 64));
                        let bits = blocks * 512 + u128::from(pos) * 8;
                        let mut length = vec![0u8; 16];
                        length.extend(bits.to_be_bytes());
                        let mut ws: Vec<u64> = words64(&core[..64])
                            .into_iter()
                            .map(u64::swap_bytes)
                            .collect();
                        ws.extend([pos, pos * 8]);
                        (ws, vec![length, image])
                    }
                    Tiger128_3 | Tiger160_3 | Tiger192_3 => {
                        let mut ws = words64(&core[..24]);
                        ws.extend([u64_at(core, 24).wrapping_mul(512), pos]);
                        (ws, vec![image])
                    }
                    Gost | GostCrypto => {
                        let bits = u64_at(core, 32).wrapping_add(pos * 8);
                        let mut ws = words32(&core[..32]);
                        ws.extend(words32(&core[64..96]));
                        ws.extend([bits & 0xffff_ffff, bits >> 32, pos]);
                        (ws, vec![image])
                    }
                    _ => {
                        let n = core.len() - 8;
                        let blocks = u64_at(core, n);
                        let bits = blocks.wrapping_mul(64).wrapping_add(pos).wrapping_mul(8);
                        let mut ws = words32(&core[..n]);
                        ws.extend([bits & 0xffff_ffff, bits >> 32]);
                        (ws, vec![image])
                    }
                }
            }
            State::Tiger4(t) => {
                let (state, passed, buf, held) = t.kept();
                let mut ws = state.to_vec();
                ws.extend([passed, held as u64]);
                (ws, vec![buf.to_vec()])
            }
            State::Haval(h) => {
                let (d, bits, buf) = h.kept();
                let mut ws: Vec<u64> = d.iter().map(|w| u64::from(*w)).collect();
                ws.extend([bits & 0xffff_ffff, bits >> 32]);
                (ws, vec![buf.to_vec()])
            }
            State::Small(s) => (vec![s.kept()], Vec::new()),
            State::Murmur(m) => {
                let (h, carry, len) = m.kept();
                let mut ws = Vec::new();
                match self.algo {
                    Murmur3a => ws.extend([h[0], carry[0]]),
                    Murmur3c => {
                        ws.extend(&h);
                        ws.extend(&carry);
                    }
                    _ => ws.extend([h[0], h[1], carry[0], carry[1]]),
                }
                ws.push(u64::from(len));
                (ws, Vec::new())
            }
            State::Xxh32(x) => {
                let (total, large, acc, buf, held, reserved) = x.kept();
                let mut ws = vec![u64::from(total), u64::from(large)];
                ws.extend(acc.iter().map(|a| u64::from(*a)));
                ws.extend(words32(&buf));
                ws.extend([held as u64, u64::from(reserved)]);
                (ws, Vec::new())
            }
            State::Xxh64(x) => {
                let (total, acc, buf, held, reserved) = x.kept();
                let mut ws = vec![total];
                ws.extend(acc);
                ws.extend(words64(&buf));
                ws.extend([held as u64, u64::from(reserved.0), reserved.1]);
                (ws, Vec::new())
            }
            State::Xxh3(_) => return None,
        })
    }

    /// The state of `algo` read back from the elements of a state's array (`at(i)` the element
    /// keyed `i`), as `HashContext::__unserialize()` reads it.
    pub(crate) fn restore<'a>(
        algo: Algo,
        at: &dyn Fn(usize) -> Option<Given<'a>>,
    ) -> Result<Hasher, Unread> {
        use Algo::*;
        let (ws, bs) = read(&slots(algo), at)?;
        let valid = match algo {
            Md2 => ws[0] & 0xff < 16,
            Sha3_224 | Sha3_256 | Sha3_384 | Sha3_512 => (ws[0] as usize) < algo.block_len(),
            Whirlpool => ws[8] < 64 && ws[9] >> 3 == ws[8],
            Tiger128_3 | Tiger160_3 | Tiger192_3 | Tiger128_4 | Tiger160_4 | Tiger192_4 => {
                ws[4] < 64
            }
            Snefru | Snefru256 | Gost | GostCrypto => ws[18] & 0xff < 32,
            Xxh32 => ws[10] < 16,
            Xxh64 => ws[9] < 32,
            _ => true,
        };
        if !valid {
            return Err(Unread::Code(INVALID));
        }
        if !algo.built() {
            return Err(Unread::Refused(UNBUILT));
        }
        let (mut h, _) =
            Hasher::new(algo, &Options::default()).map_err(|_| Unread::Refused(UNBUILT))?;
        let crate_state = |core: &[u8], image: &[u8], pos: usize| {
            load(algo, &wrapped(core, image, pos)).ok_or(Unread::Refused(UNEVEN))
        };
        let state = match algo {
            Md5 => {
                let (lo, hi) = (ws[0], ws[1]);
                if lo > 0x1fff_ffff {
                    return Err(Unread::Refused(UNEVEN));
                }
                let total = (hi << 29) | lo;
                let pos = (lo & 63) as usize;
                let mut core = bytes32(&ws[2..6]);
                core.extend((total >> 6).to_le_bytes());
                h.kept.spare = ws[6..22].to_vec();
                crate_state(&core, &bs[0], pos)?
            }
            Md4 | Sha1 | Sha224 | Sha256 | Ripemd128 | Ripemd160 | Ripemd256 | Ripemd320 => {
                let n = ws.len() - 2;
                let (lo, hi) = (ws[n], ws[n + 1]);
                if lo & 7 != 0 {
                    return Err(Unread::Refused(PART_BYTES));
                }
                let bits = (hi << 32) | lo;
                let pos = ((lo >> 3) & 63) as usize;
                let mut core = bytes32(&ws[..n]);
                core.extend((bits >> 9).to_le_bytes());
                crate_state(&core, &bs[0], pos)?
            }
            Sha384 | Sha512_224 | Sha512_256 | Sha512 => {
                let (lo, hi) = (ws[8], ws[9]);
                if lo & 7 != 0 {
                    return Err(Unread::Refused(PART_BYTES));
                }
                let bits = (u128::from(hi) << 64) | u128::from(lo);
                let pos = ((lo >> 3) & 127) as usize;
                let mut core = bytes64(&ws[..8]);
                core.extend((bits >> 10).to_le_bytes());
                crate_state(&core, &bs[0], pos)?
            }
            Md2 => {
                let pos = (ws[0] & 0xff) as usize;
                let mut core = bs[0].clone();
                core.extend(&bs[1]);
                crate_state(&core, &bs[2], pos)?
            }
            Sha3_224 | Sha3_256 | Sha3_384 | Sha3_512 => {
                let mut state = bs[0].clone();
                complement(&mut state);
                state.push(ws[0] as u8);
                load(algo, &state).ok_or(Unread::Refused(UNEVEN))?
            }
            Whirlpool => {
                let (pos, bits) = (ws[8] as usize, ws[9]);
                if bits & 7 != 0 {
                    return Err(Unread::Refused(PART_BYTES));
                }
                let length = &bs[0];
                let low = u128::from_be_bytes(length[16..].try_into().expect("16 bytes"));
                if length[..16].iter().any(|&b| b != 0)
                    || low % 512 != pos as u128 * 8
                    || low / 512 > u128::from(u64::MAX)
                    || bs[1][pos] != 0
                {
                    return Err(Unread::Refused(UNEVEN));
                }
                let words: Vec<u64> = ws[..8].iter().map(|w| w.swap_bytes()).collect();
                let mut core = bytes64(&words);
                core.extend(((low / 512) as u64).to_le_bytes());
                crate_state(&core, &bs[1], pos)?
            }
            Tiger128_3 | Tiger160_3 | Tiger192_3 => {
                let (passed, pos) = (ws[3], ws[4] as usize);
                if passed % 512 != 0 {
                    return Err(Unread::Refused(PART_BYTES));
                }
                let mut core = bytes64(&ws[..3]);
                core.extend((passed / 512).to_le_bytes());
                crate_state(&core, &bs[0], pos)?
            }
            Gost | GostCrypto => {
                let bits = ws[16] | (ws[17] << 32);
                let pos = (ws[18] & 0xff) as usize;
                let Some(passed) = bits.checked_sub(pos as u64 * 8).filter(|p| p % 256 == 0) else {
                    return Err(Unread::Refused(UNEVEN));
                };
                let mut core = bytes32(&ws[..8]);
                core.extend(passed.to_le_bytes());
                core.extend([0u8; 24]);
                core.extend(bytes32(&ws[8..16]));
                crate_state(&core, &bs[0], pos)?
            }
            Tiger128_4 | Tiger160_4 | Tiger192_4 => {
                let buf: [u8; 64] = bs[0][..].try_into().expect("64 bytes");
                State::Tiger4(Box::new(tiger4::Tiger4::restored(
                    [ws[0], ws[1], ws[2]],
                    ws[3],
                    buf,
                    ws[4] as usize,
                )))
            }
            Adler32 | Crc32 | Crc32b | Crc32c | Fnv132 | Fnv1a32 | Fnv164 | Fnv1a64 | Joaat => {
                let State::Small(s) = &h.state else {
                    unreachable!("a checksum's state")
                };
                State::Small(s.restored(ws[0]))
            }
            Murmur3a | Murmur3c | Murmur3f => {
                let State::Murmur(m) = &h.state else {
                    unreachable!("a murmur state")
                };
                let (hs, carry, len) = match algo {
                    Murmur3a => ([ws[0], 0, 0, 0], [ws[1], 0, 0, 0], ws[2]),
                    Murmur3c => (
                        [ws[0], ws[1], ws[2], ws[3]],
                        [ws[4], ws[5], ws[6], ws[7]],
                        ws[8],
                    ),
                    _ => ([ws[0], ws[1], 0, 0], [ws[2], ws[3], 0, 0], ws[4]),
                };
                let m = m
                    .restored((hs, carry, len as u32))
                    .ok_or(Unread::Refused(UNEVEN))?;
                State::Murmur(m)
            }
            Xxh32 => {
                let acc = [ws[2], ws[3], ws[4], ws[5]].map(|w| w as u32);
                let buf: [u8; 16] = bytes32(&ws[6..10])[..].try_into().expect("16 bytes");
                State::Xxh32(xxh::Xxh32::restored((
                    ws[0] as u32,
                    ws[1] as u32,
                    acc,
                    buf,
                    ws[10] as usize,
                    ws[11] as u32,
                )))
            }
            Xxh64 => {
                let buf: [u8; 32] = bytes64(&ws[5..9])[..].try_into().expect("32 bytes");
                State::Xxh64(xxh::Xxh64::restored((
                    ws[0],
                    [ws[1], ws[2], ws[3], ws[4]],
                    buf,
                    ws[9] as usize,
                    (ws[10] as u32, ws[11]),
                )))
            }
            Haval128_3 | Haval160_3 | Haval192_3 | Haval224_3 | Haval256_3 | Haval128_4
            | Haval160_4 | Haval192_4 | Haval224_4 | Haval256_4 | Haval128_5 | Haval160_5
            | Haval192_5 | Haval224_5 | Haval256_5 => {
                let State::Haval(old) = &h.state else {
                    unreachable!("a HAVAL state")
                };
                let d = [ws[0], ws[1], ws[2], ws[3], ws[4], ws[5], ws[6], ws[7]].map(|w| w as u32);
                let buf: [u8; 128] = bs[0][..].try_into().expect("128 bytes");
                State::Haval(Box::new(old.restored(d, ws[8] | (ws[9] << 32), buf)))
            }
            Snefru | Snefru256 | Xxh3 | Xxh128 => return Err(Unread::Refused(UNBUILT)),
        };
        if let Some((_, n)) = style(algo) {
            let image = bs.last().expect("the buffer").clone();
            let pos = match &state {
                State::Crate(c) => {
                    let s = c.saved();
                    usize::from(s[s.len() - n])
                }
                _ => 0,
            };
            h.kept.image = image;
            h.kept.pos = pos;
        }
        h.state = state;
        h.high = h.blocks().is_some_and(|(n, most)| n >= most / 2);
        Ok(h)
    }

    /// The crate's count of blocks and the count it may not reach, for a crate that counts its
    /// blocks without wrapping.
    fn blocks(&self) -> Option<(u128, u128)> {
        let (at, width, most) = counted(self.algo)?;
        let State::Crate(c) = &self.state else {
            return None;
        };
        let s = c.saved();
        let mut n = [0u8; 16];
        n[..width].copy_from_slice(&s[at..at + width]);
        Some((u128::from_le_bytes(n), most))
    }

    /// The crate's count of blocks taken back below the count it may not reach, where it has
    /// reached it: the digest and the state PHP serializes are the same either way.
    pub(super) fn hold_blocks(&mut self) {
        let Some((n, most)) = self.blocks() else {
            return;
        };
        let (Some((at, width, _)), State::Crate(c)) = (counted(self.algo), &self.state) else {
            return;
        };
        if n < most {
            return;
        }
        let mut s = c.saved();
        s[at..at + width].copy_from_slice(&(n - most).to_le_bytes()[..width]);
        if let Some(state) = load(self.algo, &s) {
            self.state = state;
        }
    }
}

/// For a crate that counts its blocks without wrapping: where its saved state holds the count,
/// in how many bytes, and the count past which its length in bits no longer fits what it counts
/// it in.
fn counted(algo: Algo) -> Option<(usize, usize, u128)> {
    use Algo::*;
    match algo {
        Sha1 => Some((20, 8, 1 << 55)),
        Sha224 | Sha256 => Some((32, 8, 1 << 55)),
        Sha384 | Sha512_224 | Sha512_256 | Sha512 => Some((64, 16, 1 << 118)),
        _ => None,
    }
}

/// The little-endian u64 at `at` in `b`.
fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().expect("eight bytes"))
}
