// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `Random\Engine\Mt19937`, the engine behind `mt_rand`, `rand` and the seeded shuffles.

use super::{Engine, Failure, Output, hex_word, secure, unhex_word};

const N: usize = 624;
const M: usize = 397;

/// The refusal of `MT_RAND_PHP` (mode 1), wherever a mode is given.
pub const LEGACY: &str = "MT_RAND_PHP: the legacy Mt19937 mode, which whp does not run";

/// Why a mode or a state gives no engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// `MT_RAND_PHP`, refused by name: `LEGACY`.
    Legacy,
    /// What PHP refuses itself: a mode that is neither 0 nor 1, or a state not of `serialize`'s
    /// form.
    Invalid,
}

/// A `$mode` as whp takes it: `MT_RAND_MT19937` (0) runs.
pub fn check_mode(mode: i64) -> Result<(), Refused> {
    match mode {
        0 => Ok(()),
        1 => Err(Refused::Legacy),
        _ => Err(Refused::Invalid),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mt19937 {
    state: [u32; N],
    count: usize,
}

impl Mt19937 {
    /// Seeded with an int, of which the low 32 bits count.
    pub fn new(seed: i64) -> Mt19937 {
        let mut state = [0u32; N];
        state[0] = seed as u32;
        for i in 1..N {
            let prev = state[i - 1];
            state[i] = 1_812_433_253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        let mut e = Mt19937 { state, count: 0 };
        e.reload();
        e
    }

    /// `new Mt19937($seed, $mode)`: seeded with an int in a mode `check_mode` takes.
    pub fn seeded(seed: i64, mode: i64) -> Result<Mt19937, Refused> {
        check_mode(mode)?;
        Ok(Mt19937::new(seed))
    }

    /// Seeded from the operating system, as an engine made with no seed is.
    pub fn random() -> Result<Mt19937, Failure> {
        Ok(Mt19937::new(i64::from(secure::os_u64()? as u32)))
    }

    fn reload(&mut self) {
        let s = &mut self.state;
        for i in 0..N {
            let y = (s[i] & 0x8000_0000) | (s[(i + 1) % N] & 0x7fff_ffff);
            let odd = s[(i + 1) % N] & 1;
            s[i] = s[(i + M) % N] ^ (y >> 1) ^ (odd.wrapping_neg() & 0x9908_b0df);
        }
        self.count = 0;
    }

    /// The next 32-bit output.
    pub fn next_u32(&mut self) -> u32 {
        if self.count >= N {
            self.reload();
        }
        let mut y = self.state[self.count];
        self.count += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }

    /// `__serialize`'s second element: the 624 state words, the position in them, the mode.
    pub fn serialize(&self) -> (Vec<String>, i64, i64) {
        let words = self
            .state
            .iter()
            .map(|w| hex_word(u64::from(*w), 4))
            .collect();
        (words, self.count as i64, 0)
    }

    /// The engine `__unserialize` rebuilds from `serialize`'s parts, or why it gives none.
    pub fn unserialize(words: &[&[u8]], count: i64, mode: i64) -> Result<Mt19937, Refused> {
        if words.len() != N || !(0..=N as i64).contains(&count) {
            return Err(Refused::Invalid);
        }
        let mut state = [0u32; N];
        for (w, s) in words.iter().zip(state.iter_mut()) {
            *s = unhex_word(w, 4).ok_or(Refused::Invalid)? as u32;
        }
        check_mode(mode)?;
        Ok(Mt19937 {
            state,
            count: count as usize,
        })
    }
}

impl Engine for Mt19937 {
    fn generate(&mut self) -> Result<Output, Failure> {
        Ok(Output {
            value: u64::from(self.next_u32()),
            size: 4,
        })
    }
}
