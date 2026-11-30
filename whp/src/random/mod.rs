// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's random engines, and the ways PHP draws from them: `Random\Randomizer`'s methods, and
//! `mt_rand`, `rand`, `shuffle`, `str_shuffle` and `array_rand` on the request's own Mt19937. A
//! seeded engine gives PHP's own sequence.

mod draw;
mod global;
mod lcg;
mod mt19937;
mod pcg;
mod secure;
mod xoshiro;

#[cfg(test)]
mod census;

pub use draw::{Ask, Boundary, Drawn, FloatRefusal, Pending, Randomizer};
pub use global::{Global, RAND_MAX};
pub use lcg::Lcg;
pub use mt19937::{LEGACY, Mt19937, Refused, check_mode};
pub use pcg::PcgOneseq128XslRr64;
pub use secure::Secure;
pub use xoshiro::Xoshiro256StarStar;

/// One output of an engine: its bytes, as a little-endian number, and how many there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Output {
    pub value: u64,
    pub size: u8,
}

impl Output {
    /// `generate()`'s string.
    pub fn bytes(self) -> Vec<u8> {
        self.value.to_le_bytes()[..usize::from(self.size)].to_vec()
    }
}

/// Why an engine gave no output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The operating system gave no randomness: PHP's `Random\RandomException`.
    Os,
    /// A user engine gave an empty string: PHP's `Random\BrokenRandomEngineError`.
    Empty,
    /// A draw was rejected more times in a row than PHP allows: `Random\BrokenRandomEngineError` too.
    Rejected,
}

/// What every engine does: give its next output.
pub trait Engine {
    fn generate(&mut self) -> Result<Output, Failure>;
}

/// A state word as `__serialize` writes it: its bytes, low first, in lowercase hex.
fn hex_word(w: u64, size: usize) -> String {
    w.to_le_bytes()[..size]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A state word read back from `hex_word`'s form, its hex in either case, or `None` where it is not
/// that form.
fn unhex_word(text: &[u8], size: usize) -> Option<u64> {
    if text.len() != size * 2 || !text.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let mut bytes = [0u8; 8];
    for (i, b) in bytes.iter_mut().take(size).enumerate() {
        let pair = std::str::from_utf8(&text[i * 2..i * 2 + 2]).ok()?;
        *b = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(u64::from_le_bytes(bytes))
}

/// A user engine's `generate()` string as an output: its first eight bytes, or `Empty` where it
/// is empty.
pub fn user_output(bytes: &[u8]) -> Result<Output, Failure> {
    if bytes.is_empty() {
        return Err(Failure::Empty);
    }
    let size = bytes.len().min(8);
    let mut b = [0u8; 8];
    b[..size].copy_from_slice(&bytes[..size]);
    Ok(Output {
        value: u64::from_le_bytes(b),
        size: size as u8,
    })
}
