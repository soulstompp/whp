// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The request's own Mt19937, which `mt_srand`, `srand`, `mt_rand`, `rand`, `shuffle`,
//! `str_shuffle` and `array_rand` share.

use super::{Failure, Mt19937, Randomizer, Refused, check_mode};

/// `mt_getrandmax()` and `getrandmax()`.
pub const RAND_MAX: i64 = 2_147_483_647;

#[derive(Clone, Debug, Default)]
pub struct Global {
    mt: Option<Mt19937>,
}

impl Global {
    /// `mt_srand($seed, $mode)` and `srand`: a seed of `None` is drawn from the operating system;
    /// a mode `check_mode` refuses leaves the engine as it was.
    pub fn seed(&mut self, seed: Option<i64>, mode: i64) -> Result<Result<(), Refused>, Failure> {
        if let Err(r) = check_mode(mode) {
            return Ok(Err(r));
        }
        self.mt = Some(match seed {
            Some(s) => Mt19937::new(s),
            None => Mt19937::random()?,
        });
        Ok(Ok(()))
    }

    /// The engine, seeded from the operating system if nothing has seeded it yet.
    pub fn engine(&mut self) -> Result<&mut Mt19937, Failure> {
        if self.mt.is_none() {
            self.mt = Some(Mt19937::random()?);
        }
        Ok(self.mt.as_mut().unwrap())
    }

    fn randomizer(&mut self) -> Result<Randomizer<'_>, Failure> {
        Ok(Randomizer {
            engine: self.engine()?,
        })
    }

    /// `mt_rand()` and `rand()`.
    pub fn mt_rand(&mut self) -> Result<i64, Failure> {
        Ok(i64::from(self.engine()?.next_u32() >> 1))
    }

    /// `mt_rand($min, $max)`, once `$min <= $max`.
    pub fn mt_rand_range(&mut self, min: i64, max: i64) -> Result<i64, Failure> {
        self.randomizer()?.get_int(min, max)
    }

    /// `rand($min, $max)`, either way round.
    pub fn rand_range(&mut self, min: i64, max: i64) -> Result<i64, Failure> {
        if max < min {
            self.mt_rand_range(max, min)
        } else {
            self.mt_rand_range(min, max)
        }
    }

    /// The order `shuffle` and `str_shuffle` put `items` in.
    pub fn shuffle<T>(&mut self, items: &mut [T]) -> Result<(), Failure> {
        self.randomizer()?.shuffle(items)
    }

    /// The elements `array_rand` takes, as `Randomizer::pick_keys` gives them.
    pub fn pick_keys(&mut self, slots: &[bool], num: usize) -> Result<Vec<usize>, Failure> {
        self.randomizer()?.pick_keys(slots, num)
    }
}
