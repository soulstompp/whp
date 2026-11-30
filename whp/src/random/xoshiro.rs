// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `Random\Engine\Xoshiro256StarStar`.

use super::{Engine, Failure, Output, hex_word, secure, unhex_word};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Xoshiro256StarStar {
    s: [u64; 4],
}

/// `jump()`'s and `jumpLong()`'s constants, as the generator's authors publish them.
const JUMP: [u64; 4] = [
    0x180e_c6d3_3cfd_0aba,
    0xd5a6_1266_f0c9_392c,
    0xa958_2618_e03f_c9aa,
    0x39ab_dc45_29b1_661c,
];
const JUMP_LONG: [u64; 4] = [
    0x76e1_5d3e_fefd_cbbf,
    0xc500_4e44_1c52_2fb3,
    0x7771_0069_854e_e241,
    0x3910_9bb0_2acb_e635,
];

fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Xoshiro256StarStar {
    /// Seeded from the operating system, as an engine made with no seed is.
    pub fn random() -> Result<Xoshiro256StarStar, Failure> {
        let mut seed = [0u8; 32];
        loop {
            secure::fill(&mut seed)?;
            if let Some(e) = Xoshiro256StarStar::from_bytes(&seed) {
                return Ok(e);
            }
        }
    }

    /// Seeded with an int.
    pub fn from_int(seed: i64) -> Xoshiro256StarStar {
        let mut x = seed as u64;
        let s = [
            splitmix64(&mut x),
            splitmix64(&mut x),
            splitmix64(&mut x),
            splitmix64(&mut x),
        ];
        Xoshiro256StarStar { s }
    }

    /// Seeded with a string of 32 bytes, or `None` where every byte is NUL.
    pub fn from_bytes(seed: &[u8; 32]) -> Option<Xoshiro256StarStar> {
        if seed.iter().all(|b| *b == 0) {
            return None;
        }
        let mut s = [0u64; 4];
        for (i, w) in s.iter_mut().enumerate() {
            *w = u64::from_le_bytes(seed[i * 8..i * 8 + 8].try_into().unwrap());
        }
        Some(Xoshiro256StarStar { s })
    }

    pub fn next_u64(&mut self) -> u64 {
        let s = &mut self.s;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }

    fn jump_by(&mut self, poly: &[u64; 4]) {
        let mut acc = [0u64; 4];
        for word in poly {
            for bit in 0..64 {
                if word & (1u64 << bit) != 0 {
                    for (a, s) in acc.iter_mut().zip(self.s.iter()) {
                        *a ^= s;
                    }
                }
                self.next_u64();
            }
        }
        self.s = acc;
    }

    /// `jump()`.
    pub fn jump(&mut self) {
        self.jump_by(&JUMP);
    }

    /// `jumpLong()`.
    pub fn jump_long(&mut self) {
        self.jump_by(&JUMP_LONG);
    }

    /// `__serialize`'s second element: the four state words.
    pub fn serialize(&self) -> Vec<String> {
        self.s.iter().map(|w| hex_word(*w, 8)).collect()
    }

    /// The engine `__unserialize` rebuilds from `serialize`'s words, or `None` where PHP refuses
    /// them.
    pub fn unserialize(words: &[&[u8]]) -> Option<Xoshiro256StarStar> {
        if words.len() != 4 {
            return None;
        }
        let mut s = [0u64; 4];
        for (w, x) in words.iter().zip(s.iter_mut()) {
            *x = unhex_word(w, 8)?;
        }
        if s == [0; 4] {
            return None;
        }
        Some(Xoshiro256StarStar { s })
    }
}

impl Engine for Xoshiro256StarStar {
    fn generate(&mut self) -> Result<Output, Failure> {
        Ok(Output {
            value: self.next_u64(),
            size: 8,
        })
    }
}
