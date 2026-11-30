// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! What PHP would hold for what a request makes, counted never below PHP's own count, against
//! `memory_limit`. Each string, array, object and reference is counted at the size PHP's allocator
//! gives it, rounded up; each call at the most its frame takes; each page at the most its compiled
//! code takes. What the request makes is added as it is made; what it lets go of is taken off
//! only when the count is taken again from what the request still holds, which it is once what
//! was made since may have used half the room left.

use std::any::{Any, TypeId};

use hashbrown::HashSet;

use super::{Array, Blocks};
use crate::Refusal;
use crate::value::{Key, Slot, Span, Str, Value};

/// The sizes PHP's allocator gives a small piece, smallest first.
const BINS: [u64; 30] = [
    8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 448, 512, 640,
    768, 896, 1024, 1280, 1536, 1792, 2048, 2560, 3072,
];

/// The page a larger piece is made of, in whole pages, and what PHP keeps beside the largest.
const PAGE: u64 = 4096;
const HUGE_HEAD: u64 = 24;

/// The memory PHP takes from the system at a time for its pieces, and the least it holds.
pub(crate) const CHUNK: u64 = 2 * 1024 * 1024;

/// What PHP holds for a string beside its bytes.
const STRING_HEAD: u64 = 33;

/// What PHP holds for an array beside its elements, for each element of a list, beside a list's
/// elements, and for each element of a table of keys.
const ARRAY_HEAD: u64 = 56;
const LIST_SLOT: u64 = 16;
const LIST_HEAD: u64 = 8;
const TABLE_SLOT: u64 = 40;

/// The fewest places PHP gives an array's elements.
const FIRST_PLACES: u64 = 8;

/// What PHP holds for an object beside its declared properties, and for each.
const OBJECT_HEAD: u64 = 40;
const PROPERTY: u64 = 16;

/// What PHP holds for a reference.
const REFERENCE: u64 = 32;

/// What PHP holds for a closure bound to a class beside the variables it took and its statics,
/// which take a table of their own once there is one.
const CLOSURE: u64 = 408;

/// What PHP holds for a generator beside its frame, which it holds until the generator finishes.
const GENERATOR: u64 = 320;

/// What PHP holds for an object of one of PHP's classes whose state is whp's own, beside the
/// object itself: a `HashContext` of the largest algorithm, each engine, and a `Randomizer`
/// with the engine it makes where it is given none.
const HASH_CONTEXT: u64 = 952;
const MT19937: u64 = 2600;
const PCG: u64 = 56;
const XOSHIRO: u64 = 72;
const SECURE: u64 = 16;
const RANDOMIZER: u64 = 96;

/// What PHP holds for an object of a plugin's class beside the object itself, where its class
/// does not say: the most of PHP's `PDO` and `PDORow`.
const PLUGIN_STATE: u64 = 4096;

/// The table of the settings a request changes, which PHP makes at its first `@` or the first
/// setting it changes.
const CHANGED_SETTINGS: u64 = 408;

/// What PHP holds before a page runs, and the part of its stack of calls it may take beyond the
/// calls themselves.
const START: u64 = 512 * 1024;
const STACK_PAGE: u64 = 256 * 1024;

/// What PHP's compiled code may take for each byte of a page's source, each function and method,
/// and each class.
const PER_SOURCE_BYTE: u64 = 32;
const PER_FUNCTION: u64 = 512;
const PER_CLASS: u64 = 2048;

/// What a call's frame may take for each of its places: the frame's own, its parameters, its
/// variables, and one for each instruction of its code that may make a value.
const FRAME_PLACE: u64 = 16;
const FRAME_OWN: u64 = 8;

/// `memory_limit` by default, which `whp serve` keeps as its own guard where the setting is -1.
pub const GUARD: u64 = 128 * 1024 * 1024;

/// What PHP's allocator gives for a piece of `n` bytes.
pub(crate) fn alloc(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    if let Some(&b) = BINS.iter().find(|&&b| b >= n) {
        return b;
    }
    n.div_ceil(PAGE).saturating_mul(PAGE).saturating_add(HUGE_HEAD)
}

/// What PHP holds for a string of `len` bytes.
pub(crate) fn string(len: usize) -> u64 {
    alloc((len as u64).saturating_add(STRING_HEAD))
}

/// What PHP asks the system for at once for a string of `len` bytes too long for one of its
/// chunks, as its fatal error names it: none for a shorter one, made inside a chunk.
fn string_asked(len: usize) -> Option<u64> {
    let n = (len as u128 + STRING_HEAD as u128).div_ceil(PAGE as u128) * PAGE as u128;
    u64::try_from(n).ok().filter(|&n| n >= CHUNK)
}

/// The places PHP gives an array that has used `used` of them.
fn places(used: usize) -> u64 {
    (used as u64).max(FIRST_PLACES).checked_next_power_of_two().unwrap_or(u64::MAX)
}

/// What PHP holds for array `a`, held as a list where whp is sure PHP holds it so, and as a table
/// of keys otherwise.
fn array(a: &Array) -> u64 {
    if a.used == 0 {
        return 0;
    }
    let made = a.entries.len().max(a.len).max(1);
    let table = alloc(places(made).saturating_mul(TABLE_SLOT));
    let list = |used: usize| alloc(places(used).saturating_mul(LIST_SLOT).saturating_add(LIST_HEAD));
    let data = if a.keyed {
        table
    } else if a.packed && !a.sparse && !a.removed {
        list(a.used)
    } else {
        // A list with empty places is counted at four places for each element at most.
        list(a.used.min(made.saturating_mul(4))).max(table)
    };
    ARRAY_HEAD + data
}

/// What PHP holds for an object of `props` declared properties, and with the table of its
/// properties PHP makes once one is made on it.
fn object(props: usize, made: Option<usize>) -> u64 {
    let own = alloc(OBJECT_HEAD + PROPERTY * props as u64);
    match made {
        Some(n) => own + ARRAY_HEAD + alloc(places(props + n).saturating_mul(TABLE_SLOT)),
        None => own,
    }
}

/// What PHP holds for a closure that took `slots` variables and statics.
fn closure(slots: usize) -> u64 {
    match slots {
        0 => CLOSURE,
        n => CLOSURE + ARRAY_HEAD + alloc(places(n).saturating_mul(TABLE_SLOT)),
    }
}

/// What PHP holds for a generator, with its frame of `frame` bytes where it has not finished.
fn generator(frame: Option<u64>) -> u64 {
    GENERATOR + frame.map_or(0, alloc)
}

/// What PHP holds for an object's state, beside the object: by its kind for whp's own, as its
/// class says for a plugin's (of those `plugins` compiled in), [`PLUGIN_STATE`] otherwise.
fn state(s: &(dyn Any + Send), plugins: Option<&crate::plugin::Host>) -> u64 {
    let t = s.type_id();
    let base: [(TypeId, u64); 6] = [
        (TypeId::of::<crate::builtins::HashState>(), HASH_CONTEXT),
        (TypeId::of::<crate::base::Mt>(), MT19937),
        (TypeId::of::<crate::base::Pcg>(), PCG),
        (TypeId::of::<crate::base::Xoshiro>(), XOSHIRO),
        (TypeId::of::<crate::base::Secure>(), SECURE),
        (TypeId::of::<crate::base::Randomizer>(), RANDOMIZER),
    ];
    match base.iter().find(|&&(k, _)| k == t) {
        Some(&(_, n)) => n,
        None => plugins.and_then(|h| h.state_memory(s)).unwrap_or(PLUGIN_STATE),
    }
}

/// The most a page's compiled code takes in PHP: by its source's length, its functions and
/// methods, and its classes.
pub(crate) fn compiled(source: usize, functions: usize, classes: usize) -> u64 {
    PER_SOURCE_BYTE * source as u64 + PER_FUNCTION * functions as u64 + PER_CLASS * classes as u64
}

/// The most a call's frame takes in PHP: its own places, and one for each argument past its
/// parameters, variable and value its code may make.
pub(crate) fn frame(extra: usize, vars: usize, temps: usize) -> u64 {
    FRAME_PLACE * (FRAME_OWN + extra as u64 + vars as u64 + temps as u64)
}

/// The count of a request's memory, and the limit it is held to.
#[derive(Debug, Default)]
pub(crate) struct Memory {
    /// `memory_limit` in bytes, none for -1.
    limit: Option<u64>,
    /// Whether the request is served by `whp serve`, whose guard holds where there is no limit.
    served: bool,
    /// What PHP holds before the page runs and for every page compiled so far, and the table of
    /// the settings changed once it is made.
    fixed: u64,
    changed: bool,
    /// What PHP holds for the message `error_get_last()` gives.
    raised: u64,
    /// The calls in progress, the innermost last, and their sum.
    frames: Vec<u64>,
    framed: u64,
    /// What the request held when its count was last taken, and what it has made since.
    counted: u64,
    since: u64,
    /// The string `.=` grew or made last, which the variable it was grown in takes with no
    /// further count.
    grown: Option<Span>,
    /// The pages compiled once already.
    pages: HashSet<usize>,
    /// The most the count has reached.
    #[cfg_attr(not(feature = "count"), allow(dead_code))]
    peak: u64,
    /// Under `count`, whether `memory_get_usage()` answers the count.
    #[cfg(feature = "count")]
    answers: bool,
}

/// Why whp stops a request for its memory.
pub(crate) enum Over {
    /// PHP surely stops there too: the fatal error it prints, `Allowed memory size …`.
    Fatal(Vec<u8>),
    /// whp cannot tell that PHP does not: refused by name.
    Refused(String),
}

impl Over {
    /// What a built-in gives for it: the fatal error as PHP raises it, or the refusal.
    pub(crate) fn refusal(self, line: u32) -> Refusal {
        match self {
            Over::Fatal(message) => {
                let mut r = Refusal::fatal(message, line);
                if let Some(f) = r.fatal.as_mut() {
                    f.calls = false;
                }
                r
            }
            Over::Refused(what) => Refusal::at(what, line),
        }
    }
}

impl Memory {
    /// The request starts: `limit` is `memory_limit` in bytes, none for -1.
    pub(crate) fn begin(&mut self, limit: Option<u64>, served: bool) {
        self.limit = limit;
        self.served = served;
        self.fixed = START + STACK_PAGE;
    }

    /// `memory_limit` set again while the page runs.
    pub(crate) fn set_limit(&mut self, limit: Option<u64>) {
        self.limit = limit;
    }

    /// `memory_limit` as the request has it now, in bytes: none for -1.
    pub(crate) fn limit(&self) -> Option<u64> {
        self.limit
    }

    /// The most the count may reach: the limit, less the chunk PHP's own count of its memory may
    /// round up to and one more, as whole chunks; `whp serve`'s guard where there is no limit.
    fn room(&self) -> Option<u64> {
        let limit = match (self.limit, self.served) {
            (Some(l), _) => l,
            (None, true) => GUARD,
            (None, false) => return None,
        };
        Some((limit.saturating_sub(CHUNK) / CHUNK) * CHUNK)
    }

    /// The count now.
    pub(crate) fn total(&self) -> u64 {
        self.held().saturating_add(self.since)
    }

    /// The count now, with what was made since it was last taken left out.
    fn held(&self) -> u64 {
        self.fixed
            .saturating_add(self.raised)
            .saturating_add(self.framed)
            .saturating_add(self.counted)
    }

    /// The table of the settings changed made, the first time.
    fn settings_changed(&mut self) {
        if !self.changed {
            self.changed = true;
            self.fixed = self.fixed.saturating_add(CHANGED_SETTINGS);
            self.peaked();
        }
    }

    /// The message `error_get_last()` gives is one of `len` bytes now, none once cleared.
    fn last_error(&mut self, len: Option<usize>) {
        self.raised = len.map_or(0, string);
        self.peaked();
    }

    /// Whether the count should be taken again from what the request holds: what was made since
    /// it was last taken may have used half the room left, or the count is past the room.
    pub(crate) fn due(&self) -> bool {
        match self.room() {
            Some(room) => {
                self.since > 0
                    && (self.total() > room || self.since > room.saturating_sub(self.held()) / 2)
            }
            None => false,
        }
    }

    /// Whether the count is past the room PHP's limit leaves.
    pub(crate) fn past(&self) -> Option<String> {
        let room = self.room()?;
        (self.total() > room).then(|| self.past_text())
    }

    fn past_text(&self) -> String {
        match self.limit {
            Some(l) => format!(
                "a request whose memory, as whp counts what PHP would hold, comes within two \
                 chunks of memory_limit = {l} bytes, where whp cannot tell that PHP runs on"
            ),
            None => format!(
                "a request whose memory, as whp counts what PHP would hold, passes whp serve's \
                 own guard of {GUARD} bytes, with memory_limit = -1"
            ),
        }
    }

    /// Adds `n` bytes made.
    fn add(&mut self, n: u64) {
        self.since = self.since.saturating_add(n);
        self.peaked();
    }

    /// The count now, the most it has reached where it is more.
    fn peaked(&mut self) {
        self.peak = self.peak.max(self.total());
    }

    /// The most the count has reached.
    #[cfg(feature = "count")]
    pub(crate) fn peak(&self) -> u64 {
        self.peak
    }

    /// The count taken again: what the request holds now is `held`.
    fn taken(&mut self, held: u64) {
        self.counted = held;
        self.since = 0;
    }

    /// A page compiled, which PHP holds while it runs and keeps once for what it declares.
    pub(crate) fn page(&mut self, page: usize, bytes: u64) {
        if self.pages.insert(page) {
            self.fixed = self.fixed.saturating_add(bytes);
            self.peaked();
        }
    }

    /// A call begins, its frame of `bytes`; and ends.
    pub(crate) fn push_frame(&mut self, bytes: u64) {
        self.frames.push(bytes);
        self.framed = self.framed.saturating_add(bytes);
        self.peaked();
    }

    pub(crate) fn pop_frame(&mut self) {
        self.take_frame();
    }

    /// The innermost call's frame leaves the calls in progress, its bytes given back.
    fn take_frame(&mut self) -> u64 {
        let b = self.frames.pop().unwrap_or(0);
        self.framed = self.framed.saturating_sub(b);
        b
    }
}

/// The value a count reads in a variable's, an element's or a property's slot: none for a cell,
/// whose value is counted with the cell.
fn slot_value(s: Slot) -> Option<Value> {
    match s {
        Slot::Val(v) => Some(v),
        Slot::Ref(_) => None,
    }
}

#[cfg(feature = "count")]
impl Blocks {
    /// Has `memory_get_usage()` answer the count.
    pub fn answer_memory(&mut self) {
        self.mem.answers = true;
    }

    /// Whether `memory_get_usage()` answers the count.
    pub fn memory_answers(&self) -> bool {
        self.mem.answers
    }

    /// The most the count has reached, as `memory_get_peak_usage()` answers it.
    pub fn memory_peak(&self) -> u64 {
        self.mem.peak()
    }
}

impl Blocks {
    /// The request begins with `memory_limit` at `limit` bytes, none for -1.
    pub fn memory_begins(&mut self, limit: Option<u64>) {
        let served = self.served();
        self.mem.begin(limit, served);
    }

    /// `memory_limit` set again while the page runs.
    pub fn memory_limit_set(&mut self, limit: Option<u64>) {
        self.mem.set_limit(limit);
    }

    /// `memory_limit` as the request has it now, in bytes: none for -1.
    pub fn memory_limit(&self) -> Option<u64> {
        self.mem.limit()
    }

    /// The count of what PHP would hold now, never below PHP's own.
    pub fn memory_count(&self) -> u64 {
        self.mem.total()
    }

    /// The count before a page of `bytes` of compiled code runs, numbered `page` among the
    /// process's pages.
    pub fn memory_page(&mut self, page: usize, bytes: u64) {
        self.mem.page(page, bytes);
    }

    /// Whether the count should be taken again, by [`Blocks::memory_recount`].
    pub fn memory_due(&self) -> bool {
        self.mem.due()
    }

    /// Whether the count is past the room `memory_limit` leaves, and so the request refused.
    pub fn memory_past(&self) -> Option<String> {
        self.mem.past()
    }

    /// A string of `len` bytes made.
    pub(super) fn made_string(&mut self, len: usize) {
        self.mem.add(string(len));
    }

    /// A string `.=` grew in place from `old` bytes to `new`.
    pub(super) fn grew_string(&mut self, old: usize, new: usize, s: Str) {
        self.mem.add(string(new).saturating_sub(string(old)));
        if let Str::Made(span) = s {
            self.mem.grown = Some(span);
        }
    }

    /// The string `.=` made last, made into a growing buffer.
    pub(super) fn grown(&mut self, s: Str) {
        if let Str::Made(span) = s {
            self.mem.grown = Some(span);
        }
    }

    /// A string of a growing buffer given one more holder: PHP keeps it when the buffer grows on,
    /// unless it is the string `.=` just made, taken by the variable it grew in.
    pub(super) fn kept_string(&mut self, s: Span) {
        if self.mem.grown == Some(s) {
            self.mem.grown = None;
        } else {
            self.mem.add(string(s.len as usize));
        }
    }

    /// An array whose size in PHP may have changed from `before` bytes: what PHP holds for it
    /// now, where that is more.
    pub(super) fn array_grew(&mut self, before: u64, a: &Array) {
        let after = array(a);
        if after > before {
            self.mem.add(after);
        }
    }

    /// What PHP holds for an array as it stands.
    pub(super) fn array_size(a: &Array) -> u64 {
        array(a)
    }

    /// `n` bytes PHP holds made.
    pub(super) fn made_bytes(&mut self, n: u64) {
        self.mem.add(n);
    }

    /// An object of `props` declared properties made.
    pub(super) fn made_object_of(&mut self, props: usize) {
        self.mem.add(object(props, None));
    }

    /// The table of an object's properties made, once a property is made on it.
    pub(super) fn made_properties(&mut self, props: usize) {
        self.mem.add(ARRAY_HEAD + alloc(places(props + 1).saturating_mul(TABLE_SLOT)));
    }

    /// A reference made.
    pub(super) fn made_cell(&mut self) {
        self.mem.add(REFERENCE);
    }

    /// A closure that took `slots` variables and statics made, as an object of `props` slots.
    pub(super) fn made_closure(&mut self, props: usize, slots: usize) {
        self.mem.add(closure(slots).saturating_sub(object(props, None)));
    }

    /// A generator made, as an object of `props` slots, by the innermost call, whose frame it
    /// takes: the frame leaves the calls in progress and is held by the generator. Gives back
    /// the frame's bytes.
    pub(super) fn made_generator(&mut self, props: usize) -> u64 {
        let frame = self.mem.take_frame();
        self.mem
            .add(generator(Some(frame)).saturating_sub(object(props, None)));
        frame
    }

    /// What PHP holds for state `s` of an object, beside the object.
    pub(super) fn state_size(&self, s: &(dyn Any + Send)) -> u64 {
        state(s, self.plugins)
    }

    /// The table of the settings a request changes made, at its first `@` or setting changed.
    pub fn memory_settings_changed(&mut self) {
        self.mem.settings_changed();
    }

    /// The message `error_get_last()` gives is one of `len` bytes now, none once cleared.
    pub fn memory_last_error(&mut self, len: Option<usize>) {
        self.mem.last_error(len);
    }

    /// The count taken again from what the request holds: every string a variable, an element,
    /// a key, a property, a cell or one of `also` holds, once each, every live array, object
    /// and cell, and the calls in progress.
    pub fn memory_recount(&mut self, also: &[Value]) {
        let mut seen: HashSet<Span> = HashSet::new();
        let mut held: u64 = 0;
        let mut strings = |v: Value, held: &mut u64| {
            if let Value::Str(Str::Made(s)) = v
                && seen.insert(s)
            {
                *held = held.saturating_add(string(s.len as usize));
            }
        };
        for blk in self.table.iter().filter(|b| !b.freed) {
            for &s in blk.vars.values() {
                if let Some(v) = slot_value(s) {
                    strings(v, &mut held);
                }
            }
            for a in blk.arrays.iter().filter(|a| a.refs > 0) {
                held = held.saturating_add(array(a));
                for (k, s) in a.entries.iter().flatten() {
                    if let Key::Str(k) = *k {
                        strings(Value::Str(k), &mut held);
                    }
                    if let Some(v) = slot_value(*s) {
                        strings(v, &mut held);
                    }
                }
            }
        }
        let free_objects: HashSet<u32> = self.free_objects.iter().copied().collect();
        for (i, o) in self.objects.iter().enumerate() {
            if free_objects.contains(&(i as u32)) || o.holders == 0 {
                continue;
            }
            let made = o.dynamic.map(|d| self.array(d).used);
            let own = object(o.props.len(), made);
            let own = match self.closures.get(&(i as u32)) {
                Some(c) => own.max(closure((c.captures + c.statics) as usize)),
                None => own,
            };
            let own = match self.generators.get(&(i as u32)) {
                Some(g) => {
                    let running = g.state != super::State::Finished;
                    own.max(generator(running.then_some(g.frame)))
                }
                None => own,
            };
            let state = match self.states.get(&(i as u32)) {
                Some(s) => state(&**s, self.plugins),
                None => self.lent.get(&(i as u32)).copied().unwrap_or(0),
            };
            held = held.saturating_add(own).saturating_add(state);
            for s in o.props.iter().flatten() {
                if let Some(v) = slot_value(*s) {
                    strings(v, &mut held);
                }
            }
        }
        let free: HashSet<u32> = self.free.iter().copied().collect();
        for (i, c) in self.cells.iter().enumerate() {
            if free.contains(&(i as u32)) || c.holders == 0 {
                continue;
            }
            held = held.saturating_add(REFERENCE);
            strings(c.value, &mut held);
        }
        for &v in also {
            strings(v, &mut held);
        }
        self.mem.taken(held);
    }

    /// Whether `more` bytes more fit the room `memory_limit` leaves: refused by name where they
    /// do not.
    pub fn memory_fits(&self, more: u64, what: &str, line: u32) -> Result<(), Refusal> {
        match self.mem.room() {
            Some(room) if self.mem.total().saturating_add(more) > room => Err(Refusal::at(
                format!("{what}, {}", self.mem.past_text()),
                line,
            )),
            _ => Ok(()),
        }
    }

    /// The most bytes a string made now may have, as the room `memory_limit` leaves allows.
    pub fn string_room(&self) -> usize {
        let most = u32::MAX as usize;
        match self.mem.room() {
            Some(room) => {
                let left = room.saturating_sub(self.mem.total());
                (left.saturating_sub(STRING_HEAD + HUGE_HEAD) as usize).min(most)
            }
            None => most,
        }
    }

    /// The most bytes a string may have under `memory_limit` with nothing else held.
    pub fn string_room_whole(&self) -> usize {
        let most = u32::MAX as usize;
        match self.mem.room() {
            Some(room) => (room.saturating_sub(STRING_HEAD + HUGE_HEAD) as usize).min(most),
            None => most,
        }
    }

    /// Whether a string of `len` bytes fits: refused by name where it does not, and where it is
    /// longer than whp holds one.
    pub fn string_fits(&self, len: usize, line: u32) -> Result<(), Refusal> {
        if len > u32::MAX as usize {
            return Err(Refusal::at(
                format!("a string of {len} bytes, longer than whp holds one"),
                line,
            ));
        }
        self.memory_fits(string(len), &format!("a string of {len} bytes"), line)
    }

    /// Whether a string of `len` bytes a built-in makes in one piece fits, where PHP asks for
    /// it at once and stops with its fatal error when it passes the limit: that error where PHP
    /// surely stops, since PHP holds at least one chunk already; a refusal where whp cannot tell
    /// that PHP runs on.
    pub fn string_made_fits(&self, len: usize) -> Result<(), Over> {
        if let (Some(limit), Some(asked)) = (self.mem.limit(), string_asked(len))
            && CHUNK.saturating_add(asked) > limit
        {
            return Err(Over::Fatal(
                format!("Allowed memory size of {limit} bytes exhausted (tried to allocate {asked} bytes)")
                    .into_bytes(),
            ));
        }
        if len > u32::MAX as usize {
            return Err(Over::Refused(format!(
                "a string of {len} bytes, longer than whp holds one"
            )));
        }
        match self.mem.room() {
            Some(room) if self.mem.total().saturating_add(string(len)) > room => Err(
                Over::Refused(format!("a string of {len} bytes, {}", self.mem.past_text())),
            ),
            _ => Ok(()),
        }
    }

    /// Whether an array of `n` elements made at once fits: refused by name where it does not.
    pub fn array_fits(&self, n: u64, line: u32) -> Result<(), Refusal> {
        let used = usize::try_from(n).unwrap_or(usize::MAX);
        let bytes = ARRAY_HEAD + alloc(places(used).saturating_mul(LIST_SLOT).saturating_add(LIST_HEAD));
        self.memory_fits(bytes, &format!("an array of {n} elements"), line)
    }

    /// A call begins, its frame taking `bytes` in PHP; and ends.
    pub(super) fn push_frame(&mut self, bytes: u64) {
        self.mem.push_frame(bytes);
    }

    pub(super) fn pop_frame(&mut self) {
        self.mem.pop_frame();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sizes_read_off_the_oracle() {
        // memory_get_usage() before and after each, PHP 8.5.13.
        assert_eq!(string(1), 40);
        assert_eq!(string(23), 56);
        assert_eq!(string(100), 160);
        assert_eq!(string(3047), 4096 + HUGE_HEAD);
        assert!(string(2_000_000) >= 2_002_944);
        assert_eq!(string(40_000_000), 40_001_560);
        assert_eq!(string_asked(41_943_040), Some(41_947_136));
        assert_eq!(string_asked(9_223_372_036_854_775_807), Some(9_223_372_036_854_779_904));
        assert_eq!(string_asked(1000), None);
        assert_eq!(object(0, None), 40);
        assert_eq!(object(3, None), 96);
        assert!(closure(0) >= 408);
        assert!(closure(8) >= 760);
        assert!(closure(9) >= 1080);
        assert!(closure(17) >= 1720);
        assert_eq!(generator(None), 320);
        assert_eq!(generator(Some(96)), 416);
        assert_eq!(generator(Some(96 + 32 * 14)), 960);
        assert_eq!(generator(Some(96 + 32 * 30)), 1600);
        assert_eq!(places(1), 8);
        assert_eq!(places(9), 16);
    }
}
