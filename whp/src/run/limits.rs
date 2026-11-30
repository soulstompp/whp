// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The request's two limits: `memory_limit`, held against whp's count of what PHP would hold,
//! and `max_execution_time`, against the time the page itself runs in the round's polls, its waits
//! left out; and the fatal error PHP prints where one of them stops the page.

use std::time::{Duration, Instant};

use super::throwing::Inside;
use super::*;
use crate::block::CHUNK;
use crate::ini;

/// The status PHP's process ends with after a fatal error.
const FATAL_STATUS: u8 = 255;

/// The most the request's blocks may hold, where the process may have no more than so much
/// address space: a third of it, the rest left to what a block takes as it grows. A block keeps
/// what PHP lets go of until it goes whole, so a page may hold far more in whp than PHP's count
/// of it; past this the allocator would end the process. Read once, from the process's limits;
/// none where the address space is unlimited.
fn own_ceiling() -> Option<usize> {
    static CEILING: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *CEILING.get_or_init(|| {
        let limits = std::fs::read_to_string("/proc/self/limits").ok()?;
        let line = limits
            .lines()
            .find(|l| l.starts_with("Max address space"))?;
        let soft = line
            .trim_start_matches("Max address space")
            .split_whitespace()
            .next()?;
        soft.parse::<usize>().ok().map(|n| n / 3)
    })
}

/// How often the clock is read: once a step into a loop or a call has been taken this many
/// times, and at the end of every call of a built-in.
const TICKS: u32 = 256;

/// The time the page itself has run, as `max_execution_time` counts it.
#[derive(Debug, Default)]
pub(super) struct Clock {
    /// `max_execution_time` in seconds, and as a time: none for 0.
    seconds: i64,
    limit: Option<Duration>,
    /// What the page ran in the polls before this one, since the limit was set.
    ran: Duration,
    /// When the poll running now began.
    resumed: Option<Instant>,
    /// The steps taken since the clock was last read.
    ticks: u32,
    /// Whether the limit has run out; and whether the time counted now is `hard_timeout`'s,
    /// which the shutdown functions run under once it has.
    ran_out: bool,
    hard: bool,
}

impl Clock {
    /// `max_execution_time` set to `seconds`, the page's time counted again from now, as PHP
    /// counts it from where it is set.
    fn set(&mut self, seconds: i64) {
        self.seconds = seconds;
        self.limit = u64::try_from(seconds)
            .ok()
            .filter(|&s| s > 0)
            .map(Duration::from_secs);
        self.ran = Duration::ZERO;
        self.resumed = Some(Instant::now());
        self.ticks = 0;
        self.hard = false;
    }

    /// The limit ran out, and the shutdown functions run: `hard_timeout`'s `seconds` are counted
    /// from now, none for 0.
    fn hard(&mut self, seconds: i64) {
        let limit = self.seconds;
        self.set(seconds);
        self.seconds = limit;
        self.hard = true;
    }

    /// A poll of the request begins, and ends.
    pub(super) fn poll_begins(&mut self) {
        self.resumed = Some(Instant::now());
    }

    pub(super) fn poll_ends(&mut self) {
        if let Some(t) = self.resumed.take() {
            self.ran += t.elapsed();
        }
    }

    /// Whether the page has run its limit, `weight` steps on.
    fn up(&mut self, weight: u32) -> bool {
        let Some(limit) = self.limit else {
            return false;
        };
        self.ticks = self.ticks.saturating_add(weight);
        if self.ticks < TICKS {
            return false;
        }
        self.ticks = 0;
        let now = self.resumed.map_or(Duration::ZERO, |t| t.elapsed());
        self.ran + now >= limit
    }

    /// PHP's message once the page has run its limit.
    fn message(&self) -> Vec<u8> {
        let s = if self.seconds == 1 { "" } else { "s" };
        format!(
            "Maximum execution time of {} second{s} exceeded",
            self.seconds
        )
        .into_bytes()
    }
}

/// `memory_limit`'s value as a limit in bytes: none for -1; what PHP refuses, warning, refused.
fn memory_limit_of(text: &[u8]) -> Result<Option<u64>, ()> {
    match ini::quantity(text) {
        Some(-1) => Ok(None),
        Some(n) if n >= CHUNK as i64 => Ok(Some(n as u64)),
        _ => Err(()),
    }
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// The request's limits as it begins, from its settings.
    pub(super) fn limits_begin(&mut self) {
        let limit = memory_limit_of(self.setting(b"memory_limit").unwrap_or_default())
            .unwrap_or(Some(crate::block::GUARD));
        self.blocks.memory_begins(limit);
        self.clock.set(self.setting_int(b"max_execution_time"));
    }

    /// `memory_limit` as the request has it now, read into its count.
    pub(super) fn memory_limit_read(&mut self) {
        if let Ok(limit) = memory_limit_of(self.setting(b"memory_limit").unwrap_or_default()) {
            self.blocks.memory_limit_set(limit);
        }
    }

    /// The poll of the request running now begins, and ends.
    pub(super) fn poll_begins(&mut self) {
        self.clock.poll_begins();
    }

    pub(super) fn poll_ends(&mut self) {
        self.clock.poll_ends();
    }

    /// Page `page` is about to run: PHP holds its compiled code.
    pub(super) fn page_runs(&mut self, page: &'static Page) {
        self.blocks
            .memory_page(std::ptr::from_ref(page) as usize, page.memory);
    }

    /// After each instruction: the count of the request's memory taken again where it is due, and
    /// the request refused where it is past the room `memory_limit` leaves.
    pub(super) fn memory_step(&mut self, line: u32) -> Result<(), Refusal> {
        if self.blocks.memory_due() {
            let mut also: Vec<Value> = self.stack.clone();
            also.extend(self.constants.values().copied());
            also.extend(self.consts.values().copied());
            self.blocks.memory_recount(&also);
        }
        if let Some(most) = own_ceiling()
            && self.blocks.live_bytes() > most
        {
            return Err(Refusal::at(
                format!(
                    "a request whose blocks hold more than {most} bytes, a third of the address \
                     space the process may have, keeping what PHP lets go of until its call or \
                     the request ends"
                ),
                line,
            ));
        }
        match self.blocks.memory_past() {
            Some(why) => Err(Refusal::at(why, line)),
            None => Ok(()),
        }
    }

    /// Whether the page has run past `max_execution_time` at a step into a loop or a call, or at
    /// the end of a built-in's call (`call`): PHP's fatal error there, made where it is met.
    pub(super) fn time_up(&mut self, call: Option<Inside<'_>>, line: u32) -> Option<Refusal> {
        let weight = if call.is_some() { TICKS } else { 1 };
        if !self.clock.up(weight) {
            return None;
        }
        if self.clock.hard {
            return Some(Refusal::at(
                "a shutdown function running past hard_timeout once max_execution_time has run \
                 out, where PHP's own timer stops it",
                line,
            ));
        }
        self.clock.ran_out = true;
        let r = Refusal::fatal(self.clock.message(), line);
        Some(self.fatal_traced(r, call, line))
    }

    /// After an instruction of the frame that was innermost at `depth`, at `pc`: where it stepped
    /// back into a loop, or into a call's first instruction, whether the page has run past
    /// `max_execution_time` there, PHP's fatal error at the line it goes on at.
    pub(super) fn stepped(&mut self, depth: usize, pc: usize) -> Option<Refusal> {
        self.clock.limit?;
        let top = self.frames.last()?;
        let back = self.frames.len() == depth && top.pc <= pc;
        let entered =
            self.frames.len() == depth + 1 && top.kind == FrameKind::Function && top.pc == 0;
        if !back && !entered {
            return None;
        }
        // A loop's jump back goes on, as PHP takes it, where the loop's body begins.
        let body = back
            .then(|| top.code.loops.iter().find(|&&(j, _)| j as usize == pc))
            .flatten()
            .map(|&(_, l)| l);
        let line = body.or_else(|| top.code.lines.get(top.pc).copied())?;
        self.time_up(None, line)
    }

    /// `max_execution_time` set while the page runs: its time counted again from here.
    pub(super) fn time_limit_set(&mut self, seconds: i64) {
        self.clock.set(seconds);
    }

    /// Fatal error `r`, raised on `line`, with the page and line PHP names and the trace of the
    /// calls in progress, the built-in call `call` names first where it was raised inside one.
    pub(super) fn fatal_traced(
        &mut self,
        mut r: Refusal,
        call: Option<Inside<'_>>,
        line: u32,
    ) -> Refusal {
        if r.fatal.as_ref().is_none_or(|f| f.at.is_some()) || self.frames.is_empty() {
            return r;
        }
        let class = crate::throwables::class(b"error").expect("PHP's Error");
        let o = match self.instantiate(class, line) {
            Ok(o) => o,
            Err(e) => return e,
        };
        if let Err(e) = self.made_throwable(o, call, line) {
            return e;
        }
        let mut trace = Vec::new();
        self.trace_text(o, &mut trace);
        // The trace's array, which `error_get_last()` gives with the error once it is printed.
        let kept = self.own_prop(o, crate::throwables::TRACE);
        self.blocks.share(kept);
        let kept = self.blocks.settle(kept, Home::REQUEST);
        if let Some(old) = self.fatal_trace.replace(kept) {
            self.blocks.release_temp(old);
        }
        let (page, at) = self.thrown_at(self.frames.len() - 1, line);
        self.blocks.release(Value::Object(o));
        if let Some(f) = r.fatal.as_mut() {
            if !f.calls
                && let Some(end) = trace.iter().position(|&c| c == b'\n')
            {
                trace.truncate(end);
                trace.extend_from_slice(b"\n#1 {main}");
            }
            f.at = Some((page.path.to_vec(), at, trace));
        }
        r
    }

    /// Fatal error `r` as PHP prints it, shown, logged, or neither, as the errors' settings say
    /// now; the request ends there with no destructor and no `finally` run. One whp could not
    /// place is refused. Where its line of the log is appended to a file, the request waits on
    /// the host for it, and is done once it is written.
    pub(super) fn fatal_printed(
        &mut self,
        r: Refusal,
        sink: &mut dyn Write,
    ) -> Result<Option<Wait>, Refusal> {
        let Some((mut file, mut at, trace)) = r.fatal.as_ref().and_then(|f| f.at.clone()) else {
            return Err(r.unthrown());
        };
        if r.fatal.as_ref().is_some_and(|f| f.discards) && self.buffer_may_hold() {
            return Err(Refusal::at(
                "a fatal error for memory while PHP's server holds the page in its output buffer, which it throws away",
                r.line,
            ));
        }
        let mut message = r
            .fatal
            .as_ref()
            .map(|f| f.message.clone())
            .unwrap_or_default();
        let user = r.fatal.as_ref().is_some_and(|f| f.user);
        if self.display_errors() == Display::Off {
            self.server_error = !self.headers_sent();
        }
        // One PHP raises as it compiles a page prints its kind, and one the page raised is
        // reported at `E_USER_ERROR`.
        let mut compiled = r.compiled_how();
        let (kind, mut level): (&[u8], i64) = match compiled {
            Some(how) => (how.kind(), how.level()),
            None if user => (b"Fatal error", super::errors::E_USER_ERROR),
            None => (b"Fatal error", ini::E_ERROR),
        };
        // After an error PHP raised as it compiled a page, every fatal error but one PHP raises
        // as it reads a page's grammar is reported at its level and printed with its message,
        // file and line, under the trace of its own place.
        let grammar = matches!(
            compiled,
            Some(crate::Compiled::Untraced | crate::Compiled::Parse)
        );
        match &self.compile_fatal {
            Some(_) if grammar => {}
            Some((l, m, f, a)) => {
                (level, message, file, at) = (*l, m.clone(), f.clone(), *a);
                compiled = None;
            }
            None if r.fatal.as_ref().is_some_and(|f| f.compiling) => {
                self.compile_fatal = Some((level, message.clone(), file.clone(), at));
            }
            None => {}
        }
        // The trace goes under the message only under `fatal_error_backtraces`, where the error
        // has one; the HTML form shows it under a fatal error the page raised or one PHP raised
        // as it compiled the page above `E_ERROR`, and under none at `E_ERROR`.
        let traced = !trace.is_empty() && self.setting_on(b"fatal_error_backtraces");
        if self.reported(level) {
            if self.setting_on(b"log_errors") {
                let n = at.to_string();
                let mut logged = [
                    &b"PHP "[..],
                    kind,
                    b":  ",
                    &message,
                    b" in ",
                    &file,
                    b" on line ",
                    n.as_bytes(),
                ]
                .concat();
                if traced {
                    logged.extend_from_slice(b"\nStack trace:\n");
                    logged.extend_from_slice(&trace);
                }
                self.log(logged, r.line)?;
            }
            let shown =
                (traced && (level != ini::E_ERROR || !self.html_errors)).then_some(&trace[..]);
            // The HTML form writes a parse error's message as HTML, and any other as it is.
            let escaped;
            let said: &[u8] = match compiled {
                Some(crate::Compiled::Parse) if self.html_errors => {
                    let mut out = Vec::with_capacity(message.len());
                    super::traces::html(&message, &mut out);
                    escaped = out;
                    &escaped
                }
                _ => &message,
            };
            self.displayed(kind, said, &file, at, shown);
        }
        self.status = FATAL_STATUS;
        // The shutdown functions run after it, unless it was raised in one or once the
        // request's end had begun; after a page `auto_append_file` names that fails as it is
        // compiled, with no frame left, too.
        if !self.shutting && self.ending.is_none() && self.shut < self.shutdowns.len() {
            let calls = r.fatal.as_ref().is_some_and(|f| f.calls);
            let traced = calls
                && !matches!(
                    compiled,
                    Some(crate::Compiled::Untraced | crate::Compiled::Parse)
                )
                && self.setting_on(b"fatal_error_backtraces");
            // Raised with no frame left, its trace is empty.
            if traced && self.frames.is_empty() && self.fatal_trace.is_none() {
                let empty = self.blocks.new_array(Home::REQUEST);
                self.fatal_trace = Some(Value::Array(empty));
            }
            self.fatal_recorded(level, message, file, at, traced);
            self.fatal_gives_up(r.line)?;
            return self.put_raised(sink, r.line);
        }
        self.ended = true;
        self.put_at_end(sink, r.line)
    }

    /// Fatal error `text` at `level`, at `line` of `file`, recorded for `error_get_last()`,
    /// with the trace it was placed with where `traced`.
    fn fatal_recorded(
        &mut self,
        level: i64,
        text: Vec<u8>,
        file: Vec<u8>,
        line: u32,
        traced: bool,
    ) {
        self.blocks.memory_last_error(Some(text.len()));
        self.last_error = Some(errors::Last::new(level, text, file, line));
        let trace = self.fatal_trace.take();
        self.errors_traced(traced, trace);
    }

    /// After a fatal error, the frames in progress are given up for the shutdown functions, as
    /// `exit` unwinds them, with no destructor and no `finally` run: no object alive now has its
    /// destructor run, and what a frame held PHP never lets go of.
    fn fatal_gives_up(&mut self, line: u32) -> Result<(), Refusal> {
        if self.blocks.destructor_due() || self.collection.is_some() {
            return Err(Refusal::at(
                "a fatal error while a destructor waits to run, before the shutdown functions",
                line,
            ));
        }
        let before = self.memory_now();
        let pins = self.blocks.fatal_pins();
        self.fatal_end = Some((pins, before));
        // An `@` under way stays as it set the level: nothing ends it.
        self.silences_dropped();
        self.handler_dropped();
        // Once `max_execution_time` has run out, the shutdown functions run under
        // `hard_timeout`.
        if std::mem::take(&mut self.clock.ran_out) {
            let hard = self.setting_int(b"hard_timeout");
            self.clock.hard(hard);
        }
        let (page, at) = match self.frames.last() {
            Some(top) => (top.page, top.code.lines[top.pc.saturating_sub(1)]),
            None => self.end_at.expect("a request started"),
        };
        self.exit(FATAL_STATUS, page, at);
        Ok(())
    }

    /// Once the frames a fatal error left are given up: each object a frame held stays held to
    /// the request's end, and the others are given back; what the frames held of the request's
    /// memory stays counted.
    pub(super) fn fatal_given_up(&mut self) {
        let Some((pins, before)) = self.fatal_end.take() else {
            return;
        };
        for (o, held) in pins {
            match self.blocks.object_holders(o) > held {
                true => self.blocks.release_temp(Value::Object(o)),
                false => self.fatal_kept.push(o),
            }
        }
        let after = self.memory_now();
        self.blocks.memory_kept(before.saturating_sub(after));
    }

    /// The count of the request's memory, taken again now.
    fn memory_now(&mut self) -> u64 {
        let mut also: Vec<Value> = self.stack.clone();
        also.extend(self.constants.values().copied());
        also.extend(self.consts.values().copied());
        self.blocks.memory_recount(&also);
        self.blocks.memory_count()
    }

    /// `ini_set` of `memory_limit` to `value`, which it held as `current`: the value it had
    /// before where PHP takes it; `false` where PHP keeps the one it had below the memory in use,
    /// where its warning is not seen; refused where PHP warns, and where whp cannot tell that
    /// PHP's memory in use is below it.
    pub(super) fn set_memory_limit(
        &mut self,
        f: &str,
        value: &[u8],
        current: Option<&[u8]>,
        line: u32,
    ) -> Result<Option<Value>, Refusal> {
        let shown = String::from_utf8_lossy(value).into_owned();
        let warns = |why: &str| {
            Err(Refusal::at(
                format!("{f}() of memory_limit to {shown:?}, {why}, which PHP warns about"),
                line,
            ))
        };
        let most = self.setting(b"max_memory_limit").map(<[u8]>::to_vec);
        let most = match most.as_deref().map(memory_limit_of) {
            None | Some(Ok(None)) => None,
            Some(Ok(Some(m))) => Some(m),
            Some(Err(())) => return warns("under a max_memory_limit PHP does not read"),
        };
        let limit = match ini::quantity(value) {
            None => return warns("a quantity PHP does not read"),
            Some(-1) => None,
            Some(n) if n < 0 => return warns("a quantity out of range"),
            Some(n) => Some(n as u64),
        };
        match (limit, most) {
            (None, Some(_)) => return warns("past max_memory_limit"),
            (Some(l), Some(m)) if l > m => return warns("past max_memory_limit"),
            _ => {}
        }
        if let Some(l) = limit {
            if l < CHUNK {
                // PHP holds a chunk of its memory at least, so it keeps the limit it had.
                if self.warning_seen() {
                    return warns("below the memory PHP has in use");
                }
                return Ok(Some(Value::Bool(false)));
            }
            if self
                .blocks
                .memory_count()
                .div_ceil(CHUNK)
                .saturating_mul(CHUNK)
                + CHUNK
                > l
            {
                return Err(Refusal::at(
                    format!(
                        "{f}() of memory_limit to {shown:?}, near the memory in use, where whp \
                         cannot tell whether PHP takes it"
                    ),
                    line,
                ));
            }
        }
        self.blocks.memory_limit_set(limit);
        let _ = current;
        Ok(None)
    }

    /// Whether PHP's warning at the instruction running now would be seen: reported, and shown
    /// or logged.
    fn warning_seen(&self) -> bool {
        self.reported(crate::text::E_WARNING)
            && (self.display_errors() != Display::Off || self.setting_on(b"log_errors"))
    }
}
