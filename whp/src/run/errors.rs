// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What a page raises that is not thrown: a warning, a notice or a deprecation, raised through one
//! place. The error handler `set_error_handler` set takes it first, where its levels hold it;
//! otherwise, or where the handler gives back `false`, it is recorded for `error_get_last()`,
//! logged where `log_errors` says, and shown where `display_errors` says, in the command line's
//! form, on stderr or in the HTML form, between `error_prepend_string` and
//! `error_append_string`. `@` masks it while its operand runs. A log written to a file is written
//! by the host, as a wait of the request. The functions a page reads, raises and logs them by
//! are here too.

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;

/// The levels of what a page raises, as PHP numbers them.
pub(crate) use crate::block::E_WARNING;
pub(crate) const E_USER_ERROR: i64 = 256;
pub(crate) const E_USER_WARNING: i64 = 512;
pub(crate) const E_USER_NOTICE: i64 = 1024;
pub(crate) const E_DEPRECATED: i64 = 8192;
pub(crate) const E_USER_DEPRECATED: i64 = 16384;
pub(crate) const E_NOTICE: i64 = 8;

/// The levels `@` leaves reported: `E_ERROR`, `E_PARSE`, `E_CORE_ERROR`, `E_COMPILE_ERROR`,
/// `E_USER_ERROR` and `E_RECOVERABLE_ERROR`.
const FATAL_LEVELS: i64 = 4437;

/// The levels no error handler is called for: `E_ERROR`, `E_PARSE`, `E_CORE_ERROR`,
/// `E_CORE_WARNING`, `E_COMPILE_ERROR` and `E_COMPILE_WARNING`.
const UNHANDLED: i64 = 1 | 4 | 16 | 32 | 64 | 128;

/// The permissions PHP gives a log file it makes, its `error_log_mode`.
const LOG_MODE: u32 = 0o644;

/// What a page meets where a call an instruction made raises a message for the error handler
/// while the handler is yet to be called with one the instruction raised before the call.
const HANDLER_BUSY: &str = "a message for the error handler raised in a call an instruction made after it raised one the handler had yet to take";

/// What a page meets whose compiling calls the error handler before the error that stops it.
const COMPILED_HANDLED: &str =
    "a page whose compiling calls the error handler before PHP's compile error stops it";

/// A message raised: its level, its text, and the file and line it names. The last one recorded is
/// what `error_get_last()` gives.
#[derive(Debug, Clone)]
pub(super) struct Last {
    level: i64,
    text: Vec<u8>,
    file: Vec<u8>,
    line: u32,
}

impl Last {
    /// The message `text` at `level`, naming `line` of `file`.
    pub(super) fn new(level: i64, text: Vec<u8>, file: Vec<u8>, line: u32) -> Self {
        Last {
            level,
            text,
            file,
            line,
        }
    }
}

/// The call of one of PHP's built-ins a message was raised inside, which PHP's trace shows
/// beside the error handler called for it: its name, and its arguments as the built-in took them;
/// and, where PHP's own code made the call, the built-in calling it back where one did, with its
/// arguments; and whether `call_user_func()` given a spread or a named argument made it.
#[derive(Clone)]
pub(super) struct RaisedIn {
    name: &'static [u8],
    passed: Vec<Passed>,
    by: Option<Option<(&'static [u8], Vec<Passed>)>>,
    user_call: bool,
}

/// The built-in's call an error handler's frame runs for, as [`Machine::raised_in_at`] gives it:
/// its name, its arguments, its line, who made it where PHP's own code did, and whether
/// `call_user_func()` given a spread or a named argument made it.
pub(super) type RaisedCall = (
    &'static [u8],
    Vec<Value>,
    u32,
    Option<Option<(&'static [u8], Vec<Value>)>>,
    bool,
);

/// The place of an error handler's frame, and the built-in's call it runs for a message raised
/// inside.
type RaisedAt = (usize, RaisedIn);

/// An argument a [`RaisedIn`] keeps: a string's bytes, a number, or an array or an object, one
/// holder of which each message waiting on the handler, or the handler running for it, holds.
#[derive(Clone)]
enum Passed {
    Text(Vec<u8>),
    Plain(Value),
    Held(Value),
}

impl RaisedIn {
    /// The arrays and objects the call's arguments hold.
    fn held(&self) -> impl Iterator<Item = Value> + '_ {
        let by = self.by.iter().flatten().flat_map(|(_, p)| p);
        self.passed.iter().chain(by).filter_map(|p| match p {
            Passed::Held(v) => Some(*v),
            _ => None,
        })
    }
}

/// A message as PHP shows it: on stderr, or in the page.
pub(super) enum Shown {
    Stderr(Vec<u8>),
    Page(Vec<u8>),
}

/// An `@` whose operand runs: the level it began at.
#[derive(Debug, Clone, Copy)]
pub(super) struct Silence {
    began: i64,
}

/// An error handler: the callable as the page gave it, which `set_error_handler` and
/// `get_error_handler` give back, and what it calls, found as it was set: the function, the
/// name it was found by, and the object under the call's arguments.
pub(super) struct Handler {
    given: Given,
    callee: Callee,
    name: &'static [u8],
    base: Option<Value>,
}

/// A callable as the page gave it: a function's or a static method's name; an array of a class's
/// name or an object, and a method's name; or an object, a closure or one with `__invoke`. The
/// handler holds each object it names.
enum Given {
    Name(Vec<u8>),
    Pair(Result<ObjRef, Vec<u8>>, Vec<u8>),
    Object(ObjRef),
}

impl Given {
    /// The object it holds, where it holds one.
    fn object(&self) -> Option<ObjRef> {
        match self {
            Given::Pair(Ok(o), _) | Given::Object(o) => Some(*o),
            Given::Name(_) | Given::Pair(Err(_), _) => None,
        }
    }
}

/// What the messages raised write, in the order raised: into the page, to stderr, or appended to
/// a file by the host, with what goes to stderr where the host cannot.
enum Out {
    Page(Vec<u8>),
    Stderr(Vec<u8>),
    Append {
        path: Vec<u8>,
        bytes: Vec<u8>,
        fallback: Vec<u8>,
    },
}

/// What the request waits on the host to append to a file for: a line of the log, with what goes
/// to stderr in its place where the file cannot be written; or `error_log()`'s type 3, at its
/// line, naming its file as the page gave it.
enum Appending {
    Log { fallback: Vec<u8> },
    Call { path: Vec<u8>, line: u32 },
}

/// The request's error handlers and what its messages have still to write.
#[derive(Default)]
pub(super) struct Errors {
    /// The handler messages go to, none where there is none or where it runs; the levels it
    /// takes, which stay as they are while it runs; and those `set_error_handler` set before
    /// it, the latest last.
    current: Option<Handler>,
    mask: i64,
    stack: Vec<(Option<Handler>, i64)>,
    /// The messages raised for the handler, which it is called with in turn before the next
    /// instruction, each with the number of frames there were when it was raised, the
    /// instruction of that frame it waits to run first where there is one, and the built-in's
    /// call it was raised inside where it was.
    due: VecDeque<(Last, usize, Option<usize>, Option<RaisedIn>)>,
    /// The handlers running, the innermost last: the message each was called for, the handler
    /// it is, set again once it returns unless it set another, and, where the message was raised
    /// inside a built-in's call, the place of the handler's frame and that call.
    running: Vec<(Last, Option<Handler>, Option<RaisedAt>)>,
    /// The built-in whose call is raising messages, where one is.
    raising_in: Option<RaisedIn>,
    /// What an instruction writes once the error handler has been called for what it raised as
    /// it made the text, by the number of frames there were: PHP makes the text, then writes it.
    after_handler: Vec<(usize, Vec<u8>)>,
    /// How many messages the request has raised.
    raised: u64,
    outs: VecDeque<Out>,
    appending: Option<Appending>,
    /// How the host's append went: done, or the system's error number.
    pub(super) appended: Option<Result<(), Option<i32>>>,
    /// Whether the request ended while its log waited on the host.
    done: bool,
    /// Whether the message raised last is an `E_USER_ERROR` raised under
    /// `fatal_error_backtraces`, whose trace PHP keeps for `error_get_last()`; and, once a fatal
    /// error so traced is printed, that trace, as an array the request holds.
    traced: bool,
    last_trace: Option<Value>,
}

/// What a page asks of what it raised, or raises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ask {
    /// `error_get_last()`.
    GetLast,
    /// `error_clear_last()`.
    ClearLast,
    /// `trigger_error($message, $level)`, or `user_error`.
    Trigger,
    /// `set_error_handler($callback, $error_levels)`.
    SetHandler,
    /// `restore_error_handler()`.
    RestoreHandler,
    /// `get_error_handler()`.
    GetHandler,
    /// `error_log($message, $message_type, $destination, $additional_headers)`.
    Log,
    /// `assert($assertion, $description)`.
    Assert,
    /// `assert_options($option, $value)`.
    AssertOptions,
    /// `get_exception_handler()`.
    ExceptionHandler,
}

/// What a call of one of these functions gives: its value, or a wait the host does first.
pub(super) enum Answered {
    Value(Value),
    Wait(Wait),
}

/// The function of the lowercased name `key` that reads or raises messages, if it is one.
pub(crate) fn ask(key: &[u8]) -> Option<Ask> {
    Some(match key {
        b"error_get_last" => Ask::GetLast,
        b"error_clear_last" => Ask::ClearLast,
        b"trigger_error" | b"user_error" => Ask::Trigger,
        b"set_error_handler" => Ask::SetHandler,
        b"restore_error_handler" => Ask::RestoreHandler,
        b"get_error_handler" => Ask::GetHandler,
        b"error_log" => Ask::Log,
        b"assert" => Ask::Assert,
        b"assert_options" => Ask::AssertOptions,
        b"get_exception_handler" => Ask::ExceptionHandler,
        _ => return None,
    })
}

/// The setting each of `assert_options()`'s options reads and writes, by the option's value.
fn assert_option(option: i64) -> Option<&'static [u8]> {
    Some(match option {
        1 => b"assert.active",
        2 => b"assert.callback",
        3 => b"assert.bail",
        4 => b"assert.warning",
        5 => b"assert.exception",
        _ => return None,
    })
}

/// A value as PHP's TypeError names it given: `true` and `false` by themselves, an object by its
/// class.
fn given_name(b: &Blocks, v: Value) -> String {
    match v {
        Value::Bool(true) => "true".into(),
        Value::Bool(false) => "false".into(),
        Value::Object(o) => String::from_utf8_lossy(&b.class_of(o).name).into_owned(),
        v => type_name(v).into(),
    }
}

/// What a failed assertion is described by: nothing, text, or a throwable thrown as itself.
enum Description {
    None,
    Text(Vec<u8>),
    Throwable(ObjRef),
}

/// The word PHP prints a message of `level` under.
fn kind_word(level: i64) -> &'static [u8] {
    match level {
        8 | E_USER_NOTICE => b"Notice",
        E_DEPRECATED | E_USER_DEPRECATED => b"Deprecated",
        _ => b"Warning",
    }
}

/// What PHP throws a call of `f` given `argc` arguments for, where it takes from `min` to `max`.
fn arity(f: &[u8], argc: usize, (min, max): (usize, usize), line: u32) -> Result<(), Refusal> {
    if (min..=max).contains(&argc) {
        return Ok(());
    }
    let (how, n) = match () {
        _ if min == max => ("exactly", min),
        _ if argc < min => ("at least", min),
        _ => ("at most", max),
    };
    let s = if n == 1 { "" } else { "s" };
    let m = format!(
        "{}() expects {how} {n} argument{s}, {argc} given",
        String::from_utf8_lossy(f)
    );
    Err(Refusal::throws(b"ArgumentCountError", m, line))
}

/// The text the system gives for the error number `code` where a file cannot be opened, as PHP's
/// warning says it.
fn errno_text(code: Option<i32>) -> Option<&'static str> {
    Some(match code? {
        1 => "Operation not permitted",
        2 => "No such file or directory",
        13 => "Permission denied",
        20 => "Not a directory",
        21 => "Is a directory",
        28 => "No space left on device",
        30 => "Read-only file system",
        _ => return None,
    })
}

/// The date and time `secs` after the epoch in UTC: the year, the month and the day of the
/// month from 1, the hour, the minute, the second, and the day of the week from Sunday as 0.
fn civil(secs: u64) -> (i64, usize, u64, u64, u64, u64, usize) {
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    // Days counted from 1 March of year 0, in eras of 400 years.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u64;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as usize;
    let year = yoe + era * 400 + i64::from(month <= 2);
    let weekday = (days + 4).rem_euclid(7) as usize;
    (
        year,
        month,
        day,
        rest / 3_600,
        rest / 60 % 60,
        rest % 60,
        weekday,
    )
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// The seconds since the epoch now.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The date PHP writes before a line it logs to a file, in UTC: `[28-Nov-2026 19:44:29 UTC] `.
fn file_date(secs: u64) -> String {
    let (y, mo, d, h, mi, s, _) = civil(secs);
    format!("[{d:02}-{}-{y} {h:02}:{mi:02}:{s:02} UTC] ", MONTHS[mo - 1])
}

/// The date PHP's server writes before a line of its own log: `[Sat Nov 28 19:44:29 2026] `.
fn server_date(secs: u64) -> String {
    let (y, mo, d, h, mi, s, wd) = civil(secs);
    format!(
        "[{} {} {d:2} {h:02}:{mi:02}:{s:02} {y}] ",
        DAYS[wd],
        MONTHS[mo - 1]
    )
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// The level `error_reporting` stands at as the settings give it.
    fn setting_level(&self) -> i64 {
        match self.setting(b"error_reporting") {
            None => crate::ini::E_ALL,
            Some(v) => crate::ini::leading_int(v),
        }
    }

    /// The level messages are reported at now: the setting's, or the one an `@` set.
    pub(super) fn level(&self) -> i64 {
        self.level_set.unwrap_or_else(|| self.setting_level())
    }

    /// The setting was written: the level is the setting's again.
    pub(super) fn level_written(&mut self) {
        self.level_set = None;
    }

    /// An `@` begins: the fatal levels alone are reported while its operand runs.
    pub(super) fn silence_begins(&mut self) {
        self.blocks.memory_settings_changed();
        let began = self.level();
        let set = began & FATAL_LEVELS;
        self.silences.push(Silence { began });
        self.level_set = Some(set);
    }

    /// An `@` ends, the innermost: the level it began at comes back where the level now reports
    /// only fatal errors and the one it began at reported more; a level its operand set that
    /// reports more is kept.
    pub(super) fn silence_ends(&mut self) {
        let s = self.silences.pop().expect("an @ under way");
        if self.level() & !FATAL_LEVELS == 0 && s.began & !FATAL_LEVELS != 0 {
            let set = self.setting_level();
            self.level_set = (s.began != set).then_some(s.began);
        }
    }

    /// Every `@` past the first `keep` ends, the innermost first: a throw left them.
    pub(super) fn silences_left(&mut self, keep: usize) {
        while self.silences.len() > keep {
            self.silence_ends();
        }
    }

    /// Every `@` under way is given up with the level it set left as it is: a fatal error left
    /// them.
    pub(super) fn silences_dropped(&mut self) {
        self.silences.clear();
    }

    /// Whether the error handler takes a message of `level` now.
    pub(super) fn handles(&self, level: i64) -> bool {
        self.errors.current.is_some() && self.errors.mask & level != 0 && level & UNHANDLED == 0
    }

    /// The request raises a message of `level` and `text` on `line` of the code running: the
    /// error handler is called with it before the next instruction where it takes its level;
    /// otherwise it is reported.
    pub(super) fn raise_error(
        &mut self,
        level: i64,
        text: &[u8],
        line: u32,
    ) -> Result<(), Refusal> {
        self.raise_noted()?;
        self.raise_one(level, text, line)
    }

    /// Raises `text` at `level` on `line`, as [`Self::raise_error`] does, inside the call of the
    /// built-in `f` given `passed`, which PHP's trace shows beside the error handler called for it.
    fn raised_inside(
        &mut self,
        (f, passed): (&'static [u8], &[Passed]),
        level: i64,
        text: &[u8],
        line: u32,
    ) -> Result<(), Refusal> {
        let passed = passed.to_vec();
        let by = self.raised_by();
        let user_call = self.entering.user_call;
        self.errors.raising_in = Some(RaisedIn {
            name: f,
            passed,
            by,
            user_call,
        });
        let r = self.raise_error(level, text, line);
        self.errors.raising_in = None;
        r
    }

    /// Who made the built-in's call about to raise a message, where PHP's own code made it: the
    /// built-in calling it back, with its arguments, where one did.
    fn raised_by(&self) -> Option<Option<(&'static [u8], Vec<Passed>)>> {
        if !self.entering.by_builtin {
            return None;
        }
        Some(match self.called_by(self.frames.len())? {
            callbacks::ShownBy::Builtin(name, args) => Some((name, self.kept_args(&args))),
            callbacks::ShownBy::Internal => None,
        })
    }

    /// Arguments `args` as a [`RaisedIn`] keeps them.
    fn kept_args(&self, args: &[Value]) -> Vec<Passed> {
        args.iter()
            .map(|&v| match v {
                Value::Str(s) => Passed::Text(self.blocks.bytes(s).to_vec()),
                Value::Array(_) | Value::Object(_) => Passed::Held(v),
                v => Passed::Plain(v),
            })
            .collect()
    }

    /// Arguments a [`RaisedIn`] kept, as values made in the running call's block.
    fn kept_values(&mut self, passed: Vec<Passed>) -> Vec<Value> {
        let d = self.blocks.current_block();
        passed
            .into_iter()
            .map(|p| match p {
                Passed::Text(b) => Value::Str(self.blocks.adopt(d, b)),
                Passed::Plain(v) | Passed::Held(v) => v,
            })
            .collect()
    }

    /// The built-in's call the error handler's frame at place `i` is running for, a message
    /// raised inside it: its name, its arguments, made in the running call's block, the line it
    /// was called on, who made it where PHP's own code did, and whether `call_user_func()` given a
    /// spread or a named argument made it.
    pub(super) fn raised_in_at(&mut self, i: usize) -> Option<RaisedCall> {
        let (r, at) = self.errors.running.iter().rev().find_map(|(msg, _, r)| {
            r.as_ref()
                .filter(|(at, _)| *at == i)
                .map(|(_, r)| (r.clone(), msg.line))
        })?;
        let given = self.kept_values(r.passed);
        let by =
            r.by.map(|b| b.map(|(name, passed)| (name, self.kept_values(passed))));
        Some((r.name, given, at, by, r.user_call))
    }

    /// Raises what the conversions met, as [`Self::raise_noted`] does: those past the first
    /// `from` met inside the call of the built-in `f` given `args`, which PHP's trace shows beside
    /// the error handler called for them.
    pub(super) fn raise_noted_inside(
        &mut self,
        from: usize,
        (f, args): (&'static [u8], &[Value]),
    ) -> Result<(), Refusal> {
        let passed = self.kept_args(args);
        let by = self.raised_by();
        let user_call = self.entering.user_call;
        for (i, n) in self.blocks.take_noted().into_iter().enumerate() {
            if i >= from {
                self.errors.raising_in = Some(RaisedIn {
                    name: f,
                    passed: passed.clone(),
                    by: by.clone(),
                    user_call,
                });
            }
            let r = self.raise_one(n.level, &n.text, n.line);
            self.errors.raising_in = None;
            r?;
        }
        Ok(())
    }

    /// Lets go of what the built-in's call a message was raised inside held for it.
    fn inside_gone(&mut self, inside: Option<RaisedIn>) {
        for v in inside.iter().flat_map(RaisedIn::held) {
            self.blocks.release_temp(v);
        }
    }

    /// Raises what the conversions met, in the order they met it, as [`Self::raise_error`] does.
    pub(super) fn raise_noted(&mut self) -> Result<(), Refusal> {
        for n in self.blocks.take_noted() {
            self.raise_one(n.level, &n.text, n.line)?;
        }
        Ok(())
    }

    /// Raises one message, as [`Self::raise_error`] says.
    fn raise_one(&mut self, level: i64, text: &[u8], line: u32) -> Result<(), Refusal> {
        // A comparison callback whp checks the answers of says nothing.
        if self.checking_above(self.frames.len() + 1) {
            return Err(Refusal::at(callbacks::CHECKED_SPEAKS, line));
        }
        let (file, line): (&'static [u8], u32) = match self.frames.last() {
            Some(f) => (&f.page.path, line),
            None => (b"Unknown", 0),
        };
        self.raise_in(level, text, file, line)
    }

    /// A run of `page` begins: what PHP said as it compiled the page is raised, in its order, in
    /// the page's own file. PHP's server, running the page through OPcache, compiled it once, and
    /// only the request that compiled it says it; without OPcache every run says it.
    ///
    /// A page PHP compiles no further than an error it raises as it compiles it compiles again on
    /// every run, OPcache keeping nothing of it: every run says what it said before the error,
    /// then fails with the error, its trace the calls in progress where PHP prints one. `line` is
    /// the line of the code running that began the run.
    ///
    /// A page whose class PHP's server links as OPcache compiles the page, and fails, is kept
    /// compiled: only the request that compiled it says what PHP said, and every run there fails
    /// with the class's error.
    pub(super) fn compiled_says(&mut self, page: &'static Page, line: u32) -> Result<(), Refusal> {
        let once = || {
            page.said_once
                .swap(true, std::sync::atomic::Ordering::Relaxed)
        };
        let linked = match self.cached(page) {
            true => page.linked_fails.as_ref(),
            false => None,
        };
        let unsaid =
            page.fails.is_none() && (page.said.is_empty() || (self.cached(page) && once()));
        if unsaid && linked.is_none() {
            return Ok(());
        }
        let before = self.errors.due.len();
        if !unsaid {
            for s in &page.said {
                self.raise_in(s.level, &s.text, &page.path, s.line)?;
            }
        }
        let fails = match (&page.fails, linked) {
            (Some((how, message, at)), _) => Some((*how, &message[..], *at)),
            (None, Some((Some((how, message)), _, at))) => Some((*how, &message[..], *at)),
            (None, Some((None, what, at))) => {
                return Err(Refusal::at(*what, *at).in_file(&page.path));
            }
            (None, None) => None,
        };
        let Some((how, message, at)) = fails else {
            return Ok(());
        };
        let mut r = Refusal::compiled(how, message.to_vec(), at).in_file(&page.path);
        if self.errors.due.len() > before {
            return Err(Refusal::at(COMPILED_HANDLED, at).in_file(&page.path));
        }
        let trace = match how {
            crate::Compiled::Traced | crate::Compiled::Linked if !self.frames.is_empty() => {
                let t = self.fatal_traced(Refusal::fatal(Vec::new(), line), None, line);
                match t.fatal.and_then(|f| f.at) {
                    Some((_, _, trace)) => trace,
                    None => return Err(r.unthrown()),
                }
            }
            crate::Compiled::Traced | crate::Compiled::Linked => b"#0 {main}".to_vec(),
            _ => Vec::new(),
        };
        let file: &[u8] = if at == 0 { b"Unknown" } else { &page.path };
        if let Some(f) = r.fatal.as_mut() {
            f.at = Some((file.to_vec(), at, trace));
            // One PHP raises past the page's grammar holds every message after it, but where PHP's
            // server compiles the page through OPcache.
            f.compiling = matches!(how, crate::Compiled::Traced | crate::Compiled::Linked)
                && !self.cached(page);
        }
        Err(r)
    }

    /// A run of `page`, an included page whose frame is pushed next on `line`, begins, as
    /// [`Machine::compiled_says`] says: the error handler is called with what PHP said as it
    /// compiled the page before the page's first instruction, as PHP calls it while it compiles.
    pub(super) fn included_says(&mut self, page: &'static Page, line: u32) -> Result<(), Refusal> {
        let before = self.errors.due.len();
        self.compiled_says(page, line)?;
        let depth = self.frames.len() + 1;
        for due in self.errors.due.iter_mut().skip(before) {
            (due.1, due.2) = (depth, None);
        }
        Ok(())
    }

    /// Class `c` of `page` is linked as its statement runs: what PHP says as it links it is
    /// raised by every request, PHP's server's through OPcache among them.
    pub(super) fn linked_says(
        &mut self,
        page: &'static Page,
        c: &'static Class,
    ) -> Result<(), Refusal> {
        for s in &c.kin.said {
            self.raise_in(s.level, &s.text, &page.path, s.line)?;
        }
        Ok(())
    }

    /// The request raises a message as [`Machine::raise_error`] does, naming `file`.
    fn raise_in(&mut self, level: i64, text: &[u8], file: &[u8], line: u32) -> Result<(), Refusal> {
        self.errors.raised += 1;
        // After an error PHP raised as it compiled a page, a message goes to no handler, is
        // neither shown nor logged, and leaves `error_get_last()` as it was; `E_USER_ERROR` still
        // ends the request, printed as that error.
        if self.compile_fatal.is_some() {
            if level != E_USER_ERROR {
                return Ok(());
            }
            let mut r = Refusal::fatal(text.to_vec(), line);
            if let Some(f) = r.fatal.as_mut() {
                f.user = true;
            }
            return Err(r);
        }
        let msg = Last {
            level,
            text: text.to_vec(),
            file: file.to_vec(),
            line,
        };
        // Every message PHP raises, taken, silenced or not reported, sets what it keeps of the
        // last one's trace.
        self.errors.traced = level == E_USER_ERROR && self.setting_on(b"fatal_error_backtraces");
        if self.handles(level) {
            // A variable read whose value is assigned next PHP reads and assigns in one step, so
            // the handler is called once the assignment is made, and a throw out of it follows
            // the assignment. So with a variable read as the key an element is read or written
            // at, put in its place first where it is read late: the element is reached on what
            // the handler had not yet changed.
            let assigned = self.frames.last().and_then(|f| {
                let read = matches!(
                    f.pc.checked_sub(1).map(|p| f.code.ops[p]),
                    Some(Op::Load(_))
                );
                let at = match f.code.ops.get(f.pc) {
                    Some(Op::Put(_)) => f.pc + 1,
                    _ => f.pc,
                };
                let assigns = matches!(
                    f.code.ops.get(at),
                    Some(
                        Op::Store(_)
                            | Op::StoreDim(_)
                            | Op::Compound { .. }
                            | Op::CompoundDim { .. }
                            | Op::Dim
                            | Op::Arg { .. }
                    )
                );
                (read && assigns).then_some(at)
            });
            let depth = self.frames.len();
            let inside = self.errors.raising_in.clone();
            for v in inside.iter().flat_map(RaisedIn::held) {
                self.blocks.share(v);
            }
            self.errors.due.push_back((msg, depth, assigned, inside));
            return Ok(());
        }
        self.report(msg)
    }

    /// Raises the warnings PHP gives as its process starts, before the request: in no file, for
    /// no handler, and gone from `error_get_last()` as the request begins. One not displayed is
    /// logged, whatever `log_errors` says; with `display_startup_errors` off none is displayed.
    pub(super) fn process_says(&mut self) -> Result<(), Refusal> {
        for text in self.process_settings().startup_warnings() {
            let unlogged = !self.setting_on(b"log_errors");
            let shown = self.setting_on(b"display_startup_errors");
            let hidden = !shown || (unlogged && self.display_errors() == Display::Off);
            if hidden && self.level() & E_WARNING != 0 {
                let logged = [&b"PHP Warning:  "[..], text, b" in Unknown on line 0"].concat();
                self.log(logged, 0)?;
            }
            if !shown {
                continue;
            }
            self.report(Last {
                level: E_WARNING,
                text: text.clone(),
                file: b"Unknown".to_vec(),
                line: 0,
            })?;
            self.last_error = None;
            self.blocks.memory_last_error(None);
        }
        Ok(())
    }

    /// Raises the warning `text` of PHP's request startup, before the page's first line: in no
    /// file, and for no handler; shown only where `display_startup_errors` is on as well.
    pub(super) fn raise_startup(&mut self, text: &[u8]) -> Result<(), Refusal> {
        self.errors.traced = false;
        let shown = self.setting_on(b"display_startup_errors");
        self.report_shown(
            Last {
                level: E_WARNING,
                text: [&b"PHP Request Startup: "[..], text].concat(),
                file: b"Unknown".to_vec(),
                line: 0,
            },
            shown,
        )
    }

    /// A message under `kind` (`Warning`, `Fatal error`), raised in `file` on `line`, in the form
    /// `display_errors` and `html_errors` show it in, with its stack trace `trace` after it where
    /// the form prints one: none where it is not shown.
    pub(super) fn form(
        &self,
        kind: &[u8],
        text: &[u8],
        file: &[u8],
        line: u32,
        trace: Option<&[u8]>,
    ) -> Option<Shown> {
        let display = self.display_errors();
        if display == Display::Off {
            return None;
        }
        let n = line.to_string();
        let n = n.as_bytes();
        let traced = |mut out: Vec<u8>| {
            if let Some(t) = trace {
                out.extend_from_slice(b"Stack trace:\n");
                out.extend_from_slice(t);
                out.push(b'\n');
            }
            out
        };
        // PHP's server shows an error on stderr in the page, as on stdout.
        if display == Display::Stderr && !self.html_errors && !self.is_served() {
            let out = [kind, b": ", text, b" in ", file, b" on line ", n, b"\n"].concat();
            return Some(Shown::Stderr(traced(out)));
        }
        Some(Shown::Page(if self.html_errors {
            traced(
                [
                    b"<br />\n<b>",
                    kind,
                    b"</b>:  ",
                    text,
                    b" in <b>",
                    file,
                    b"</b> on line <b>",
                    n,
                    b"</b><br />\n",
                ]
                .concat(),
            )
        } else {
            traced(
                [
                    b"\n",
                    kind,
                    b": ",
                    text,
                    b" in ",
                    file,
                    b" on line ",
                    n,
                    b"\n",
                ]
                .concat(),
            )
        }))
    }

    /// Raises PHP's warning for the variable at `at` not set, read as `$GLOBALS[…]` where
    /// `global`.
    pub(super) fn undefined_variable(
        &mut self,
        at: At,
        global: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let name = match at {
            At::Var(_, name) => name.to_vec(),
            At::Named(_, k) => self.blocks.global_name(k),
            At::Elem(..) | At::Prop(..) | At::Declared(..) => {
                unreachable!("a variable's place")
            }
        };
        // `$GLOBALS['this']` names no variable of the request's, and PHP says so as of any other.
        let head: &[u8] = match global && name != b"this" {
            true => b"Undefined global variable $",
            false => b"Undefined variable $",
        };
        self.raise_error(E_WARNING, &[head, &name].concat(), line)
    }

    /// Raises PHP's warning for the key `k` an array does not hold, read.
    pub(super) fn undefined_key(&mut self, k: Key, line: u32) -> Result<(), Refusal> {
        let text = match k {
            Key::Int(i) => format!("Undefined array key {i}").into_bytes(),
            Key::Str(s) => [&b"Undefined array key \""[..], self.blocks.bytes(s), b"\""].concat(),
        };
        self.raise_error(E_WARNING, &text, line)
    }

    /// Raises PHP's warning for the property at `at` not set, read.
    pub(super) fn undefined_property(&mut self, at: At, line: u32) -> Result<(), Refusal> {
        let (o, name) = match at {
            At::Prop(o, n) => (o, self.blocks.bytes(n)),
            At::Declared(o, i) => (o, &self.blocks.class_of(o).props[i as usize][..]),
            At::Var(..) | At::Named(..) | At::Elem(..) => unreachable!("a property's place"),
        };
        let class = &self.blocks.class_of(o).name;
        let mut m = b"Undefined property: ".to_vec();
        m.extend_from_slice(&members::shown_member(class, b"::$", name));
        self.raise_error(E_WARNING, &m, line)
    }

    /// An uncaught throwable's fatal error, recorded for `error_get_last()` as PHP records it:
    /// `Uncaught `, its text, and `thrown`, in the file and on the line the throwable names, with
    /// no trace.
    pub(super) fn uncaught_recorded(&mut self, text: &[u8], file: Vec<u8>, line: u32) {
        let mut t = b"Uncaught ".to_vec();
        t.extend_from_slice(text);
        t.extend_from_slice(b"\n  thrown");
        self.blocks.memory_last_error(Some(t.len()));
        self.last_error = Some(Last::new(crate::ini::E_ERROR, t, file, line));
        self.errors_traced(false, None);
    }

    /// A message no handler took: recorded for `error_get_last()`, and, where `error_reporting`
    /// reports its level and `ignore_repeated_errors` does not find it the last one again,
    /// logged as `log_errors` says and shown as `display_errors` and `html_errors` say.
    fn report(&mut self, msg: Last) -> Result<(), Refusal> {
        self.report_shown(msg, true)
    }

    /// [`Self::report`], the message shown only where `shown` lets it be.
    fn report_shown(&mut self, msg: Last, shown: bool) -> Result<(), Refusal> {
        let repeated = self.setting_on(b"ignore_repeated_errors")
            && self.last_error.as_ref().is_some_and(|l| {
                l.text == msg.text
                    && (self.setting_on(b"ignore_repeated_source")
                        || (l.file == msg.file && l.line == msg.line))
            });
        let Last {
            level,
            line,
            ref text,
            ref file,
        } = msg;
        let (text, file) = (text.clone(), file.clone());
        self.blocks.memory_last_error(Some(text.len()));
        self.last_error = Some(msg);
        // A fatal error, which the call that raised it places and traces.
        if level == E_USER_ERROR {
            let mut r = Refusal::fatal(text, line);
            if let Some(f) = r.fatal.as_mut() {
                f.user = true;
            }
            return Err(r);
        }
        if repeated || self.level() & level == 0 {
            return Ok(());
        }
        let kind = kind_word(level);
        let n = line.to_string();
        let n = n.as_bytes();
        if self.setting_on(b"log_errors") {
            let logged = [
                b"PHP ",
                kind,
                b":  ",
                &text,
                b" in ",
                &file,
                b" on line ",
                n,
            ]
            .concat();
            self.log(logged, line)?;
        }
        if shown {
            self.displayed(kind, &text, &file, line, None);
        }
        Ok(())
    }

    /// A message under `kind` shown as `display_errors` and `html_errors` say, with its stack
    /// trace `trace` where the form prints one: on stderr, or in the page between
    /// `error_prepend_string` and `error_append_string`, after what messages wrote before it.
    pub(super) fn displayed(
        &mut self,
        kind: &[u8],
        text: &[u8],
        file: &[u8],
        line: u32,
        trace: Option<&[u8]>,
    ) {
        match self.form(kind, text, file, line, trace) {
            None => {}
            Some(Shown::Stderr(out)) => self.errors.outs.push_back(Out::Stderr(out)),
            Some(Shown::Page(shown)) => {
                let around = |name: &[u8]| self.setting(name).unwrap_or_default().to_vec();
                let mut out = around(b"error_prepend_string");
                out.extend_from_slice(&shown);
                out.extend_from_slice(&around(b"error_append_string"));
                self.errors.outs.push_back(Out::Page(out));
            }
        }
    }

    /// What PHP's own log takes of a line `text`: on the command line, stderr, the line as it
    /// is; under PHP's server, its log, after the date.
    fn sapi_logged(&self, text: &[u8]) -> Vec<u8> {
        let mut out = match self.is_served() {
            true => server_date(now()).into_bytes(),
            false => Vec::new(),
        };
        out.extend_from_slice(text);
        out.push(b'\n');
        out
    }

    /// `path`, a file the page names, from the request's working directory.
    fn in_cwd(&self, path: &[u8]) -> Vec<u8> {
        match path.first() {
            Some(b'/') => path.to_vec(),
            _ => [&self.cwd[..], b"/", path].concat(),
        }
    }

    /// Logs the line `text` where `error_log` says: appended to its file after the date, or,
    /// with none, or where the file cannot be written, to PHP's own log.
    pub(super) fn log(&mut self, text: Vec<u8>, line: u32) -> Result<(), Refusal> {
        let to = self.setting(b"error_log").unwrap_or_default().to_vec();
        let fallback = self.sapi_logged(&text);
        if to.is_empty() {
            self.errors.outs.push_back(Out::Stderr(fallback));
            return Ok(());
        }
        if to == b"syslog" {
            return Err(Refusal::at(
                "a message logged to syslog, as error_log says",
                line,
            ));
        }
        let zone = self.setting(b"date.timezone").unwrap_or_default();
        if !zone.is_empty() && zone != b"UTC" {
            return Err(Refusal::at(
                "a line logged to a file under a date.timezone other than UTC",
                line,
            ));
        }
        if self
            .setting(b"error_log_mode")
            .is_some_and(|m| m != b"0644")
        {
            return Err(Refusal::at(
                "a log file made under an error_log_mode other than 0644",
                line,
            ));
        }
        let mut bytes = file_date(now()).into_bytes();
        bytes.extend_from_slice(&text);
        bytes.push(b'\n');
        let path = self.in_cwd(&to);
        self.errors.outs.push_back(Out::Append {
            path,
            bytes,
            fallback,
        });
        Ok(())
    }

    /// Writes what the messages raised have written, in order: into the page, after what it
    /// wrote before, and to stderr, what the conversions met raised first. At a line to append
    /// to a file, the request waits on the host to append it, and what follows it is written
    /// after.
    pub(super) fn put_raised(
        &mut self,
        sink: &mut dyn Write,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        self.raise_noted()?;
        while let Some(out) = self.errors.outs.pop_front() {
            match out {
                Out::Page(bytes) => {
                    self.out_bytes += bytes.len() as u64;
                    sink.write_all(&bytes)
                        .map_err(|e| Refusal::at(format!("writing the page out: {e}"), line))?;
                    self.wrote();
                }
                Out::Stderr(bytes) => self.stderr.extend_from_slice(&bytes),
                Out::Append {
                    path,
                    bytes,
                    fallback,
                } => {
                    self.errors.appending = Some(Appending::Log { fallback });
                    return Ok(Some(Wait::Append {
                        path,
                        bytes,
                        mode: LOG_MODE,
                    }));
                }
            }
        }
        Ok(None)
    }

    /// What the messages raised have written, written as the request ends there: where a line of
    /// the log waits on the host, the request waits on it, and is done once it is written.
    pub(super) fn put_at_end(
        &mut self,
        sink: &mut dyn Write,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let wait = self.put_raised(sink, line)?;
        if wait.is_some() {
            self.errors.done = true;
        }
        Ok(wait)
    }

    /// An error shown in the page, `bytes`: written now, unless what messages wrote before it
    /// waits to be written, after which it goes.
    pub(super) fn shown(
        &mut self,
        bytes: Vec<u8>,
        sink: &mut dyn Write,
        line: u32,
    ) -> Result<(), Refusal> {
        if !self.errors.outs.is_empty() {
            self.errors.outs.push_back(Out::Page(bytes));
            return Ok(());
        }
        self.out_bytes += bytes.len() as u64;
        sink.write_all(&bytes)
            .map_err(|e| Refusal::at(format!("writing the page out: {e}"), line))?;
        self.wrote();
        Ok(())
    }

    /// An error shown on stderr, `bytes`, after what messages wrote before it.
    pub(super) fn shown_on_stderr(&mut self, bytes: Vec<u8>) {
        match self.errors.outs.is_empty() {
            true => self.stderr.extend_from_slice(&bytes),
            false => self.errors.outs.push_back(Out::Stderr(bytes)),
        }
    }

    /// What the instruction that ran left, `flow`, with what its messages wrote written: where a
    /// line of the log waits on the host, the request waits there first, and where the request
    /// ended, it ends once the log is written.
    pub(super) fn after_raised(
        &mut self,
        flow: Result<Flow, Refusal>,
        sink: &mut dyn Write,
        line: u32,
    ) -> Result<Flow, Refusal> {
        let put = self.put_raised(sink, line);
        match (flow, put) {
            (Err(r), _) | (Ok(_), Err(r)) => Err(r),
            (Ok(flow), Ok(None)) => Ok(flow),
            (Ok(Flow::Go), Ok(Some(w))) => Ok(Flow::Wait(w)),
            (Ok(Flow::Done), Ok(Some(w))) => {
                self.errors.done = true;
                Ok(Flow::Wait(w))
            }
            (Ok(Flow::Wait(_)), Ok(Some(_))) => Err(Refusal::at(
                "a line logged to a file by an instruction that waits",
                line,
            )),
        }
    }

    /// As the request resumes: the host's answer to the append it waited on taken, and the rest
    /// of what its messages wrote written. Gives the wait the request waits on next, or, where it
    /// ended before, that it is done.
    pub(super) fn log_resumed(
        &mut self,
        sink: &mut dyn Write,
    ) -> Result<Option<Option<Wait>>, Refusal> {
        let line = self
            .frames
            .last()
            .map_or(0, |f| f.code.lines[f.pc.saturating_sub(1)]);
        if let Some(waited) = self.errors.appending.take() {
            let answer = self.errors.appended.take().unwrap_or(Ok(()));
            match waited {
                Appending::Log { fallback } => {
                    if answer.is_err() {
                        self.errors.outs.push_front(Out::Stderr(fallback));
                    }
                }
                Appending::Call { path, line } => match answer {
                    Ok(()) => self.stack.push(Value::Bool(true)),
                    Err(code) => {
                        let Some(why) = errno_text(code) else {
                            return Err(Refusal::at(
                                "error_log() to a file the host could not write, for a reason \
                                 whp does not word",
                                line,
                            ));
                        };
                        let text = [
                            &b"error_log("[..],
                            &path,
                            b"): Failed to open stream: ",
                            why.as_bytes(),
                        ]
                        .concat();
                        self.raise_error(E_WARNING, &text, line)?;
                        self.stack.push(Value::Bool(false));
                    }
                },
            }
        }
        if let Some(w) = self.put_raised(sink, line)? {
            return Ok(Some(Some(w)));
        }
        Ok(self.errors.done.then_some(None))
    }

    /// Whether a message waits on the error handler with nothing before it: the frames that ran
    /// the instruction that raised it are all there is, and no call the machine made for an
    /// instruction has returned unanswered.
    pub(super) fn handler_due(&self) -> bool {
        let n = self.frames.len();
        let after = |at: Option<usize>| match (at, self.frames.last()) {
            (Some(at), Some(f)) => f.pc > at,
            _ => true,
        };
        self.errors
            .due
            .front()
            .is_some_and(|&(_, depth, at, _)| depth > n || (depth == n && after(at)))
            && !self.drives.last().is_some_and(|d| d.base == n)
    }

    /// The messages the instruction running raised before it calls a method of the page's, which
    /// PHP calls once the handler has taken them: due now, none held for after the instruction.
    /// Gives back whether the handler is called next, the instruction to run again once it has
    /// returned.
    pub(super) fn handler_first(&mut self) -> bool {
        let n = self.frames.len();
        for due in self.errors.due.iter_mut() {
            if due.1 == n {
                due.2 = None;
            }
        }
        self.handler_due() && self.errors.due.front().is_some_and(|d| d.1 == n)
    }

    /// Whether the error handler is running.
    pub(super) fn handler_running(&self) -> bool {
        !self.errors.running.is_empty()
    }

    /// The messages that wait on the error handler, given up: an `exit` left the instruction
    /// that raised them.
    pub(super) fn handler_dropped(&mut self) {
        for (_, _, _, inside) in std::mem::take(&mut self.errors.due) {
            self.inside_gone(inside);
        }
        self.written_after(self.frames.len());
    }

    /// Calls the error handler with the next message that waits on it: with its level, its
    /// text, its file and its line, as a call from the code that raised it. While it runs, no
    /// handler takes a message.
    pub(super) fn handler_begins(
        &mut self,
        line: u32,
        sink: &mut dyn Write,
    ) -> Result<Flow, Refusal> {
        let Some(h) = self.errors.current.take() else {
            return Err(Refusal::at(HANDLER_BUSY, line));
        };
        let (msg, _, _, inside) = self
            .errors
            .due
            .pop_front()
            .expect("a message for the handler");
        let (callee, name, base) = (h.callee, h.name, h.base);
        let d = self.blocks.current_block();
        let text = self.blocks.adopt(d, msg.text.clone());
        let file = self.blocks.adopt(d, msg.file.clone());
        let called_at = msg.line;
        let args = [
            Value::Int(msg.level),
            Value::Str(text),
            Value::Str(file),
            Value::Int(i64::from(msg.line)),
        ];
        // The handler's frame, where it has one, is the next.
        let inside = inside.map(|r| (self.frames.len(), r));
        self.errors.running.push((msg, Some(h), inside));
        self.push_kept(callee, name, base);
        self.stack.extend(args);
        let frames = self.frames.len();
        self.after_handled(line);
        let called = self.call(name, args.len(), false, false, called_at)?;
        // What one of PHP's functions as the handler prints goes out as it returns.
        if !self.printed.is_empty() {
            self.out_bytes += self.printed.len() as u64;
            sink.write_all(&self.printed)
                .map_err(|e| Refusal::at(format!("writing the page out: {e}"), line))?;
            self.wrote();
            self.printed.clear();
        }
        if called.is_some() {
            return Err(Refusal::at("an error handler whose call waits", called_at));
        }
        if self.frames.len() > frames {
            self.frame().inner = Inner::Keep;
        }
        Ok(Flow::Go)
    }

    /// The handler running gave back `r`: it is the error handler again unless it set another,
    /// and where `r` is `false`, its message is reported as if no handler had taken it.
    pub(super) fn handled(&mut self, r: Value) -> Result<(), Refusal> {
        let (msg, h, inside) = self.errors.running.pop().expect("a handler running");
        self.handler_back(h);
        self.inside_gone(inside.map(|(_, r)| r));
        let declined = matches!(r, Value::Bool(false));
        self.blocks.release_temp(r);
        if declined && msg.level == E_USER_ERROR {
            return Err(Refusal::at(
                "E_USER_ERROR a handler declined, a fatal error PHP prints with the trace of the \
                 trigger_error() call the handler has returned from",
                msg.line,
            ));
        }
        if declined {
            self.report(msg)?;
        }
        // Once the handler has been called for the last message the instruction raised making
        // its text, the text is written.
        let n = self.frames.len();
        if !self.errors.due.iter().any(|d| d.1 == n) {
            self.written_after(n);
        }
        Ok(())
    }

    /// The handler running threw, or `exit` left it: it is the error handler again unless it set
    /// another. The text the instruction that raised its message made is written, as PHP writes
    /// it before it takes up the throw.
    pub(super) fn handler_threw(&mut self) {
        if let Some((_, h, inside)) = self.errors.running.pop() {
            self.handler_back(h);
            self.inside_gone(inside.map(|(_, r)| r));
        }
        self.written_after(self.frames.len());
    }

    /// The text `bytes` the instruction running made is written once the error handler has been
    /// called for what it raised making it.
    pub(super) fn write_after_handler(&mut self, bytes: Vec<u8>) {
        self.errors.after_handler.push((self.frames.len(), bytes));
    }

    /// How many messages the request has raised, those the conversions met and not yet raised
    /// among them.
    pub(super) fn messages_raised(&self) -> u64 {
        self.errors.raised + self.blocks.noted_len() as u64
    }

    /// Whether the error handler is to be called for a message the instruction running raised.
    pub(super) fn handler_waits_here(&self) -> bool {
        let n = self.frames.len();
        self.errors.due.iter().any(|d| d.1 == n)
    }

    /// The text instructions of the frames from the `n`th up made, waiting on the error handler,
    /// goes out after what the messages raised so far wrote.
    fn written_after(&mut self, n: usize) {
        while self
            .errors
            .after_handler
            .last()
            .is_some_and(|&(at, _)| at >= n)
        {
            let (_, bytes) = self.errors.after_handler.pop().expect("text to write");
            self.errors.outs.push_back(Out::Page(bytes));
        }
    }

    /// Handler `h`, whose call has ended, the error handler again, unless the call set another,
    /// where it goes.
    fn handler_back(&mut self, h: Option<Handler>) {
        match self.errors.current {
            None => self.errors.current = h,
            Some(_) => self.handler_gone(h),
        }
    }

    /// Lets go of handler `h` and the object it holds.
    fn handler_gone(&mut self, h: Option<Handler>) {
        if let Some(o) = h.and_then(|h| h.given.object()) {
            self.blocks.release(Value::Object(o));
        }
    }

    /// A fatal error printed: whether `error_get_last()` gives it with the trace of the calls in
    /// progress, and that trace, where whp kept it.
    pub(super) fn errors_traced(&mut self, traced: bool, trace: Option<Value>) {
        self.errors.traced = traced;
        let kept = if traced { trace } else { None };
        if !traced && let Some(t) = trace {
            self.blocks.release_temp(t);
        }
        if let Some(old) = std::mem::replace(&mut self.errors.last_trace, kept) {
            self.blocks.release_temp(old);
        }
    }

    /// The trace `error_get_last()` gives with a fatal error, where whp keeps one.
    #[cfg(feature = "count")]
    pub(super) fn errors_trace(&self) -> Option<Value> {
        self.errors.last_trace
    }

    /// Every handler the request keeps let go of, as it ends.
    pub(super) fn handlers_released(&mut self) {
        let mut all: Vec<Option<Handler>> = vec![self.errors.current.take()];
        all.extend(
            std::mem::take(&mut self.errors.stack)
                .into_iter()
                .map(|(h, _)| h),
        );
        for (_, h, inside) in std::mem::take(&mut self.errors.running) {
            all.push(h);
            self.inside_gone(inside.map(|(_, r)| r));
        }
        for (_, _, _, inside) in std::mem::take(&mut self.errors.due) {
            self.inside_gone(inside);
        }
        for h in all {
            self.handler_gone(h);
        }
        if let Some(t) = self.errors.last_trace.take() {
            self.blocks.release_temp(t);
        }
    }

    /// The objects the request's handlers hold, and the arguments of the built-ins' calls the
    /// messages they wait on or run for were raised inside.
    #[cfg(feature = "count")]
    pub(super) fn handler_roots(&self) -> Vec<Value> {
        let running = self.errors.running.iter().map(|(_, h, _)| h);
        let mut roots: Vec<Value> = std::iter::once(&self.errors.current)
            .chain(self.errors.stack.iter().map(|(h, _)| h))
            .chain(running)
            .filter_map(|h| h.as_ref().and_then(|h| h.given.object()))
            .map(Value::Object)
            .collect();
        let inside = (self.errors.due.iter().filter_map(|d| d.3.as_ref())).chain(
            self.errors
                .running
                .iter()
                .filter_map(|r| r.2.as_ref().map(|(_, r)| r)),
        );
        roots.extend(inside.flat_map(RaisedIn::held));
        roots
    }

    /// The handler callable `v` gives, found as `set_error_handler` finds it, holding the object
    /// it names; what PHP throws where it calls nothing.
    fn handler_of(&mut self, v: Value, line: u32) -> Result<Handler, Refusal> {
        let (callee, name, base) = self.resolve_kept(v, line)?;
        let given = match v {
            Value::Str(s) => Given::Name(self.blocks.bytes(s).to_vec()),
            Value::Object(o) => Given::Object(o),
            Value::Array(a) => {
                let method = match self.blocks.get(a, Key::Int(1)) {
                    Some(Value::Str(m)) => self.blocks.bytes(m).to_vec(),
                    _ => unreachable!("an array callable's method, found"),
                };
                match self.blocks.get(a, Key::Int(0)) {
                    Some(Value::Object(o)) => Given::Pair(Ok(o), method),
                    Some(Value::Str(c)) => Given::Pair(Err(self.blocks.bytes(c).to_vec()), method),
                    _ => unreachable!("an array callable's object or class, found"),
                }
            }
            _ => unreachable!("a callable, found"),
        };
        // PHP finds a method a name or an array gives again where each message is raised, in the
        // scope that raised it.
        let hidden = |func: &Function| func.vis != crate::parse::Visibility::Public;
        if !matches!(given, Given::Object(_))
            && let Callee::Method(_, func) | Callee::Static { func, .. } = callee
            && hidden(func)
        {
            return Err(Refusal::at(
                "a private or protected method as the error handler, which PHP finds again where \
                 each message is raised",
                line,
            ));
        }
        if let Some(o) = given.object() {
            self.blocks.share(Value::Object(o));
        }
        Ok(Handler {
            given,
            callee,
            name,
            base,
        })
    }

    /// The string `v` an argument gives as the text of a message, as `f` reads it: a number or
    /// a bool written as text in coercive mode.
    fn message_given(&self, f: &[u8], v: Value, line: u32) -> Result<Vec<u8>, Refusal> {
        let strict = self.frames.last().is_some_and(|fr| fr.page.strict);
        Ok(match v {
            Value::Str(s) => self.blocks.bytes(s).to_vec(),
            Value::Array(_) => {
                return Err(Refusal::throws(
                    TYPE_ERROR,
                    format!(
                        "{}(): Argument #1 ($message) must be of type string, array given",
                        String::from_utf8_lossy(f)
                    ),
                    line,
                ));
            }
            v @ (Value::Int(_) | Value::Float(_) | Value::Bool(_)) if !strict => {
                match text_piece(&self.blocks, v, line)? {
                    Piece::Text(t) => t.bytes().to_vec(),
                    Piece::Str(s) => self.blocks.bytes(s).to_vec(),
                }
            }
            v => {
                return Err(Refusal::at(
                    format!(
                        "{}() given a message of {}",
                        String::from_utf8_lossy(f),
                        type_name(v)
                    ),
                    line,
                ));
            }
        })
    }

    /// The whole number argument `v` of `f` gives for its parameter `param` (#`n`), as PHP reads
    /// it in coercive mode: a numeric string's, or a bool's.
    fn int_arg(
        &self,
        f: &[u8],
        v: Value,
        (n, param): (u32, &str),
        line: u32,
    ) -> Result<i64, Refusal> {
        let strict = self.frames.last().is_some_and(|fr| fr.page.strict);
        let name = String::from_utf8_lossy(f);
        match v {
            Value::Int(i) => Ok(i),
            Value::Bool(b) if !strict => Ok(i64::from(b)),
            Value::Str(s) if !strict => match numeric(self.blocks.bytes(s)) {
                Numeric::Int(i) => Ok(i),
                Numeric::No => Err(Refusal::throws(
                    TYPE_ERROR,
                    format!("{name}(): Argument #{n} (${param}) must be of type int, string given"),
                    line,
                )),
                _ => Err(Refusal::at(
                    format!("{name}() given a ${param} other than a whole number"),
                    line,
                )),
            },
            v => Err(Refusal::at(
                format!("{name}() given a ${param} of {}", type_name(v)),
                line,
            )),
        }
    }

    /// The answer to `ask`, called as `f` with `args`: none where it threw a throwable it was
    /// given.
    pub(super) fn errors_answer(
        &mut self,
        ask: Ask,
        f: &'static [u8],
        args: &[Value],
        line: u32,
    ) -> Result<Option<Answered>, Refusal> {
        match ask {
            Ask::Assert => Ok(self.assert_answer(f, args, line)?.map(Answered::Value)),
            Ask::AssertOptions => Ok(Some(Answered::Value(self.assert_options(f, args, line)?))),
            Ask::ExceptionHandler => {
                arity(f, args.len(), (0, 0), line)?;
                let h = self.exception_handler;
                self.blocks.share(h);
                Ok(Some(Answered::Value(h)))
            }
            ask => self.errors_value(ask, f, args, line).map(Some),
        }
    }

    /// Whether `zend.assertions` runs assertions now: above 0; at 0 they are skipped, and below
    /// 0 they are compiled out, which no page can change.
    pub(super) fn assertions_run(&self) -> bool {
        self.setting_int(b"zend.assertions") > 0
    }

    /// `assert($assertion, $description)`, its description given it as PHP compiles it where the
    /// page gave none: `true` where `assert.active` is off or the assertion holds; where it
    /// fails, its description thrown as an `AssertionError`, or as itself where it is a
    /// throwable, or, with `assert.exception` off, PHP's warning raised and `false`.
    fn assert_answer(
        &mut self,
        f: &'static [u8],
        args: &[Value],
        line: u32,
    ) -> Result<Option<Value>, Refusal> {
        // A call PHP's compiler did not see as `assert()`, of a value, checks the settings first.
        if !self.assertions_run() || !self.setting_on(b"assert.active") {
            return Ok(Some(Value::Bool(true)));
        }
        arity(f, args.len(), (1, 2), line)?;
        let strict = self.frames.last().is_some_and(|fr| fr.page.strict);
        let given = |what: &str| {
            Refusal::throws(
                TYPE_ERROR,
                format!(
                    "assert(): Argument #2 ($description) must be of type Throwable|string|null, \
                     {what} given"
                ),
                line,
            )
        };
        let description = match args.get(1).copied() {
            None | Some(Value::Null) => Description::None,
            Some(Value::Str(s)) => Description::Text(self.blocks.bytes(s).to_vec()),
            Some(Value::Object(o)) if crate::throwables::is_throwable(self.blocks.class_of(o)) => {
                Description::Throwable(o)
            }
            Some(Value::Object(o)) if crate::value::stringable(&self.blocks, o) => {
                return Err(Refusal::at(crate::value::UNCALLED_TO_STRING, line));
            }
            Some(v @ (Value::Object(_) | Value::Array(_))) => {
                return Err(given(&given_name(&self.blocks, v)));
            }
            Some(v) if strict => return Err(given(&given_name(&self.blocks, v))),
            Some(v) => match text_piece(&self.blocks, v, line)? {
                Piece::Text(t) => Description::Text(t.bytes().to_vec()),
                Piece::Str(s) => Description::Text(self.blocks.bytes(s).to_vec()),
            },
        };
        if truthy(&self.blocks, args[0], line)? {
            return Ok(Some(Value::Bool(true)));
        }
        if !self
            .setting(b"assert.callback")
            .unwrap_or_default()
            .is_empty()
        {
            return Err(Refusal::at(
                "a failed assertion with assert.callback set, a callback PHP calls",
                line,
            ));
        }
        let text = match description {
            Description::Throwable(o) => {
                self.blocks.share(Value::Object(o));
                self.raise(o);
                return Ok(None);
            }
            Description::Text(t) => Some(t),
            Description::None => None,
        };
        if self.setting_on(b"assert.exception") {
            let mut r = Refusal::throws(b"AssertionError", text.unwrap_or_default(), line);
            if let Some(t) = r.thrown.as_mut() {
                t.code = 1;
            }
            return Err(r);
        }
        if self.setting_on(b"assert.warning") {
            let said = match text {
                Some(t) => [&b"assert(): "[..], &t, b" failed"].concat(),
                None => b"assert(): Assertion failed".to_vec(),
            };
            self.raise_error(E_WARNING, &said, line)?;
        }
        Ok(Some(Value::Bool(false)))
    }

    /// `assert_options($option, $value)`, which PHP deprecates: the setting the option names, as
    /// an int, or the callback's name or null; set for the request where a value is given.
    fn assert_options(
        &mut self,
        f: &'static [u8],
        args: &[Value],
        line: u32,
    ) -> Result<Value, Refusal> {
        self.raise_error(
            E_DEPRECATED,
            b"Function assert_options() is deprecated since 8.3",
            line,
        )?;
        arity(f, args.len(), (1, 2), line)?;
        let strict = self.frames.last().is_some_and(|fr| fr.page.strict);
        let given = |b: &Blocks, v: Value| {
            Refusal::throws(
                TYPE_ERROR,
                format!(
                    "assert_options(): Argument #1 ($option) must be of type int, {} given",
                    given_name(b, v)
                ),
                line,
            )
        };
        let option = match args[0] {
            Value::Int(n) => n,
            v if strict => return Err(given(&self.blocks, v)),
            Value::Bool(b) => i64::from(b),
            Value::Float(x) if x.fract() == 0.0 && x.abs() < 9.0e15 => x as i64,
            Value::Str(s) => match numeric(self.blocks.bytes(s)) {
                Numeric::Int(n) => n,
                Numeric::No => return Err(given(&self.blocks, args[0])),
                _ => {
                    return Err(Refusal::at(
                        "assert_options() given an option other than a whole number",
                        line,
                    ));
                }
            },
            v @ (Value::Array(_) | Value::Object(_)) => return Err(given(&self.blocks, v)),
            _ => {
                return Err(Refusal::at(
                    "assert_options() given an option other than an int",
                    line,
                ));
            }
        };
        let Some(name) = assert_option(option) else {
            return Err(Refusal::throws(
                b"ValueError",
                "assert_options(): Argument #1 ($option) must be an ASSERT_* constant",
                line,
            ));
        };
        let old = self.setting(name).unwrap_or_default().to_vec();
        let answer = match name {
            b"assert.callback" if old.is_empty() => Value::Null,
            b"assert.callback" => self.string(&old),
            _ => Value::Int(i64::from(crate::ini::on(&old))),
        };
        let Some(&v) = args.get(1) else {
            return Ok(answer);
        };
        let value = match v {
            Value::Array(_) => {
                self.raise_error(E_WARNING, b"Array to string conversion", line)?;
                b"Array".to_vec()
            }
            v => match text_piece(&self.blocks, v, line)? {
                Piece::Text(t) => t.bytes().to_vec(),
                Piece::Str(s) => self.blocks.bytes(s).to_vec(),
            },
        };
        let shown = String::from_utf8_lossy(name);
        if crate::ini::assert_deprecated(&shown, &value)
            && matches!(name, b"assert.bail" | b"assert.callback")
        {
            return Err(Refusal::at(
                format!(
                    "assert_options() setting {shown} to {:?}, which whp does not honour yet",
                    String::from_utf8_lossy(&value)
                ),
                line,
            ));
        }
        self.set_for_request(name, value);
        Ok(answer)
    }

    /// Raises, before the page's first byte, the deprecations PHP raises at startup for the
    /// settings the process was given, in the forms the errors' settings show them in: shown
    /// only where `display_startup_errors` is on as well, and logged where they are not shown or
    /// where `log_errors` says.
    pub(super) fn startup_raised(&mut self, sink: &mut dyn Write) -> Result<(), Refusal> {
        let process = self.process_settings();
        for name in process.deprecated() {
            if self.level() & E_DEPRECATED == 0 {
                continue;
            }
            let text = format!("PHP Startup: {name} INI setting is deprecated");
            let shown =
                self.display_errors() != Display::Off && self.setting_on(b"display_startup_errors");
            if !shown || self.setting_on(b"log_errors") {
                if !self.setting(b"error_log").unwrap_or_default().is_empty() {
                    return Err(Refusal::at(
                        format!("the deprecation PHP logs at startup to error_log: {text}"),
                        0,
                    ));
                }
                let logged = [
                    &b"PHP Deprecated:  "[..],
                    text.as_bytes(),
                    b" in Unknown on line 0",
                ];
                self.log(logged.concat(), 0)?;
            }
            if shown && self.html_errors {
                return Err(Refusal::at(
                    format!("the deprecation PHP prints at startup under html_errors: {text}"),
                    0,
                ));
            }
            if shown {
                self.displayed(b"Deprecated", text.as_bytes(), b"Unknown", 0, None);
            }
        }
        match self.put_raised(sink, 0)? {
            None => Ok(()),
            Some(_) => Err(Refusal::at("a line logged to a file at startup", 0)),
        }
    }

    /// The answer to `ask`, one of the functions that read or raise messages, called as `f` with
    /// `args`.
    fn errors_value(
        &mut self,
        ask: Ask,
        f: &'static [u8],
        args: &[Value],
        line: u32,
    ) -> Result<Answered, Refusal> {
        let value = match ask {
            Ask::Assert | Ask::AssertOptions | Ask::ExceptionHandler => {
                unreachable!("answered by errors_answer")
            }
            Ask::GetLast => {
                arity(f, args.len(), (0, 0), line)?;
                let Some(last) = self.last_error.clone() else {
                    return Ok(Answered::Value(Value::Null));
                };
                // PHP's trace holds the calls' arguments past their calls: whp keeps it only for a
                // fatal error it has printed.
                let trace = self.errors.last_trace.filter(|_| self.errors.traced);
                if self.errors.traced && trace.is_none() {
                    return Err(Refusal::at(
                        "error_get_last() after an E_USER_ERROR raised under \
                         fatal_error_backtraces, whose trace PHP keeps with it",
                        line,
                    ));
                }
                let d = self.blocks.current_block();
                let a = self.blocks.new_array(d);
                let text = Value::Str(self.blocks.adopt(d, last.text));
                let file = Value::Str(self.blocks.adopt(d, last.file));
                let entries = [
                    (&b"type"[..], Value::Int(last.level)),
                    (b"message", text),
                    (b"file", file),
                    (b"line", Value::Int(i64::from(last.line))),
                ];
                for (k, v) in entries {
                    self.blocks.set(a, Key::Str(Str::Page(k)), v, line)?;
                }
                if let Some(t) = trace {
                    self.blocks.share(t);
                    self.blocks.set(a, Key::Str(Str::Page(b"trace")), t, line)?;
                }
                Value::Array(a)
            }
            Ask::ClearLast => {
                arity(f, args.len(), (0, 0), line)?;
                self.last_error = None;
                self.blocks.memory_last_error(None);
                Value::Null
            }
            Ask::Trigger => {
                arity(f, args.len(), (1, 2), line)?;
                let text = self.message_given(f, args[0], line)?;
                let level = match args.get(1) {
                    None => E_USER_NOTICE,
                    Some(&v) => self.int_arg(f, v, (2, "error_level"), line)?,
                };
                // The arguments as the call took them, which its trace shows: the message as a
                // string, the level as given.
                let mut passed = vec![Passed::Text(text.clone())];
                match args.get(1) {
                    Some(&Value::Str(s)) => {
                        passed.push(Passed::Text(self.blocks.bytes(s).to_vec()))
                    }
                    Some(&v) => passed.push(Passed::Plain(v)),
                    None => {}
                }
                match level {
                    E_USER_WARNING | E_USER_NOTICE | E_USER_DEPRECATED => {}
                    E_USER_ERROR => {
                        let text = "Passing E_USER_ERROR to trigger_error() is deprecated since \
                                    8.4, throw an exception or call exit with a string message \
                                    instead";
                        self.raised_inside((f, &passed), E_DEPRECATED, text.as_bytes(), line)?;
                        // PHP calls the handler with what it took before the fatal error ends
                        // the request; whp calls it after the call.
                        if !self.handles(E_USER_ERROR) && !self.errors.due.is_empty() {
                            return Err(Refusal::at(
                                format!(
                                    "{}() at E_USER_ERROR, fatal, after a message the error \
                                     handler takes",
                                    String::from_utf8_lossy(f)
                                ),
                                line,
                            ));
                        }
                    }
                    _ => {
                        return Err(Refusal::throws(
                            b"ValueError",
                            format!(
                                "{}(): Argument #2 ($error_level) must be one of E_USER_ERROR, \
                                 E_USER_WARNING, E_USER_NOTICE, or E_USER_DEPRECATED",
                                String::from_utf8_lossy(f)
                            ),
                            line,
                        ));
                    }
                }
                self.raised_inside((f, &passed), level, &text, line)?;
                Value::Bool(true)
            }
            Ask::SetHandler => {
                arity(f, args.len(), (1, 2), line)?;
                let handler = match args[0] {
                    Value::Null => None,
                    v => Some(self.handler_of(v, line)?),
                };
                let mask = match args
                    .get(1)
                    .map(|&v| self.int_arg(f, v, (2, "error_levels"), line))
                {
                    None => crate::ini::E_ALL,
                    Some(Ok(mask)) => mask,
                    Some(Err(r)) => {
                        self.handler_gone(handler);
                        return Err(r);
                    }
                };
                let before = self.errors.current.take();
                let given = self.handler_value(before.as_ref(), line);
                self.errors.stack.push((before, self.errors.mask));
                self.errors.current = handler;
                self.errors.mask = mask;
                given?
            }
            Ask::RestoreHandler => {
                arity(f, args.len(), (0, 0), line)?;
                let gone = self.errors.current.take();
                self.handler_gone(gone);
                if let Some((h, mask)) = self.errors.stack.pop() {
                    self.errors.current = h;
                    self.errors.mask = mask;
                }
                Value::Bool(true)
            }
            Ask::GetHandler => {
                arity(f, args.len(), (0, 0), line)?;
                let current = self.errors.current.take();
                let given = self.handler_value(current.as_ref(), line);
                self.errors.current = current;
                given?
            }
            Ask::Log => return self.error_log(f, args, line),
        };
        Ok(Answered::Value(value))
    }

    /// What `set_error_handler` and `get_error_handler` give for the handler `h`: the callable as
    /// the page gave it, or null.
    fn handler_value(&mut self, h: Option<&Handler>, line: u32) -> Result<Value, Refusal> {
        let Some(h) = h else {
            return Ok(Value::Null);
        };
        let d = self.blocks.current_block();
        Ok(match &h.given {
            Given::Name(n) => Value::Str(self.blocks.adopt(d, n.clone())),
            Given::Object(o) => {
                self.blocks.share(Value::Object(*o));
                Value::Object(*o)
            }
            Given::Pair(first, method) => {
                let first = match first {
                    Ok(o) => {
                        self.blocks.share(Value::Object(*o));
                        Value::Object(*o)
                    }
                    Err(c) => Value::Str(self.blocks.adopt(d, c.clone())),
                };
                let method = Value::Str(self.blocks.adopt(d, method.clone()));
                let a = self.blocks.new_array(d);
                self.blocks.set(a, Key::Int(0), first, line)?;
                self.blocks.set(a, Key::Int(1), method, line)?;
                Value::Array(a)
            }
        })
    }

    /// `error_log($message, $message_type, $destination, $additional_headers)`: type 0 to the
    /// log `error_log` names, as a message is logged; 3 appended to the file the destination
    /// names, as it is, the request waiting on the host for it; 4 to PHP's own log.
    fn error_log(&mut self, f: &[u8], args: &[Value], line: u32) -> Result<Answered, Refusal> {
        arity(f, args.len(), (1, 4), line)?;
        let text = self.message_given(f, args[0], line)?;
        let kind = match args.get(1) {
            None => 0,
            Some(&v) => self.int_arg(f, v, (2, "message_type"), line)?,
        };
        let to = match args.get(2) {
            None | Some(Value::Null) => None,
            Some(&Value::Str(s)) => Some(self.blocks.bytes(s).to_vec()),
            Some(&v) => {
                return Err(Refusal::at(
                    format!("error_log() given a destination of {}", type_name(v)),
                    line,
                ));
            }
        };
        match kind {
            1 => return Err(Refusal::at("error_log() sending its message by mail", line)),
            2 => {
                return Err(Refusal::throws(
                    b"ValueError",
                    "TCP/IP option is not available for error logging",
                    line,
                ));
            }
            3 => {
                let path = to.unwrap_or_default();
                if path.is_empty() {
                    return Err(Refusal::throws(
                        b"ValueError",
                        "Path must not be empty",
                        line,
                    ));
                }
                match stream_scheme(&path) {
                    None => {}
                    Some(b"php") if path == b"php://stdout" && !self.is_served() => {
                        self.errors.outs.push_back(Out::Page(text));
                        return Ok(Answered::Value(Value::Bool(true)));
                    }
                    Some(b"php") if path == b"php://stderr" && !self.is_served() => {
                        self.errors.outs.push_back(Out::Stderr(text));
                        return Ok(Answered::Value(Value::Bool(true)));
                    }
                    Some(_) => {
                        return Err(Refusal::at(
                            format!(
                                "error_log() to the stream {}",
                                String::from_utf8_lossy(&path)
                            ),
                            line,
                        ));
                    }
                }
                let to = self.in_cwd(&path);
                // PHP's streams open a file through the links its path names, and a process's
                // own descriptors link to no path a stream opens.
                let own = [&b"/dev/std"[..], b"/dev/fd/", b"/proc/self/fd/"];
                if own.iter().any(|p| to.starts_with(p)) {
                    return Err(Refusal::at(
                        format!(
                            "error_log() to {}, which PHP's streams open through the link it is",
                            String::from_utf8_lossy(&path)
                        ),
                        line,
                    ));
                }
                self.errors.appending = Some(Appending::Call { path, line });
                return Ok(Answered::Wait(Wait::Append {
                    path: to,
                    bytes: text,
                    mode: 0o666,
                }));
            }
            4 => {
                let out = self.sapi_logged(&text);
                self.errors.outs.push_back(Out::Stderr(out));
            }
            _ => self.log(text, line)?,
        }
        Ok(Answered::Value(Value::Bool(true)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_written_as_php_writes_it_in_its_logs() {
        // 2026-11-28 19:44:29 UTC, a Saturday.
        let t = 1_795_895_069;
        assert_eq!(file_date(t), "[28-Nov-2026 19:44:29 UTC] ");
        assert_eq!(server_date(t), "[Sat Nov 28 19:44:29 2026] ");
        assert_eq!(server_date(0), "[Thu Jan  1 00:00:00 1970] ");
        // 2024-02-29 00:00:00 UTC, a Thursday.
        assert_eq!(file_date(1_709_164_800), "[29-Feb-2024 00:00:00 UTC] ");
    }
}
