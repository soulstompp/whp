// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The base: PHP's own classes whose objects hold state of whp's own, written on the plugin
//! interface as one extension of whp's own, compiled into every host and into every request given
//! none. It may declare what a plugin may not: PHP's own class names, the magic methods
//! `__debugInfo`, `__serialize`, `__unserialize` and `__clone`, state that `clone` copies, and a
//! private constructor. No page learns of it as an extension: its classes are those of PHP's own
//! extensions that declare them (`hash`, `random`).

mod random;

pub(crate) use random::{Mt, Pcg, Randomizer, Secure, Xoshiro};

use crate::builtins::HashState;

crate::extension! {
    /// PHP's own classes that hold state of whp's own.
    pub(crate) struct Base;
    name: "base",
    version: env!("CARGO_PKG_VERSION"),
    requires: [],
    settings: [],
    constants: [],
    functions: [],
    classes: [HashState, Mt, Pcg, Xoshiro, Secure, Randomizer],
}
