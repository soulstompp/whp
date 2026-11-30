// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What PHP would hold for what a request makes, counted never below PHP's own count, against
//! `memory_limit`. Each string, array, object and reference is counted at the size PHP's allocator
//! gives it, rounded up; each call at the most its frame takes; each page at the most its compiled
//! code takes. What the request makes is added as it is made. An array, an object or a call's
//! block is taken off as it goes, a block with the strings made in it; a string the request lets
//! go of in a block that stays is taken off only when the count is taken again from what the
//! request still holds, which it is once what was made since may have used half the room left.

use std::any::{Any, TypeId};

use hashbrown::HashSet;

use super::{Array, Blocks, Home};
use crate::Refusal;
use crate::value::{ArrayRef, Key, ObjRef, Slot, Span, Str, Value};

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

/// What PHP holds for a piece cut from a string beside its bytes, at the least: its count of
/// what `explode` and `str_split` make.
const PIECE_HEAD: u64 = 25;

/// The largest piece PHP makes inside one of its chunks; a larger one is a block of its own.
const LARGEST_IN_CHUNK: u64 = CHUNK - PAGE;

/// How PHP makes the room of an array of pieces: grown as the pieces are appended, or made at
/// once for the pieces it will hold.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Made {
    Appended,
    AtItsSize(u64),
}

/// What PHP asks for at once for the room of a list of `places`.
fn list_room(places: u64) -> u64 {
    let n = places.saturating_mul(LIST_SLOT).saturating_add(LIST_HEAD);
    match BINS.iter().find(|&&b| b >= n) {
        Some(&b) => b,
        None => n.div_ceil(PAGE).saturating_mul(PAGE),
    }
}

/// Whether PHP makes a piece of `n` bytes as a block of its own, outside its chunks.
fn own_block(n: u64) -> bool {
    n > LARGEST_IN_CHUNK
}

/// What PHP holds while an array of pieces is made, as whp counts it and at the least.
#[derive(Default)]
struct Held {
    /// The most whp's count of what PHP holds in its chunks has reached so far: PHP keeps a
    /// chunk it has taken while the array is made.
    peak: u64,
    /// The pieces made so far: whp's count, the least PHP holds for them, the largest.
    pieces: u64,
    least_pieces: u64,
    largest: u64,
    /// The string cut, which PHP holds in its chunks or as a block of its own.
    subject_in_chunks: u64,
    subject_own: u64,
}

impl Held {
    /// A piece of `len` bytes made: nothing for an empty one, nor for one of one byte where
    /// `shared`, as PHP shares those.
    fn piece(&mut self, len: u64, shared: bool) {
        if len == 0 || (len == 1 && shared) {
            return;
        }
        let most = string(len as usize);
        self.pieces = self.pieces.saturating_add(most);
        self.least_pieces = self
            .least_pieces
            .saturating_add(alloc(len.saturating_add(PIECE_HEAD)));
        self.largest = self.largest.max(most);
    }

    /// The most PHP holds with `in_chunks` bytes in its chunks by whp's count and `own` in
    /// blocks of their own: the whole chunks it has taken, one more for the blocks of their own
    /// whp's count holds among the rest, and the blocks.
    fn most(&self, in_chunks: u64, own: u64) -> u64 {
        let chunks = self.peak.max(in_chunks).div_ceil(LARGEST_IN_CHUNK).max(1) + 1;
        chunks.saturating_mul(CHUNK).saturating_add(own)
    }

    /// The least PHP holds with the pieces made so far, the string cut and `own` in blocks of
    /// their own: a chunk at least, and as many as the pieces fill.
    fn least(&self, own: u64) -> u64 {
        let bytes = self.least_pieces.saturating_add(self.subject_in_chunks);
        let chunks = bytes.div_ceil(CHUNK).max(1);
        chunks
            .saturating_mul(CHUNK)
            .saturating_add(own)
            .saturating_add(self.subject_own)
    }
}

/// What PHP's allocator gives for a piece of `n` bytes.
pub(crate) fn alloc(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    if let Some(&b) = BINS.iter().find(|&&b| b >= n) {
        return b;
    }
    n.div_ceil(PAGE)
        .saturating_mul(PAGE)
        .saturating_add(HUGE_HEAD)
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
    (used as u64)
        .max(FIRST_PLACES)
        .checked_next_power_of_two()
        .unwrap_or(u64::MAX)
}

/// What PHP holds for array `a`, held as a list where whp is sure PHP holds it so, and as a table
/// of keys otherwise.
fn array(a: &Array) -> u64 {
    if a.used == 0 {
        return 0;
    }
    let made = a.entries.len().max(a.len).max(1);
    let table = alloc(places(made).saturating_mul(TABLE_SLOT));
    let list = |used: usize| {
        alloc(
            places(used)
                .saturating_mul(LIST_SLOT)
                .saturating_add(LIST_HEAD),
        )
    };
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
        None => plugins
            .and_then(|h| h.state_memory(s))
            .unwrap_or(PLUGIN_STATE),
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
                    f.discards = true;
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

    /// Takes off `n` bytes PHP has let go of: from what was made since the count was last taken
    /// first, then from what it found held.
    fn free(&mut self, n: u64) {
        let recent = n.min(self.since);
        self.since -= recent;
        self.counted = self.counted.saturating_sub(n - recent);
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

    /// `n` bytes PHP holds made for a string or an array of block `d`, which PHP lets go of with
    /// the block where nothing has let go of them first.
    pub(super) fn made_in(&mut self, d: Home, n: u64) {
        self.mem.add(n);
        let b = &mut self.table[d];
        b.counted = b.counted.saturating_add(n);
    }

    /// `n` bytes PHP held for a string or an array of block `d` let go of, taken off the count.
    fn gone_from(&mut self, d: Home, n: u64) {
        let b = &mut self.table[d];
        let n = n.min(b.counted);
        b.counted -= n;
        self.mem.free(n);
    }

    /// Block `d` goes: what the count holds for its strings and arrays is taken off, but for
    /// each array of it still held, which only a cycle the block goes with holds and PHP keeps
    /// until its cycle collection runs, with the strings of the block it holds.
    pub(super) fn block_counted_goes(&mut self, d: Home) {
        let mut kept: u64 = 0;
        let mut seen: HashSet<Span> = HashSet::new();
        for a in self.table[d].arrays.iter().filter(|a| a.refs > 0) {
            kept = kept.saturating_add(array(a));
            for (k, s) in a.entries.iter().flatten() {
                let k = match *k {
                    Key::Str(Str::Made(k)) => Some(k),
                    _ => None,
                };
                let v = match slot_value(*s) {
                    Some(Value::Str(Str::Made(v))) => Some(v),
                    _ => None,
                };
                for sp in [k, v].into_iter().flatten() {
                    if sp.block == d.0 && seen.insert(sp) {
                        kept = kept.saturating_add(string(sp.len as usize));
                    }
                }
            }
        }
        let n = self.table[d].counted.saturating_sub(kept);
        self.gone_from(d, n);
    }

    /// Array `r`, its last holder gone: what PHP holds for it is taken off the count.
    pub(super) fn array_gone(&mut self, r: ArrayRef) {
        let n = array(&self.table[r.block as usize].arrays[r.slot as usize]);
        self.gone_from(Home(r.block), n);
    }

    /// Object `o`, its place about to be freed: what PHP holds for it and its state, as a count
    /// taken now would find them, taken off the count. What its properties held goes as they go.
    pub(super) fn object_gone(&mut self, o: ObjRef) {
        let i = o.index;
        let own = object(self.objects[i as usize].class.info.len(), None);
        let own = match self.closures.get(&i) {
            Some(c) => own.max(closure((c.captures + c.statics) as usize)),
            None => own,
        };
        let own = match self.generators.get(&i) {
            Some(g) => own.max(generator(
                (g.state != super::State::Finished).then_some(g.frame),
            )),
            None => own,
        };
        let state = match self.states.get(&i) {
            Some(s) => state(&**s, self.plugins),
            None => self.lent.get(&i).copied().unwrap_or(0),
        };
        self.mem.free(own.saturating_add(state));
    }

    /// The table of the properties made on object `o`, which is going, taken off the count as
    /// it was counted when made.
    pub(super) fn properties_gone(&mut self, o: ObjRef) {
        let declared = self.objects[o.index as usize].class.info.len();
        self.mem
            .free(ARRAY_HEAD + alloc(places(declared + 1).saturating_mul(TABLE_SLOT)));
    }

    /// A string of `len` bytes made in block `d`.
    pub(super) fn made_string(&mut self, d: Home, len: usize) {
        self.made_in(d, string(len));
    }

    /// A string `.=` grew in place in block `d` from `old` bytes to `new`.
    pub(super) fn grew_string(&mut self, d: Home, old: usize, new: usize, s: Str) {
        self.made_in(d, string(new).saturating_sub(string(old)));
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
            self.made_in(Home(s.block), string(s.len as usize));
        }
    }

    /// An array of block `d` whose size in PHP may have changed from `before` bytes: what PHP
    /// holds for it now, where that is more.
    pub(super) fn array_grew(&mut self, d: Home, before: u64, a: &Array) {
        let after = array(a);
        if after > before {
            self.made_in(d, after);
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
        self.mem
            .add(ARRAY_HEAD + alloc(places(props + 1).saturating_mul(TABLE_SLOT)));
    }

    /// A reference made.
    pub(super) fn made_cell(&mut self) {
        self.mem.add(REFERENCE);
    }

    /// A closure that took `slots` variables and statics made, as an object of `props` slots.
    pub(super) fn made_closure(&mut self, props: usize, slots: usize) {
        self.mem
            .add(closure(slots).saturating_sub(object(props, None)));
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

    /// A generator of one of the `Whp\` functions made, as an object of `props` slots, its frame
    /// of `frame` bytes held by the generator.
    pub(super) fn made_native(&mut self, props: usize, frame: u64) {
        self.mem
            .add(generator(Some(frame)).saturating_sub(object(props, None)));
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

    /// `bytes` PHP keeps to the request's end, what the frames a fatal error left held.
    pub fn memory_kept(&mut self, bytes: u64) {
        self.mem.fixed = self.mem.fixed.saturating_add(bytes);
    }

    /// The count taken again from what the request holds: every string a variable, an element,
    /// a key, a property, a cell or one of `also` holds, once each, every live array, object
    /// and cell, and the calls in progress. Each block's strings and arrays are its own part of
    /// it, which goes with the block.
    pub fn memory_recount(&mut self, also: &[Value]) {
        let mut seen: HashSet<Span> = HashSet::new();
        let mut held: u64 = 0;
        let mut per: Vec<u64> = vec![0; self.table.len()];
        let mut strings = |v: Value, held: &mut u64, per: &mut [u64]| {
            if let Value::Str(Str::Made(s)) = v
                && seen.insert(s)
            {
                let n = string(s.len as usize);
                *held = held.saturating_add(n);
                if let Some(p) = per.get_mut(s.block as usize) {
                    *p = p.saturating_add(n);
                }
            }
        };
        for (d, blk) in self.table.iter().enumerate().filter(|(_, b)| !b.freed) {
            for &s in blk.vars.values() {
                if let Some(v) = slot_value(s) {
                    strings(v, &mut held, &mut per);
                }
            }
            for a in blk.arrays.iter().filter(|a| a.refs > 0) {
                held = held.saturating_add(array(a));
                per[d] = per[d].saturating_add(array(a));
                for (k, s) in a.entries.iter().flatten() {
                    if let Key::Str(k) = *k {
                        strings(Value::Str(k), &mut held, &mut per);
                    }
                    if let Some(v) = slot_value(*s) {
                        strings(v, &mut held, &mut per);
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
                    strings(v, &mut held, &mut per);
                }
            }
        }
        let free: HashSet<u32> = self.free.iter().copied().collect();
        for (i, c) in self.cells.iter().enumerate() {
            if free.contains(&(i as u32)) || c.holders == 0 {
                continue;
            }
            held = held.saturating_add(REFERENCE);
            strings(c.value, &mut held, &mut per);
        }
        for &v in also {
            strings(v, &mut held, &mut per);
        }
        for (blk, n) in self.table.iter_mut().zip(per) {
            blk.counted = n;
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
        let bytes = ARRAY_HEAD
            + alloc(
                places(used)
                    .saturating_mul(LIST_SLOT)
                    .saturating_add(LIST_HEAD),
            );
        self.memory_fits(bytes, &format!("an array of {n} elements"), line)
    }

    /// Whether an array of `n` strings cut from a string fits, with `strings` the bytes PHP holds
    /// for them ([`Blocks::piece_bytes`]): refused by name where it does not, before any is made.
    /// Where `grown` is given, PHP grows the array as it appends, holding its room before the last
    /// growth beside the new one for a moment, with what it made for each element so far, at
    /// least the bytes `grown` says.
    pub fn pieces_fit(
        &self,
        n: u64,
        strings: u64,
        grown: Option<u64>,
        line: u32,
    ) -> Result<(), Refusal> {
        let used = usize::try_from(n).unwrap_or(usize::MAX);
        let room = places(used);
        let list =
            |p: u64| ARRAY_HEAD + alloc(p.saturating_mul(LIST_SLOT).saturating_add(LIST_HEAD));
        let before = match grown {
            Some(each) if room > FIRST_PLACES => {
                list(room / 2).saturating_add((room / 2).saturating_mul(each))
            }
            _ => 0,
        };
        self.memory_fits(
            list(room).saturating_add(before.max(strings)),
            &format!("an array of {n} strings"),
            line,
        )
    }

    /// As [`Blocks::pieces_fit`], where it would refuse the count taken again first, from what the
    /// request holds and `also`, so that what was let go since the count was last taken is not
    /// counted.
    pub fn pieces_fit_now(
        &mut self,
        n: u64,
        strings: u64,
        grown: Option<u64>,
        also: &[Value],
        line: u32,
    ) -> Result<(), Refusal> {
        if self.pieces_fit(n, strings, grown, line).is_ok() {
            return Ok(());
        }
        self.memory_recount(also);
        self.pieces_fit(n, strings, grown, line)
    }

    /// As [`Blocks::array_fits`], where it would refuse the count taken again first, from what the
    /// request holds and `also`.
    pub fn array_fits_now(&mut self, n: u64, also: &[Value], line: u32) -> Result<(), Refusal> {
        if self.array_fits(n, line).is_ok() {
            return Ok(());
        }
        self.memory_recount(also);
        self.array_fits(n, line)
    }

    /// What PHP holds at least for an array of `n` elements: a list's room.
    pub fn list_bytes(n: usize) -> u64 {
        ARRAY_HEAD
            + alloc(
                places(n)
                    .saturating_mul(LIST_SLOT)
                    .saturating_add(LIST_HEAD),
            )
    }

    /// What PHP holds for a piece of `len` bytes cut from a string: nothing for an empty one, nor
    /// for one of one byte where `shared`, as PHP shares those.
    pub fn piece_bytes(len: usize, shared: bool) -> u64 {
        match len {
            0 => 0,
            1 if shared => 0,
            n => string(n),
        }
    }

    /// The most elements an array may have in the room `memory_limit` leaves with nothing else
    /// held, as [`Blocks::array_fits`] counts it: none where there is no room for the smallest.
    pub fn array_most(&self) -> usize {
        let Some(left) = self.mem.room() else {
            return usize::MAX;
        };
        let fits = |n: u64| {
            ARRAY_HEAD + alloc(n.saturating_mul(LIST_SLOT).saturating_add(LIST_HEAD)) <= left
        };
        let mut n = FIRST_PLACES;
        if !fits(n) {
            return 0;
        }
        while n < u64::MAX / 4 && fits(n * 2) {
            n *= 2;
        }
        usize::try_from(n).unwrap_or(usize::MAX)
    }

    /// What whp says refusing an array of `n` elements past the room `memory_limit` leaves.
    pub fn array_past_text(&self, n: usize) -> String {
        format!("an array of {n} elements, {}", self.mem.past_text())
    }

    /// Whether array `r`, grown from `before` bytes as PHP holds it, still fits the room
    /// `memory_limit` leaves with nothing else held: refused by name where it does not, as PHP
    /// stops where it cannot make the array its room.
    pub(super) fn array_grown_fits(
        &self,
        r: super::ArrayRef,
        before: u64,
        line: u32,
    ) -> Result<(), Refusal> {
        let after = Self::array_size(self.array(r));
        match self.mem.room() {
            Some(room) if after > before && after > room => Err(Refusal::at(
                format!(
                    "an array of {} elements, {}",
                    self.len(r),
                    self.mem.past_text()
                ),
                line,
            )),
            _ => Ok(()),
        }
    }

    /// Whether PHP makes the array of pieces `name` cuts from a string, whose lengths `lens`
    /// gives in order, under `memory_limit`, before any is made: `Ok` where it surely does;
    /// PHP's fatal error where it surely stops at the array's room or at one of its chunks, as
    /// PHP raises it; a refusal by name where whp cannot tell which. `subject` is the length of
    /// the string cut where PHP surely holds it while it cuts; `shared` says a piece of one byte
    /// is PHP's own; `made` how PHP makes the array's room.
    pub(crate) fn pieces_made_fit(
        &self,
        name: &str,
        lens: impl IntoIterator<Item = usize>,
        (subject, shared, made): (Option<usize>, bool, Made),
    ) -> Result<(), Over> {
        let Some(limit) = self.mem.limit() else {
            return Ok(());
        };
        let total = self.mem.total();
        let mut lens = lens.into_iter().peekable();
        let mut held = Held {
            peak: total,
            ..Held::default()
        };
        if let Some(s) = subject {
            let s = s as u64;
            match s.saturating_add(PIECE_HEAD) > LARGEST_IN_CHUNK {
                true => held.subject_own = s,
                false => held.subject_in_chunks = s,
            }
        }
        let fatal = |asked: u64| {
            Over::Fatal(
                format!("Allowed memory size of {limit} bytes exhausted (tried to allocate {asked} bytes)")
                    .into_bytes(),
            )
        };
        let refused = |n: u64| {
            Over::Refused(format!(
                "{name}() making an array of {n} pieces or more under memory_limit = {limit} \
                 bytes, where whether PHP's memory runs out first hangs on where its allocator \
                 finds room"
            ))
        };
        let mut cap = match made {
            Made::Appended => FIRST_PLACES,
            Made::AtItsSize(n) => {
                let p = places(usize::try_from(n).unwrap_or(usize::MAX));
                let room = list_room(p);
                let most = match own_block(room) {
                    true => held.most(total, room),
                    false => held.most(total.saturating_add(room), 0),
                };
                if most > limit {
                    return Err(
                        match own_block(room) && held.least(0).saturating_add(room) > limit {
                            true => fatal(room),
                            false => refused(n),
                        },
                    );
                }
                p
            }
        };
        let mut count = 0u64;
        loop {
            let room = list_room(cap);
            let own = if own_block(room) { room } else { 0 };
            // The pieces that fill the room it has.
            while count < cap {
                let Some(len) = lens.next() else {
                    break;
                };
                held.piece(len as u64, shared);
                count += 1;
            }
            let now = total.saturating_add(held.pieces).saturating_add(room - own);
            if held.most(now, own) > limit {
                return Err(
                    match held.least(own) > limit && held.largest <= LARGEST_IN_CHUNK {
                        true => fatal(CHUNK),
                        false => refused(count),
                    },
                );
            }
            held.peak = held.peak.max(now);
            if lens.peek().is_none() {
                return Ok(());
            }
            // The room grown, the room before it held beside it until what it held is moved.
            let grown = list_room(cap.saturating_mul(2));
            let transient = match own_block(grown) {
                true => held.most(now, own.saturating_add(grown)),
                false => held.most(now.saturating_add(grown), own),
            };
            if transient > limit {
                let delta = grown.saturating_sub(room);
                let sure = own_block(room) && own_block(grown);
                return Err(
                    match sure && held.least(room).saturating_add(delta) > limit {
                        true => fatal(delta),
                        false => refused(count + 1),
                    },
                );
            }
            held.peak = held
                .peak
                .max(now.saturating_add(if own_block(grown) { 0 } else { grown }));
            cap = cap.saturating_mul(2);
        }
    }

    /// As [`Blocks::pieces_made_fit`], the count taken again first from what the request holds
    /// and `also` where it would not say `Ok`, so that what was let go since the count was last
    /// taken is not counted.
    pub(crate) fn pieces_made_fit_now<I: IntoIterator<Item = usize>>(
        &mut self,
        name: &str,
        lens: impl Fn() -> I,
        how: (Option<usize>, bool, Made),
        also: &[Value],
    ) -> Result<(), Over> {
        if self.pieces_made_fit(name, lens(), how).is_ok() {
            return Ok(());
        }
        self.memory_recount(also);
        self.pieces_made_fit(name, lens(), how)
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
        assert_eq!(
            string_asked(9_223_372_036_854_775_807),
            Some(9_223_372_036_854_779_904)
        );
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
