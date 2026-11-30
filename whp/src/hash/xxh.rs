// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! xxHash: XXH32, XXH64, and XXH3 at 64 and 128 bits, as the xxHash specification (v0.2.0)
//! describes them, each digest written most significant byte first.

const P32_1: u32 = 0x9E37_79B1;
const P32_2: u32 = 0x85EB_CA77;
const P32_3: u32 = 0xC2B2_AE3D;
const P32_4: u32 = 0x27D4_EB2F;
const P32_5: u32 = 0x1656_67B1;

const P64_1: u64 = 0x9E37_79B1_85EB_CA87;
const P64_2: u64 = 0xC2B2_AE3D_27D4_EB4F;
const P64_3: u64 = 0x1656_67B1_9E37_79F9;
const P64_4: u64 = 0x85EB_CA77_C2B2_AE63;
const P64_5: u64 = 0x27D4_EB2F_1656_67C5;
const PRIME_MX1: u64 = 0x1656_6791_9E37_79F9;
const PRIME_MX2: u64 = 0x9FB2_1C65_1E98_DF25;

/// The shortest secret XXH3 takes.
pub(super) const SECRET_MIN: usize = 136;
/// The most of a secret PHP keeps.
pub(super) const SECRET_MAX: usize = 256;

/// XXH3's default secret.
const DEFAULT_SECRET: [u8; 192] = [
    0xb8, 0xfe, 0x6c, 0x39, 0x23, 0xa4, 0x4b, 0xbe, 0x7c, 0x01, 0x81, 0x2c, 0xf7, 0x21, 0xad, 0x1c,
    0xde, 0xd4, 0x6d, 0xe9, 0x83, 0x90, 0x97, 0xdb, 0x72, 0x40, 0xa4, 0xa4, 0xb7, 0xb3, 0x67, 0x1f,
    0xcb, 0x79, 0xe6, 0x4e, 0xcc, 0xc0, 0xe5, 0x78, 0x82, 0x5a, 0xd0, 0x7d, 0xcc, 0xff, 0x72, 0x21,
    0xb8, 0x08, 0x46, 0x74, 0xf7, 0x43, 0x24, 0x8e, 0xe0, 0x35, 0x90, 0xe6, 0x81, 0x3a, 0x26, 0x4c,
    0x3c, 0x28, 0x52, 0xbb, 0x91, 0xc3, 0x00, 0xcb, 0x88, 0xd0, 0x65, 0x8b, 0x1b, 0x53, 0x2e, 0xa3,
    0x71, 0x64, 0x48, 0x97, 0xa2, 0x0d, 0xf9, 0x4e, 0x38, 0x19, 0xef, 0x46, 0xa9, 0xde, 0xac, 0xd8,
    0xa8, 0xfa, 0x76, 0x3f, 0xe3, 0x9c, 0x34, 0x3f, 0xf9, 0xdc, 0xbb, 0xc7, 0xc7, 0x0b, 0x4f, 0x1d,
    0x8a, 0x51, 0xe0, 0x4b, 0xcd, 0xb4, 0x59, 0x31, 0xc8, 0x9f, 0x7e, 0xc9, 0xd9, 0x78, 0x73, 0x64,
    0xea, 0xc5, 0xac, 0x83, 0x34, 0xd3, 0xeb, 0xc3, 0xc5, 0x81, 0xa0, 0xff, 0xfa, 0x13, 0x63, 0xeb,
    0x17, 0x0d, 0xdd, 0x51, 0xb7, 0xf0, 0xda, 0x49, 0xd3, 0x16, 0x55, 0x26, 0x29, 0xd4, 0x68, 0x9e,
    0x2b, 0x16, 0xbe, 0x58, 0x7d, 0x47, 0xa1, 0xfc, 0x8f, 0xf8, 0xb8, 0xd1, 0x7a, 0xd0, 0x31, 0xce,
    0x45, 0xcb, 0x3a, 0x8f, 0x95, 0x16, 0x04, 0x28, 0xaf, 0xd7, 0xfb, 0xca, 0xbb, 0x4b, 0x40, 0x7e,
];

fn r32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

fn r64(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

/// Bytes held back until a whole stripe or block can be taken.
fn feed<const N: usize>(
    buf: &mut [u8; N],
    held: &mut usize,
    mut data: &[u8],
    mut stripe: impl FnMut(&[u8]),
) {
    if *held > 0 {
        let take = (N - *held).min(data.len());
        buf[*held..*held + take].copy_from_slice(&data[..take]);
        *held += take;
        data = &data[take..];
        if *held < N {
            return;
        }
        stripe(&buf[..]);
        *held = 0;
    }
    let (whole, rest) = data.as_chunks::<N>();
    for s in whole {
        stripe(s);
    }
    buf[..rest.len()].copy_from_slice(rest);
    *held = rest.len();
}

fn round32(acc: u32, lane: u32) -> u32 {
    acc.wrapping_add(lane.wrapping_mul(P32_2))
        .rotate_left(13)
        .wrapping_mul(P32_1)
}

/// The state of `xxh32`, its fields those PHP's `HashContext` serializes.
#[derive(Clone)]
pub(super) struct Xxh32 {
    /// The four accumulators; the third is the seed until a stripe is taken.
    acc: [u32; 4],
    buf: [u8; 16],
    held: usize,
    /// The input's length, wrapping at 32 bits.
    total: u32,
    /// Not 0 once the input or a piece of it reached a stripe's length.
    large: u32,
    /// A word PHP keeps and never reads.
    reserved: u32,
}

/// The fields of `xxh32`'s state, in PHP's order: the length, whether it is large, the
/// accumulators, the buffer, the bytes it holds and the reserved word.
pub(super) type Xxh32Kept = (u32, u32, [u32; 4], [u8; 16], usize, u32);

impl Xxh32 {
    pub(super) fn new(seed: u32) -> Xxh32 {
        let acc = [
            seed.wrapping_add(P32_1).wrapping_add(P32_2),
            seed.wrapping_add(P32_2),
            seed,
            seed.wrapping_sub(P32_1),
        ];
        Xxh32 {
            acc,
            buf: [0; 16],
            held: 0,
            total: 0,
            large: 0,
            reserved: 0,
        }
    }

    pub(super) fn kept(&self) -> Xxh32Kept {
        (
            self.total,
            self.large,
            self.acc,
            self.buf,
            self.held,
            self.reserved,
        )
    }

    /// The state read back from what [`Xxh32::kept`] gives, the bytes held under 16.
    pub(super) fn restored(k: Xxh32Kept) -> Xxh32 {
        let (total, large, acc, buf, held, reserved) = k;
        Xxh32 {
            acc,
            buf,
            held,
            total,
            large,
            reserved,
        }
    }

    pub(super) fn update(&mut self, data: &[u8]) {
        self.total = self.total.wrapping_add(data.len() as u32);
        if data.len() >= 16 || self.total >= 16 {
            self.large |= 1;
        }
        let acc = &mut self.acc;
        feed(&mut self.buf, &mut self.held, data, |s| {
            for (i, a) in acc.iter_mut().enumerate() {
                *a = round32(*a, r32(s, 4 * i));
            }
        });
    }

    pub(super) fn finish(self) -> Vec<u8> {
        let mut acc = if self.large != 0 {
            let [a1, a2, a3, a4] = self.acc;
            a1.rotate_left(1)
                .wrapping_add(a2.rotate_left(7))
                .wrapping_add(a3.rotate_left(12))
                .wrapping_add(a4.rotate_left(18))
        } else {
            self.acc[2].wrapping_add(P32_5)
        };
        acc = acc.wrapping_add(self.total);
        let rest = &self.buf[..self.held];
        let (words, bytes) = rest.as_chunks::<4>();
        for w in words {
            acc = acc
                .wrapping_add(r32(w, 0).wrapping_mul(P32_3))
                .rotate_left(17)
                .wrapping_mul(P32_4);
        }
        for &b in bytes {
            acc = acc
                .wrapping_add(u32::from(b).wrapping_mul(P32_5))
                .rotate_left(11)
                .wrapping_mul(P32_1);
        }
        acc ^= acc >> 15;
        acc = acc.wrapping_mul(P32_2);
        acc ^= acc >> 13;
        acc = acc.wrapping_mul(P32_3);
        acc ^= acc >> 16;
        acc.to_be_bytes().to_vec()
    }
}

fn round64(acc: u64, lane: u64) -> u64 {
    acc.wrapping_add(lane.wrapping_mul(P64_2))
        .rotate_left(31)
        .wrapping_mul(P64_1)
}

fn merge64(acc: u64, lane: u64) -> u64 {
    (acc ^ round64(0, lane))
        .wrapping_mul(P64_1)
        .wrapping_add(P64_4)
}

/// The state of `xxh64`, its fields those PHP's `HashContext` serializes.
#[derive(Clone)]
pub(super) struct Xxh64 {
    /// The four accumulators; the third is the seed until a stripe is taken.
    acc: [u64; 4],
    buf: [u8; 32],
    held: usize,
    total: u64,
    /// Two words PHP keeps and never reads.
    reserved: (u32, u64),
}

/// The fields of `xxh64`'s state, in PHP's order: the length, the accumulators, the buffer, the
/// bytes it holds and the two reserved words.
pub(super) type Xxh64Kept = (u64, [u64; 4], [u8; 32], usize, (u32, u64));

impl Xxh64 {
    pub(super) fn new(seed: u64) -> Xxh64 {
        let acc = [
            seed.wrapping_add(P64_1).wrapping_add(P64_2),
            seed.wrapping_add(P64_2),
            seed,
            seed.wrapping_sub(P64_1),
        ];
        Xxh64 {
            acc,
            buf: [0; 32],
            held: 0,
            total: 0,
            reserved: (0, 0),
        }
    }

    pub(super) fn kept(&self) -> Xxh64Kept {
        (self.total, self.acc, self.buf, self.held, self.reserved)
    }

    /// The state read back from what [`Xxh64::kept`] gives, the bytes held under 32.
    pub(super) fn restored(k: Xxh64Kept) -> Xxh64 {
        let (total, acc, buf, held, reserved) = k;
        Xxh64 {
            acc,
            buf,
            held,
            total,
            reserved,
        }
    }

    pub(super) fn update(&mut self, data: &[u8]) {
        self.total = self.total.wrapping_add(data.len() as u64);
        let acc = &mut self.acc;
        feed(&mut self.buf, &mut self.held, data, |s| {
            for (i, a) in acc.iter_mut().enumerate() {
                *a = round64(*a, r64(s, 8 * i));
            }
        });
    }

    pub(super) fn finish(self) -> Vec<u8> {
        let mut acc = if self.total >= 32 {
            let [a1, a2, a3, a4] = self.acc;
            let mut acc = a1
                .rotate_left(1)
                .wrapping_add(a2.rotate_left(7))
                .wrapping_add(a3.rotate_left(12))
                .wrapping_add(a4.rotate_left(18));
            for a in self.acc {
                acc = merge64(acc, a);
            }
            acc
        } else {
            self.acc[2].wrapping_add(P64_5)
        };
        acc = acc.wrapping_add(self.total);
        // The bytes left are those the length leaves past its last stripe, as PHP counts them.
        let mut rest = &self.buf[..(self.total & 31) as usize];
        while rest.len() >= 8 {
            acc = (acc ^ round64(0, r64(rest, 0)))
                .rotate_left(27)
                .wrapping_mul(P64_1)
                .wrapping_add(P64_4);
            rest = &rest[8..];
        }
        if rest.len() >= 4 {
            acc = (acc ^ u64::from(r32(rest, 0)).wrapping_mul(P64_1))
                .rotate_left(23)
                .wrapping_mul(P64_2)
                .wrapping_add(P64_3);
            rest = &rest[4..];
        }
        for &b in rest {
            acc = (acc ^ u64::from(b).wrapping_mul(P64_5))
                .rotate_left(11)
                .wrapping_mul(P64_1);
        }
        avalanche_xxh64(acc).to_be_bytes().to_vec()
    }
}

fn avalanche_xxh64(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(P64_2);
    x ^= x >> 29;
    x = x.wrapping_mul(P64_3);
    x ^= x >> 32;
    x
}

fn avalanche(mut x: u64) -> u64 {
    x ^= x >> 37;
    x = x.wrapping_mul(PRIME_MX1);
    x ^= x >> 32;
    x
}

fn mul128(a: u64, b: u64) -> (u64, u64) {
    let m = u128::from(a) * u128::from(b);
    (m as u64, (m >> 64) as u64)
}

fn fold(a: u64, b: u64) -> u64 {
    let (lo, hi) = mul128(a, b);
    lo ^ hi
}

/// The longest input hashed without the large inputs' blocks.
const MID_MAX: usize = 240;

/// XXH3 at 64 or 128 bits, incremental.
#[derive(Clone)]
pub(super) struct Xxh3 {
    wide: bool,
    seed: u64,
    /// The secret of inputs up to [`MID_MAX`] bytes.
    secret: Vec<u8>,
    /// The secret of longer inputs: derived from the seed when one is given.
    long: Vec<u8>,
    acc: [u64; 8],
    /// Input not yet taken in blocks.
    buf: Vec<u8>,
    /// The last stripe of the last block taken.
    last: [u8; 64],
    total: u64,
}

impl Xxh3 {
    pub(super) fn with_seed(wide: bool, seed: u64) -> Xxh3 {
        let mut long = DEFAULT_SECRET.to_vec();
        if seed != 0 {
            for i in 0..12 {
                let lo = r64(&long, 16 * i).wrapping_add(seed);
                let hi = r64(&long, 16 * i + 8).wrapping_sub(seed);
                long[16 * i..16 * i + 8].copy_from_slice(&lo.to_le_bytes());
                long[16 * i + 8..16 * i + 16].copy_from_slice(&hi.to_le_bytes());
            }
        }
        Xxh3::start(wide, seed, DEFAULT_SECRET.to_vec(), long)
    }

    pub(super) fn with_secret(wide: bool, secret: &[u8]) -> Xxh3 {
        Xxh3::start(wide, 0, secret.to_vec(), secret.to_vec())
    }

    fn start(wide: bool, seed: u64, secret: Vec<u8>, long: Vec<u8>) -> Xxh3 {
        let acc = [
            P32_3 as u64,
            P64_1,
            P64_2,
            P64_3,
            P64_4,
            P32_2 as u64,
            P64_5,
            P32_1 as u64,
        ];
        Xxh3 {
            wide,
            seed,
            secret,
            long,
            acc,
            buf: Vec::new(),
            last: [0; 64],
            total: 0,
        }
    }

    fn stripes(&self) -> usize {
        (self.long.len() - 64) / 8
    }

    fn accumulate(acc: &mut [u64; 8], stripe: &[u8], secret: &[u8], at: usize) {
        for i in 0..8 {
            let lane = r64(stripe, 8 * i);
            let value = lane ^ r64(secret, at + 8 * i);
            acc[i ^ 1] = acc[i ^ 1].wrapping_add(lane);
            acc[i] = acc[i].wrapping_add((value & 0xFFFF_FFFF).wrapping_mul(value >> 32));
        }
    }

    fn scramble(acc: &mut [u64; 8], secret: &[u8]) {
        let at = secret.len() - 64;
        for (i, a) in acc.iter_mut().enumerate() {
            *a ^= *a >> 47;
            *a ^= r64(secret, at + 8 * i);
            *a = a.wrapping_mul(P32_1 as u64);
        }
    }

    pub(super) fn update(&mut self, data: &[u8]) {
        self.total += data.len() as u64;
        self.buf.extend_from_slice(data);
        let block = 64 * self.stripes();
        let mut at = 0;
        while self.buf.len() - at > block {
            let b = &self.buf[at..at + block];
            for n in 0..self.stripes() {
                Xxh3::accumulate(&mut self.acc, &b[64 * n..64 * n + 64], &self.long, 8 * n);
            }
            Xxh3::scramble(&mut self.acc, &self.long);
            self.last.copy_from_slice(&b[block - 64..]);
            at += block;
        }
        self.buf.drain(..at);
    }

    pub(super) fn finish(self) -> Vec<u8> {
        let (lo, hi) = if self.total <= MID_MAX as u64 {
            self.short()
        } else {
            self.large()
        };
        if self.wide {
            let mut out = hi.to_be_bytes().to_vec();
            out.extend_from_slice(&lo.to_be_bytes());
            out
        } else {
            lo.to_be_bytes().to_vec()
        }
    }

    /// Inputs of up to [`MID_MAX`] bytes, all held in `buf`: the low and high halves (the 64-bit
    /// digest is its own `lo`).
    fn short(&self) -> (u64, u64) {
        let s = &self.secret[..];
        let d = &self.buf[..];
        let n = d.len();
        let seed = self.seed;
        let wide = self.wide;
        match n {
            0 => {
                if wide {
                    (
                        avalanche_xxh64(seed ^ r64(s, 64) ^ r64(s, 72)),
                        avalanche_xxh64(seed ^ r64(s, 80) ^ r64(s, 88)),
                    )
                } else {
                    (avalanche_xxh64(seed ^ r64(s, 56) ^ r64(s, 64)), 0)
                }
            }
            1..=3 => {
                let combined = u32::from(d[n - 1])
                    | ((n as u32) << 8)
                    | (u32::from(d[0]) << 16)
                    | (u32::from(d[n >> 1]) << 24);
                let low =
                    (u64::from(r32(s, 0) ^ r32(s, 4)).wrapping_add(seed)) ^ u64::from(combined);
                if wide {
                    let high = (u64::from(r32(s, 8) ^ r32(s, 12)).wrapping_sub(seed))
                        ^ u64::from(combined.swap_bytes().rotate_left(13));
                    (avalanche_xxh64(low), avalanche_xxh64(high))
                } else {
                    (avalanche_xxh64(low), 0)
                }
            }
            4..=8 => {
                let first = r32(d, 0);
                let last = r32(d, n - 4);
                let modified = seed ^ (u64::from((seed as u32).swap_bytes()) << 32);
                if wide {
                    let combined = u64::from(first) | (u64::from(last) << 32);
                    let value = (r64(s, 16) ^ r64(s, 24)).wrapping_add(modified) ^ combined;
                    let (mut low, mut high) = mul128(value, P64_1.wrapping_add((n as u64) << 2));
                    high = high.wrapping_add(low << 1);
                    low ^= high >> 3;
                    low ^= low >> 35;
                    low = low.wrapping_mul(PRIME_MX2);
                    low ^= low >> 28;
                    (low, avalanche(high))
                } else {
                    let combined = u64::from(last) | (u64::from(first) << 32);
                    let mut value = (r64(s, 8) ^ r64(s, 16)).wrapping_sub(modified) ^ combined;
                    value ^= value.rotate_left(49) ^ value.rotate_left(24);
                    value = value.wrapping_mul(PRIME_MX2);
                    value ^= (value >> 35).wrapping_add(n as u64);
                    value = value.wrapping_mul(PRIME_MX2);
                    value ^= value >> 28;
                    (value, 0)
                }
            }
            9..=16 => {
                let first = r64(d, 0);
                let last = r64(d, n - 8);
                if wide {
                    let val1 = (r64(s, 32) ^ r64(s, 40)).wrapping_sub(seed) ^ first ^ last;
                    let val2 = (r64(s, 48) ^ r64(s, 56)).wrapping_add(seed) ^ last;
                    let (lo, hi) = mul128(val1, P64_1);
                    let mut low = lo.wrapping_add(((n as u64) - 1) << 54);
                    let mut high = hi
                        .wrapping_add((val2 >> 32) << 32)
                        .wrapping_add((val2 & 0xFFFF_FFFF).wrapping_mul(P32_2 as u64));
                    low ^= high.swap_bytes();
                    let (lo2, hi2) = mul128(low, P64_2);
                    low = lo2;
                    high = hi2.wrapping_add(high.wrapping_mul(P64_2));
                    (avalanche(low), avalanche(high))
                } else {
                    let low = (r64(s, 24) ^ r64(s, 32)).wrapping_add(seed) ^ first;
                    let high = (r64(s, 40) ^ r64(s, 48)).wrapping_sub(seed) ^ last;
                    let (mlo, mhi) = mul128(low, high);
                    let value = (n as u64)
                        .wrapping_add(low.swap_bytes())
                        .wrapping_add(high)
                        .wrapping_add(mlo ^ mhi);
                    (avalanche(value), 0)
                }
            }
            _ => self.medium(),
        }
    }

    fn mix(d: &[u8], s: &[u8], at: usize, seed: u64) -> u64 {
        fold(
            r64(d, 0) ^ r64(s, at).wrapping_add(seed),
            r64(d, 8) ^ r64(s, at + 8).wrapping_sub(seed),
        )
    }

    fn mix_two(acc: &mut [u64; 2], d1: &[u8], d2: &[u8], s: &[u8], at: usize, seed: u64) {
        acc[0] = acc[0].wrapping_add(Xxh3::mix(d1, s, at, seed));
        acc[1] = acc[1].wrapping_add(Xxh3::mix(d2, s, at + 16, seed));
        acc[0] ^= r64(d2, 0).wrapping_add(r64(d2, 8));
        acc[1] ^= r64(d1, 0).wrapping_add(r64(d1, 8));
    }

    /// Inputs of 17 to [`MID_MAX`] bytes.
    fn medium(&self) -> (u64, u64) {
        let s = &self.secret[..];
        let d = &self.buf[..];
        let n = d.len();
        let seed = self.seed;
        if !self.wide {
            let mut acc = (n as u64).wrapping_mul(P64_1);
            if n <= 128 {
                let rounds = ((n - 1) >> 5) + 1;
                for i in (0..rounds).rev() {
                    let start = i * 16;
                    let end = n - i * 16 - 16;
                    acc = acc.wrapping_add(Xxh3::mix(&d[start..], s, i * 32, seed));
                    acc = acc.wrapping_add(Xxh3::mix(&d[end..], s, i * 32 + 16, seed));
                }
            } else {
                let chunks = n >> 4;
                for i in 0..8 {
                    acc = acc.wrapping_add(Xxh3::mix(&d[i * 16..], s, i * 16, seed));
                }
                acc = avalanche(acc);
                for i in 8..chunks {
                    acc = acc.wrapping_add(Xxh3::mix(&d[i * 16..], s, (i - 8) * 16 + 3, seed));
                }
                acc = acc.wrapping_add(Xxh3::mix(&d[n - 16..], s, 119, seed));
            }
            return (avalanche(acc), 0);
        }
        let mut acc = [(n as u64).wrapping_mul(P64_1), 0];
        if n <= 128 {
            let rounds = ((n - 1) >> 5) + 1;
            for i in (0..rounds).rev() {
                let start = i * 16;
                let end = n - i * 16 - 16;
                Xxh3::mix_two(
                    &mut acc,
                    &d[start..start + 16],
                    &d[end..end + 16],
                    s,
                    i * 32,
                    seed,
                );
            }
        } else {
            let chunks = n >> 5;
            for i in 0..4 {
                Xxh3::mix_two(&mut acc, &d[i * 32..], &d[i * 32 + 16..], s, i * 32, seed);
            }
            acc[0] = avalanche(acc[0]);
            acc[1] = avalanche(acc[1]);
            for i in 4..chunks {
                Xxh3::mix_two(
                    &mut acc,
                    &d[i * 32..],
                    &d[i * 32 + 16..],
                    s,
                    (i - 4) * 32 + 3,
                    seed,
                );
            }
            Xxh3::mix_two(
                &mut acc,
                &d[n - 16..],
                &d[n - 32..],
                s,
                103,
                0u64.wrapping_sub(seed),
            );
        }
        let low = acc[0].wrapping_add(acc[1]);
        let high = acc[0]
            .wrapping_mul(P64_1)
            .wrapping_add(acc[1].wrapping_mul(P64_4))
            .wrapping_add((n as u64).wrapping_sub(seed).wrapping_mul(P64_2));
        (avalanche(low), 0u64.wrapping_sub(avalanche(high)))
    }

    fn merge(acc: &[u64; 8], s: &[u8], at: usize, init: u64) -> u64 {
        let mut result = init;
        for i in 0..4 {
            result = result.wrapping_add(fold(
                acc[2 * i] ^ r64(s, at + 16 * i),
                acc[2 * i + 1] ^ r64(s, at + 16 * i + 8),
            ));
        }
        avalanche(result)
    }

    /// Inputs longer than [`MID_MAX`] bytes: `buf` holds the last block, `last` the stripe
    /// before it.
    fn large(&self) -> (u64, u64) {
        let s = &self.long[..];
        let mut acc = self.acc;
        let d = &self.buf[..];
        let full = (d.len() - 1) / 64;
        for n in 0..full {
            Xxh3::accumulate(&mut acc, &d[64 * n..64 * n + 64], s, 8 * n);
        }
        let mut stripe = [0u8; 64];
        if d.len() >= 64 {
            stripe.copy_from_slice(&d[d.len() - 64..]);
        } else {
            let from_last = 64 - d.len();
            stripe[..from_last].copy_from_slice(&self.last[d.len()..]);
            stripe[from_last..].copy_from_slice(d);
        }
        Xxh3::accumulate(&mut acc, &stripe, s, s.len() - 71);
        let lo = Xxh3::merge(&acc, s, 11, self.total.wrapping_mul(P64_1));
        let hi = if self.wide {
            Xxh3::merge(&acc, s, s.len() - 75, !self.total.wrapping_mul(P64_2))
        } else {
            0
        };
        (lo, hi)
    }
}
