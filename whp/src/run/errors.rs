// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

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
pub(crate) const E_WARNING: i64 = 2;
pub(crate) const E_USER_ERROR: i64 = 256;
pub(crate) const E_USER_WARNING: i64 = 512;
pub(crate) const E_USER_NOTICE: i64 = 1024;
pub(crate) const E_DEPRECATED: i64 = 8192;
pub(crate) const E_USER_DEPRECATED: i64 = 16384;

/// The levels `@` leaves reported: `E_ERROR`, `E_PARSE`, `E_CORE_ERROR`, `E_COMPILE_ERROR`,
/// `E_USER_ERROR` and `E_RECOVERABLE_ERROR`.
const FATAL_LEVELS: i64 = 4437;

/// The levels no error handler is called for: `E_ERROR`, `E_PARSE`, `E_CORE_ERROR`,
/// `E_CORE_WARNING`, `E_COMPILE_ERROR` and `E_COMPILE_WARNING`.
const UNHANDLED: i64 = 1 | 4 | 16 | 32 | 64 | 128;

/// The permissions PHP gives a log file it makes, its `error_log_mode`.
const LOG_MODE: u32 = 0o644;

/// A message raised: its level, its text, and the file and line it names. The last one recorded is
/// what `error_get_last()` gives.
#[derive(Debug, Clone)]
pub(super) struct Last {
    level: i64,
    text: Vec<u8>,
    file: Vec<u8>,
    line: u32,
}

/// A message as PHP shows it: on stderr, or in the page.
pub(super) enum Shown {
    Stderr(Vec<u8>),
    Page(Vec<u8>),
}

/// An `@` whose operand runs: the level it began at, and the level it set.
#[derive(Debug, Clone, Copy)]
pub(super) struct Silence {
    began: i64,
    set: i64,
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
    /// instruction, each with the number of frames there were when it was raised, and the
    /// instruction of that frame it waits to run first where there is one.
    due: VecDeque<(Last, usize, Option<usize>)>,
    /// The handlers running, the innermost last: the message each was called for, and the
    /// handler it is, set again once it returns unless it set another.
    running: Vec<(Last, Option<Handler>)>,
    outs: VecDeque<Out>,
    appending: Option<Appending>,
    /// How the host's append went: done, or the system's error number.
    pub(super) appended: Option<Result<(), Option<i32>>>,
    /// Whether the request ended while its log waited on the host.
    done: bool,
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
        _ => return None,
    })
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
    (year, month, day, rest / 3_600, rest / 60 % 60, rest % 60, weekday)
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
        self.silences.push(Silence { began, set });
        self.level_set = Some(set);
    }

    /// An `@` ends, the innermost: the level it began at comes back, unless its operand set
    /// another.
    pub(super) fn silence_ends(&mut self) {
        let s = self.silences.pop().expect("an @ under way");
        if self.level() == s.set {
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

    /// Whether the error handler takes a message of `level` now.
    fn handles(&self, level: i64) -> bool {
        self.errors.current.is_some() && self.errors.mask & level != 0 && level & UNHANDLED == 0
    }

    /// The request raises a message of `level` and `text` on `line` of the code running: the
    /// error handler is called with it before the next instruction where it takes its level;
    /// otherwise it is reported.
    pub(super) fn raise_error(&mut self, level: i64, text: &[u8], line: u32) -> Result<(), Refusal> {
        let (file, line): (&[u8], u32) = match self.frames.last() {
            Some(f) => (&f.page.path, line),
            None => (b"Unknown", 0),
        };
        let msg = Last {
            level,
            text: text.to_vec(),
            file: file.to_vec(),
            line,
        };
        if self.handles(level) {
            // A variable read whose value is assigned next PHP reads and assigns in one step, so
            // the handler is called once the assignment is made, and a throw out of it follows
            // the assignment.
            let assigned = self.frames.last().and_then(|f| {
                let read = matches!(f.pc.checked_sub(1).map(|p| f.code.ops[p]), Some(Op::Load(_)));
                let assigns = matches!(
                    f.code.ops.get(f.pc),
                    Some(
                        Op::Store(_)
                            | Op::StoreDim(_)
                            | Op::Compound { .. }
                            | Op::CompoundDim { .. }
                    )
                );
                (read && assigns).then_some(f.pc)
            });
            let depth = self.frames.len();
            self.errors.due.push_back((msg, depth, assigned));
            return Ok(());
        }
        self.report(msg)
    }

    /// Raises the warning `text` of PHP's request startup, before the page's first line: in no
    /// file, and for no handler.
    pub(super) fn raise_startup(&mut self, text: &[u8]) -> Result<(), Refusal> {
        self.report(Last {
            level: E_WARNING,
            text: [&b"PHP Request Startup: "[..], text].concat(),
            file: b"Unknown".to_vec(),
            line: 0,
        })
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
            [
                b"<br />\n<b>", kind, b"</b>:  ", text, b" in <b>", file, b"</b> on line <b>", n,
                b"</b><br />\n",
            ]
            .concat()
        } else {
            traced([b"\n", kind, b": ", text, b" in ", file, b" on line ", n, b"\n"].concat())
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

    /// A message no handler took: recorded for `error_get_last()`, and, where `error_reporting`
    /// reports its level and `ignore_repeated_errors` does not find it the last one again,
    /// logged as `log_errors` says and shown as `display_errors` and `html_errors` say.
    fn report(&mut self, msg: Last) -> Result<(), Refusal> {
        let repeated = self.setting_on(b"ignore_repeated_errors")
            && self.last_error.as_ref().is_some_and(|l| {
                l.text == msg.text
                    && (self.setting_on(b"ignore_repeated_source")
                        || (l.file == msg.file && l.line == msg.line))
            });
        let Last {
            level, line, ref text, ref file,
        } = msg;
        let (text, file) = (text.clone(), file.clone());
        self.blocks.memory_last_error(Some(text.len()));
        self.last_error = Some(msg);
        if level == E_USER_ERROR {
            return Err(Refusal::at(
                "E_USER_ERROR no error handler took, a fatal error PHP prints with its trace",
                line,
            ));
        }
        if repeated || self.level() & level == 0 {
            return Ok(());
        }
        let kind = kind_word(level);
        let n = line.to_string();
        let n = n.as_bytes();
        if self.setting_on(b"log_errors") {
            let logged = [b"PHP ", kind, b":  ", &text, b" in ", &file, b" on line ", n].concat();
            self.log(logged, line)?;
        }
        self.displayed(kind, &text, &file, line, None);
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
            return Err(Refusal::at("a message logged to syslog, as error_log says", line));
        }
        let zone = self.setting(b"date.timezone").unwrap_or_default();
        if !zone.is_empty() && zone != b"UTC" {
            return Err(Refusal::at(
                "a line logged to a file under a date.timezone other than UTC",
                line,
            ));
        }
        if self.setting(b"error_log_mode").is_some_and(|m| m != b"0644") {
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
    /// wrote before, and to stderr. At a line to append to a file, the request waits on the host
    /// to append it, and what follows it is written after.
    pub(super) fn put_raised(
        &mut self,
        sink: &mut dyn Write,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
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
        let line = self.frames.last().map_or(0, |f| f.code.lines[f.pc.saturating_sub(1)]);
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
            .is_some_and(|&(_, depth, at)| depth > n || (depth == n && after(at)))
            && !self.drives.last().is_some_and(|d| d.base == n)
    }
    /// The messages that wait on the error handler, given up: an `exit` left the instruction
    /// that raised them.
    pub(super) fn handler_dropped(&mut self) {
        self.errors.due.clear();
    }

    /// Calls the error handler with the next message that waits on it: with its level, its
    /// text, its file and its line, as a call from the code that raised it. While it runs, no
    /// handler takes a message.
    pub(super) fn handler_begins(&mut self, line: u32, sink: &mut dyn Write) -> Result<Flow, Refusal> {
        let (msg, ..) = self.errors.due.pop_front().expect("a message for the handler");
        let h = self.errors.current.take().expect("an error handler");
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
        self.errors.running.push((msg, Some(h)));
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
        let (msg, h) = self.errors.running.pop().expect("a handler running");
        self.handler_back(h);
        let declined = matches!(r, Value::Bool(false));
        self.blocks.release_temp(r);
        if declined {
            self.report(msg)?;
        }
        Ok(())
    }

    /// The handler running threw, or `exit` left it: it is the error handler again unless it set
    /// another.
    pub(super) fn handler_threw(&mut self) {
        if let Some((_, h)) = self.errors.running.pop() {
            self.handler_back(h);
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

    /// Every handler the request keeps let go of, as it ends.
    pub(super) fn handlers_released(&mut self) {
        let mut all: Vec<Option<Handler>> = vec![self.errors.current.take()];
        all.extend(std::mem::take(&mut self.errors.stack).into_iter().map(|(h, _)| h));
        all.extend(std::mem::take(&mut self.errors.running).into_iter().map(|(_, h)| h));
        for h in all {
            self.handler_gone(h);
        }
    }

    /// The objects the request's handlers hold.
    #[cfg(feature = "count")]
    pub(super) fn handler_roots(&self) -> Vec<Value> {
        let running = self.errors.running.iter().map(|(_, h)| h);
        std::iter::once(&self.errors.current)
            .chain(self.errors.stack.iter().map(|(h, _)| h))
            .chain(running)
            .filter_map(|h| h.as_ref().and_then(|h| h.given.object()))
            .map(Value::Object)
            .collect()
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
    fn int_arg(&self, f: &[u8], v: Value, (n, param): (u32, &str), line: u32) -> Result<i64, Refusal> {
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

    /// The answer to `ask`, called as `f` with `args`.
    pub(super) fn errors_answer(
        &mut self,
        ask: Ask,
        f: &'static [u8],
        args: &[Value],
        line: u32,
    ) -> Result<Answered, Refusal> {
        let value = match ask {
            Ask::GetLast => {
                arity(f, args.len(), (0, 0), line)?;
                let Some(last) = self.last_error.clone() else {
                    return Ok(Answered::Value(Value::Null));
                };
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
                match level {
                    E_USER_WARNING | E_USER_NOTICE | E_USER_DEPRECATED => {}
                    E_USER_ERROR if self.handles(E_USER_ERROR) => {
                        let text = "Passing E_USER_ERROR to trigger_error() is deprecated since \
                                    8.4, throw an exception or call exit with a string message \
                                    instead";
                        self.raise_error(E_DEPRECATED, text.as_bytes(), line)?;
                    }
                    E_USER_ERROR => {
                        return Err(Refusal::at(
                            format!(
                                "{}() at E_USER_ERROR, a fatal error PHP prints with its trace",
                                String::from_utf8_lossy(f)
                            ),
                            line,
                        ));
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
                self.raise_error(level, &text, line)?;
                Value::Bool(true)
            }
            Ask::SetHandler => {
                arity(f, args.len(), (1, 2), line)?;
                let handler = match args[0] {
                    Value::Null => None,
                    v => Some(self.handler_of(v, line)?),
                };
                let mask = match args.get(1).map(|&v| self.int_arg(f, v, (2, "error_levels"), line)) {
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
                    return Err(Refusal::throws(b"ValueError", "Path must not be empty", line));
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
