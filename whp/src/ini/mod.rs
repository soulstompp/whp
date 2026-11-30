// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's settings as PHP takes them at startup: its php.ini files read as PHP reads them, found
//! and applied in PHP's order, and the base's settings with the values PHP keeps of them.
//!
//! A host gives [`start`] its flags (`-c`, `-n`, `-d`), its environment and its way of running,
//! and the files through [`Files`]; [`Startup`] holds the file read, the files scanned, what each
//! name was given ([`Config`], as `get_cfg_var` reads it), each base setting's value, and the
//! lines PHP writes to stderr while reading. Whatever whp does not read as PHP does is refused
//! by name before anything runs. [`Process`] holds the settings every request of the process
//! reads, once each setting whp does not honour yet ([`Kind`]) is checked against PHP's default.

mod kinds;
mod order;
mod process;
mod read;
mod table;

#[cfg(test)]
mod census;

pub use kinds::Kind;
pub use order::{Files, Host, Startup, Way, start};
pub use process::Process;
pub use read::{Cfg, Config, Key};
pub use table::{Access, Reading, Setting, quantity, setting, settings};

pub(crate) use kinds::{E_ALL, E_ERROR, assert_deprecated, leading_int, on, refused};
pub(crate) use process::{SetAnswer, of_extension, others_extension, others_setting, set_answer};
pub(crate) use table::index_of;

impl Setting {
    /// How whp stands to the setting: honoured, unread, or refused away from PHP's default.
    pub fn kind(&self) -> Kind {
        kinds::kind_of(self.name())
    }
}
