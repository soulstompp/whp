// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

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
}

impl Clock {
    /// `max_execution_time` set to `seconds`, the page's time counted again from now, as PHP
    /// counts it from where it is set.
    fn set(&mut self, seconds: i64) {
        self.seconds = seconds;
        self.limit = u64::try_from(seconds).ok().filter(|&s| s > 0).map(Duration::from_secs);
        self.ran = Duration::ZERO;
        self.resumed = Some(Instant::now());
        self.ticks = 0;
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
        format!("Maximum execution time of {} second{s} exceeded", self.seconds).into_bytes()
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
        let entered = self.frames.len() == depth + 1
            && top.kind == FrameKind::Function
            && top.pc == 0;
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
        let Some((file, at, trace)) = r.fatal.as_ref().and_then(|f| f.at.clone()) else {
            return Err(r.unthrown());
        };
        if r.fatal.as_ref().is_some_and(|f| f.discards) && self.buffer_may_hold() {
            return Err(Refusal::at(
                "a fatal error for memory while PHP's server holds the page in its output buffer, which it throws away",
                r.line,
            ));
        }
        let message = r.fatal.as_ref().map(|f| f.message.clone()).unwrap_or_default();
        let user = r.fatal.as_ref().is_some_and(|f| f.user);
        if self.display_errors() == Display::Off {
            self.server_error = !self.headers_sent();
        }
        // One PHP raises as it compiles a page prints its kind, and one the page raised is
        // reported at `E_USER_ERROR`.
        let compiled = r.compiled_how();
        let (kind, level): (&[u8], i64) = match compiled {
            Some(how) => (how.kind(), how.level()),
            None if user => (b"Fatal error", super::errors::E_USER_ERROR),
            None => (b"Fatal error", ini::E_ERROR),
        };
        // The trace goes under the message only under `fatal_error_backtraces`, where the error
        // has one; the HTML form shows it under a fatal error the page raised or one PHP raised
        // as it compiled the page above `E_ERROR`, and under none at `E_ERROR`.
        let traced = !trace.is_empty() && self.setting_on(b"fatal_error_backtraces");
        if self.reported(level) {
            if self.setting_on(b"log_errors") {
                let n = at.to_string();
                let mut logged = [
                    &b"PHP "[..], kind, b":  ", &message, b" in ", &file, b" on line ",
                    n.as_bytes(),
                ]
                .concat();
                if traced {
                    logged.extend_from_slice(b"\nStack trace:\n");
                    logged.extend_from_slice(&trace);
                }
                self.log(logged, r.line)?;
            }
            let shown = (traced && (level != ini::E_ERROR || !self.html_errors)).then_some(&trace[..]);
            self.displayed(kind, &message, &file, at, shown);
        }
        self.status = FATAL_STATUS;
        self.ended = true;
        self.put_at_end(sink, r.line)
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
            if self.blocks.memory_count().div_ceil(CHUNK).saturating_mul(CHUNK) + CHUNK > l {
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
