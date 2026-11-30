// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `whp-pdo-host`: the `whp` command with PDO and its drivers compiled in, as a plugin's user
//! builds their own.

#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    whp_tokio::main(whp_pdo::compiled_in(whp::plugin::Host::new()))
}
