// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's cycle collector, as whp runs it. A release that leaves an array or an object still held
//! puts it in PHP's buffer of possible cycles, once while it stays there; one freed leaves it, its
//! slot taken by the next to enter. When a new one is about to enter a buffer holding the mark less
//! one, PHP collects first: whatever only the buffer's members and one another hold is garbage.
//! Its destructors run in the buffer's order, then it is freed in that order, each freeing first
//! what only it held. `gc_collect_cycles()` runs the same collection.
//!
//! Where a release's effect on PHP's buffer is not known to whp, the moment PHP collects is not
//! known either, and a page that may have reached it, or reads the collector, is refused.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use hashbrown::{HashMap, HashSet};

use super::{Blocks, Home, Reach, Work};
use crate::Refusal;
use crate::value::{ArrayRef, CellRef, Key, ObjRef, Slot, Str, Value};

/// What a page meets where PHP's collector does what whp has not read: a collection inside a
/// destructor or while a `foreach` runs, a destructor that makes objects or roots during one, an
/// array holding itself by reference with objects to destroy, or a mark past the highest read.
pub const CYCLE_COLLECTION: &str = "a cycle collection PHP runs on its own";

/// What a page meets where PHP may have collected by now, or where it reads the collector, after a
/// release whose effect on PHP's buffer whp does not know.
pub const ROOTS_UNKNOWN: &str = "a cycle collection after a release whp does not count as PHP does";

/// What `gc_status()` meets once PHP's buffer would have grown past the sizes read.
pub const BUFFER_UNREAD: &str =
    "gc_status() once PHP's buffer of possible cycles has grown past what whp read";

/// The mark at first, and how far one collection PHP runs on its own moves it.
const FIRST_MARK: u64 = 10_001;
const MARK_STEP: u64 = 10_000;
/// A collection that frees fewer than this raises the mark; one that frees as many lowers it.
const FREES_ENOUGH: u64 = 100;
/// The highest mark read on PHP.
const HIGHEST_MARK: u64 = 1_000_001;
/// The size `gc_status()` gives PHP's buffer at first, and the largest read.
const FIRST_SIZE: u64 = 16_384;
const LARGEST_SIZE: u64 = 131_072;

/// What one release that leaves an array or an object still held does to PHP's buffer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kept {
    /// Nothing: an operand PHP lets go of without a word to its collector, or a copy only whp
    /// makes.
    Temp,
    /// It puts what it leaves held in the buffer: a variable, an element or a property let go, a
    /// call's variables as it returns, or what a freed array, object or cell held.
    Root,
    /// whp does not know which.
    Doubt,
}

/// How PHP holds an array, for its buffer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Held {
    /// The page's own: one member of the buffer while it stays held.
    Own,
    /// `[]` as the page's code writes it, which PHP shares between all its holders and never puts
    /// in the buffer.
    Empty,
    /// An array the page's code writes out whole, which PHP keeps with that code: one member of
    /// the buffer for every copy whp makes of it, which is never garbage.
    Literal(LitId),
    /// One whose holders whp cannot match to PHP's.
    Unsure,
    /// One whp copied to another block, where the copy stands for PHP's array: letting it go
    /// is whp's alone.
    Moved,
}

/// An array the page's code writes out whole: the code, the run of it, and its place in it.
pub type LitId = (usize, u32, u32);

/// How the buffer's index hashes its members: the same way on every request, so the index grows
/// at the same moments each time a page runs, and a page's requests leave the process's memory at
/// the size its first ones reached. Its members are the request's own places, never the page's
/// input.
type SameEachRequest = std::hash::BuildHasherDefault<std::hash::DefaultHasher>;

/// A member of PHP's buffer.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Root {
    Object(ObjRef),
    Array(ArrayRef),
    Literal(LitId),
}

/// What a collection looks through: an object, an array or a cell.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Node {
    Obj(ObjRef),
    Arr(ArrayRef),
    Cell(CellRef),
}

/// The node a slot names, as it names it, live or not.
fn raw_node(s: Slot) -> Option<Node> {
    match s {
        Slot::Val(Value::Object(o)) => Some(Node::Obj(o)),
        Slot::Val(Value::Array(r)) => Some(Node::Arr(r)),
        Slot::Ref(c) => Some(Node::Cell(c)),
        Slot::Val(_) => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Idle,
    /// A collection's destructors are running.
    Destructors,
    /// A collection is freeing its garbage.
    Freeing,
}

/// A collection whose destructors are running: the garbage it frees once they have run, in PHP's
/// order; the objects whose destructors it runs, and the one running, which the collection keeps
/// by one holder of its own while its destructor runs; whether `gc_collect_cycles()` called it;
/// and when it began.
struct Running {
    free: Vec<Node>,
    dtors: Vec<ObjRef>,
    current: Option<ObjRef>,
    manual: bool,
    began: Instant,
}

/// One pass of a collection: the objects among its garbage whose destructors run, a generator's
/// close among them, in PHP's order; and the rest of its garbage in that order, of which what is
/// garbage still once they have run is freed.
struct Pass {
    dtors: Vec<ObjRef>,
    free: Vec<Node>,
}

/// What a turn of a collection's destructors does with its object: nothing, where it has gone or
/// its destructor has run since; call its destructor; or close it, a generator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Turn {
    Gone,
    Destruct,
    Close,
}

/// What a page meets where a collection's second pass finds destructors still to run.
pub const SECOND_PASS_DESTRUCTORS: &str =
    "a cycle collection whose second pass finds destructors still to run";

/// What a page meets where a collection closes a generator stopped inside a try statement whose
/// `finally` its close runs.
pub const COLLECTED_FINALLY: &str =
    "a cycle collection that closes a generator stopped inside a try statement with a finally";

/// PHP's buffer of possible cycles and its collector's counts.
pub(super) struct Collector {
    /// The buffer's slots: a member, or a slot one left when it was freed.
    slots: Vec<Option<Root>>,
    /// The slots left free, the last left taken first.
    free: Vec<u32>,
    /// Each member's slot.
    at: HashMap<Root, u32, SameEachRequest>,
    roots: u64,
    threshold: u64,
    runs: u64,
    collected: u64,
    enabled: bool,
    /// `gc_enable()` or `gc_disable()` has run, and `zend.enable_gc` reads as it left it.
    toggled: bool,
    /// The size `gc_status()` gives the buffer; none once it would grow past the sizes read.
    size: Option<u64>,
    /// The releases since the request began whose effect on the buffer whp does not know.
    doubt: u64,
    /// A collection PHP runs on its own is due: the releases after it wait, and so does the member
    /// that was about to enter.
    due: bool,
    trigger: Option<Root>,
    /// The releases put off behind the collection running, done once it has run.
    parked: VecDeque<Work>,
    /// The request's end has begun: PHP collects nothing more.
    ended: bool,
    refused: Option<&'static str>,
    phase: Phase,
    /// A collection is closing a generator, in its destructors' turn.
    closing: bool,
    /// The objects whose destructors the running collection ran that nothing else holds, which
    /// it keeps by one holder of its own for its second pass.
    kept: Vec<ObjRef>,
    running: Option<Running>,
    started: Instant,
    /// Under `whp serve`, the arrays the page writes out whole that OPcache keeps out of PHP's
    /// buffer, and whether one has entered whp's: PHP's server counts its collector otherwise.
    opcache_lits: HashSet<LitId>,
    opcache_differs: bool,
    collector_time: Duration,
    destructor_time: Duration,
    free_time: Duration,
}

impl Collector {
    pub(super) fn new() -> Self {
        Collector {
            slots: Vec::new(),
            free: Vec::new(),
            at: HashMap::default(),
            roots: 0,
            threshold: FIRST_MARK,
            runs: 0,
            collected: 0,
            enabled: true,
            toggled: false,
            size: Some(FIRST_SIZE),
            doubt: 0,
            due: false,
            trigger: None,
            parked: VecDeque::new(),
            ended: false,
            refused: None,
            phase: Phase::Idle,
            closing: false,
            kept: Vec::new(),
            running: None,
            started: Instant::now(),
            collector_time: Duration::ZERO,
            destructor_time: Duration::ZERO,
            free_time: Duration::ZERO,
            opcache_lits: HashSet::new(),
            opcache_differs: false,
        }
    }

    /// Whether a collection PHP runs on its own is due.
    pub(super) fn due(&self) -> bool {
        self.due
    }

    fn refuse(&mut self, what: &'static str) {
        self.refused.get_or_insert(what);
    }

    /// The size the buffer takes once its slots reach `used`, or the mark is raised past it.
    fn grow(&mut self, used: u64) {
        while let Some(s) = self.size
            && used >= s
        {
            self.size = (s * 2 <= LARGEST_SIZE).then_some(s * 2);
        }
    }
}

impl Blocks {
    // -----------------------------------------------------------------------------------------
    // The buffer

    /// What a release that left `v` still held does to the buffer, as `kept` says.
    pub(super) fn kept_value(&mut self, v: Value, kept: Kept) {
        match v {
            Value::Array(r) => self.kept_array(r, kept),
            // An enum's case never enters PHP's buffer.
            Value::Object(o) if self.object(o).class.kin.kind == crate::parse::ClassKind::Enum => {}
            Value::Object(o) => self.root_event(Root::Object(o), kept),
            _ => {}
        }
    }

    /// What a release that left array `r` still held does to the buffer, as `kept` says.
    pub(super) fn kept_array(&mut self, r: ArrayRef, kept: Kept) {
        match self.held(r) {
            Held::Own => self.root_event(Root::Array(r), kept),
            Held::Empty | Held::Moved => {}
            Held::Literal(id) => self.root_event(Root::Literal(id), kept),
            Held::Unsure => {
                if kept != Kept::Temp {
                    self.doubted();
                }
            }
        }
    }

    /// Array `r`'s last holder went, as `kept` says: it leaves the buffer, or, where PHP keeps
    /// it still, what PHP does with it is done. Gives what letting go of its elements does.
    pub(super) fn array_freed(&mut self, r: ArrayRef, kept: Kept) -> Kept {
        match self.held(r) {
            Held::Own | Held::Empty => {
                self.forget_root(Root::Array(r));
                Kept::Root
            }
            Held::Moved => {
                self.forget_root(Root::Array(r));
                Kept::Temp
            }
            Held::Literal(id) => {
                self.root_event(Root::Literal(id), kept);
                Kept::Temp
            }
            Held::Unsure => {
                self.forget_root(Root::Array(r));
                if kept != Kept::Temp {
                    self.doubted();
                }
                if self.array(r).twin {
                    Kept::Temp
                } else {
                    Kept::Doubt
                }
            }
        }
    }

    /// How PHP holds array `r`: one whp copied apart from a holder PHP shares it with is unsure.
    fn held(&self, r: ArrayRef) -> Held {
        let a = self.array(r);
        if a.twin { Held::Unsure } else { a.held }
    }

    fn root_event(&mut self, root: Root, kept: Kept) {
        match kept {
            Kept::Temp => {}
            Kept::Root => self.add_root(root),
            Kept::Doubt => {
                if !self.gc.at.contains_key(&root) {
                    self.doubted();
                }
            }
        }
    }

    /// A release whose effect on the buffer whp does not know.
    fn doubted(&mut self) {
        if self.gc.ended {
            return;
        }
        if self.gc.phase == Phase::Destructors {
            self.gc.refuse(CYCLE_COLLECTION);
        }
        self.gc.doubt += 1;
        self.check_doubt();
    }

    /// Where PHP may have collected by now, with objects whose destructors and ids show it, the
    /// page is refused.
    fn check_doubt(&mut self) {
        let gc = &mut self.gc;
        if gc.doubt > 0
            && gc.enabled
            && !gc.ended
            && self.made_object
            && gc.roots + gc.doubt + 1 >= gc.threshold
        {
            gc.refuse(ROOTS_UNKNOWN);
        }
    }

    /// `root` is about to enter the buffer: where a collection is due first, it waits for it.
    fn add_root(&mut self, root: Root) {
        if self.gc.ended || self.gc.at.contains_key(&root) {
            return;
        }
        if let Root::Literal(id) = root
            && self.gc.opcache_lits.contains(&id)
        {
            self.gc.opcache_differs = true;
        }
        match self.gc.phase {
            // What a generator's close lets go of stays for the collection's second pass.
            Phase::Destructors if self.gc.closing => {
                self.enter_root(root);
                return;
            }
            Phase::Destructors => {
                self.gc.refuse(CYCLE_COLLECTION);
                return;
            }
            Phase::Freeing => {
                self.enter_root(root);
                return;
            }
            Phase::Idle => {}
        }
        if self.gc.enabled && self.gc.roots + 1 >= self.gc.threshold {
            self.gc.due = true;
            self.gc.trigger = Some(root);
            return;
        }
        self.enter_root(root);
        self.check_doubt();
    }

    /// `root` enters the buffer: in the slot left last, or at its end.
    fn enter_root(&mut self, root: Root) {
        let gc = &mut self.gc;
        let slot = match gc.free.pop() {
            Some(s) => {
                gc.slots[s as usize] = Some(root);
                s
            }
            None => {
                gc.slots.push(Some(root));
                (gc.slots.len() - 1) as u32
            }
        };
        gc.at.insert(root, slot);
        gc.roots += 1;
        let used = gc.slots.len() as u64;
        gc.grow(used);
        if let Root::Array(r) = root {
            self.table[r.block as usize].rooted += 1;
        }
    }

    /// `root` is freed: it leaves the buffer, its slot left for the next to enter. One a call's
    /// block takes with it, which PHP keeps until it collects, leaves PHP's count unknown.
    pub(super) fn forget_root(&mut self, root: Root) {
        if self.gc.trigger == Some(root) {
            self.gc.trigger = None;
        }
        let Some(slot) = self.gc.at.remove(&root) else {
            return;
        };
        let gc = &mut self.gc;
        gc.slots[slot as usize] = None;
        gc.free.push(slot);
        gc.roots -= 1;
        if let Root::Array(r) = root {
            self.table[r.block as usize].rooted -= 1;
        }
        if self.sweeping {
            self.doubted();
        }
    }

    /// Array `old`, about to be let go, was copied to `new`, which PHP holds as the same array:
    /// `new` takes its slot in the buffer.
    pub(super) fn moved_array(&mut self, old: ArrayRef, new: ArrayRef) {
        self.array_mut(old).held = Held::Moved;
        if self.gc.trigger == Some(Root::Array(old)) {
            self.gc.trigger = Some(Root::Array(new));
        }
        let Some(slot) = self.gc.at.remove(&Root::Array(old)) else {
            return;
        };
        self.gc.slots[slot as usize] = Some(Root::Array(new));
        self.gc.at.insert(Root::Array(new), slot);
        self.table[old.block as usize].rooted -= 1;
        self.table[new.block as usize].rooted += 1;
    }

    /// Block `d` goes: an array of it still in the buffer goes with it, though PHP keeps it.
    pub(super) fn block_goes(&mut self, d: Home) {
        if self.table[d].rooted == 0 {
            return;
        }
        let gone: Vec<Root> = self
            .gc
            .at
            .keys()
            .copied()
            .filter(|r| matches!(r, Root::Array(a) if a.home() == d))
            .collect();
        let sweeping = std::mem::replace(&mut self.sweeping, true);
        for r in gone {
            self.forget_root(r);
        }
        self.sweeping = sweeping;
    }

    /// An object was made: one a collection's destructor makes is refused.
    pub(super) fn object_made(&mut self) {
        if self.gc.phase == Phase::Destructors {
            self.gc.refuse(CYCLE_COLLECTION);
        }
    }

    /// The request's end has begun, or `exit` came: PHP collects nothing more.
    pub fn gc_ends(&mut self) {
        self.gc.ended = true;
    }

    /// The request goes while a collection is due or running: the releases it put off are done,
    /// and its own holders let go of.
    #[cfg(feature = "count")]
    pub(super) fn gc_dropped(&mut self) {
        self.gc.ended = true;
        self.gc.due = false;
        self.gc.trigger = None;
        self.gc.phase = Phase::Idle;
        let parked = std::mem::take(&mut self.gc.parked);
        for w in parked.into_iter().rev() {
            self.owed.0.push_front(w);
        }
        if let Some(o) = self.gc.running.take().and_then(|run| run.current)
            && let Some(obj) = self.objects.get_mut(o.index as usize)
            && obj.generation == o.generation
        {
            obj.holders = obj.holders.saturating_sub(1);
        }
        self.kept_go();
    }

    /// Whether a collection PHP runs on its own is due.
    pub fn collection_due(&self) -> bool {
        self.gc.due
    }

    /// What the collector met that whp refuses, if anything.
    pub fn gc_refused(&self) -> Option<&'static str> {
        self.gc
            .refused
            .or(self.cycle_object.then_some(CYCLE_COLLECTION))
    }

    /// The object a collection running keeps, with one holder, while its destructor runs, for
    /// the audit.
    #[cfg(feature = "count")]
    pub fn collection_holds(&self) -> Vec<ObjRef> {
        self.gc
            .running
            .as_ref()
            .and_then(|r| r.current)
            .into_iter()
            .chain(self.gc.kept.iter().copied())
            .collect()
    }

    /// The slots the releases put off behind a collection still hold, for the audit.
    #[cfg(feature = "count")]
    pub(super) fn gc_parked(&self) -> impl Iterator<Item = Slot> + '_ {
        self.gc.parked.iter().filter_map(|w| match w {
            Work::Release(s, _, _) => Some(*s),
            Work::Free(_) => None,
        })
    }

    // -----------------------------------------------------------------------------------------
    // A collection

    /// Whether node `n` is an object whose destructor a collection runs: one of a class with a
    /// destructor, or a generator, which its close ends, either not yet destroyed.
    fn dtor_of(&self, n: Node) -> Option<ObjRef> {
        let Node::Obj(o) = n else { return None };
        let obj = self.object(o);
        ((obj.class.dtor.is_some() || self.generators.contains_key(&o.index)) && !obj.destructed)
            .then_some(o)
    }

    /// One pass of a collection from the members of the buffer `roots`, by slot: its garbage,
    /// the objects among it whose destructors run, and the rest, of which what is garbage still
    /// once they have run is freed.
    fn pass(&self, roots: &[Option<Node>]) -> Result<Pass, &'static str> {
        let starts: Vec<Node> = roots.iter().flatten().copied().collect();
        let (garbage, unsure) = self.garbage(&starts, None);
        if unsure {
            return Err(ROOTS_UNKNOWN);
        }
        if self.holds_itself_with_destructors(&garbage) {
            return Err(CYCLE_COLLECTION);
        }
        let order = self.order(roots, &garbage);
        let dtors: Vec<ObjRef> = order.iter().filter_map(|&n| self.dtor_of(n)).collect();
        let own: HashSet<Node> = dtors.iter().map(|&o| Node::Obj(o)).collect();
        let free = order.into_iter().filter(|n| !own.contains(n)).collect();
        Ok(Pass { dtors, free })
    }

    /// Begins a collection: the one PHP runs on its own that is due, or `gc_collect_cycles()`'s
    /// (`manual`). `walking` says whether a `foreach` is running. Finds the garbage and empties the
    /// buffer; gives back the objects whose destructors run, in PHP's order. None where there is
    /// nothing to collect.
    pub fn collect_begin(
        &mut self,
        manual: bool,
        walking: bool,
    ) -> Result<Option<Vec<ObjRef>>, &'static str> {
        let began = Instant::now();
        if walking || !self.destructor_bases.is_empty() || self.gc.phase != Phase::Idle {
            return Err(CYCLE_COLLECTION);
        }
        if !manual && self.gc.opcache_differs {
            return Err(crate::opcache::GC_COUNTS);
        }
        if self.gc.doubt > 0 && self.made_object {
            return Err(ROOTS_UNKNOWN);
        }
        if !manual {
            self.gc.due = false;
            self.gc.parked = std::mem::take(&mut self.owed.0);
        }
        if self.gc.roots == 0 {
            return Ok(None);
        }
        let roots: Vec<Option<Node>> = self
            .gc
            .slots
            .iter()
            .map(|s| s.and_then(|r| self.root_node(r)))
            .collect();
        let Pass { dtors, free } = self.pass(&roots)?;
        self.empty_buffer();
        self.gc.runs += 1;
        self.gc.phase = Phase::Destructors;
        self.gc.running = Some(Running {
            free,
            dtors: dtors.clone(),
            current: None,
            manual,
            began,
        });
        self.gc.collector_time += began.elapsed();
        Ok(Some(dtors))
    }

    /// The turn of object `o` among the running collection's destructors: where it is still
    /// there and its destructor has not run since, the collection keeps it by one holder of its
    /// own while its destructor runs, or while it is closed, a generator.
    pub fn collection_turn(&mut self, o: ObjRef) -> Turn {
        if self.live_object(o).is_none() || self.object(o).destructed {
            return Turn::Gone;
        }
        let turn = match self.generators.contains_key(&o.index) {
            true => Turn::Close,
            false => Turn::Destruct,
        };
        let obj = self.object_mut(o);
        obj.destructed = true;
        obj.holders += 1;
        if let Some(run) = self.gc.running.as_mut() {
            run.current = Some(o);
        }
        turn
    }

    /// One of a collection's destructors is called, as a release at a statement calls one.
    pub fn collection_destructor_begins(&mut self) {
        self.destructor_bases.push(Reach::ROOT.entered(false));
    }

    /// The collection running closes generator `o`, in its destructors' turn: what it holds is
    /// let go in a free's order, what that and the destructors it makes due leave held entering
    /// the buffer until the turn ends.
    pub fn collection_closes(&mut self, o: ObjRef) {
        self.collection_destructor_begins();
        self.gc.closing = true;
        self.generator_dispose(o);
        self.collection_destructor_ends();
    }

    /// One of a collection's destructors has returned.
    pub fn collection_destructor_ends(&mut self) {
        self.destructor_bases.pop();
    }

    /// The turn of the object whose destructor the running collection ran last is over, the
    /// destructors and releases it made due done: the collection's holder of it goes, unless
    /// nothing else holds it, when the collection keeps it for its second pass.
    pub fn collection_turn_ends(&mut self) {
        self.gc.closing = false;
        if let Some(o) = self.gc.running.as_mut().and_then(|r| r.current.take())
            && let Some(obj) = self.objects.get_mut(o.index as usize)
            && obj.generation == o.generation
        {
            match obj.holders {
                0 | 1 => self.gc.kept.push(o),
                _ => obj.holders -= 1,
            }
        }
    }

    /// The running collection lets go of what it kept for its second pass and did not free.
    fn kept_go(&mut self) {
        for o in std::mem::take(&mut self.gc.kept) {
            if let Some(obj) = self.objects.get_mut(o.index as usize)
                && obj.generation == o.generation
            {
                obj.holders = obj.holders.saturating_sub(1);
            }
        }
    }

    /// Frees what of `free`, garbage in PHP's order, is still there and still garbage, giving
    /// back how many arrays and objects went.
    fn free_still(&mut self, free: &[Node]) -> u64 {
        let still: Vec<Node> = free.iter().copied().filter(|&n| self.exists(n)).collect();
        let (left, _) = self.garbage(&still, Some(&still));
        self.free_garbage(&still, &left)
    }

    /// Ends the collection running once its destructors have run: what none of them reached
    /// that is garbage still is freed; where any ran, a second pass from what they ran on and
    /// what entered the buffer since frees what is garbage then; the counts move, and, for a
    /// collection PHP ran on its own, the mark moves, the member that was about to enter enters
    /// and the releases put off are done. Gives back how many arrays and objects it freed.
    pub fn collect_finish(&mut self) -> Result<i64, &'static str> {
        let freeing = Instant::now();
        let mut run = self.gc.running.take().expect("a collection running");
        self.gc.destructor_time += freeing.duration_since(run.began);
        self.gc.phase = Phase::Freeing;
        let free = std::mem::take(&mut run.free);
        let mut freed = self.free_still(&free);
        if !run.dtors.is_empty() {
            let mut roots: Vec<Option<Node>> = run
                .dtors
                .iter()
                .filter(|&&o| self.live_object(o).is_some())
                .map(|&o| Some(Node::Obj(o)))
                .collect();
            roots.extend(
                self.gc
                    .slots
                    .iter()
                    .map(|s| s.and_then(|r| self.root_node(r))),
            );
            if roots.iter().any(Option::is_some) {
                let second = self.pass(&roots)?;
                if !second.dtors.is_empty() {
                    return Err(SECOND_PASS_DESTRUCTORS);
                }
                self.empty_buffer();
                self.gc.runs += 1;
                freed += self.free_still(&second.free);
            }
        }
        self.kept_go();
        self.gc.phase = Phase::Idle;
        let gc = &mut self.gc;
        gc.collected += freed;
        gc.free_time += freeing.elapsed();
        gc.collector_time += freeing.elapsed();
        if !run.manual {
            if freed < FREES_ENOUGH {
                gc.threshold += MARK_STEP;
                if gc.threshold > HIGHEST_MARK {
                    return Err(CYCLE_COLLECTION);
                }
            } else {
                gc.threshold = gc.threshold.saturating_sub(MARK_STEP).max(FIRST_MARK);
            }
            let mark = gc.threshold;
            gc.grow(mark);
            let parked = std::mem::take(&mut gc.parked);
            if let Some(t) = gc.trigger.take()
                && self.root_alive(t)
            {
                self.add_root(t);
            }
            for w in parked.into_iter().rev() {
                self.owed.0.push_front(w);
            }
            self.run_owed();
        }
        Ok(freed as i64)
    }

    /// Empties the buffer, as a collection does.
    fn empty_buffer(&mut self) {
        for r in std::mem::take(&mut self.gc.at).into_keys() {
            if let Root::Array(a) = r {
                self.table[a.block as usize].rooted -= 1;
            }
        }
        self.gc.slots.clear();
        self.gc.free.clear();
        self.gc.roots = 0;
    }

    /// Whether a member of the buffer is still there to enter it.
    fn root_alive(&self, r: Root) -> bool {
        match r {
            Root::Literal(_) => true,
            Root::Object(o) => self.live_object(o).is_some(),
            Root::Array(a) => self.root_node(Root::Array(a)).is_some(),
        }
    }

    /// What a collection looks through for a member of the buffer: none for an array the page's
    /// code wrote out whole, which PHP keeps with the code.
    fn root_node(&self, r: Root) -> Option<Node> {
        match r {
            Root::Object(o) => self.live_object(o).map(|_| Node::Obj(o)),
            Root::Array(a) => self.node_of(Value::Array(a)),
            Root::Literal(_) => None,
        }
    }

    /// What a collection looks through for a value: a live object, or a live array that can hold
    /// one.
    fn node_of(&self, v: Value) -> Option<Node> {
        match v {
            Value::Object(o) => self.live_object(o).map(|_| Node::Obj(o)),
            Value::Array(r) => {
                let alive = self
                    .table
                    .get(r.block as usize)
                    .is_some_and(|b| b.made_by(r.call) && (r.slot as usize) < b.arrays.len());
                if !alive {
                    return None;
                }
                let a = self.array(r);
                (a.refs > 0 && !matches!(a.held, Held::Empty | Held::Literal(_)))
                    .then_some(Node::Arr(r))
            }
            _ => None,
        }
    }

    fn slot_node(&self, s: Slot) -> Option<Node> {
        match s {
            Slot::Val(v) => self.node_of(v),
            Slot::Ref(c) => self.live_cell(c).map(|_| Node::Cell(c)),
        }
    }

    /// Whether a node a collection found is still there, after its destructors ran.
    fn exists(&self, n: Node) -> bool {
        match n {
            Node::Obj(o) => self
                .objects
                .get(o.index as usize)
                .is_some_and(|obj| obj.generation == o.generation),
            Node::Arr(r) => self.node_of(Value::Array(r)).is_some(),
            Node::Cell(c) => self.live_cell(c).is_some(),
        }
    }

    /// What a node holds that a collection looks through, in order: an object's declared
    /// properties then the ones made on it, an array's elements, a cell's value.
    fn members(&self, n: Node) -> Vec<Node> {
        let mut out = Vec::new();
        match n {
            Node::Obj(o) => {
                let obj = self.object(o);
                out.extend(
                    obj.props
                        .iter()
                        .flatten()
                        .filter_map(|&s| self.slot_node(s)),
                );
                // A generator not finished holds its variables too, in its own block.
                out.extend(
                    self.generator_vars(o)
                        .into_iter()
                        .filter_map(|s| self.slot_node(s)),
                );
                if let Some(d) = obj.dynamic {
                    let a = self.array(d);
                    if a.refs > 1 {
                        out.extend(self.node_of(Value::Array(d)));
                    } else {
                        out.extend(
                            a.entries
                                .iter()
                                .flatten()
                                .filter_map(|&(_, s)| self.slot_node(s)),
                        );
                    }
                }
            }
            Node::Arr(r) => out.extend(
                self.array(r)
                    .entries
                    .iter()
                    .flatten()
                    .filter_map(|&(_, s)| self.slot_node(s)),
            ),
            Node::Cell(c) => out.extend(self.node_of(self.cell(c).value)),
        }
        out
    }

    /// How many holders whp counts for a node.
    fn holders_of(&self, n: Node) -> u32 {
        match n {
            Node::Obj(o) => self.object(o).holders - self.gc.kept.contains(&o) as u32,
            Node::Arr(r) => self.array(r).refs,
            Node::Cell(c) => self.cell(c).holders,
        }
    }

    /// The garbage among what `starts` reach: what only they and one another hold. Within
    /// `within` only, where given. Also whether an array whp cannot match to PHP's was met.
    fn garbage(&self, starts: &[Node], within: Option<&[Node]>) -> (HashSet<Node>, bool) {
        let allowed: Option<HashSet<Node>> = within.map(|w| w.iter().copied().collect());
        let ok = |n: &Node| allowed.as_ref().is_none_or(|a| a.contains(n));
        let mut seen: HashSet<Node> = HashSet::new();
        let mut list: Vec<Node> = Vec::new();
        for &n in starts {
            if ok(&n) && seen.insert(n) {
                list.push(n);
            }
        }
        let mut inner: HashMap<Node, u32> = HashMap::new();
        let mut unsure = false;
        let mut i = 0;
        while i < list.len() {
            let n = list[i];
            i += 1;
            if let Node::Arr(r) = n
                && self.array(r).twin
            {
                unsure = true;
            }
            for m in self.members(n) {
                if !ok(&m) {
                    continue;
                }
                *inner.entry(m).or_insert(0) += 1;
                if seen.insert(m) {
                    list.push(m);
                }
            }
        }
        let mut live: HashSet<Node> = HashSet::new();
        let mut todo: Vec<Node> = list
            .iter()
            .copied()
            .filter(|n| self.holders_of(*n) > inner.get(n).copied().unwrap_or(0))
            .collect();
        for &n in &todo {
            live.insert(n);
        }
        while let Some(n) = todo.pop() {
            for m in self.members(n) {
                if ok(&m) && live.insert(m) {
                    todo.push(m);
                }
            }
        }
        let garbage = list.into_iter().filter(|n| !live.contains(n)).collect();
        (garbage, unsure)
    }

    /// Whether the garbage holds an array that holds itself by reference, and an object whose
    /// destructor is still to run.
    fn holds_itself_with_destructors(&self, garbage: &HashSet<Node>) -> bool {
        let to_destroy = garbage.iter().any(|&n| {
            matches!(n, Node::Obj(o) if {
                let obj = self.object(o);
                obj.class.dtor.is_some() && !obj.destructed
            })
        });
        to_destroy
            && garbage.iter().any(|&n| match n {
                Node::Cell(c) => match self.node_of(self.cell(c).value) {
                    Some(a @ Node::Arr(_)) => {
                        garbage.contains(&a) && self.members(a).contains(&Node::Cell(c))
                    }
                    _ => false,
                },
                _ => false,
            })
    }

    /// The garbage in PHP's order. First the members of the buffer that are garbage, by slot, the
    /// slots of those that are not, and of those freed, filled from the front by the last ones.
    /// Then, from each of those in turn, what they reach that is garbage and was not in the
    /// buffer: from each, its first member not met yet next, the others set aside, taken last
    /// first; a member is met when it is set aside.
    fn order(&self, roots: &[Option<Node>], garbage: &HashSet<Node>) -> Vec<Node> {
        let mut slots: Vec<Option<Node>> = roots
            .iter()
            .map(|r| r.filter(|n| garbage.contains(n)))
            .collect();
        let (mut i, mut j) = (0, slots.len());
        loop {
            while i < j && slots[i].is_some() {
                i += 1;
            }
            while j > i && slots[j - 1].is_none() {
                j -= 1;
            }
            if i >= j {
                break;
            }
            slots[i] = slots[j - 1].take();
            j -= 1;
            i += 1;
        }
        let firsts: Vec<Node> = slots.into_iter().flatten().collect();
        let in_buffer: HashSet<Node> = firsts.iter().copied().collect();
        let mut order = firsts.clone();
        let mut met: HashSet<Node> = HashSet::new();
        for &root in &firsts {
            if !met.insert(root) {
                continue;
            }
            let mut set_aside: Vec<Node> = Vec::new();
            let mut at = root;
            loop {
                let mut next = None;
                for m in self.members(at) {
                    if garbage.contains(&m) && met.insert(m) {
                        if next.is_none() {
                            next = Some(m);
                        } else {
                            set_aside.push(m);
                        }
                    }
                }
                at = match next.or_else(|| set_aside.pop()) {
                    Some(n) => n,
                    None => break,
                };
                if !in_buffer.contains(&at) {
                    order.push(at);
                }
            }
        }
        order
    }

    /// Frees the garbage `left`, in the order given: each node first frees what it holds that
    /// nothing else holds any more, in its order, then itself. What it holds that is not garbage
    /// is let go of as a freed object lets go of it. Gives back how many arrays and objects went.
    fn free_garbage(&mut self, order: &[Node], left: &HashSet<Node>) -> u64 {
        let mut freed: HashSet<Node> = HashSet::new();
        let mut count = 0;
        for &first in order {
            if !left.contains(&first) || !freed.insert(first) {
                continue;
            }
            let members = self.take_members(first);
            let mut walk: Vec<(Node, Vec<Slot>, usize)> = vec![(first, members, 0)];
            while let Some((_, members, next)) = walk.last_mut() {
                let Some(&s) = members.get(*next) else {
                    let (n, _, _) = walk.pop().expect("a node being freed");
                    count += self.freed(n);
                    continue;
                };
                *next += 1;
                if raw_node(s).is_some_and(|m| freed.contains(&m)) {
                    continue;
                }
                match self.slot_node(s) {
                    Some(m) if left.contains(&m) => {
                        if self.one_fewer(m) > 0 {
                            continue;
                        }
                        freed.insert(m);
                        let ms = self.take_members(m);
                        walk.push((m, ms, 0));
                    }
                    _ => self.release_from(s, self.root(), Kept::Root),
                }
            }
        }
        count
    }

    /// One holder fewer of a garbage node not yet freed, giving back how many are left.
    fn one_fewer(&mut self, n: Node) -> u32 {
        match n {
            Node::Obj(o) => {
                let obj = self.object_mut(o);
                obj.holders = obj.holders.saturating_sub(1);
                obj.holders
            }
            Node::Arr(r) => {
                let a = self.array_mut(r);
                a.refs = a.refs.saturating_sub(1);
                a.refs
            }
            Node::Cell(c) => {
                let cell = self.cell_mut(c);
                cell.holders = cell.holders.saturating_sub(1);
                cell.holders
            }
        }
    }

    /// What a garbage node being freed holds, taken from it, in order.
    fn take_members(&mut self, n: Node) -> Vec<Slot> {
        match n {
            Node::Obj(o) => {
                let before = self.table_bytes();
                let obj = self.object_mut(o);
                let props = std::mem::take(&mut obj.props);
                let dynamic = obj.dynamic.take();
                if dynamic.is_some() {
                    self.properties_gone(o);
                }
                self.prop_bytes -= props.capacity() * size_of::<Option<Slot>>();
                let after = self.table_bytes();
                self.resized(Home::REQUEST, before, after);
                let mut out: Vec<Slot> = props.into_iter().flatten().collect();
                if let Some(d) = dynamic {
                    if self.array(d).refs > 1 {
                        out.push(Slot::Val(Value::Array(d)));
                    } else {
                        self.array_mut(d).refs = 0;
                        self.array_gone(d);
                        out.extend(self.array(d).entries.iter().flatten().map(|&(_, s)| s));
                    }
                }
                out
            }
            Node::Arr(r) => {
                self.array_mut(r).refs = 0;
                self.array_gone(r);
                self.array(r)
                    .entries
                    .iter()
                    .flatten()
                    .map(|&(_, s)| s)
                    .collect()
            }
            Node::Cell(c) => vec![Slot::Val(self.cell(c).value)],
        }
    }

    /// The end of freeing a garbage node, once what it held is let go: an object's place is freed,
    /// a cell's too. Gives back 1 for an array or an object, which PHP counts.
    fn freed(&mut self, n: Node) -> u64 {
        match n {
            Node::Obj(o) => {
                self.free_place(o);
                1
            }
            Node::Arr(_) => 1,
            Node::Cell(c) => {
                self.free_cell_place(c);
                0
            }
        }
    }

    // -----------------------------------------------------------------------------------------
    // The functions

    /// `gc_status()`: the collector's counts and times, as PHP gives them.
    pub fn gc_status(&mut self, line: u32) -> Result<Value, Refusal> {
        if self.gc.opcache_differs {
            return Err(Refusal::at(crate::opcache::GC_COUNTS, line));
        }
        if self.gc.doubt > 0 {
            return Err(Refusal::at(ROOTS_UNKNOWN, line));
        }
        if self.gc.phase != Phase::Idle {
            return Err(Refusal::at(CYCLE_COLLECTION, line));
        }
        let Some(size) = self.gc.size else {
            return Err(Refusal::at(BUFFER_UNREAD, line));
        };
        let gc = &self.gc;
        let secs = |d: Duration| Value::Float(d.as_secs_f64());
        let entries: [(&'static [u8], Value); 12] = [
            (b"running", Value::Bool(false)),
            (b"protected", Value::Bool(false)),
            (b"full", Value::Bool(false)),
            (b"runs", Value::Int(gc.runs as i64)),
            (b"collected", Value::Int(gc.collected as i64)),
            (b"threshold", Value::Int(gc.threshold as i64)),
            (b"buffer_size", Value::Int(size as i64)),
            (b"roots", Value::Int(gc.roots as i64)),
            (b"application_time", secs(gc.started.elapsed())),
            (b"collector_time", secs(gc.collector_time)),
            (b"destructor_time", secs(gc.destructor_time)),
            (b"free_time", secs(gc.free_time)),
        ];
        let a = self.new_array(self.current_block());
        for (k, v) in entries {
            self.set(a, Key::Str(Str::Page(k)), v, line)?;
        }
        Ok(Value::Array(a))
    }

    /// Under `whp serve`, the array the page writes out whole `id` names is one OPcache keeps out of
    /// PHP's buffer.
    pub fn opcache_literal(&mut self, id: LitId) {
        self.gc.opcache_lits.insert(id);
    }

    /// `gc_enable()` and `gc_disable()`: whether PHP collects on its own.
    pub fn gc_set_enabled(&mut self, on: bool) {
        self.gc.enabled = on;
        self.gc.toggled = true;
    }

    /// `gc_enabled()`.
    pub fn gc_enabled(&self) -> bool {
        self.gc.enabled
    }

    /// What `zend.enable_gc` reads as once `gc_enable()` or `gc_disable()` has set it.
    pub fn gc_setting(&self) -> Option<&'static [u8]> {
        self.gc
            .toggled
            .then_some(if self.gc.enabled { b"1" } else { b"0" })
    }
}
