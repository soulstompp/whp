// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! A PDO page run in this process as `whp-pdo-host run` runs it, with whp's holder audit on: its
//! settings what the command line's would be, its working directory the page's, every plugin's
//! wait answered on one runtime, so the pools a page makes outlive it as a process's do.

use std::ffi::OsStr;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use whp::ini::{Files, Process, Way};
use whp::plugin::Host;
use whp::{CommandLine, Options, Page, Refusal, Request, Step, Store, Wait};

/// What a page gave: its stdout, its stderr, and its status (3 where whp refused it).
pub struct Ran {
    pub stdout: Vec<u8>,
    pub stderr: String,
    pub status: u8,
}

/// The page a request runs, and no other: no PDO page includes one.
struct Entry(&'static Page, Vec<u8>);

impl Store for Entry {
    fn kept(&self, path: &[u8], _: &[u8], _: &[u8]) -> Option<&'static Page> {
        (path == self.1.as_slice()).then_some(self.0)
    }
    fn load(&self, path: &[u8], _: &[u8], _: &[u8]) -> Result<&'static Page, Refusal> {
        self.kept(path, b"", b"")
            .ok_or_else(|| Refusal::at("an include, which no PDO page makes", 0))
    }
}

/// The machine's files, as the settings read them.
struct Disk;

impl Files for Disk {
    fn read(&self, path: &[u8]) -> Option<Vec<u8>> {
        let path = Path::new(OsStr::from_bytes(path));
        path.is_file().then(|| std::fs::read(path).ok()).flatten()
    }
    fn is_dir(&self, path: &[u8]) -> bool {
        Path::new(OsStr::from_bytes(path)).is_dir()
    }
    fn files_in(&self, dir: &[u8]) -> Vec<Vec<u8>> {
        let Ok(entries) = std::fs::read_dir(OsStr::from_bytes(dir)) else {
            return Vec::new();
        };
        entries
            .filter_map(Result::ok)
            .filter(|e| e.path().is_file())
            .map(|e| e.file_name().into_vec())
            .collect()
    }
    fn real(&self, path: &[u8]) -> Option<Vec<u8>> {
        std::fs::canonicalize(OsStr::from_bytes(path))
            .ok()
            .map(|p| p.into_os_string().into_vec())
    }
}

/// The host whp-pdo-host is, its command line's settings for `dir`, and the runtime its plugins'
/// waits are answered on.
pub struct Audited {
    host: &'static Host,
    settings: &'static Process,
    runtime: tokio::runtime::Runtime,
    dir: Vec<u8>,
}

impl Audited {
    pub fn new(dir: &Path) -> Audited {
        let dir = dir.canonicalize().unwrap().into_os_string().into_vec();
        let env = |name: &[u8]| std::env::var_os(OsStr::from_bytes(name)).map(OsStringExt::into_vec);
        let given = whp::ini::Host {
            way: Way::Run,
            cwd: &dir,
            c: None,
            n: false,
            d: &[],
            env: &env,
        };
        let started = whp::ini::start(&given, &Disk).unwrap();
        let settings = Box::leak(Box::new(Process::new(started, Way::Run).unwrap()));
        let host = Box::leak(Box::new(whp_pdo::compiled_in(Host::new())));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        Audited {
            host,
            settings,
            runtime,
            dir,
        }
    }

    /// Runs `name`, a page of the directory, as `source`, every holder audited after each of its
    /// instructions; the audit's panic, where a count differs from the holders found.
    pub fn run(&self, name: &str, source: &[u8]) -> Result<Ran, String> {
        let quiet = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let ran = catch_unwind(AssertUnwindSafe(|| self.audited(name, source)));
        std::panic::set_hook(quiet);
        ran.map_err(|e| {
            e.downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default()
        })
    }

    fn audited(&self, name: &str, source: &[u8]) -> Ran {
        // A connection the request lets go of goes back to its pool on the runtime.
        let _on = self.runtime.enter();
        let mut real = self.dir.clone();
        real.push(b'/');
        real.extend_from_slice(name.as_bytes());
        let page: &'static Page = Box::leak(Box::new(
            match self
                .host
                .compile_page_with(&real, source, Options::of(self.settings))
            {
                Ok(p) => p,
                Err(r) => {
                    return Ran {
                        stdout: Vec::new(),
                        stderr: format!("{r}\n"),
                        status: 3,
                    };
                }
            },
        ));
        let store = Entry(page, name.as_bytes().to_vec());
        let mut request = Request::new(&store, page);
        request.plugins(self.host);
        request.settings(self.settings);
        request.command_line(CommandLine {
            path: name.as_bytes().to_vec(),
            args: Vec::new(),
            env: std::env::vars_os()
                .map(|(k, v)| (k.into_vec(), v.into_vec()))
                .collect(),
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default(),
        });
        request.in_dir(&self.dir);
        request.audit_counts();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let status = loop {
            let step = request.resume(&mut stdout);
            stderr.extend(request.stderr());
            match step {
                Ok(Step::Done(outcome)) => break outcome.status,
                Ok(Step::Wait(Wait::Later(later))) => {
                    request.answered(self.runtime.block_on(later));
                }
                Ok(Step::Wait(Wait::Sleep(d))) => std::thread::sleep(d),
                Ok(Step::Wait(Wait::Append { .. })) => panic!("no PDO page logs to a file"),
                Ok(Step::Wait(Wait::Page { path, .. })) => {
                    match store.load(&path, b"", b"") {
                        Ok(p) => request.loaded(p),
                        Err(r) => {
                            stderr.extend(format!("{}\n", request.failed(r)).bytes());
                            break 3;
                        }
                    }
                }
                Err(r) => {
                    stderr.extend(format!("{r}\n").bytes());
                    break 3;
                }
            }
        };
        Ran {
            stdout,
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
            status,
        }
    }
}
