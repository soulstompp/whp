// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The `whp` command as a library: [`main`] is the command, with the plugins a host compiles in.
//! The `whp` binary this crate ships passes none; a host with plugins is a binary of its own,
//! of a few lines, so no plugin's dependency enters whp or whp-tokio:
//!
//! ```no_run
//! fn main() -> std::process::ExitCode {
//!     whp_tokio::main(whp::plugin::Host::new())
//! }
//! ```
//!
//! `whp run <page> [<arg>...]`: runs a page as one request on the tokio stack and writes it to
//! stdout. Everything after the page is the page's, as PHP's command line has it: `$argv` holds
//! the page's path and each argument as written, `--` and options among them, and the request is
//! filled with whp's environment as the process received it.
//!
//! `whp serve <dir> [--addr <addr>]`: serves the pages under `<dir>` over HTTP/1.1, each HTTP
//! request one request, until the process is stopped.
//!
//! `whp run -m` prints the extensions loaded, the plugins compiled in among them, as `php -m`
//! does.
//!
//! Both take PHP's settings as PHP's command line takes them, among whp's own flags before the
//! page or the directory: `-c <file or directory>`, `-n` and `-d name[=value]`, with `PHPRC` and
//! `PHP_INI_SCAN_DIR` read as PHP reads them, and no php.ini of whp's own. A directory gives
//! `php-cli.ini` to `run` and `php-cli-server.ini` to `serve`, then `php.ini`. What whp does not
//! read as PHP does, or does not honour yet away from PHP's default, is refused by name before
//! anything runs, with whp's refusal status; nothing is loaded at run time, so `extension=` and
//! `zend_extension=` among them.
//!
//! `whp run` exits with the page's status when the page went out whole (0, or what its `exit`
//! gave), 3 when whp refused it (the refusal, its page and its line, on stderr), and 2 when it
//! could not start: a wrong argument, or a directory it cannot serve.
//!
//! Built with the `round` feature, `run` also takes, before the page, `--repeat N`, N requests one
//! after another, each filled with its own time;
//! `--concurrent N`, one request and then N at once, each of which must give the same bytes; and
//! `serve` and `run` take `--workers W`, the stack's worker threads, and `--round <file>`, one
//! JSON line a request saying what the stack and the request did.

#![forbid(unsafe_code)]

mod host;
mod serve;
mod store;

#[cfg(feature = "round")]
mod round;

use std::ffi::OsString;
use std::net::SocketAddr;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::process::ExitCode;

use store::FileStore;
use whp::plugin::Host;

const REFUSED: u8 = 3;

/// `whp run`'s arguments: the page, its own arguments, and the round's flags.
#[cfg_attr(not(feature = "round"), allow(dead_code))]
pub(crate) struct Args {
    /// The page's path as written.
    pub page: Vec<u8>,
    /// Every argument after the page: the page's own.
    pub page_args: Vec<Vec<u8>>,
    pub repeat: u64,
    pub concurrent: u64,
    pub workers: Option<usize>,
    pub round: Option<String>,
    pub ini: Ini,
}

pub(crate) struct ServeArgs {
    pub dir: PathBuf,
    pub addr: SocketAddr,
    pub workers: Option<usize>,
    pub round: Option<String>,
    pub ini: Ini,
}

/// The settings' flags, as PHP's command line takes them: `-c`'s file or directory, `-n`, and
/// each `-d` in order.
#[derive(Default)]
pub(crate) struct Ini {
    c: Option<Vec<u8>>,
    n: bool,
    d: Vec<Vec<u8>>,
}

enum Command {
    Run(Args),
    Serve(ServeArgs),
    /// `whp run -m`: the extensions loaded, as `php -m` prints them.
    Modules,
}

/// Takes `arg`, and the value after it, where it is `-n`, `-c` or `-d`, the value written after
/// the flag or as the next argument: whether it was one, or none where its value is missing.
fn ini_flag(ini: &mut Ini, arg: &[u8], it: &mut impl Iterator<Item = OsString>) -> Option<bool> {
    if arg == b"-n" {
        ini.n = true;
        return Some(true);
    }
    if arg.starts_with(b"--") {
        return Some(false);
    }
    let mut value = |rest: &[u8]| match rest {
        [] => it.next().map(OsStringExt::into_vec),
        rest => Some(rest.to_vec()),
    };
    if let Some(rest) = arg.strip_prefix(b"-c") {
        ini.c = Some(value(rest)?);
        return Some(true);
    }
    if let Some(rest) = arg.strip_prefix(b"-d") {
        ini.d.push(value(rest)?);
        return Some(true);
    }
    Some(false)
}

/// The files of the machine, as PHP reads its php.ini files.
struct Disk;

impl whp::ini::Files for Disk {
    fn read(&self, path: &[u8]) -> Option<Vec<u8>> {
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(path));
        if !path.is_file() {
            return None;
        }
        std::fs::read(path).ok()
    }

    fn is_dir(&self, path: &[u8]) -> bool {
        std::path::Path::new(std::ffi::OsStr::from_bytes(path)).is_dir()
    }

    fn files_in(&self, dir: &[u8]) -> Vec<Vec<u8>> {
        let Ok(entries) = std::fs::read_dir(std::ffi::OsStr::from_bytes(dir)) else {
            return Vec::new();
        };
        entries
            .filter_map(Result::ok)
            .filter(|e| e.path().is_file())
            .map(|e| e.file_name().into_vec())
            .collect()
    }

    fn real(&self, path: &[u8]) -> Option<Vec<u8>> {
        std::fs::canonicalize(std::ffi::OsStr::from_bytes(path))
            .ok()
            .map(|p| p.into_os_string().into_vec())
    }
}

/// The settings the flags, `PHPRC`, `PHP_INI_SCAN_DIR` and their files give a process running
/// pages `way` from `cwd`, PHP's messages while reading them written to stderr; or the refusal
/// of what whp does not read as PHP does, or does not honour yet, written there, and whp's
/// refusal status.
fn startup(
    ini: &Ini,
    way: whp::ini::Way,
    cwd: &[u8],
) -> Result<&'static whp::ini::Process, ExitCode> {
    let env = |name: &[u8]| {
        std::env::var_os(std::ffi::OsStr::from_bytes(name)).map(OsStringExt::into_vec)
    };
    let host = whp::ini::Host {
        way,
        cwd,
        c: ini.c.as_deref(),
        n: ini.n,
        d: &ini.d,
        env: &env,
    };
    let refused = |r: whp::Refusal| {
        eprintln!("{r}");
        ExitCode::from(REFUSED)
    };
    let started = whp::ini::start(&host, &Disk).map_err(refused)?;
    for line in &started.stderr {
        eprintln!("{line}");
    }
    let process = whp::ini::Process::new(started, way).map_err(refused)?;
    Ok(Box::leak(Box::new(process)))
}

fn usage() -> ExitCode {
    eprintln!("usage: whp run [-n] [-c <file or dir>] [-d name[=value]]... <page.php> [<arg>...]");
    eprintln!("       whp run -m");
    eprintln!(
        "       whp serve [-n] [-c <file or dir>] [-d name[=value]]... <dir> [--addr <addr>]"
    );
    #[cfg(feature = "round")]
    {
        eprintln!(
            "       whp run [--repeat N] [--concurrent N] [--workers W] [--round <file.jsonl>] \
             <page.php> [<arg>...]"
        );
        eprintln!("       whp serve <dir> [--addr <addr>] [--workers W] [--round <file.jsonl>]");
    }
    eprintln!("everything after the page is the page's own, as PHP's command line has it");
    eprintln!(
        "exits with the page's status when it went out whole, 3 when whp refused it, 2 when it \
         cannot start"
    );
    ExitCode::from(2)
}

/// The next argument, as text.
fn text(it: &mut impl Iterator<Item = OsString>) -> Option<String> {
    it.next()?.into_string().ok()
}

/// Takes `arg`, and the value after it, where it is one of `whp run`'s own flags: whether it was,
/// or none where its value is wrong.
#[cfg(feature = "round")]
fn run_flag(a: &mut Args, arg: &[u8], it: &mut impl Iterator<Item = OsString>) -> Option<bool> {
    match arg {
        b"--repeat" => a.repeat = text(it)?.parse().ok().filter(|&n| n > 0)?,
        b"--concurrent" => a.concurrent = text(it)?.parse().ok().filter(|&n| n > 0)?,
        b"--workers" => a.workers = Some(text(it)?.parse().ok().filter(|&n| n > 0)?),
        b"--round" => a.round = Some(text(it)?),
        _ => return Some(false),
    }
    Some(true)
}

/// Without the `round` feature, `whp run` has no flags of its own.
#[cfg(not(feature = "round"))]
fn run_flag(_: &mut Args, _: &[u8], _: &mut impl Iterator<Item = OsString>) -> Option<bool> {
    Some(false)
}

// The flags take a value from the same iterator, so the loops cannot be `for`s.
#[allow(clippy::while_let_on_iterator)]
fn args() -> Option<Command> {
    let mut it = std::env::args_os().skip(1);
    match text(&mut it).as_deref() {
        Some("run") => {
            let mut a = Args {
                page: Vec::new(),
                page_args: Vec::new(),
                repeat: 1,
                concurrent: 0,
                workers: None,
                round: None,
                ini: Ini::default(),
            };
            // whp's own flags come before the page; everything after it is the page's.
            let mut arg = it.next()?.into_vec();
            if arg == b"-m" {
                return it.next().is_none().then_some(Command::Modules);
            }
            loop {
                if ini_flag(&mut a.ini, &arg, &mut it)? {
                    arg = it.next()?.into_vec();
                    continue;
                }
                if !run_flag(&mut a, &arg, &mut it)? {
                    break;
                }
                arg = it.next()?.into_vec();
            }
            if arg.is_empty() || arg.starts_with(b"--") {
                return None;
            }
            a.page = arg;
            a.page_args = it.map(OsStringExt::into_vec).collect();
            Some(Command::Run(a))
        }
        Some("serve") => {
            let mut dir = None;
            let mut a = ServeArgs {
                dir: PathBuf::new(),
                addr: SocketAddr::from(([127, 0, 0, 1], 8080)),
                workers: None,
                round: None,
                ini: Ini::default(),
            };
            while let Some(arg) = it.next() {
                // The settings' flags come before the directory.
                if dir.is_none() && ini_flag(&mut a.ini, arg.as_encoded_bytes(), &mut it)? {
                    continue;
                }
                let arg = arg.into_string().ok()?;
                match arg.as_str() {
                    "--addr" => a.addr = text(&mut it)?.parse().ok()?,
                    #[cfg(feature = "round")]
                    "--workers" => {
                        a.workers = Some(text(&mut it)?.parse().ok().filter(|&n| n > 0)?);
                    }
                    #[cfg(feature = "round")]
                    "--round" => a.round = Some(text(&mut it)?),
                    _ if dir.is_none() && !arg.starts_with("--") => dir = Some(arg),
                    _ => return None,
                }
            }
            a.dir = PathBuf::from(dir?);
            Some(Command::Serve(a))
        }
        _ => None,
    }
}

/// The stack's runtime, with its timer and its IO driver: a page's waits on the network, a
/// plugin's connection to a server among them, are the same under `run` as under `serve`.
fn runtime(workers: Option<usize>) -> Result<tokio::runtime::Runtime, ExitCode> {
    let mut builder = tokio::runtime::Builder::new_multi_thread();
    builder.enable_time();
    builder.enable_io();
    if let Some(w) = workers {
        builder.worker_threads(w);
    }
    builder.build().map_err(|e| {
        eprintln!("whp: the tokio runtime did not start: {e}");
        ExitCode::from(2)
    })
}

/// The `whp` command, `whp run` or `whp serve` as the process's arguments ask, every request
/// with `plugins` compiled in: what a host's own binary calls from its `main`.
pub fn main(plugins: Host) -> ExitCode {
    let plugins: &'static Host = Box::leak(Box::new(plugins));
    match args() {
        Some(Command::Run(args)) => run(args, plugins),
        Some(Command::Serve(args)) => serve(args, plugins),
        Some(Command::Modules) => {
            print!("{}", plugins.modules());
            ExitCode::SUCCESS
        }
        None => usage(),
    }
}

/// The process's working directory.
fn cwd() -> Result<PathBuf, ExitCode> {
    std::env::current_dir().map_err(|e| {
        eprintln!("whp: no working directory: {e}");
        ExitCode::from(2)
    })
}

fn run(args: Args, plugins: &'static Host) -> ExitCode {
    let cwd = match cwd() {
        Ok(d) => d,
        Err(code) => return code,
    };
    let settings = match startup(&args.ini, whp::ini::Way::Run, cwd.as_os_str().as_bytes()) {
        Ok(s) => s,
        Err(code) => return code,
    };
    let store: &'static FileStore = Box::leak(Box::new(FileStore::new(cwd, plugins, settings)));
    let runtime = match runtime(args.workers) {
        Ok(r) => r,
        Err(code) => return code,
    };
    let env = std::env::vars_os()
        .map(|(k, v)| (k.into_vec(), v.into_vec()))
        .collect();
    let given: &'static host::Given = Box::leak(Box::new(host::Given {
        path: args.page.clone(),
        args: args.page_args.clone(),
        env,
        plugins,
        settings,
    }));
    let result = runtime.block_on(async move {
        #[cfg(feature = "round")]
        {
            round::drive(store, given, &args).await
        }
        #[cfg(not(feature = "round"))]
        {
            let _ = &args;
            tokio::spawn(async move {
                let mut out = std::io::BufWriter::new(std::io::stdout());
                host::page(store, given, &mut out)
                    .await
                    .map(|s| s.outcome.status)
                    .map_err(|r| r.refusal)
            })
            .await
            .map_err(|e| whp::Refusal::at(format!("the request's task: {e}"), 0))?
        }
    });
    match result {
        Ok(status) => ExitCode::from(status),
        Err(r) => {
            eprintln!("{r}");
            ExitCode::from(REFUSED)
        }
    }
}

fn serve(args: ServeArgs, plugins: &'static Host) -> ExitCode {
    let settings = match cwd()
        .and_then(|cwd| startup(&args.ini, whp::ini::Way::Serve, cwd.as_os_str().as_bytes()))
    {
        Ok(s) => s,
        Err(code) => return code,
    };
    let dir = match args.dir.canonicalize() {
        Ok(d) if d.is_dir() => d,
        Ok(d) => {
            eprintln!("whp: not a directory: {}", d.display());
            return ExitCode::from(2);
        }
        Err(e) => {
            eprintln!("whp: {}: {e}", args.dir.display());
            return ExitCode::from(2);
        }
    };
    let store: &'static FileStore = Box::leak(Box::new(FileStore::new(dir, plugins, settings)));
    #[cfg(feature = "round")]
    let log = match args.round.as_deref().map(round::Log::create).transpose() {
        Ok(log) => log,
        Err(e) => {
            eprintln!("whp: the round's file: {e}");
            return ExitCode::from(2);
        }
    };
    #[cfg(not(feature = "round"))]
    let _ = &args.round;
    let env: &'static [(Vec<u8>, Vec<u8>)] = Box::leak(
        std::env::vars_os()
            .map(|(k, v)| (k.into_vec(), v.into_vec()))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    let server = serve::Server {
        store,
        plugins,
        settings,
        addr: args.addr,
        env,
        #[cfg(feature = "round")]
        log,
    };
    let runtime = match runtime(args.workers) {
        Ok(r) => r,
        Err(code) => return code,
    };
    match runtime.block_on(serve::listen(server)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("whp: serving at {}: {e}", args.addr);
            ExitCode::from(2)
        }
    }
}
