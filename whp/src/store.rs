// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Where a request finds its pages. The host keeps them: a page is compiled the first time a
//! request asks for it, and every later request reads the kept page.

use crate::Refusal;
use crate::compile::Page;

/// `include_path` as PHP holds it with no setting given.
pub const INCLUDE_PATH: &[u8] = b".:/usr/local/lib/php";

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

    /// The compiled page at `path` as [`Store::kept`] gives it, for a request whose
    /// `include_path` holds `include_path`: PHP looks for a path that is neither absolute nor
    /// begins `./` or `../` in each of its directories in turn, then beside the page naming it,
    /// then in the working directory. A store that searches only the working directory and
    /// beside the page keeps nothing for any other `include_path`.
    fn kept_on(
        &self,
        path: &[u8],
        from_dir: &[u8],
        cwd: &[u8],
        include_path: &[u8],
    ) -> Option<&'static Page> {
        searched_alike(path, include_path)
            .then(|| self.kept(path, from_dir, cwd))
            .flatten()
    }

    /// Reads and compiles the page as [`Store::load`] does, for a request whose `include_path`
    /// holds `include_path`, found as [`Store::kept_on`] says. A store that searches only the
    /// working directory and beside the page refuses a search along any other `include_path`.
    fn load_on(
        &self,
        path: &[u8],
        from_dir: &[u8],
        cwd: &[u8],
        include_path: &[u8],
    ) -> Result<&'static Page, Refusal> {
        if !searched_alike(path, include_path) {
            return Err(Refusal::at(
                format!(
                    "an include of {} along the include_path {}, which this host's store does not \
                     search",
                    String::from_utf8_lossy(path),
                    String::from_utf8_lossy(include_path)
                ),
                0,
            ));
        }
        self.load(path, from_dir, cwd)
    }
}

/// Whether PHP finds `path` along `include_path` where a store that searches only the working
/// directory, then beside the page naming it, finds it: a path searched along no `include_path`,
/// or an `include_path` of the working directory alone or PHP's own.
pub fn searched_alike(path: &[u8], include_path: &[u8]) -> bool {
    !searched(path) || include_path == b"." || include_path == INCLUDE_PATH
}

/// Whether PHP searches for `path` along `include_path`: it is neither absolute nor begins `./`
/// or `../`.
pub fn searched(path: &[u8]) -> bool {
    !(path.starts_with(b"/") || path.starts_with(b"./") || path.starts_with(b"../"))
}
