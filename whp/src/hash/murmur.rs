// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! MurmurHash3: `murmur3a` (x86, 32 bits), `murmur3c` (x86, 128 bits) and `murmur3f` (x64, 128
//! bits), each word of the digest written most significant byte first.

const A_C1: u32 = 0xCC9E_2D51;
const A_C2: u32 = 0x1B87_3593;

const C_C1: u32 = 0x239B_961B;
const C_C2: u32 = 0xAB0E_9789;
const C_C3: u32 = 0x38B3_4AE5;
const C_C4: u32 = 0xA1E3_8B93;

const F_C1: u64 = 0x87C3_7B91_1142_53D5;
const F_C2: u64 = 0x4CF5_AD43_2745_937F;

fn fmix32(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h
}

fn fmix64(mut k: u64) -> u64 {
    k ^= k >> 33;
    k = k.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    k ^= k >> 33;
    k = k.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    k ^= k >> 33;
    k
}

/// A little-endian word of up to four bytes.
fn le32(b: &[u8]) -> u32 {
    b.iter().rev().fold(0, |w, &x| (w << 8) | u32::from(x))
}

/// A little-endian word of up to eight bytes.
fn le64(b: &[u8]) -> u64 {
    b.iter().rev().fold(0, |w, &x| (w << 8) | u64::from(x))
}

#[derive(Clone, Copy)]
enum Kind {
    X86_32,
    X86_128,
    X64_128,
}

#[derive(Clone)]
pub(super) struct Murmur {
    kind: Kind,
    h: [u64; 4],
    buf: [u8; 16],
    held: usize,
    total: u64,
}

fn a_k(k: u32) -> u32 {
    k.wrapping_mul(A_C1).rotate_left(15).wrapping_mul(A_C2)
}

impl Murmur {
    pub(super) fn x86_32(seed: u32) -> Murmur {
        Murmur::start(Kind::X86_32, u64::from(seed))
    }
    pub(super) fn x86_128(seed: u32) -> Murmur {
        Murmur::start(Kind::X86_128, u64::from(seed))
    }
    pub(super) fn x64_128(seed: u64) -> Murmur {
        Murmur::start(Kind::X64_128, seed)
    }

    fn start(kind: Kind, seed: u64) -> Murmur {
        Murmur {
            kind,
            h: [seed; 4],
            buf: [0; 16],
            held: 0,
            total: 0,
        }
    }

    fn block_len(&self) -> usize {
        match self.kind {
            Kind::X86_32 => 4,
            _ => 16,
        }
    }

    fn block(&mut self, b: &[u8]) {
        match self.kind {
            Kind::X86_32 => {
                let mut h = self.h[0] as u32;
                h ^= a_k(le32(b));
                h = h.rotate_left(13).wrapping_mul(5).wrapping_add(0xE654_6B64);
                self.h[0] = u64::from(h);
            }
            Kind::X86_128 => {
                let [mut h1, mut h2, mut h3, mut h4] = self.h.map(|w| w as u32);
                let k1 = le32(&b[0..4]);
                let k2 = le32(&b[4..8]);
                let k3 = le32(&b[8..12]);
                let k4 = le32(&b[12..16]);
                h1 ^= k1.wrapping_mul(C_C1).rotate_left(15).wrapping_mul(C_C2);
                h1 = h1
                    .rotate_left(19)
                    .wrapping_add(h2)
                    .wrapping_mul(5)
                    .wrapping_add(0x561C_CD1B);
                h2 ^= k2.wrapping_mul(C_C2).rotate_left(16).wrapping_mul(C_C3);
                h2 = h2
                    .rotate_left(17)
                    .wrapping_add(h3)
                    .wrapping_mul(5)
                    .wrapping_add(0x0BCA_A747);
                h3 ^= k3.wrapping_mul(C_C3).rotate_left(17).wrapping_mul(C_C4);
                h3 = h3
                    .rotate_left(15)
                    .wrapping_add(h4)
                    .wrapping_mul(5)
                    .wrapping_add(0x96CD_1C35);
                h4 ^= k4.wrapping_mul(C_C4).rotate_left(18).wrapping_mul(C_C1);
                h4 = h4
                    .rotate_left(13)
                    .wrapping_add(h1)
                    .wrapping_mul(5)
                    .wrapping_add(0x32AC_3B17);
                self.h = [h1, h2, h3, h4].map(u64::from);
            }
            Kind::X64_128 => {
                let [mut h1, mut h2, ..] = self.h;
                let k1 = le64(&b[0..8]);
                let k2 = le64(&b[8..16]);
                h1 ^= k1.wrapping_mul(F_C1).rotate_left(31).wrapping_mul(F_C2);
                h1 = h1
                    .rotate_left(27)
                    .wrapping_add(h2)
                    .wrapping_mul(5)
                    .wrapping_add(0x52DC_E729);
                h2 ^= k2.wrapping_mul(F_C2).rotate_left(33).wrapping_mul(F_C1);
                h2 = h2
                    .rotate_left(31)
                    .wrapping_add(h1)
                    .wrapping_mul(5)
                    .wrapping_add(0x3849_5AB5);
                self.h[0] = h1;
                self.h[1] = h2;
            }
        }
    }

    pub(super) fn update(&mut self, mut data: &[u8]) {
        let n = self.block_len();
        self.total += data.len() as u64;
        if self.held > 0 {
            let take = (n - self.held).min(data.len());
            self.buf[self.held..self.held + take].copy_from_slice(&data[..take]);
            self.held += take;
            data = &data[take..];
            if self.held < n {
                return;
            }
            let b = self.buf;
            self.block(&b[..n]);
            self.held = 0;
        }
        let mut blocks = data.chunks_exact(n);
        for b in &mut blocks {
            self.block(b);
        }
        let rest = blocks.remainder();
        self.buf[..rest.len()].copy_from_slice(rest);
        self.held = rest.len();
    }

    pub(super) fn finish(self) -> Vec<u8> {
        let tail = &self.buf[..self.held];
        match self.kind {
            Kind::X86_32 => {
                let mut h = self.h[0] as u32;
                if !tail.is_empty() {
                    h ^= a_k(le32(tail));
                }
                h ^= self.total as u32;
                fmix32(h).to_be_bytes().to_vec()
            }
            Kind::X86_128 => {
                let [mut h1, mut h2, mut h3, mut h4] = self.h.map(|w| w as u32);
                let part =
                    |i: usize| le32(&tail[(4 * i).min(tail.len())..(4 * i + 4).min(tail.len())]);
                if tail.len() > 12 {
                    h4 ^= part(3)
                        .wrapping_mul(C_C4)
                        .rotate_left(18)
                        .wrapping_mul(C_C1);
                }
                if tail.len() > 8 {
                    h3 ^= part(2)
                        .wrapping_mul(C_C3)
                        .rotate_left(17)
                        .wrapping_mul(C_C4);
                }
                if tail.len() > 4 {
                    h2 ^= part(1)
                        .wrapping_mul(C_C2)
                        .rotate_left(16)
                        .wrapping_mul(C_C3);
                }
                if !tail.is_empty() {
                    h1 ^= part(0)
                        .wrapping_mul(C_C1)
                        .rotate_left(15)
                        .wrapping_mul(C_C2);
                }
                let len = self.total as u32;
                h1 ^= len;
                h2 ^= len;
                h3 ^= len;
                h4 ^= len;
                h1 = h1.wrapping_add(h2).wrapping_add(h3).wrapping_add(h4);
                h2 = h2.wrapping_add(h1);
                h3 = h3.wrapping_add(h1);
                h4 = h4.wrapping_add(h1);
                h1 = fmix32(h1);
                h2 = fmix32(h2);
                h3 = fmix32(h3);
                h4 = fmix32(h4);
                h1 = h1.wrapping_add(h2).wrapping_add(h3).wrapping_add(h4);
                h2 = h2.wrapping_add(h1);
                h3 = h3.wrapping_add(h1);
                h4 = h4.wrapping_add(h1);
                [h1, h2, h3, h4]
                    .iter()
                    .flat_map(|w| w.to_be_bytes())
                    .collect()
            }
            Kind::X64_128 => {
                let [mut h1, mut h2, ..] = self.h;
                if tail.len() > 8 {
                    h2 ^= le64(&tail[8..])
                        .wrapping_mul(F_C2)
                        .rotate_left(33)
                        .wrapping_mul(F_C1);
                }
                if !tail.is_empty() {
                    h1 ^= le64(&tail[..tail.len().min(8)])
                        .wrapping_mul(F_C1)
                        .rotate_left(31)
                        .wrapping_mul(F_C2);
                }
                h1 ^= self.total;
                h2 ^= self.total;
                h1 = h1.wrapping_add(h2);
                h2 = h2.wrapping_add(h1);
                h1 = fmix64(h1);
                h2 = fmix64(h2);
                h1 = h1.wrapping_add(h2);
                h2 = h2.wrapping_add(h1);
                [h1, h2].iter().flat_map(|w| w.to_be_bytes()).collect()
            }
        }
    }
}
