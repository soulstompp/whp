// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `whp-brick`: the `whp` command with PDO, its drivers and `Whp\Sqlc\prepare()` compiled in, the
//! brick templates composed as it starts.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    let host = whp_pdo::compiled_in(whp::plugin::Host::new());
    match whp_pdo::sqlc::compiled_in(host, whp_brick::templates()) {
        Ok(host) => whp_tokio::main(host),
        Err(e) => {
            eprintln!("whp-brick: {e}");
            ExitCode::FAILURE
        }
    }
}
