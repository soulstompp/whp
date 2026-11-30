// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! whp, the warren home page: PHP 8's templates, run as requests.
//!
//! A request comes in, a page runs top to bottom, the page goes out, and everything the request
//! made is thrown away. Each page gives PHP's own bytes, or is refused with a [`Refusal`] that
//! names what whp met and the line it met it on; whp never runs a page differently.
//!
//! A request is an iterator over its waits. In PHP a request runs to its end inside the engine,
//! which blocks at every sleep and every page it loads. Here a page is compiled once
//! ([`compile_page`]) and kept by its host's [`Store`], and a [`Request`] runs it, writing the
//! page to a sink the host gives it, until it must wait: `sleep()`, `usleep()`, a page its
//! store has not kept, or a line for a log file. It hands the wait back as a [`Step`], the host does it with whatever Rust
//! library suits it, and resumes the request. whp does no I/O of its own: the store, the timer,
//! the loader and the runtime are the host's. [`run()`] drives one request to its end on the
//! calling thread.
//!
//! ```
//! use whp::{Page, Refusal, Request, Step, Store, Wait, compile_page};
//!
//! /// A store holding one page, kept from the start.
//! struct One(&'static Page);
//!
//! impl Store for One {
//!     fn kept(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Option<&'static Page> {
//!         Some(self.0)
//!     }
//!     fn load(&self, _path: &[u8], _from_dir: &[u8], _cwd: &[u8]) -> Result<&'static Page, Refusal> {
//!         Ok(self.0)
//!     }
//! }
//!
//! let source = b"<p><?= 'Hello, ' . 'world' ?></p>\n";
//! let page: &'static Page = Box::leak(Box::new(compile_page(b"/hello.php", source).unwrap()));
//! let store = One(page);
//! let mut out = Vec::new();
//! let mut request = Request::new(&store, page);
//! loop {
//!     match request.resume(&mut out).unwrap() {
//!         Step::Done(_) => break,
//!         Step::Wait(Wait::Sleep(time)) => std::thread::sleep(time),
//!         Step::Wait(Wait::Page { path, from_dir, cwd, include_path }) => {
//!             let loaded = store.load_on(&path, &from_dir, &cwd, &include_path);
//!             let loaded = loaded.map_err(|r| request.failed(r));
//!             request.loaded(loaded.unwrap());
//!         }
//!         // A plugin's wait: a host with a runtime polls it and hands back its answer.
//!         Step::Wait(Wait::Later(later)) => panic!("{} waits on a runtime", later.function()),
//!         // A line for a log file: a host appends it and says how that went.
//!         Step::Wait(Wait::Append { .. }) => request.appended(Ok(())),
//!     }
//! }
//! assert_eq!(out, b"<p>Hello, world</p>\n");
//! ```
//!
//! Plugins are Rust crates compiled into a host with whp, through [`plugin`], the one part of
//! whp a plugin uses: their functions and classes a page calls as it calls PHP's own.
//!
//! The `whp-tokio` crate is the host on the tokio stack, the `whp` command: `whp run` runs a page
//! from the command line, and `whp serve` serves a directory's pages over HTTP. Its library
//! builds the same command with plugins compiled in.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod assertion;
mod base;
mod block;
mod builtins;
mod compile;
mod extensions;
mod family;
mod hash;
mod http;
pub mod ini;
mod interfaces;
mod json;
pub mod lex;
mod math;
mod names;
mod number;
mod opcache;
mod parse;
mod password;
mod pcre;
pub mod plugin;
mod print;
// PHP's random engines: the functions draw from Mt19937 and the operating system's, the base's
// classes from every engine.
mod random;
mod run;
mod said;
mod stops;
mod store;
mod strings;
mod text;
mod throwables;
mod tree;
mod types;
mod value;

pub use compile::{Options, Page, compile_page, compile_page_with};
pub use http::{
    BodyForm, Form, HttpRequest, Limits, POST_MAX_SIZE, Upload, body_form, body_form_in, read_form,
    read_form_in,
};
pub use run::{CommandLine, Outcome, Request, Step, Wait, run};
pub use store::Store;

#[cfg(feature = "count")]
pub use block::{
    EndedCells, HeldBytes, live_block_bytes, live_cells, live_objects, take_ended_cells,
};

use std::fmt;

/// A page whp will not run, or will not run further: what it met, and where. whp refuses
/// rather than give a page PHP would not give.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// What whp met, in plain words: the construct, the value or the limit.
    pub what: String,
    /// The page it was met in, as its path.
    pub file: String,
    /// The line it was met on.
    pub line: u32,
    /// Where PHP throws there: the throwable it throws, which the machine throws in the refusal's
    /// place wherever it can.
    pub(crate) thrown: Option<Box<Throw>>,
    /// Where PHP stops there with a fatal error: the error, which the machine prints in the
    /// refusal's place wherever it can.
    pub(crate) fatal: Option<Box<Fatal>>,
}

/// A fatal error PHP raises: its message, as PHP writes it after `Fatal error: `, and, once the
/// machine has placed it where the error was met, the page and the line PHP names and the trace
/// of the calls in progress PHP writes under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fatal {
    pub message: Vec<u8>,
    pub at: Option<(Vec<u8>, u32, Vec<u8>)>,
    /// Whether the trace shows every call in progress: PHP's for running out of memory shows the
    /// built-in call it ran out in, and `{main}`.
    pub calls: bool,
    /// Whether PHP's server throws away what its output buffer holds before printing it, as it
    /// does for running out of memory.
    pub discards: bool,
    /// Where PHP raises it as it reads or compiles a page rather than as the page runs: how it
    /// prints it.
    pub compiled: Option<Compiled>,
    /// Whether the page raised it, at `E_USER_ERROR`: reported at that level, and its trace
    /// shown in the HTML form too, where PHP's own fatal errors show none.
    pub user: bool,
    /// Whether PHP raised it as it compiled a page the request was beginning, past reading its
    /// grammar: every message raised after it, to the request's end, is said as PHP then says it.
    pub compiling: bool,
}

/// How PHP prints an error it raises as it reads or compiles a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Compiled {
    /// `Fatal error`, with the trace of the calls in progress.
    Traced,
    /// `Fatal error` at `E_ERROR`, with the trace of the calls in progress: what PHP raises as
    /// it links a class that leaves abstract methods unimplemented.
    Linked,
    /// `Fatal error`, with no trace: what PHP rejects as it reads the page's grammar.
    Untraced,
    /// `Parse error`, with no trace.
    Parse,
}

impl Compiled {
    /// The error's level, as `error_reporting` and `error_get_last` read it.
    pub(crate) fn level(self) -> i64 {
        match self {
            Compiled::Parse => 4,
            Compiled::Linked => 1,
            _ => 64,
        }
    }

    /// What PHP prints before its message.
    pub(crate) fn kind(self) -> &'static [u8] {
        match self {
            Compiled::Parse => b"Parse error",
            _ => b"Fatal error",
        }
    }
}

/// A throwable PHP's own code throws: its class, by its name, its message and its code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Throw {
    pub class: &'static [u8],
    pub message: Vec<u8>,
    pub code: i64,
}

impl Refusal {
    /// A refusal of `what`, met on `line` of a page not yet named.
    pub fn at(what: impl Into<String>, line: u32) -> Self {
        Refusal {
            what: what.into(),
            file: String::new(),
            line,
            thrown: None,
            fatal: None,
        }
    }

    /// The fatal error PHP raises on `line`, with `message`. Where whp cannot print it, it
    /// refuses it by its message.
    pub(crate) fn fatal(message: impl Into<Vec<u8>>, line: u32) -> Self {
        let message = message.into();
        Refusal {
            what: format!(
                "the fatal error PHP raises there: {}",
                String::from_utf8_lossy(&message)
            ),
            file: String::new(),
            line,
            thrown: None,
            fatal: Some(Box::new(Fatal {
                message,
                at: None,
                calls: true,
                discards: false,
                compiled: None,
                user: false,
                compiling: false,
            })),
        }
    }

    /// The error PHP raises on `line` as it reads or compiles a page, with `message`, printed as
    /// `how` says: the page gives it before anything of it runs.
    pub(crate) fn compiled(how: Compiled, message: impl Into<Vec<u8>>, line: u32) -> Self {
        let mut r = Refusal::fatal(message, line);
        r.what = format!(
            "the {} PHP raises as it compiles the page: {}",
            String::from_utf8_lossy(how.kind()).to_lowercase(),
            r.fatal
                .as_ref()
                .map_or(String::new(), |f| String::from_utf8_lossy(&f.message)
                    .into_owned())
        );
        if let Some(f) = r.fatal.as_mut() {
            f.compiled = Some(how);
        }
        r
    }

    /// How PHP prints it, where it is an error PHP raises as it reads or compiles a page.
    pub(crate) fn compiled_how(&self) -> Option<Compiled> {
        self.fatal.as_ref().and_then(|f| f.compiled)
    }

    /// What PHP throws on `line`: an object of the throwable class `class` names, with
    /// `message`. Where whp cannot throw it, it refuses it by its class and message.
    pub(crate) fn throws(class: &'static [u8], message: impl Into<Vec<u8>>, line: u32) -> Self {
        let message = message.into();
        Refusal {
            what: format!(
                "the throwable PHP throws there, {}: {}",
                String::from_utf8_lossy(class),
                String::from_utf8_lossy(&message)
            ),
            file: String::new(),
            line,
            thrown: Some(Box::new(Throw {
                class,
                message,
                code: 0,
            })),
            fatal: None,
        }
    }

    /// The throwable with `code` as its code.
    pub(crate) fn with_code(mut self, code: i64) -> Self {
        if let Some(t) = self.thrown.as_mut() {
            t.code = code;
        }
        self
    }

    /// Names the page the refusal was met in, unless it already names one.
    pub fn in_file(self, path: &[u8]) -> Self {
        if self.file.is_empty() {
            Refusal {
                file: String::from_utf8_lossy(path).into_owned(),
                ..self
            }
        } else {
            self
        }
    }

    /// The refusal alone, met where whp does not throw what PHP throws.
    pub(crate) fn unthrown(self) -> Self {
        Refusal {
            thrown: None,
            fatal: None,
            ..self
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "whp refuses {}, at {}:{}",
            self.what, self.file, self.line
        )
    }
}

impl std::error::Error for Refusal {}
