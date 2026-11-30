// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `Random\Engine\PcgOneseq128XslRr64`.

use super::{Engine, Failure, Output, hex_word, secure, unhex_word};

const MULTIPLIER: u128 = 0x2360_ed05_1fc6_5da4_4385_df64_9fcc_f645;
const INCREMENT: u128 = 0x5851_f42d_4c95_7f2d_1405_7b7e_f767_814f;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PcgOneseq128XslRr64 {
    state: u128,
}

impl PcgOneseq128XslRr64 {
    fn seeded(seed: u128) -> PcgOneseq128XslRr64 {
        let mut e = PcgOneseq128XslRr64 { state: 0 };
        e.step();
        e.state = e.state.wrapping_add(seed);
        e.step();
        e
    }

    /// Seeded from the operating system, as an engine made with no seed is.
    pub fn random() -> Result<PcgOneseq128XslRr64, Failure> {
        let mut seed = [0u8; 16];
        secure::fill(&mut seed)?;
        Ok(PcgOneseq128XslRr64::from_bytes(&seed))
    }

    /// Seeded with an int.
    pub fn from_int(seed: i64) -> PcgOneseq128XslRr64 {
        PcgOneseq128XslRr64::seeded(u128::from(seed as u64))
    }

    /// Seeded with a string of 16 bytes.
    pub fn from_bytes(seed: &[u8; 16]) -> PcgOneseq128XslRr64 {
        let hi = u64::from_le_bytes(seed[..8].try_into().unwrap());
        let lo = u64::from_le_bytes(seed[8..].try_into().unwrap());
        PcgOneseq128XslRr64::seeded((u128::from(hi) << 64) | u128::from(lo))
    }

    fn step(&mut self) {
        self.state = self.state.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
    }

    pub fn next_u64(&mut self) -> u64 {
        self.step();
        let hi = (self.state >> 64) as u64;
        let lo = self.state as u64;
        (hi ^ lo).rotate_right((hi >> 58) as u32)
    }

    /// `jump($advance)`: the state `advance` outputs ahead.
    pub fn jump(&mut self, advance: u64) {
        let mut delta = advance;
        let mut cur_mult = MULTIPLIER;
        let mut cur_plus = INCREMENT;
        let mut acc_mult: u128 = 1;
        let mut acc_plus: u128 = 0;
        while delta > 0 {
            if delta & 1 == 1 {
                acc_mult = acc_mult.wrapping_mul(cur_mult);
                acc_plus = acc_plus.wrapping_mul(cur_mult).wrapping_add(cur_plus);
            }
            cur_plus = cur_mult.wrapping_add(1).wrapping_mul(cur_plus);
            cur_mult = cur_mult.wrapping_mul(cur_mult);
            delta >>= 1;
        }
        self.state = acc_mult.wrapping_mul(self.state).wrapping_add(acc_plus);
    }

    /// `__serialize`'s second element: the state's high and low words.
    pub fn serialize(&self) -> Vec<String> {
        vec![
            hex_word((self.state >> 64) as u64, 8),
            hex_word(self.state as u64, 8),
        ]
    }

    /// The engine `__unserialize` rebuilds from `serialize`'s words, or `None` where PHP refuses
    /// them.
    pub fn unserialize(words: &[&[u8]]) -> Option<PcgOneseq128XslRr64> {
        if words.len() != 2 {
            return None;
        }
        let hi = unhex_word(words[0], 8)?;
        let lo = unhex_word(words[1], 8)?;
        Some(PcgOneseq128XslRr64 {
            state: (u128::from(hi) << 64) | u128::from(lo),
        })
    }
}

impl Engine for PcgOneseq128XslRr64 {
    fn generate(&mut self) -> Result<Output, Failure> {
        Ok(Output {
            value: self.next_u64(),
            size: 8,
        })
    }
}
