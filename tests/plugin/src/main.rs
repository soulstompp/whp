// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `whp-test-host`: the `whp` command with the test plugin's two extensions compiled in, as a
//! plugin's user builds their own.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    whp_tokio::main(
        whp::plugin::Host::new()
            .with(whp_test_plugin::Test)
            .with(whp_test_plugin::More),
    )
}
