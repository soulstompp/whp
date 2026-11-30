// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `Random\Engine\Secure`: the operating system's randomness, and the seeds of engines made
//! without one.

use super::{Engine, Failure, Output};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Secure;

/// Fills `bytes` from the operating system.
pub fn fill(bytes: &mut [u8]) -> Result<(), Failure> {
    getrandom::fill(bytes).map_err(|_| Failure::Os)
}

/// Eight bytes from the operating system, as a number.
pub fn os_u64() -> Result<u64, Failure> {
    let mut b = [0u8; 8];
    fill(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

impl Engine for Secure {
    fn generate(&mut self) -> Result<Output, Failure> {
        Ok(Output {
            value: os_u64()?,
            size: 8,
        })
    }
}
