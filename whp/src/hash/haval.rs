// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! HAVAL (Zheng, Pieprzyk and Seberry): three, four or five passes over 1024-bit blocks, its
//! 256-bit result folded to 128, 160, 192 or 224 bits.

/// The fraction of pi, 32 bits at a time: the first eight are the initial state, the rest the
/// constants of passes 2 to 5.
const PI: [u32; 136] = [
    0x243F6A88, 0x85A308D3, 0x13198A2E, 0x03707344, 0xA4093822, 0x299F31D0, 0x082EFA98, 0xEC4E6C89,
    0x452821E6, 0x38D01377, 0xBE5466CF, 0x34E90C6C, 0xC0AC29B7, 0xC97C50DD, 0x3F84D5B5, 0xB5470917,
    0x9216D5D9, 0x8979FB1B, 0xD1310BA6, 0x98DFB5AC, 0x2FFD72DB, 0xD01ADFB7, 0xB8E1AFED, 0x6A267E96,
    0xBA7C9045, 0xF12C7F99, 0x24A19947, 0xB3916CF7, 0x0801F2E2, 0x858EFC16, 0x636920D8, 0x71574E69,
    0xA458FEA3, 0xF4933D7E, 0x0D95748F, 0x728EB658, 0x718BCD58, 0x82154AEE, 0x7B54A41D, 0xC25A59B5,
    0x9C30D539, 0x2AF26013, 0xC5D1B023, 0x286085F0, 0xCA417918, 0xB8DB38EF, 0x8E79DCB0, 0x603A180E,
    0x6C9E0E8B, 0xB01E8A3E, 0xD71577C1, 0xBD314B27, 0x78AF2FDA, 0x55605C60, 0xE65525F3, 0xAA55AB94,
    0x57489862, 0x63E81440, 0x55CA396A, 0x2AAB10B6, 0xB4CC5C34, 0x1141E8CE, 0xA15486AF, 0x7C72E993,
    0xB3EE1411, 0x636FBC2A, 0x2BA9C55D, 0x741831F6, 0xCE5C3E16, 0x9B87931E, 0xAFD6BA33, 0x6C24CF5C,
    0x7A325381, 0x28958677, 0x3B8F4898, 0x6B4BB9AF, 0xC4BFE81B, 0x66282193, 0x61D809CC, 0xFB21A991,
    0x487CAC60, 0x5DEC8032, 0xEF845D5D, 0xE98575B1, 0xDC262302, 0xEB651B88, 0x23893E81, 0xD396ACC5,
    0x0F6D6FF3, 0x83F44239, 0x2E0B4482, 0xA4842004, 0x69C8F04A, 0x9E1F9B5E, 0x21C66842, 0xF6E96C9A,
    0x670C9C61, 0xABD388F0, 0x6A51A0D2, 0xD8542F68, 0x960FA728, 0xAB5133A3, 0x6EEF0B6C, 0x137A3BE4,
    0xBA3BF050, 0x7EFB2A98, 0xA1F1651D, 0x39AF0176, 0x66CA593E, 0x82430E88, 0x8CEE8619, 0x456F9FB4,
    0x7D84A5C3, 0x3B8B5EBE, 0xE06F75D8, 0x85C12073, 0x401A449F, 0x56C16AA6, 0x4ED3AA62, 0x363F7706,
    0x1BFEDF72, 0x429B023D, 0x37D0D724, 0xD00A1248, 0xDB0FEAD3, 0x49F1C09B, 0x075372C9, 0x80991B7B,
    0x25D479D8, 0xF6E8DEF7, 0xE3FE501A, 0xB6794C3B, 0x976CE0BD, 0x04C006BA, 0xC1A94FB6, 0x409F60C4,
];

/// The order each pass reads the block's 32 words in.
const ORDER: [[usize; 32]; 5] = [
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    ],
    [
        5, 14, 26, 18, 11, 28, 7, 16, 0, 23, 20, 22, 1, 10, 4, 8, 30, 3, 21, 9, 17, 24, 29, 6, 19,
        12, 15, 13, 2, 25, 31, 27,
    ],
    [
        19, 9, 4, 20, 28, 17, 8, 22, 29, 14, 25, 12, 24, 30, 16, 26, 31, 15, 7, 3, 1, 0, 18, 27,
        13, 6, 21, 10, 23, 11, 5, 2,
    ],
    [
        24, 4, 0, 14, 2, 7, 28, 23, 26, 6, 30, 20, 18, 25, 19, 3, 22, 11, 31, 21, 8, 27, 12, 9, 1,
        29, 5, 15, 17, 10, 16, 13,
    ],
    [
        27, 3, 21, 26, 17, 11, 20, 29, 19, 0, 12, 7, 13, 8, 31, 10, 5, 9, 14, 30, 18, 6, 28, 24, 2,
        23, 16, 22, 4, 1, 25, 15,
    ],
];

/// For each count of passes, each pass's permutation: which of x6..x0 the pass's function takes
/// in each of its places, x6's place first.
const PHI: [[[usize; 7]; 5]; 3] = [
    [
        [1, 0, 3, 5, 6, 2, 4],
        [4, 2, 1, 0, 5, 3, 6],
        [6, 1, 2, 3, 4, 5, 0],
        [0; 7],
        [0; 7],
    ],
    [
        [2, 6, 1, 4, 5, 3, 0],
        [3, 5, 2, 0, 1, 6, 4],
        [1, 4, 3, 6, 0, 2, 5],
        [6, 4, 0, 5, 2, 1, 3],
        [0; 7],
    ],
    [
        [3, 4, 1, 0, 5, 2, 6],
        [6, 2, 1, 0, 3, 4, 5],
        [2, 6, 0, 4, 3, 1, 5],
        [1, 5, 3, 2, 0, 4, 6],
        [2, 5, 0, 6, 4, 3, 1],
    ],
];

/// The pass's function, `x[i]` being xi.
fn f(pass: usize, x: &[u32; 7]) -> u32 {
    let [x0, x1, x2, x3, x4, x5, x6] = *x;
    match pass {
        0 => (x1 & x4) ^ (x2 & x5) ^ (x3 & x6) ^ (x0 & x1) ^ x0,
        1 => {
            (x1 & x2 & x3)
                ^ (x2 & x4 & x5)
                ^ (x1 & x2)
                ^ (x1 & x4)
                ^ (x2 & x6)
                ^ (x3 & x5)
                ^ (x4 & x5)
                ^ (x0 & x2)
                ^ x0
        }
        2 => (x1 & x2 & x3) ^ (x1 & x4) ^ (x2 & x5) ^ (x3 & x6) ^ (x0 & x3) ^ x0,
        3 => {
            (x1 & x2 & x3)
                ^ (x2 & x4 & x5)
                ^ (x3 & x4 & x6)
                ^ (x1 & x4)
                ^ (x2 & x6)
                ^ (x3 & x4)
                ^ (x3 & x5)
                ^ (x3 & x6)
                ^ (x4 & x5)
                ^ (x4 & x6)
                ^ (x0 & x4)
                ^ x0
        }
        _ => (x1 & x4) ^ (x2 & x5) ^ (x3 & x6) ^ (x0 & x1 & x2 & x3) ^ (x0 & x5) ^ x0,
    }
}

const VERSION: u8 = 1;

#[derive(Clone)]
pub(super) struct Haval {
    passes: usize,
    /// The digest's length in bytes.
    len: usize,
    d: [u32; 8],
    /// The block under way, its bytes past the input's end as PHP's own buffer leaves them.
    buf: [u8; 128],
    /// The input's length in bits, which places the block under way.
    bits: u64,
}

impl Haval {
    pub(super) fn new(passes: usize, len: usize) -> Haval {
        let mut d = [0; 8];
        d.copy_from_slice(&PI[..8]);
        Haval {
            passes,
            len,
            d,
            buf: [0; 128],
            bits: 0,
        }
    }

    /// The state as PHP's `HashContext` serializes it: the eight words, the length in bits, the
    /// buffer.
    pub(super) fn kept(&self) -> ([u32; 8], u64, [u8; 128]) {
        (self.d, self.bits, self.buf)
    }

    /// The same algorithm holding what [`Haval::kept`] gives.
    pub(super) fn restored(&self, d: [u32; 8], bits: u64, buf: [u8; 128]) -> Haval {
        Haval {
            passes: self.passes,
            len: self.len,
            d,
            buf,
            bits,
        }
    }

    fn held(&self) -> usize {
        ((self.bits >> 3) & 127) as usize
    }

    fn compress(&mut self, block: &[u8]) {
        let mut w = [0u32; 32];
        for (i, x) in w.iter_mut().enumerate() {
            *x = u32::from_le_bytes(block[4 * i..4 * i + 4].try_into().unwrap());
        }
        // t[i] is xi of the step about to run.
        let mut t = self.d;
        let phis = &PHI[self.passes - 3];
        for pass in 0..self.passes {
            for j in 0..32 {
                let phi = &phis[pass];
                let mut args = [0u32; 7];
                for place in 0..7 {
                    args[6 - place] = t[phi[place]];
                }
                let k = if pass == 0 {
                    0
                } else {
                    PI[8 + 32 * (pass - 1) + j]
                };
                let p = f(pass, &args)
                    .rotate_right(7)
                    .wrapping_add(t[7].rotate_right(11))
                    .wrapping_add(w[ORDER[pass][j]])
                    .wrapping_add(k);
                t = [p, t[0], t[1], t[2], t[3], t[4], t[5], t[6]];
            }
        }
        for (d, x) in self.d.iter_mut().zip(t) {
            *d = d.wrapping_add(x);
        }
    }

    /// Takes the next piece, as PHP's own buffer takes it: a block that completes the buffer is
    /// copied into it first, even from an empty buffer.
    pub(super) fn update(&mut self, mut data: &[u8]) {
        let held = self.held();
        self.bits = self.bits.wrapping_add((data.len() as u64).wrapping_mul(8));
        if held + data.len() < 128 {
            self.buf[held..held + data.len()].copy_from_slice(data);
            return;
        }
        let take = 128 - held;
        self.buf[held..].copy_from_slice(&data[..take]);
        data = &data[take..];
        let b = self.buf;
        self.compress(&b);
        let (blocks, rest) = data.as_chunks::<128>();
        for b in blocks {
            self.compress(b);
        }
        self.buf[..rest.len()].copy_from_slice(rest);
    }

    pub(super) fn finish(mut self) -> Vec<u8> {
        let bits = self.bits;
        let fpt = (self.len * 8) as u32;
        let mut tail = self.buf[..self.held()].to_vec();
        tail.push(0x01);
        while tail.len() % 128 != 118 {
            tail.push(0);
        }
        tail.push((((fpt & 3) as u8) << 6) | ((self.passes as u8) << 3) | VERSION);
        tail.push((fpt >> 2) as u8);
        tail.extend_from_slice(&bits.to_le_bytes());
        for b in tail.as_chunks::<128>().0 {
            self.compress(b);
        }
        let d = self.d;
        let out: Vec<u32> = match self.len {
            16 => vec![
                d[0].wrapping_add(
                    ((d[7] & 0x0000_00FF)
                        | (d[6] & 0xFF00_0000)
                        | (d[5] & 0x00FF_0000)
                        | (d[4] & 0x0000_FF00))
                        .rotate_right(8),
                ),
                d[1].wrapping_add(
                    ((d[7] & 0x0000_FF00)
                        | (d[6] & 0x0000_00FF)
                        | (d[5] & 0xFF00_0000)
                        | (d[4] & 0x00FF_0000))
                        .rotate_right(16),
                ),
                d[2].wrapping_add(
                    ((d[7] & 0x00FF_0000)
                        | (d[6] & 0x0000_FF00)
                        | (d[5] & 0x0000_00FF)
                        | (d[4] & 0xFF00_0000))
                        .rotate_right(24),
                ),
                d[3].wrapping_add(
                    (d[7] & 0xFF00_0000)
                        | (d[6] & 0x00FF_0000)
                        | (d[5] & 0x0000_FF00)
                        | (d[4] & 0x0000_00FF),
                ),
            ],
            20 => vec![
                d[0].wrapping_add(
                    ((d[7] & 0x3F) | (d[6] & (0x7F << 25)) | (d[5] & (0x3F << 19)))
                        .rotate_right(19),
                ),
                d[1].wrapping_add(
                    ((d[7] & (0x3F << 6)) | (d[6] & 0x3F) | (d[5] & (0x7F << 25))).rotate_right(25),
                ),
                d[2].wrapping_add((d[7] & (0x7F << 12)) | (d[6] & (0x3F << 6)) | (d[5] & 0x3F)),
                d[3].wrapping_add(
                    ((d[7] & (0x3F << 19)) | (d[6] & (0x7F << 12)) | (d[5] & (0x3F << 6))) >> 6,
                ),
                d[4].wrapping_add(
                    ((d[7] & (0x7F << 25)) | (d[6] & (0x3F << 19)) | (d[5] & (0x7F << 12))) >> 12,
                ),
            ],
            24 => vec![
                d[0].wrapping_add(((d[7] & 0x1F) | (d[6] & (0x3F << 26))).rotate_right(26)),
                d[1].wrapping_add((d[7] & (0x1F << 5)) | (d[6] & 0x1F)),
                d[2].wrapping_add(((d[7] & (0x3F << 10)) | (d[6] & (0x1F << 5))) >> 5),
                d[3].wrapping_add(((d[7] & (0x1F << 16)) | (d[6] & (0x3F << 10))) >> 10),
                d[4].wrapping_add(((d[7] & (0x1F << 21)) | (d[6] & (0x1F << 16))) >> 16),
                d[5].wrapping_add(((d[7] & (0x3F << 26)) | (d[6] & (0x1F << 21))) >> 21),
            ],
            28 => vec![
                d[0].wrapping_add((d[7] >> 27) & 0x1F),
                d[1].wrapping_add((d[7] >> 22) & 0x1F),
                d[2].wrapping_add((d[7] >> 18) & 0x0F),
                d[3].wrapping_add((d[7] >> 13) & 0x1F),
                d[4].wrapping_add((d[7] >> 9) & 0x0F),
                d[5].wrapping_add((d[7] >> 4) & 0x1F),
                d[6].wrapping_add(d[7] & 0x0F),
            ],
            _ => d.to_vec(),
        };
        out.iter().flat_map(|w| w.to_le_bytes()).collect()
    }
}
