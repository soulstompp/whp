// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Pages read from the filesystem, compiled once, and kept for the life of the process, each with
//! the time its file was last modified when it was read.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use whp::ini::Process;
use whp::plugin::Host;
use whp::{Options, Page, Refusal, Store};

/// A page as a request names it: its path as written, the directory of the page naming it, the
/// request's working directory, the `include_path` it is looked for along, and whether it is
/// included, and so held to `open_basedir`.
type Named = (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, bool);

/// The `include_path` of a page named as the process's own entry is: the working directory,
/// then beside the page naming it.
const PLAIN: &[u8] = b".";

/// Every page a request names, kept by the path it was named by, the directory it was named from,
/// the working directory it was named in and the `include_path` it was looked for along, so a
/// later request finds it without touching the filesystem. Its root is the directory `whp serve`
/// serves, or the working directory of `whp run`. It compiles each page under the process's
/// settings.
pub struct FileStore {
    root: PathBuf,
    /// The host whose plugins' classes the pages it compiles may extend.
    plugins: &'static Host,
    /// What the process's settings change in how a page compiles.
    options: Options,
    /// The process's `open_basedir`: the directories a page it includes must lie in, where it
    /// names any.
    open_basedir: Option<Vec<u8>>,
    kept: Mutex<HashMap<Named, &'static Page>>,
    by_path: Mutex<HashMap<PathBuf, &'static Page>>,
    reads: AtomicU64,
    bytes: AtomicU64,
}

impl FileStore {
    pub fn new(root: PathBuf, plugins: &'static Host, settings: &'static Process) -> Self {
        FileStore {
            root,
            plugins,
            options: Options::of(settings),
            open_basedir: settings
                .get(b"open_basedir")
                .filter(|d| !d.is_empty())
                .map(<[u8]>::to_vec),
            kept: Mutex::default(),
            by_path: Mutex::default(),
            reads: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
        }
    }

    /// How many files the store has read, and their bytes.
    #[cfg(feature = "round")]
    pub fn reads(&self) -> (u64, u64) {
        (
            self.reads.load(Ordering::Relaxed),
            self.bytes.load(Ordering::Relaxed),
        )
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Where PHP looks for a page: an absolute path as it is; `./` and `../` from the working
    /// directory; any other relative path in each directory of `include_path` in turn (a relative
    /// one from the working directory), then beside the page that names it, then in the working
    /// directory. The first that exists is the page.
    fn resolve(path: &[u8], from_dir: &[u8], cwd: &[u8], include_path: &[u8]) -> PathBuf {
        let p = Path::new(OsStr::from_bytes(path));
        let cwd = Path::new(OsStr::from_bytes(cwd));
        if p.is_absolute() {
            return p.to_path_buf();
        }
        if path.starts_with(b"./") || path.starts_with(b"../") {
            return cwd.join(p);
        }
        let along = include_path
            .split(|&b| b == b':')
            .filter(|d| !d.is_empty())
            .map(|d| cwd.join(Path::new(OsStr::from_bytes(d))).join(p));
        let beside = Path::new(OsStr::from_bytes(from_dir)).join(p);
        along
            .chain([beside])
            .find(|c| c.exists())
            .unwrap_or_else(|| cwd.join(p))
    }

    fn named(path: &[u8], from: &[u8], cwd: &[u8], include_path: &[u8], included: bool) -> Named {
        let (p, f, c, i) = (
            path.to_vec(),
            from.to_vec(),
            cwd.to_vec(),
            include_path.to_vec(),
        );
        (p, f, c, i, included)
    }

    /// Whether `real` lies in one of the directories `open_basedir` names, each a relative one
    /// from the working directory.
    fn within(open_basedir: &[u8], real: &Path, cwd: &[u8]) -> bool {
        let cwd = Path::new(OsStr::from_bytes(cwd));
        open_basedir
            .split(|&b| b == b':')
            .filter(|d| !d.is_empty())
            .filter_map(|d| {
                cwd.join(Path::new(OsStr::from_bytes(d)))
                    .canonicalize()
                    .ok()
            })
            .any(|base| real.starts_with(base))
    }

    /// The page `path` names, found along `include_path`, read, compiled and kept; where
    /// `basedir`, one outside the process's `open_basedir` refused, as PHP warns about it.
    fn found(
        &self,
        path: &[u8],
        from_dir: &[u8],
        cwd: &[u8],
        include_path: &[u8],
        basedir: bool,
    ) -> Result<&'static Page, Refusal> {
        let named = Self::named(path, from_dir, cwd, include_path, basedir);
        if let Some(page) = self.kept.lock().expect("the store").get(&named) {
            return Ok(page);
        }
        let unreadable = |e: std::io::Error| {
            Refusal::at(
                format!(
                    "a page that cannot be read, {}: {e}",
                    String::from_utf8_lossy(path)
                ),
                0,
            )
        };
        let real = Self::resolve(path, from_dir, cwd, include_path)
            .canonicalize()
            .map_err(unreadable)?;
        if basedir
            && let Some(dirs) = &self.open_basedir
            && !Self::within(dirs, &real, cwd)
        {
            return Err(Refusal::at(
                format!(
                    "an include of {}, outside open_basedir, which PHP warns about",
                    real.display()
                ),
                0,
            ));
        }
        let page = {
            let mut by_path = self.by_path.lock().expect("the store");
            match by_path.get(&real) {
                Some(page) => *page,
                None => {
                    let source = std::fs::read(&real).map_err(unreadable)?;
                    let modified = std::fs::metadata(&real)
                        .and_then(|m| m.modified())
                        .map_err(unreadable)?;
                    self.reads.fetch_add(1, Ordering::Relaxed);
                    self.bytes.fetch_add(source.len() as u64, Ordering::Relaxed);
                    let compiled = self.plugins.compile_page_with(
                        real.as_os_str().as_bytes(),
                        &source,
                        self.options,
                    )?;
                    let page: &'static Page = Box::leak(Box::new(compiled.modified_at(modified)));
                    by_path.insert(real, page);
                    page
                }
            }
        };
        self.kept.lock().expect("the store").insert(named, page);
        Ok(page)
    }
}

impl Store for FileStore {
    fn kept(&self, path: &[u8], from_dir: &[u8], cwd: &[u8]) -> Option<&'static Page> {
        let named = Self::named(path, from_dir, cwd, PLAIN, false);
        self.kept.lock().expect("the store").get(&named).copied()
    }

    fn load(&self, path: &[u8], from_dir: &[u8], cwd: &[u8]) -> Result<&'static Page, Refusal> {
        self.found(path, from_dir, cwd, PLAIN, false)
    }

    fn kept_on(
        &self,
        path: &[u8],
        from_dir: &[u8],
        cwd: &[u8],
        include_path: &[u8],
    ) -> Option<&'static Page> {
        let named = Self::named(path, from_dir, cwd, include_path, true);
        self.kept.lock().expect("the store").get(&named).copied()
    }

    fn load_on(
        &self,
        path: &[u8],
        from_dir: &[u8],
        cwd: &[u8],
        include_path: &[u8],
    ) -> Result<&'static Page, Refusal> {
        self.found(path, from_dir, cwd, include_path, true)
    }
}
