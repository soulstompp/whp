// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The brick example's one piece of Rust beside its host: where its templates are.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

/// The templates of sql-composer's brick example: the directory `BRICK_SQLC_DIR` names, or else
/// `sql-composer/examples/brick/sqlc` in the nearest directory above this example that holds a
/// checkout of sql-composer.
pub fn templates() -> PathBuf {
    if let Some(dir) = std::env::var_os("BRICK_SQLC_DIR") {
        return PathBuf::from(dir);
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let under = Path::new("sql-composer/examples/brick/sqlc");
    here.ancestors()
        .map(|a| a.join(under))
        .find(|d| d.is_dir())
        .unwrap_or_else(|| here.join(under))
}
