// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a request finds its pages. The host keeps them: a page is compiled the first time a
//! request asks for it, and every later request reads the kept page.

use crate::Refusal;
use crate::compile::Page;

/// The pages a request may run, kept by the host.
///
/// A page is named by its path as written, the directory of the page naming it, and the
/// request's working directory: PHP looks for a relative path in the working directory first,
/// then beside the page that names it. A compiled page carries its real path, every symlink and
/// `..` resolved, which is the path PHP prints for it.
pub trait Store {
    /// The compiled page at `path`, as a page in `from_dir` names it in a request working in
    /// `cwd`, if the store has kept it. A kept page lives as long as the process.
    fn kept(&self, path: &[u8], from_dir: &[u8], cwd: &[u8]) -> Option<&'static Page>;

    /// Reads and compiles the page, and keeps it if the store keeps pages. It may wait on the
    /// disk, so a host calls it where a thread may wait: a request that needs a page not kept
    /// hands the host a wait for it, and the host hands the request the page this gives back.
    fn load(&self, path: &[u8], from_dir: &[u8], cwd: &[u8]) -> Result<&'static Page, Refusal>;
}
