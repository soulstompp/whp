// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `whp run <page> [<arg>...]`: runs a page as one request on the tokio stack and writes it to
//! stdout. Everything after the page is the page's, as PHP's command line has it: `$argv` holds
//! the page's path and each argument as written, `--` and options among them, and the request is
//! filled with whp's environment as the process received it.
//!
//! `whp serve <dir> [--addr <addr>]`: serves the pages under `<dir>` over HTTP/1.1, each HTTP
//! request one request, until the process is stopped.
//!
//! `whp run` exits with the page's status when the page went out whole (0, or what its `exit`
//! gave), 3 when whp refused it (the refusal, its page and its line, on stderr), and 2 when it
//! could not start: a wrong argument, or a directory it cannot serve.
//!
//! This binary compiles in no plugin; a host with plugins is a binary of its own over
//! [`whp_tokio::main`].

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    whp_tokio::main(whp::plugin::Host::new())
}
