// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `lcg_value`'s generator: L'Ecuyer's combined linear congruential generator, seeded once from
//! the operating system.

use super::{Failure, secure};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lcg {
    s1: i32,
    s2: i32,
}

impl Lcg {
    /// Seeded from the operating system.
    pub fn new() -> Result<Lcg, Failure> {
        let r = secure::os_u64()?;
        let s1 = (r as u32 % 2_147_483_562) as i32 + 1;
        let s2 = ((r >> 32) as u32 % 2_147_483_398) as i32 + 1;
        Ok(Lcg { s1, s2 })
    }

    /// `lcg_value()`.
    pub fn value(&mut self) -> f64 {
        let k = self.s1 / 53_668;
        self.s1 = 40_014 * (self.s1 - k * 53_668) - k * 12_211;
        if self.s1 < 0 {
            self.s1 += 2_147_483_563;
        }
        let k = self.s2 / 52_774;
        self.s2 = 40_692 * (self.s2 - k * 52_774) - k * 3_791;
        if self.s2 < 0 {
            self.s2 += 2_147_483_399;
        }
        let mut z = self.s1 - self.s2;
        if z < 1 {
            z += 2_147_483_562;
        }
        f64::from(z) * 4.656613e-10
    }
}
