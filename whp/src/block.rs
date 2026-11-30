// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A request's blocks: the request's own, and one for each call in progress, the innermost last.
//! A block holds what its call made: its variables, its strings, its growing strings and its
//! arrays. A call's block is let go whole when the call returns, once what it gives back is
//! copied out; the request's own goes when the request does.
//!
//! A value names where it lies (its block, the call that made that block, and its place in it)
//! rather than pointing into memory. So the blocks are plain data the request owns, and a request
//! that waits moves between threads whole. Every read goes through the blocks and finds the block
//! its value names still made by the same call: a value read after its block went stops the
//! request there, and never reads another call's memory.
//!
//! A reference is a cell in one table the request owns: a value, the count of the slots that
//! hold it, and its home, the block it lives as long as. Nothing holds anything of a block younger
//! than its own: a write lands in its slot's home, copying there what lies deeper, so a call's
//! block goes whole with the cells homed in it.
//!
//! An object is an entry in a second table the request owns, named by its place and a generation
//! as a cell is: its class, its properties, the count of the slots that hold it, and its home. A
//! write into a property lands in the object's home, and a handle written into a slot older than
//! the object's home moves the object there, with what its properties hold. An object nobody holds
//! is freed at once, its place taken again by the next object made; one whose class has a
//! destructor falls due first, and every release after it waits until its destructor has run.

use std::borrow::Borrow;
use std::collections::VecDeque;
use std::hash::{BuildHasher, Hash, Hasher};
use std::mem::size_of;

use hashbrown::{DefaultHashBuilder, HashMap, HashSet, HashTable};

mod closures;
mod collect;
mod generators;
pub(crate) mod memory;

pub use closures::{Closure, Lazy, Target};
pub use collect::{COLLECTED_FINALLY, CYCLE_COLLECTION, Held, Kept, Turn};
pub use generators::{
    CLOSURE as GEN_CLOSURE, DELEGATE, FIXED as GEN_FIXED, KEY, RETURN, State, VALUE,
};
pub(crate) use memory::{CHUNK, GUARD, Made, compiled as compiled_memory, frame as frame_memory};

use crate::Refusal;
use crate::compile::Class;
use crate::value::{ArrayRef, CellRef, Key, ObjRef, Piece, Slot, Span, Str, Value};

/// The first chunk of a block's strings, and the most a chunk grows to.
const CHUNK_FIRST: usize = 256;
const CHUNK_MOST: usize = 64 * 1024;

/// A string longer than this is a chunk of its own.
const OWN: usize = CHUNK_MOST / 4;

/// The place of a span that is a growing buffer, rather than a chunk.
const BUF: u32 = 1 << 31;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// A chunk of the block's strings, which is never written past the room it was made with.
    Chunk(usize),
    /// A growing buffer, which `.=` starts and which moves as it grows.
    Buf(usize),
}

impl Place {
    fn of(code: u32) -> Place {
        if code & BUF == 0 {
            Place::Chunk(code as usize)
        } else {
            Place::Buf((code & !BUF) as usize)
        }
    }

    fn code(self) -> u32 {
        match self {
            Place::Chunk(i) => i as u32,
            Place::Buf(i) => i as u32 | BUF,
        }
    }
}

/// What a value read after its block was let go meets: whp's own fault, never a page's, so the
/// request stops.
#[cold]
fn gone() -> ! {
    panic!("whp read a value after its block was let go")
}

/// A block, by its place in the request's table: where what a call makes goes, a frame's scope,
/// a cell's or an object's home. The request's own is [`Home::REQUEST`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Home(u32);

impl Home {
    /// The request's own block, which no call's place ever is.
    pub const REQUEST: Home = Home(0);
}

impl std::fmt::Display for Home {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl ArrayRef {
    /// The block the array lies in.
    pub fn home(self) -> Home {
        Home(self.block)
    }
}

impl Span {
    /// The block the string lies in.
    pub fn home(self) -> Home {
        Home(self.block)
    }
}

impl std::ops::Index<Home> for Vec<Block> {
    type Output = Block;

    fn index(&self, d: Home) -> &Block {
        &self[d.0 as usize]
    }
}

impl std::ops::IndexMut<Home> for Vec<Block> {
    fn index_mut(&mut self, d: Home) -> &mut Block {
        &mut self[d.0 as usize]
    }
}

/// Where a slot lies: a variable of the scope whose block is a home, one named there by a key
/// made while the request ran (`$GLOBALS[$k]` in the request's scope, `$$name` in any), an
/// element of an array, or a property of an object, by its name.
#[derive(Clone, Copy, Debug)]
pub enum At {
    Var(Home, &'static [u8]),
    Named(Home, Key),
    Elem(ArrayRef, Key),
    /// A property made on an object, not one its class declares.
    Prop(ObjRef, Str),
    /// A property the object's class declares, by its place among them.
    Declared(ObjRef, u32),
}

/// A variable's name: one a page writes, or one made while the request ran, which the request's
/// block keeps and counts.
enum Name {
    Page(&'static [u8]),
    Made(Box<[u8]>),
}

impl Name {
    fn bytes(&self) -> &[u8] {
        match self {
            Name::Page(b) => b,
            Name::Made(b) => b,
        }
    }

    /// The bytes the name holds beyond the map's own room.
    fn held(&self) -> usize {
        match self {
            Name::Page(_) => 0,
            Name::Made(b) => b.len(),
        }
    }
}

impl Borrow<[u8]> for Name {
    fn borrow(&self) -> &[u8] {
        self.bytes()
    }
}

impl Hash for Name {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.bytes().hash(state)
    }
}

impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool {
        self.bytes() == other.bytes()
    }
}

impl Eq for Name {}

/// An array: an ordered map from keys to slots, shared between its holders and copied before a
/// holder writes to it. `refs` counts its holders.
pub struct Array {
    refs: u32,
    /// Every entry in order; a removed one leaves its position empty.
    entries: Vec<Option<(Key, Slot)>>,
    /// The hash of each position's key.
    hashes: Vec<u64>,
    /// The positions of the live entries, by their keys' hashes.
    index: HashTable<usize>,
    len: usize,
    /// The key the next appended element takes; none until an int key has been used.
    next: Option<i64>,
    /// The array's pointer, which `current`, `key`, `next`, `prev`, `reset` and `end` read and
    /// move: the position of a live entry, or the end of the entries once it is off the array,
    /// where the next element appended lands on it. [`LOST`] where whp cannot tell where PHP has
    /// it.
    pos: usize,
    /// PHP surely holds the array as a list numbered from 0 in order with no empty places, which
    /// `array_values` hands back as it is.
    packed: bool,
    /// PHP may hold empty places among the array's elements: one was removed, or an int key was
    /// written past the next one.
    sparse: bool,
    /// An element was removed from it, or from the array it was made from, so PHP may hold the
    /// empty place the element left.
    removed: bool,
    /// PHP surely holds the array as a table of keys rather than a list: a string key was written
    /// to it. It puts every element added after the ones it holds.
    keyed: bool,
    /// The most places PHP may have used for the array's elements, the empty ones among them.
    used: usize,
    /// PHP shares the array with a holder whp copied it apart for, so PHP may copy it before a
    /// write that whp makes in place.
    twin: bool,
    /// An int key was written past the next one, so PHP may hold empty places whp does not.
    skipped: bool,
    /// PHP may hold the elements in places other than whp's entries, empty ones among them:
    /// an element was added after empty places at the end, which PHP drops; or to an array
    /// with empty places once its first room was used, which PHP may move together; or the
    /// array was copied from a list with empty places, which PHP may keep.
    unplaced: bool,
    /// How PHP holds it, for its buffer of possible cycles.
    held: Held,
}

/// The pointer of an array where whp cannot tell where PHP has it: off the array when PHP may
/// have moved its elements together under it, or when PHP may have copied the array for a write
/// whp made in place.
const LOST: usize = usize::MAX;

/// What reading or moving a [`LOST`] pointer meets.
const LOST_POINTER: &str = "an array's pointer, off the array when PHP may have moved it";

/// The places PHP first holds an array's elements in. Once it has used them all, an element added
/// after others were removed may move the rest together, and a pointer off the array is no
/// longer where that element lands.
const FIRST_ROOM: usize = 8;

/// The most compiled patterns a request keeps; one past them is compiled at each call.
const KEPT_PATTERNS: usize = 4096;

/// How `next`, `prev`, `reset` and `end` move an array's pointer.
#[derive(Clone, Copy)]
pub enum Move {
    Next,
    Prev,
    First,
    Last,
}

impl Array {
    /// A new, empty array with one holder: whoever made it.
    fn new(room: usize) -> Self {
        Array {
            refs: 1,
            entries: Vec::with_capacity(room),
            hashes: Vec::with_capacity(room),
            index: HashTable::with_capacity(room),
            len: 0,
            next: None,
            pos: 0,
            packed: true,
            sparse: false,
            removed: false,
            keyed: false,
            used: 0,
            twin: false,
            skipped: false,
            unplaced: false,
            held: Held::Own,
        }
    }

    /// Whether an empty place lies between two of its elements.
    fn holes_inside(&self) -> bool {
        let end = self
            .entries
            .iter()
            .rposition(|e| e.is_some())
            .map_or(0, |p| p + 1);
        self.entries[..end].iter().any(|e| e.is_none())
    }

    /// Whether the pointer is off the array, past its last entry.
    fn off(&self) -> bool {
        self.pos == self.entries.len()
    }

    /// The position of the first live entry at or after `from`, or the end of the entries.
    fn live_from(&self, from: usize) -> usize {
        (from..self.entries.len())
            .find(|&p| self.entries[p].is_some())
            .unwrap_or(self.entries.len())
    }

    /// The pointer put on the first element, or off an array with none.
    fn rewind(&mut self) {
        self.pos = self.live_from(0);
    }

    /// What an array made again from this one's live entries, in order, carries over: the
    /// pointer on the same element, or off the array; and what PHP may hold of it. A copy
    /// `apart` from a holder that shares the array puts a pointer that is off the array on its
    /// first element, as PHP does.
    fn carry_to(&self, new: &mut Array, apart: bool) {
        new.pos = if self.pos == LOST {
            LOST
        } else if self.off() {
            if apart { 0 } else { new.entries.len() }
        } else {
            self.entries[..self.pos]
                .iter()
                .filter(|e| e.is_some())
                .count()
        };
        new.packed = self.packed;
        new.sparse = self.sparse;
        new.removed = self.removed;
        new.keyed = self.keyed;
        new.used = self.used.max(new.entries.len());
        new.twin = self.twin && !apart;
        new.skipped = self.skipped;
        // A copy of a list keeps the empty places PHP holds, which whp's copy drops.
        new.unplaced = self.unplaced || (!self.keyed && self.holes_inside());
    }

    /// The bytes the array holds beyond its own place in its block.
    fn bytes(&self) -> usize {
        self.entries.capacity() * size_of::<Option<(Key, Slot)>>()
            + self.hashes.capacity() * size_of::<u64>()
            + self.index.allocation_size()
    }

    /// Appends an entry whose key the array does not hold.
    fn append(&mut self, hash: u64, key: Key, slot: Slot) {
        let pos = self.entries.len();
        if self.entries.last().is_some_and(|e| e.is_none()) || (pos >= FIRST_ROOM && self.len < pos)
        {
            self.unplaced = true;
        }
        self.entries.push(Some((key, slot)));
        self.hashes.push(hash);
        let Array { index, hashes, .. } = self;
        index.insert_unique(hash, pos, |&p| hashes[p]);
        self.len += 1;
    }

    /// Every live entry with its key's hash, in order.
    fn items(&self) -> Vec<(u64, Key, Slot)> {
        self.entries
            .iter()
            .zip(&self.hashes)
            .filter_map(|(e, &h)| e.map(|(k, s)| (h, k, s)))
            .collect()
    }
}

/// A reference: the value its holders share, how many slots hold it, and the block it lives as
/// long as. A freed cell's generation goes up by one.
struct Cell {
    value: Value,
    holders: u32,
    home: Home,
    generation: u32,
}

/// An object: its class, its declared properties in their class's order (none where one is
/// unset), the array of the properties made on it in the order made, how many slots hold it, the
/// block it lives as long as, and its generation, which goes up by one when its place is freed;
/// and whether its destructor has been queued to run, which it never is twice.
struct Object {
    class: &'static Class,
    props: Vec<Option<Slot>>,
    dynamic: Option<ArrayRef>,
    holders: u32,
    home: Home,
    generation: u32,
    destructed: bool,
}

/// The object table PHP's server keeps beside whp's under `whp serve`, where OPcache never makes
/// some objects: by each of whp's places, the place that server gives the object there, none for
/// one OPcache never makes; its free places, the last freed taken first; and whether an object
/// OPcache may or may not make was made, after which no id is sure.
#[derive(Default)]
struct Shadow {
    at: Vec<Option<u32>>,
    free: Vec<u32>,
    len: u32,
    /// The place the object made last took there, and whether it was a free one.
    last: Option<(u32, bool)>,
    unsure: bool,
}

impl Shadow {
    /// An object made at whp's place `place`: it takes the place freed last there too, if any.
    fn make(&mut self, place: u32) {
        let (s, reused) = match self.free.pop() {
            Some(s) => (s, true),
            None => {
                self.len += 1;
                (self.len - 1, false)
            }
        };
        let p = place as usize;
        if self.at.len() <= p {
            self.at.resize(p + 1, None);
        }
        self.at[p] = Some(s);
        self.last = Some((s, reused));
    }

    /// The object made last, at whp's place `place`, is one PHP's server never makes.
    fn unmade(&mut self, place: u32) {
        let s = self.at.get_mut(place as usize).and_then(Option::take);
        match (s, self.last.take()) {
            (Some(s), Some((last, reused))) if s == last => match reused {
                true => self.free.push(s),
                false => self.len -= 1,
            },
            _ => self.unsure = true,
        }
    }

    /// The object at whp's place `place` is freed.
    fn free(&mut self, place: u32) {
        if let Some(s) = self.at.get_mut(place as usize).and_then(Option::take) {
            self.free.push(s);
        }
        self.last = None;
    }

    /// Whether the object at whp's place `place` has the same id in PHP's server.
    fn shows(&self, place: u32) -> bool {
        !self.unsure && self.at.get(place as usize).copied().flatten() == Some(place)
    }
}

/// A release put off because a destructor or a cycle collection runs first: one holder of what a
/// slot holds, let go, with where the release stood when it was put off and what it does to PHP's
/// roots; or the place of an object whose properties have gone, freed.
#[derive(Clone, Copy, Debug)]
enum Work {
    Release(Slot, Reach, Kept),
    Free(ObjRef),
}

/// What freeing a value nested deeper than PHP frees meets: PHP's own release runs out of stack.
pub const FREEING_TOO_DEEP: &str = "freeing values nested deeper than PHP can";

/// What a destructor that falls due deeper inside a release than PHP can call one meets: PHP
/// throws its error for running out of stack there.
pub const DESTRUCTOR_TOO_DEEP: &str =
    "a destructor called inside a release nested deeper than PHP can, an error PHP throws";

/// The deepest release of each shape PHP ran in every run, read off the oracle (PHP 8.5.11, its
/// default 8 MiB stack): arrays nested in arrays, objects held by an object's property, objects
/// each holding an array that holds the next, and objects each holding the next through a
/// reference. And the deepest such chain of objects whose class has a destructor.
const PHP_FREES_ARRAYS: u64 = 261_350;
const PHP_FREES_OBJECTS: u64 = 104_550;
const PHP_FREES_OBJECTS_THROUGH_ARRAYS: u64 = 74_650;
const PHP_FREES_OBJECTS_THROUGH_REFERENCES: u64 = 87_125;
const PHP_DESTRUCTS_OBJECTS: u64 = 103_900;
/// The objects PHP frees beyond `PHP_FREES_OBJECTS` when its request ends.
const PHP_FREES_MORE_AT_THE_END: u64 = 50;

/// The stack a release may use, in the units the weights below are counted in, so that each
/// shape above fits exactly and one more of it does not.
const FREE_BUDGET: u64 =
    PHP_FREES_ARRAYS * PHP_FREES_OBJECTS * (2 * PHP_FREES_OBJECTS_THROUGH_ARRAYS - 1);
/// An array let go by an array or by a variable.
const FREE_ARRAY: u64 = FREE_BUDGET / PHP_FREES_ARRAYS;
/// An object let go by an object's property or by a variable.
const FREE_OBJECT: u64 = FREE_BUDGET / PHP_FREES_OBJECTS;
/// An array let go by an object's property, or an object let go by an array.
const FREE_ACROSS: u64 = (FREE_BUDGET - FREE_OBJECT) / (2 * PHP_FREES_OBJECTS_THROUGH_ARRAYS - 1);
/// What a reference the release frees on the way adds.
const FREE_CELL: u64 =
    (FREE_BUDGET - FREE_OBJECT) / (PHP_FREES_OBJECTS_THROUGH_REFERENCES - 1) - FREE_OBJECT;
/// What a destructor's call needs beyond the release it is called from.
const DESTRUCTOR_CALL: u64 = FREE_BUDGET - PHP_DESTRUCTS_OBJECTS * FREE_OBJECT;
/// The stack a release may use as the request ends.
const FREE_BUDGET_AT_THE_END: u64 = FREE_BUDGET + PHP_FREES_MORE_AT_THE_END * FREE_OBJECT;

/// What holds a value a release lets go of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holder {
    /// A variable, the operand stack, or anything else that is not an array or an object.
    Root,
    Array,
    Object,
}

/// Where a release stands: the stack PHP's release has used on the way to the holder, what the
/// holder is, and whether a reference freed on the way lies between them.
#[derive(Clone, Copy, Debug)]
struct Reach {
    used: u64,
    holder: Holder,
    through_cell: bool,
}

impl Reach {
    const ROOT: Reach = Reach {
        used: 0,
        holder: Holder::Root,
        through_cell: false,
    };

    /// The stack used once the release enters an array (`array`) or an object held here.
    fn entered(self, array: bool) -> u64 {
        let own = match (array, self.holder) {
            (true, Holder::Root | Holder::Array) => FREE_ARRAY,
            (false, Holder::Root | Holder::Object) => FREE_OBJECT,
            _ => FREE_ACROSS,
        };
        let cell = if self.through_cell { FREE_CELL } else { 0 };
        self.used.saturating_add(own).saturating_add(cell)
    }
}

impl Default for Reach {
    fn default() -> Self {
        Reach::ROOT
    }
}

impl Reach {
    /// Where a release of what an array or an object holds stands, the holder entered at `used`.
    fn inside(used: u64, holder: Holder) -> Reach {
        Reach {
            used,
            holder,
            through_cell: false,
        }
    }
}

/// An array or an object a release is letting go of what it holds, one slot after another.
enum Freeing {
    /// An array nobody holds: the next position to let go, the stack used once inside it, and
    /// what letting go of its elements does to PHP's roots.
    Array {
        r: ArrayRef,
        next: usize,
        used: u64,
        inner: Kept,
    },
    /// An object nobody holds: its declared properties, taken from it, the next to let go, the
    /// array of those made on it, and the stack used once inside it.
    Object {
        o: ObjRef,
        props: Vec<Option<Slot>>,
        next: usize,
        dynamic: Option<ArrayRef>,
        used: u64,
    },
}

/// The releases put off behind a destructor that is due, in the order they are owed, and where
/// the release stood that made it due. Each `Release` holds one holder of what its slot holds.
#[derive(Default)]
pub struct Owed(VecDeque<Work>, Reach);

impl Owed {
    /// The slots the releases still hold, for the audit.
    #[cfg(feature = "count")]
    pub fn slots(&self) -> impl Iterator<Item = Slot> + '_ {
        self.0.iter().filter_map(|w| match w {
            Work::Release(s, _, _) => Some(*s),
            Work::Free(_) => None,
        })
    }
}

/// What a settling walk starts on: a value, with whether another holder keeps it as well; an
/// object; or a cell.
#[derive(Clone, Copy)]
enum Settle {
    Value(Value, bool),
    Object(ObjRef),
    Cell(CellRef),
}

/// What a settling walk is inside, waiting on what it holds to be settled, each with the block
/// it settles into, `to`.
enum Settling {
    /// An array being copied into the block: its entries, the next to take, the copy so far, the
    /// key it appends after its last, whether another holder keeps it, and the entry whose value
    /// or cell is being settled.
    Array {
        r: ArrayRef,
        items: Vec<(u64, Key, Slot)>,
        next: usize,
        new: Box<Array>,
        src_next: Option<i64>,
        shared: bool,
        waiting: Option<(u64, Key, Slot)>,
        to: Home,
    },
    /// An object moved home to the block: the next of its declared properties to settle, how
    /// many it has (that many stands for the array of those made on it), and the property being
    /// settled, with whether it holds a value rather than a cell.
    Object {
        o: ObjRef,
        next: usize,
        len: usize,
        waiting: Option<(usize, bool)>,
        to: Home,
    },
    /// A cell moved home to the block, its value settled once started.
    Cell { c: CellRef, started: bool, to: Home },
}

impl Settling {
    /// The block it settles into.
    fn to(&self) -> Home {
        match *self {
            Settling::Array { to, .. }
            | Settling::Object { to, .. }
            | Settling::Cell { to, .. } => to,
        }
    }
}

struct Block {
    /// The call that made the block; 0 for the request's own. A freed block keeps it until its
    /// place is taken again.
    call: u32,
    /// Whether the block's place is free: its call has returned.
    freed: bool,
    /// The block's position on the list of calls in progress, the request's 0: a block of a
    /// higher rank is younger. A freed block keeps the rank it had. A closure's block, which is
    /// on no list, ranks as the outermost call of the closure in progress, or past every call
    /// where none is.
    rank: u32,
    /// Whether the block is a closure's own, living as long as its object.
    owned: bool,
    /// The call's variables; the request's own are the page's.
    vars: HashMap<Name, Slot>,
    chunks: Vec<Vec<u8>>,
    /// The chunk short strings go into.
    small: Option<usize>,
    /// The room of the next chunk for short strings.
    next_chunk: usize,
    bufs: Vec<Vec<u8>>,
    arrays: Vec<Array>,
    /// The cells made or moved here; one since freed or moved out stays listed until the list
    /// is tidied or the block goes.
    homed: Vec<CellRef>,
    /// The objects made or moved here, listed as `homed` lists cells.
    objects: Vec<ObjRef>,
    /// The names of the variables of a call made by a name made while it ran (`$$name`), in the
    /// order made, a name made again listed again.
    named: Vec<Box<[u8]>>,
    /// How many of the block's arrays are in PHP's buffer of possible cycles.
    rooted: u32,
    /// The bytes the block holds.
    held: usize,
    /// What the count of PHP's memory holds for the block's strings and arrays.
    counted: u64,
}

impl Block {
    fn new(call: u32, rank: u32) -> Self {
        Block {
            call,
            freed: false,
            rank,
            owned: false,
            vars: HashMap::new(),
            chunks: Vec::new(),
            small: None,
            next_chunk: CHUNK_FIRST,
            bufs: Vec::new(),
            arrays: Vec::new(),
            homed: Vec::new(),
            objects: Vec::new(),
            named: Vec::new(),
            rooted: 0,
            held: 0,
            counted: 0,
        }
    }

    /// Whether the block is still the one call `call` made: its place not freed since, nor
    /// taken again by another call.
    fn made_by(&self, call: u32) -> bool {
        !self.freed && self.call == call
    }

    fn place(&self, p: Place) -> &Vec<u8> {
        match p {
            Place::Chunk(i) => &self.chunks[i],
            Place::Buf(i) => &self.bufs[i],
        }
    }

    fn place_mut(&mut self, p: Place) -> &mut Vec<u8> {
        match p {
            Place::Chunk(i) => &mut self.chunks[i],
            Place::Buf(i) => &mut self.bufs[i],
        }
    }

    /// Two different places of the block: the first to write to, the second to read from.
    fn two(&mut self, to: Place, from: Place) -> (&mut Vec<u8>, &[u8]) {
        match (to, from) {
            (Place::Chunk(a), Place::Chunk(b)) => pair(&mut self.chunks, a, b),
            (Place::Buf(a), Place::Buf(b)) => pair(&mut self.bufs, a, b),
            (Place::Chunk(a), Place::Buf(b)) => (&mut self.chunks[a], &self.bufs[b]),
            (Place::Buf(a), Place::Chunk(b)) => (&mut self.bufs[a], &self.chunks[b]),
        }
    }
}

fn pair(v: &mut [Vec<u8>], to: usize, from: usize) -> (&mut Vec<u8>, &[u8]) {
    if to < from {
        let (low, high) = v.split_at_mut(from);
        (&mut low[to], &high[0])
    } else {
        let (low, high) = v.split_at_mut(to);
        (&mut high[0], &low[from])
    }
}

#[cfg(feature = "count")]
static LIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(feature = "count")]
static LIVE_CELLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The bytes every block of the process still holds, across all its requests: 0 once every
/// request has ended.
#[cfg(feature = "count")]
pub fn live_block_bytes() -> usize {
    LIVE.load(std::sync::atomic::Ordering::Relaxed)
}

/// The cells every request of the process still holds: 0 once every request has ended.
#[cfg(feature = "count")]
pub fn live_cells() -> usize {
    LIVE_CELLS.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(feature = "count")]
static LIVE_OBJECTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The objects every request of the process still holds: 0 once every request has ended.
#[cfg(feature = "count")]
pub fn live_objects() -> usize {
    LIVE_OBJECTS.load(std::sync::atomic::Ordering::Relaxed)
}

/// The bytes one request's blocks still hold, which its host reads after the request has gone:
/// 0 once its blocks have gone with it.
#[cfg(feature = "count")]
#[derive(Debug, Clone, Default)]
pub struct HeldBytes(std::sync::Arc<std::sync::atomic::AtomicUsize>);

#[cfg(feature = "count")]
impl HeldBytes {
    /// The bytes the request's blocks hold now.
    pub fn get(&self) -> usize {
        self.0.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn add(&self, n: usize) {
        self.0.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
    }

    fn sub(&self, n: usize) {
        self.0.fetch_sub(n, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(feature = "count")]
static ENDED_LEFT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(feature = "count")]
static ENDED_MOST: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(feature = "count")]
static ENDED_TABLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What the requests that ended since the last reading did with their cells, each read as its
/// blocks went.
#[cfg(feature = "count")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EndedCells {
    /// The cells left: those a call's block swept while a slot still counted as holding them,
    /// and those still live once the request let go of everything it held at its end (its own
    /// variables, its functions' statics and what its arrays still held), read before its blocks
    /// dropped. 0 where every holder was counted exactly.
    pub left: usize,
    /// The most cells any of them held live at once.
    pub most: usize,
    /// The longest any of their cell tables grew: the furthest place a cell took, plus one.
    pub table: usize,
}

/// What the requests that ended since the last reading did with their cells; reading it starts
/// the next reading from nothing. A request run alone reads its own.
#[cfg(feature = "count")]
pub fn take_ended_cells() -> EndedCells {
    use std::sync::atomic::Ordering::Relaxed;
    EndedCells {
        left: ENDED_LEFT.swap(0, Relaxed),
        most: ENDED_MOST.swap(0, Relaxed),
        table: ENDED_TABLE.swap(0, Relaxed),
    }
}

#[cfg(feature = "count")]
impl Drop for Block {
    fn drop(&mut self) {
        LIVE.fetch_sub(self.held, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(feature = "count")]
impl Drop for Blocks {
    fn drop(&mut self) {
        use std::sync::atomic::Ordering::Relaxed;
        // A request that ran to its end lets go of what it still holds, as a call's return does:
        // its variables, its functions' statics, then what its arrays still hold. A cell live
        // after that was held more often than counted.
        if self.list.len() == 1 {
            // Nothing falls due as the request goes: its end ran every destructor, or a refusal
            // stopped it, and the releases owed behind one are done here.
            self.sweeping = true;
            self.gc_dropped();
            if let Some((o, owed)) = self.take_due() {
                self.release(Value::Object(o));
                self.owed = owed;
                self.run_owed();
            }
            self.release_vars(Home::REQUEST);
            for c in std::mem::take(&mut self.statics) {
                if self.live_cell(c).is_some() {
                    self.release_cell(c);
                }
            }
            self.release_arrays(Home::REQUEST);
            self.release_owned_cells();
        }
        let live = self.cells.len() - self.free.len();
        ENDED_LEFT.fetch_add(live + self.swept_held, Relaxed);
        ENDED_MOST.fetch_max(self.most_cells, Relaxed);
        ENDED_TABLE.fetch_max(self.cells.len(), Relaxed);
        LIVE_CELLS.fetch_sub(live, Relaxed);
        // Objects still live hold one another, and go with the blocks.
        LIVE_OBJECTS.fetch_sub(self.objects.len() - self.free_objects.len(), Relaxed);
        // Every block goes with them, with all it holds.
        self.held_bytes.sub(self.live);
    }
}

/// A request's blocks, its cells, its objects, and the count of the bytes they hold.
pub struct Blocks {
    /// The request's blocks, by place: the request's own at 0, never freed.
    table: Vec<Block>,
    /// The places freed, the last freed taken first.
    free_blocks: Vec<u32>,
    /// The places of the calls in progress, the request's first and the innermost last.
    list: Vec<u32>,
    cells: Vec<Cell>,
    /// The cells free to be made again.
    free: Vec<u32>,
    hasher: DefaultHashBuilder,
    /// The bytes the live blocks hold, and the most they held at once.
    live: usize,
    peak: usize,
    /// The bytes the largest block of a call held when it was let go.
    call_max: usize,
    /// The most cells live at once.
    #[cfg(feature = "count")]
    most_cells: usize,
    /// The cells a call's block freed while a slot still counted as holding them.
    #[cfg(feature = "count")]
    swept_held: usize,
    /// The bytes the live blocks hold, as the request's host reads them once it has gone.
    #[cfg(feature = "count")]
    held_bytes: HeldBytes,
    /// The functions' statics, which the request's table of statics holds until it ends.
    #[cfg(feature = "count")]
    statics: Vec<CellRef>,
    /// The request's objects, live and freed, by place.
    objects: Vec<Object>,
    /// The places of the objects freed, the last freed taken first.
    free_objects: Vec<u32>,
    /// Whether a new object takes a new place, past every other, and never a freed one: from
    /// when the request's end runs the destructors of the objects left, by place.
    new_places_only: bool,
    /// The bytes the objects' declared properties take.
    prop_bytes: usize,
    /// Whether the request has made an object.
    made_object: bool,
    /// Whether a call's block going is letting go of what only a cycle held.
    sweeping: bool,
    /// Whether a call's block going freed an object only a cycle of references held, or let go
    /// of an array that holds one: PHP keeps such an object until its cycle collection runs.
    cycle_object: bool,
    /// PHP's buffer of possible cycles and its collector.
    gc: collect::Collector,
    /// Served by `whp serve`: the object table PHP's server keeps, where OPcache never makes
    /// some objects.
    shadow: Option<Shadow>,
    /// Whether the `max()` or `min()` about to run is one OPcache may work out while it compiles.
    fold: bool,
    /// Whether the `min()` about to run is called by its name with two arguments written.
    pair: bool,
    /// The error the last `json_encode` left, as `json_last_error` gives it.
    json_error: i64,
    /// What the `jsonSerialize()` of each object the `json_encode` about to run encodes gave, by
    /// the encoding's number for it.
    json_given: Vec<(usize, Value)>,
    /// The error the last `preg_*` call left, as `preg_last_error` gives it.
    preg_error: i64,
    /// Each pattern a `preg_*` call compiled, by its text, kept for the rest of the request.
    patterns: HashMap<Box<[u8]>, std::sync::Arc<crate::pcre::Regex>>,
    /// The string `strtok` last started on and where its next token is looked for, until the
    /// tokens run out.
    tokens: Option<(Vec<u8>, usize)>,
    /// An object whose last holder went and whose destructor is to run before anything else is
    /// released; the queue holds it, with one holder.
    due: Option<ObjRef>,
    /// The releases owed after the due destructor, in order.
    owed: Owed,
    /// Where the release stood that made the due object's destructor fall due.
    due_at: Reach,
    /// For each destructor running, the stack used by the release it was called from, the
    /// innermost last: a release made inside it starts there.
    destructor_bases: Vec<u64>,
    /// The stack a release may use: less at a statement than as the request ends.
    free_budget: u64,
    /// What a walk met that PHP cannot do, past its stack: the request stops at the instruction
    /// that met it.
    too_deep: Option<&'static str>,
    /// The names of the request's variables in the order its end walks them, each once, and
    /// the same names as a set.
    globals: Vec<Box<[u8]>>,
    listed: HashSet<Box<[u8]>>,
    /// Whether the request's end has stopped running destructors: none falls due after it.
    destructors_stopped: bool,
    /// Whether a fatal error has stopped the page: no generator runs its `finally` after it.
    unclean: bool,
    /// The typed properties `unset` has reached, by object and place: PHP calls an object's
    /// `__get` and its kin for those, and not for one left uninitialized from its declaration.
    cleared: Vec<(ObjRef, u32)>,
    /// The typed properties that hold a reference, each with its cell: a write through the cell
    /// is one each property's type must take.
    typed_refs: Vec<(CellRef, ObjRef, u32)>,
    /// Whether the code writing runs in strict mode, as the machine last set it: a write
    /// through a reference a typed property holds converts in that mode.
    pub strict: bool,
    /// The request's `precision` and `serialize_precision`, as the machine last set them: the
    /// digits a float is written with as text, and by `var_dump`, `var_export` and `json_encode`.
    pub precision: i64,
    pub serialize_precision: i64,
    /// The request's `default_charset`, as the machine last set it: the charset a string function
    /// given none reads its bytes in.
    pub charset: Vec<u8>,
    /// The PCRE limit the request has set below PHP's default, as the machine last read them:
    /// `pcre.backtrack_limit` or `pcre.recursion_limit`, which a match may then reach.
    pub pcre_lowered: Option<&'static str>,
    /// What `__debugInfo` gave for each argument of the `var_dump` or `print_r` about to run, by
    /// position: none for an argument with no `__debugInfo`.
    debug: Vec<Option<ArrayRef>>,
    /// The Rust state of each object of a plugin's class, by the object's place: freed with the
    /// object.
    states: HashMap<u32, Box<dyn std::any::Any + Send>>,
    /// The states taken out for a call of their class's, by the object's place, each with what
    /// PHP holds for it, until the call gives it back.
    lent: HashMap<u32, u64>,
    /// The plugins the request's host compiled in, whose classes say what PHP holds for their
    /// objects' states.
    plugins: Option<&'static crate::plugin::Host>,
    /// The generation of each place an object of a plugin's class keeps a slot in, by the
    /// object's place: up by one each time the place is let go, so an old name of it never
    /// reaches what is kept there next. Freed with the object.
    kept_generations: HashMap<u32, Vec<u32>>,
    /// The draw that picks which freed place a call takes next.
    #[cfg(feature = "scramble")]
    scramble: u64,
    /// The request's own Mt19937, which `mt_rand` and its kin draw from, and the generator
    /// `uniqid` draws its more entropy from, each seeded at its first use.
    random: crate::random::Global,
    lcg: Option<crate::random::Lcg>,
    /// What each closure is, by its object's place: freed with the object, and its block with it.
    closures: HashMap<u32, closures::Closure>,
    /// The closures' blocks whose calls are in progress, each with the place of its outermost
    /// call's block, the innermost last.
    running: Vec<(u32, Home)>,
    /// What `var_dump` and `print_r` show of each closure they are about to print, by its
    /// object's place: made before they run, let go after.
    shown: HashMap<u32, ArrayRef>,
    /// The count of what PHP would hold for what the request holds, against `memory_limit`.
    mem: memory::Memory,
    /// What each generator is, by its object's place: freed with the object, and its block with
    /// it.
    generators: HashMap<u32, generators::Generator>,
    /// What a conversion met on the way that PHP raises a message for, in order, until the
    /// machine raises it through the request.
    noted: std::cell::RefCell<Vec<Noted>>,
}

/// A message a conversion meets: PHP's level and text, and the line it is raised on.
#[derive(Debug, Clone)]
pub struct Noted {
    pub level: i64,
    pub text: Vec<u8>,
    pub line: u32,
}

/// The levels a conversion's message is raised at.
pub const E_WARNING: i64 = 2;
pub const E_DEPRECATED: i64 = 8192;

/// The seed the places are drawn from: `WHP_SCRAMBLE_SEED` as the build was given it, in decimal,
/// or a fixed one.
#[cfg(feature = "scramble")]
const SCRAMBLE_SEED: u64 = match option_env!("WHP_SCRAMBLE_SEED") {
    Some(s) => {
        let s = s.as_bytes();
        let mut n: u64 = 0;
        let mut i = 0;
        while i < s.len() {
            assert!(
                s[i].is_ascii_digit(),
                "WHP_SCRAMBLE_SEED is a decimal number"
            );
            n = n.wrapping_mul(10).wrapping_add((s[i] - b'0') as u64);
            i += 1;
        }
        n
    }
    None => 0x5eed_0001,
};

impl Blocks {
    /// A request's blocks: its own, and no call yet. Under `scramble` some places are made freed
    /// at the start, so even the first call's place is drawn.
    pub fn new() -> Self {
        #[cfg_attr(not(feature = "scramble"), allow(unused_mut))]
        let mut b = Self::empty();
        #[cfg(feature = "scramble")]
        {
            let made = 1 + b.draw() % 4;
            for _ in 0..made {
                let mut freed = Block::new(u32::MAX, 0);
                freed.freed = true;
                b.table.push(freed);
                b.free_blocks.push((b.table.len() - 1) as u32);
            }
        }
        b
    }

    /// The next draw from the seed.
    #[cfg(feature = "scramble")]
    fn draw(&mut self) -> u64 {
        self.scramble = self.scramble.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.scramble;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// The freed place a new call takes: the last freed, or under `scramble` one drawn among them.
    fn take_freed(&mut self) -> Option<u32> {
        #[cfg(feature = "scramble")]
        if !self.free_blocks.is_empty() {
            let i = (self.draw() % self.free_blocks.len() as u64) as usize;
            return Some(self.free_blocks.swap_remove(i));
        }
        self.free_blocks.pop()
    }

    fn empty() -> Self {
        Blocks {
            table: vec![Block::new(0, 0)],
            free_blocks: Vec::new(),
            list: vec![0],
            cells: Vec::new(),
            free: Vec::new(),
            hasher: DefaultHashBuilder::default(),
            live: 0,
            peak: 0,
            call_max: 0,
            #[cfg(feature = "count")]
            most_cells: 0,
            #[cfg(feature = "count")]
            swept_held: 0,
            #[cfg(feature = "count")]
            held_bytes: HeldBytes::default(),
            #[cfg(feature = "count")]
            statics: Vec::new(),
            objects: Vec::new(),
            free_objects: Vec::new(),
            new_places_only: false,
            prop_bytes: 0,
            made_object: false,
            sweeping: false,
            cycle_object: false,
            gc: collect::Collector::new(),
            shadow: None,
            fold: false,
            pair: false,
            json_error: 0,
            json_given: Vec::new(),
            preg_error: 0,
            patterns: HashMap::new(),
            tokens: None,
            due: None,
            owed: Owed::default(),
            due_at: Reach::ROOT,
            destructor_bases: Vec::new(),
            free_budget: FREE_BUDGET,
            too_deep: None,
            globals: Vec::new(),
            listed: HashSet::new(),
            destructors_stopped: false,
            unclean: false,
            cleared: Vec::new(),
            typed_refs: Vec::new(),
            strict: false,
            precision: crate::print::PRECISION,
            serialize_precision: crate::print::SERIALIZE_PRECISION,
            charset: b"UTF-8".to_vec(),
            pcre_lowered: None,
            debug: Vec::new(),
            states: HashMap::new(),
            lent: HashMap::new(),
            plugins: None,
            kept_generations: HashMap::new(),
            #[cfg(feature = "scramble")]
            scramble: SCRAMBLE_SEED,
            random: crate::random::Global::default(),
            lcg: None,
            closures: HashMap::new(),
            running: Vec::new(),
            shown: HashMap::new(),
            mem: memory::Memory::default(),
            generators: HashMap::new(),
            noted: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// A conversion meets what PHP raises a message of `level` and `text` for, on `line`.
    pub fn note(&self, level: i64, text: impl Into<Vec<u8>>, line: u32) {
        self.noted.borrow_mut().push(Noted {
            level,
            text: text.into(),
            line,
        });
    }

    /// The messages the conversions met since the last time, in order.
    pub fn take_noted(&mut self) -> Vec<Noted> {
        std::mem::take(self.noted.get_mut())
    }

    /// How many messages are noted and not yet raised.
    pub fn noted_len(&self) -> usize {
        self.noted.borrow().len()
    }

    /// The levels of the messages noted past the first `from`, together.
    pub fn noted_levels(&self, from: usize) -> i64 {
        self.noted
            .borrow()
            .iter()
            .skip(from)
            .fold(0, |l, n| l | n.level)
    }

    /// Takes back what was noted past the first `keep`: what a conversion tried and did not go
    /// through with.
    pub fn unnote(&self, keep: usize) {
        self.noted.borrow_mut().truncate(keep);
    }

    /// The request's own Mt19937.
    pub fn random(&mut self) -> &mut crate::random::Global {
        &mut self.random
    }

    /// The generator `uniqid` draws its more entropy from, seeded at its first use.
    pub fn lcg(&mut self) -> Result<&mut crate::random::Lcg, crate::random::Failure> {
        if self.lcg.is_none() {
            self.lcg = Some(crate::random::Lcg::new()?);
        }
        Ok(self.lcg.as_mut().expect("seeded"))
    }

    /// The plugins the request's host compiled in.
    pub fn compiled_in(&mut self, plugins: &'static crate::plugin::Host) {
        self.plugins = Some(plugins);
    }

    /// Gives object `o`, of a plugin's class, its Rust state, in place of any it held: what PHP
    /// holds for it is counted as made, or, given back by a call, what it holds past what it
    /// held when lent.
    pub fn set_state(&mut self, o: ObjRef, state: Box<dyn std::any::Any + Send>) {
        self.object(o);
        let size = self.state_size(&*state);
        let lent = self.lent.remove(&o.index);
        let new = self.states.insert(o.index, state).is_none();
        match lent {
            Some(was) => self.made_bytes(size.saturating_sub(was)),
            None if new => self.made_bytes(size),
            None => {}
        }
    }

    /// Takes the Rust state of object `o` out, for a call of its class's to run on; the call
    /// gives it back with [`Blocks::set_state`].
    pub fn take_state(&mut self, o: ObjRef) -> Option<Box<dyn std::any::Any + Send>> {
        self.object(o);
        let state = self.states.remove(&o.index);
        if let Some(s) = &state {
            let size = self.state_size(&**s);
            self.lent.insert(o.index, size);
        }
        state
    }

    /// Whether object `o` holds Rust state.
    pub fn has_state(&self, o: ObjRef) -> bool {
        self.object(o);
        self.states.contains_key(&o.index)
    }

    /// Whether any object the request holds has Rust state.
    pub fn has_states(&self) -> bool {
        !self.states.is_empty()
    }

    /// The error the last `json_encode` left: 0 where it had none.
    pub fn json_error(&self) -> i64 {
        self.json_error
    }

    /// What the `jsonSerialize()` calls made for the `json_encode` about to run gave.
    pub fn json_given(&self) -> &[(usize, Value)] {
        &self.json_given
    }

    /// Sets what the `jsonSerialize()` calls made for the `json_encode` about to run gave.
    pub fn set_json_given(&mut self, given: Vec<(usize, Value)>) {
        self.json_given = given;
    }

    /// Takes back what the `jsonSerialize()` calls gave, once their `json_encode` has run.
    pub fn take_json_given(&mut self) -> Vec<(usize, Value)> {
        std::mem::take(&mut self.json_given)
    }

    pub fn set_json_error(&mut self, e: i64) {
        self.json_error = e;
    }

    /// The error the last `preg_*` call left: 0 where it had none.
    pub fn preg_error(&self) -> i64 {
        self.preg_error
    }

    pub fn set_preg_error(&mut self, e: i64) {
        self.preg_error = e;
    }

    /// The pattern a `preg_*` call compiled earlier in the request from exactly this text.
    pub(crate) fn kept_pattern(&self, text: &[u8]) -> Option<std::sync::Arc<crate::pcre::Regex>> {
        self.patterns.get(text).cloned()
    }

    /// Keeps a compiled pattern by its text for the rest of the request, while fewer than
    /// [`KEPT_PATTERNS`] are kept.
    pub(crate) fn keep_pattern(&mut self, text: &[u8], re: std::sync::Arc<crate::pcre::Regex>) {
        if self.patterns.len() < KEPT_PATTERNS {
            self.patterns.insert(text.into(), re);
        }
    }

    /// The string `strtok` goes on with and where, none before one is started or once its tokens
    /// have run out.
    pub fn tokens(&mut self) -> &mut Option<(Vec<u8>, usize)> {
        &mut self.tokens
    }

    /// The block what is made now goes into: the innermost call's, or the request's.
    pub fn current_block(&self) -> Home {
        Home(*self.list.last().expect("the request's block"))
    }

    /// The block of the call that called the innermost one.
    pub fn caller(&self) -> Home {
        Home(self.list[self.list.len() - 2])
    }

    /// Whether block `a` may go before block `b`, so that `b` holds nothing of it: its call came
    /// after `b`'s on the list of calls in progress. The request's block goes last of all; a
    /// closure's block may go before any other, and any other before it, but that the calls of
    /// the closure in progress go first.
    pub fn younger(&self, a: Home, b: Home) -> bool {
        if a == b || a == Home::REQUEST {
            return false;
        }
        if self.table[b].owned {
            return true;
        }
        self.table[a].rank > self.table[b].rank
    }

    /// The bytes the request's own block holds.
    pub fn request_bytes(&self) -> usize {
        self.table[Home::REQUEST].held
    }

    /// The most bytes the blocks held at once.
    pub fn peak_bytes(&self) -> usize {
        self.peak
    }

    /// The bytes the request's blocks hold now.
    pub fn live_bytes(&self) -> usize {
        self.live
    }

    /// The bytes the largest block of a call held.
    pub fn call_block_max(&self) -> usize {
        self.call_max
    }

    /// What reads the bytes the request's blocks hold once the request has gone.
    #[cfg(feature = "count")]
    pub fn held_bytes(&self) -> HeldBytes {
        self.held_bytes.clone()
    }

    fn resized(&mut self, d: Home, before: usize, after: usize) {
        let b = &mut self.table[d];
        if after >= before {
            let n = after - before;
            b.held += n;
            self.live += n;
            self.peak = self.peak.max(self.live);
            #[cfg(feature = "count")]
            {
                LIVE.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
                self.held_bytes.add(n);
            }
        } else {
            let n = before - after;
            b.held -= n;
            self.live -= n;
            #[cfg(feature = "count")]
            {
                LIVE.fetch_sub(n, std::sync::atomic::Ordering::Relaxed);
                self.held_bytes.sub(n);
            }
        }
    }

    /// The block `block` names, if the call that made it is still in progress.
    fn block(&self, block: u32, call: u32) -> &Block {
        match self.table.get(block as usize) {
            Some(b) if b.made_by(call) => b,
            _ => gone(),
        }
    }

    /// A new block for a call, numbered `call` among the request's calls, in the place freed
    /// last, or a new one.
    pub fn push_call(&mut self, call: u64) {
        let rank = self.list.len() as u32;
        let place = match self.take_freed() {
            Some(p) => {
                self.table[p as usize] = Block::new(call as u32, rank);
                p
            }
            None => {
                self.table.push(Block::new(call as u32, rank));
                (self.table.len() - 1) as u32
            }
        };
        self.list.push(place);
    }

    /// The frame of the call just begun takes `bytes` of PHP's memory, until its block goes.
    pub fn call_frame(&mut self, bytes: u64) {
        self.push_frame(bytes);
    }

    /// Lets the innermost call's block go, with `v`, what the call gives back, settled into the
    /// caller's block first. The call's variables are released already. An object still homed in
    /// the block and still held is held only by what the block holds, and moves home to the
    /// request's block with what it holds, to wait there for PHP's cycle collection. Then an
    /// array of the block still counted as held gives up its references, and every cell still
    /// homed in the block is freed with it.
    pub fn pop_call(&mut self, v: Value) -> Value {
        let d = self.current_block();
        self.pop_frame();
        let v = self.settle(v, self.caller());
        let objects = std::mem::take(&mut self.table[d].objects);
        for o in objects {
            if let Some(obj) = self.live_object(o)
                && obj.home == d
            {
                self.settle_walk(Settle::Object(o), Home::REQUEST);
            }
        }
        self.sweeping = true;
        self.release_arrays(d);
        let homed = std::mem::take(&mut self.table[d].homed);
        for c in homed {
            if self.live_cell(c).is_some_and(|cell| cell.home == d) {
                #[cfg(feature = "count")]
                {
                    self.swept_held += 1;
                }
                self.free_cell(c);
            }
        }
        self.sweeping = false;
        // An array of the block still held after that is held only from a cycle the block
        // goes with: what it holds goes with it, and an object among that PHP keeps until its
        // cycle collection runs.
        let mut met = HashSet::new();
        for slot in 0..self.table[d].arrays.len() {
            if self.table[d].arrays[slot].refs > 0 {
                let r = ArrayRef {
                    block: d.0,
                    call: self.table[d].call,
                    slot: slot as u32,
                };
                if self.holds_object(Value::Array(r), &mut met) {
                    self.cycle_object = true;
                }
            }
        }
        self.block_counted_goes(d);
        self.block_goes(d);
        let place = self.list.pop().expect("a call's block");
        // The closure whose outermost call this was ranks past every call again.
        if let Some(&(call, owned)) = self.running.last()
            && call == place
        {
            self.running.pop();
            self.table[owned].rank = u32::MAX;
        }
        let was = &self.table[place as usize];
        let mut freed = Block::new(was.call, was.rank);
        freed.freed = true;
        let left = std::mem::replace(&mut self.table[place as usize], freed);
        self.free_blocks.push(place);
        self.live -= left.held;
        #[cfg(feature = "count")]
        self.held_bytes.sub(left.held);
        self.call_max = self.call_max.max(left.held);
        drop(left);
        v
    }

    /// Each array of block `d` still counted as held gives up the references it holds.
    fn release_arrays(&mut self, d: Home) {
        for slot in 0..self.table[d].arrays.len() {
            if self.table[d].arrays[slot].refs == 0 {
                continue;
            }
            for pos in 0..self.table[d].arrays[slot].entries.len() {
                let e = &mut self.table[d].arrays[slot].entries[pos];
                if let Some((k, Slot::Ref(c))) = *e {
                    *e = Some((k, Slot::Val(Value::Null)));
                    self.release_cell_temp(c);
                }
            }
        }
    }

    // -----------------------------------------------------------------------------------------
    // Settling: a value made to lie in a block no younger than its slot's home

    /// `v` with every string and array that lies in a block younger than `h` copied into block
    /// `h`, arrays element by element, and every cell and object they hold that is homed younger
    /// than `h` moved home to `h`, its value or its properties settled too. It takes one holder of
    /// `v` and gives one of what it gives back.
    pub fn settle(&mut self, v: Value, h: Home) -> Value {
        match v {
            Value::Str(s) => Value::Str(self.settle_str(s, h)),
            Value::Array(r) if self.younger(r.home(), h) => {
                let shared = self.holds_elsewhere(v, 1);
                self.settle_walk(Settle::Value(v, shared), h)
            }
            Value::Object(o) if self.younger(self.object(o).home, h) => {
                self.settle_walk(Settle::Object(o), h);
                v
            }
            v => v,
        }
    }

    /// Moves cell `c` home to `h` where it lives younger, its value settled there.
    pub fn settle_cell(&mut self, c: CellRef, h: Home) {
        if self.younger(self.cell(c).home, h) {
            self.settle_walk(Settle::Cell(c), h);
        }
    }

    /// Whether more than `moved` holders hold `v`, an array: someone keeps it besides the holders
    /// being moved.
    fn holds_elsewhere(&self, v: Value, moved: u32) -> bool {
        matches!(v, Value::Array(r) if self.array(r).refs > moved)
    }

    /// Settles what `first` names into block `h`, and everything it holds in turn, in the order
    /// met: each array's elements in order, each object's declared properties then the ones made
    /// on it, a cell's value. Each cell is visited once, so an array that holds itself is copied
    /// once over, and each object once, by its home. Where another holder keeps an array as well,
    /// PHP shares one array between them, and both copies say so. The walk keeps what it is
    /// inside on a list of its own, never on the thread's stack. Gives back what `first` settles
    /// to: the new value, the object, or null for a cell.
    fn settle_walk(&mut self, first: Settle, h: Home) -> Value {
        let mut seen = HashSet::new();
        let mut walk: Vec<Settling> = Vec::new();
        let mut done = self.settle_enter(first, h, &mut seen, &mut walk);
        loop {
            let Some(top) = walk.last_mut() else {
                return done.unwrap_or(Value::Null);
            };
            // What a step holds settles where the step settles.
            let h = top.to();
            let child = match top {
                Settling::Array {
                    items,
                    next,
                    new,
                    shared,
                    waiting,
                    ..
                } => {
                    if let Some((hash, k, s)) = waiting.take() {
                        let s = match s {
                            Slot::Val(_) => Slot::Val(done.take().expect("a settled value")),
                            Slot::Ref(c) => {
                                self.cell_mut(c).holders += 1;
                                Slot::Ref(c)
                            }
                        };
                        new.append(hash, k, s);
                    }
                    match items.get(*next).copied() {
                        Some((hash, k, s)) => {
                            *next += 1;
                            let k = match k {
                                Key::Str(t) => Key::Str(self.settle_str(t, h)),
                                k => k,
                            };
                            *waiting = Some((hash, k, s));
                            Some(match s {
                                Slot::Val(e) => {
                                    self.share(e);
                                    let kept = *shared || self.holds_elsewhere(e, 2);
                                    Settle::Value(e, kept)
                                }
                                Slot::Ref(c) => Settle::Cell(c),
                            })
                        }
                        None => None,
                    }
                }
                Settling::Object {
                    o,
                    next,
                    len,
                    waiting,
                    ..
                } => {
                    let o = *o;
                    match waiting.take() {
                        Some((i, true)) if i == *len => {
                            let Some(Value::Array(d)) = done.take() else {
                                unreachable!("an array")
                            };
                            self.object_mut(o).dynamic = Some(d);
                        }
                        Some((i, true)) => {
                            let v = done.take().expect("a settled value");
                            self.object_mut(o).props[i] = Some(Slot::Val(v));
                        }
                        _ => {}
                    }
                    let mut child = None;
                    while *next < *len {
                        let i = *next;
                        *next += 1;
                        match self.object(o).props[i] {
                            Some(Slot::Val(v)) => {
                                let shared = self.holds_elsewhere(v, 1);
                                *waiting = Some((i, true));
                                child = Some(Settle::Value(v, shared));
                                break;
                            }
                            Some(Slot::Ref(c)) => {
                                *waiting = Some((i, false));
                                child = Some(Settle::Cell(c));
                                break;
                            }
                            None => {}
                        }
                    }
                    if child.is_none() && *next == *len {
                        *next += 1;
                        if let Some(d) = self.object(o).dynamic {
                            *waiting = Some((*len, true));
                            child = Some(Settle::Value(Value::Array(d), false));
                        }
                    }
                    child
                }
                Settling::Cell { c, started, .. } => {
                    if *started {
                        let v = done.take().expect("a settled value");
                        self.cell_mut(*c).value = v;
                        None
                    } else {
                        *started = true;
                        let v = self.cell(*c).value;
                        let shared = self.holds_elsewhere(v, 1);
                        Some(Settle::Value(v, shared))
                    }
                }
            };
            done = match child {
                Some(start) => self.settle_enter(start, h, &mut seen, &mut walk),
                None => {
                    let finished = walk.pop().expect("a walk");
                    let to = finished.to();
                    Some(self.settle_finish(finished, to))
                }
            };
        }
    }

    /// Starts settling what `start` names: what needs nothing inside it settled is settled at
    /// once and given back; anything else goes on `walk`.
    fn settle_enter(
        &mut self,
        start: Settle,
        h: Home,
        seen: &mut HashSet<u32>,
        walk: &mut Vec<Settling>,
    ) -> Option<Value> {
        match start {
            Settle::Value(Value::Str(s), _) => Some(Value::Str(self.settle_str(s, h))),
            Settle::Value(Value::Array(r), shared) if self.younger(r.home(), h) => {
                let src = self.array(r);
                let (next, len) = (src.next, src.len);
                walk.push(Settling::Array {
                    r,
                    items: src.items(),
                    next: 0,
                    new: Box::new(Array::new(len)),
                    src_next: next,
                    shared,
                    waiting: None,
                    to: h,
                });
                None
            }
            Settle::Value(Value::Object(o), _) | Settle::Object(o) => {
                let home = self.object(o).home;
                if !self.younger(home, h) {
                    return Some(Value::Object(o));
                }
                // One a closure holds may be held from its block still: it moves to the request's,
                // which outlives every closure.
                let h = if self.table[home].owned {
                    Home::REQUEST
                } else {
                    h
                };
                self.object_mut(o).home = h;
                self.list_object(h, o);
                // What a closure or a generator holds lies in its own block, which goes with
                // it, wherever it is held.
                let len = match self.own_home(o) {
                    Some(_) => 0,
                    None => self.object(o).props.len(),
                };
                walk.push(Settling::Object {
                    o,
                    next: 0,
                    len,
                    waiting: None,
                    to: h,
                });
                None
            }
            Settle::Value(v, _) => Some(v),
            Settle::Cell(c) => {
                let home = self.cell(c).home;
                if !seen.insert(c.index) || !self.younger(home, h) {
                    return Some(Value::Null);
                }
                let h = if self.table[home].owned {
                    Home::REQUEST
                } else {
                    h
                };
                self.cell_mut(c).home = h;
                self.list_home(h, c);
                walk.push(Settling::Cell {
                    c,
                    started: false,
                    to: h,
                });
                None
            }
        }
    }

    /// The end of settling what a step of the walk was inside, once all it holds is settled.
    fn settle_finish(&mut self, finished: Settling, h: Home) -> Value {
        match finished {
            Settling::Array {
                r,
                mut new,
                src_next,
                shared,
                ..
            } => {
                new.next = src_next;
                self.array(r).carry_to(&mut new, false);
                new.held = self.array(r).held;
                if shared {
                    new.twin = true;
                    self.array_mut(r).twin = true;
                }
                let a = self.adopt_array(h, *new);
                self.moved_array(r, a);
                self.release_temp(Value::Array(r));
                Value::Array(a)
            }
            Settling::Object { o, .. } => Value::Object(o),
            Settling::Cell { .. } => Value::Null,
        }
    }

    fn settle_str(&mut self, s: Str, h: Home) -> Str {
        match s {
            Str::Made(sp) if self.younger(sp.home(), h) => {
                let len = sp.len as usize;
                let (to, at) = self.reserve(h, len);
                self.append(h, to, &Piece::Str(s));
                self.made_string(h, len);
                self.span(h, to, at, len)
            }
            Str::Made(sp) => {
                if let Place::Buf(_) = Place::of(sp.place) {
                    self.kept_string(sp);
                }
                s
            }
            s => s,
        }
    }

    // -----------------------------------------------------------------------------------------
    // Objects

    fn live_object(&self, o: ObjRef) -> Option<&Object> {
        self.objects
            .get(o.index as usize)
            .filter(|obj| obj.generation == o.generation && obj.holders > 0)
    }

    fn object(&self, o: ObjRef) -> &Object {
        match self.objects.get(o.index as usize) {
            Some(obj) if obj.generation == o.generation => obj,
            _ => gone(),
        }
    }

    fn object_mut(&mut self, o: ObjRef) -> &mut Object {
        match self.objects.get_mut(o.index as usize) {
            Some(obj) if obj.generation == o.generation => obj,
            _ => gone(),
        }
    }

    /// A new object of `class`, homed in block `home`, its declared properties `props`, which lie
    /// there already, with one holder: whoever made it. It takes the place freed last, if any,
    /// until the request's end runs the destructors left.
    pub fn new_object(
        &mut self,
        class: &'static Class,
        props: Vec<Option<Slot>>,
        home: Home,
    ) -> ObjRef {
        let before = self.table_bytes();
        self.made_object_of(class.info.len().max(props.len()));
        self.prop_bytes += props.capacity() * size_of::<Option<Slot>>();
        let freed = match self.new_places_only {
            true => None,
            false => self.free_objects.pop(),
        };
        let o = match freed {
            Some(i) => {
                let obj = &mut self.objects[i as usize];
                obj.class = class;
                obj.props = props;
                obj.dynamic = None;
                obj.holders = 1;
                obj.home = home;
                obj.destructed = false;
                ObjRef {
                    index: i,
                    generation: obj.generation,
                }
            }
            None => {
                self.objects.push(Object {
                    class,
                    props,
                    dynamic: None,
                    holders: 1,
                    home,
                    generation: 0,
                    destructed: false,
                });
                ObjRef {
                    index: (self.objects.len() - 1) as u32,
                    generation: 0,
                }
            }
        };
        if let Some(s) = &mut self.shadow {
            s.make(o.index);
        }
        let after = self.table_bytes();
        self.resized(Home::REQUEST, before, after);
        self.made_object = true;
        self.object_made();
        #[cfg(feature = "count")]
        LIVE_OBJECTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.list_object(home, o);
        o
    }

    /// A shallow copy of object `o`, homed in block `home`, with one holder: whoever made it. Its
    /// properties share their values with `o`'s, and a reference with `o` where another slot holds
    /// it too; a reference only `o` holds is copied as its value. It takes its id as `new` does.
    pub fn clone_object(&mut self, o: ObjRef, home: Home) -> ObjRef {
        let obj = self.object(o);
        let (class, dynamic) = (obj.class, obj.dynamic);
        let slots = obj.props[..class.info.len()].to_vec();
        let mut props = Vec::with_capacity(slots.len());
        let mut refs = Vec::new();
        for (i, s) in slots.into_iter().enumerate() {
            props.push(s.map(|s| match s {
                Slot::Val(v) => {
                    self.share(v);
                    Slot::Val(v)
                }
                Slot::Ref(c) if self.cell(c).holders == 1 => {
                    let v = self.cell(c).value;
                    self.share(v);
                    Slot::Val(v)
                }
                Slot::Ref(c) => {
                    self.cell_mut(c).holders += 1;
                    refs.push((c, i as u32));
                    Slot::Ref(c)
                }
            }));
        }
        let cleared: Vec<u32> = self
            .cleared
            .iter()
            .filter(|&&(c, _)| c == o)
            .map(|&(_, i)| i)
            .collect();
        let copy = self.new_object(class, props, home);
        for (c, i) in refs {
            if class.info[i as usize].ty.is_some() {
                self.typed_refs.push((c, copy, i));
            }
        }
        for i in cleared {
            self.cleared.push((copy, i));
        }
        if let Some(d) = dynamic {
            let made = self.copy_apart(home, d);
            self.made_properties(class.info.len());
            self.object_mut(copy).dynamic = Some(made);
        }
        copy
    }

    /// Takes the slot of declared property `i` of object `o` out, as a write that may set a
    /// readonly property again first does, giving it back to release.
    pub fn reopen(&mut self, o: ObjRef, i: u32) -> Option<Slot> {
        self.object_mut(o).props[i as usize].take()
    }

    /// Object `o`, of a plugin's class, keeps `s` past the call that gave it, taking the caller's
    /// holder of what `s` holds: in a slot after its declared properties, which no printer, cast
    /// or walk shows, settled into the object's home as a property is, and let go when the object
    /// goes as its properties are. Its place among the kept slots, and that place's generation.
    pub fn keep(&mut self, o: ObjRef, s: Slot) -> (u32, u32) {
        let home = self.object(o).home;
        let s = match s {
            Slot::Ref(c) => {
                self.settle_cell(c, home);
                Slot::Ref(c)
            }
            Slot::Val(v) => Slot::Val(self.settle(v, home)),
        };
        let declared = self.object(o).class.info.len();
        let before = self.table_bytes();
        let obj = self.object_mut(o);
        let cap = obj.props.capacity();
        let free = obj
            .props
            .get(declared..)
            .and_then(|k| k.iter().position(Option::is_none));
        let at = match free {
            Some(i) => {
                obj.props[declared + i] = Some(s);
                i
            }
            None => {
                obj.props.push(Some(s));
                obj.props.len() - 1 - declared
            }
        };
        let grown = obj.props.capacity() - cap;
        self.prop_bytes += grown * size_of::<Option<Slot>>();
        let after = self.table_bytes();
        self.resized(Home::REQUEST, before, after);
        let generations = self.kept_generations.entry(o.index).or_default();
        if generations.len() <= at {
            generations.resize(at + 1, 0);
        }
        (at as u32, generations[at])
    }

    /// Whether place `n` of what object `o` keeps is still of generation `generation`: not let
    /// go since it was kept.
    pub fn kept_live(&self, o: ObjRef, n: u32, generation: u32) -> bool {
        self.object(o);
        self.kept_generations
            .get(&o.index)
            .and_then(|g| g.get(n as usize))
            .is_some_and(|&g| g == generation)
    }

    /// Whether object `o` is still the one its place holds, and held.
    pub fn is_live(&self, o: ObjRef) -> bool {
        self.live_object(o).is_some()
    }

    /// Whether letting go of `s` lets go of the last holder of an object whose destructor has
    /// not run, which falls due.
    pub fn would_destruct(&self, s: Slot) -> bool {
        let Slot::Val(Value::Object(o)) = s else {
            return false;
        };
        let obj = self.object(o);
        obj.holders == 1 && obj.class.dtor.is_some() && !obj.destructed
    }

    /// What object `o` keeps at place `n` of its kept slots.
    pub fn kept(&self, o: ObjRef, n: u32) -> Option<Slot> {
        let obj = self.object(o);
        let at = obj.class.info.len() + n as usize;
        obj.props.get(at).copied().flatten()
    }

    /// Takes what object `o` keeps at place `n` out, giving it back to release; the place's
    /// generation goes up by one.
    pub fn unkeep(&mut self, o: ObjRef, n: u32) -> Option<Slot> {
        let declared = self.object(o).class.info.len();
        if let Some(g) = self
            .kept_generations
            .get_mut(&o.index)
            .and_then(|g| g.get_mut(n as usize))
        {
            *g = g.wrapping_add(1);
        }
        self.object_mut(o)
            .props
            .get_mut(declared + n as usize)
            .and_then(Option::take)
    }

    /// Writes `v` to what object `o` keeps at place `n`: through its cell, where it keeps a
    /// reference, as a write to the variable does; in its own place otherwise, settled into the
    /// object's home. The value it held is released. It takes one holder of `v`.
    pub fn write_kept(&mut self, o: ObjRef, n: u32, v: Value, line: u32) -> Result<(), Refusal> {
        let declared = self.object(o).class.info.len();
        if let Some(Slot::Ref(_)) = self.kept(o, n) {
            return self.write(At::Declared(o, (declared + n as usize) as u32), v, line);
        }
        let home = self.object(o).home;
        let v = self.settle(v, home);
        let at = declared + n as usize;
        let old = match self.object_mut(o).props.get_mut(at) {
            Some(s) => s.replace(Slot::Val(v)),
            None => {
                self.release_temp(v);
                return Err(Refusal::at(
                    "a write to a slot a plugin's object does not keep",
                    line,
                ));
            }
        };
        if let Some(old) = old {
            self.release_slot_held(old);
        }
        Ok(())
    }

    /// Lists object `o` among those homed in block `d`. A full list is first tidied of the objects
    /// since freed or moved out.
    fn list_object(&mut self, d: Home, o: ObjRef) {
        let before = self.table[d].objects.capacity();
        if self.table[d].objects.len() == before && before >= 8 {
            let mut listed = std::mem::take(&mut self.table[d].objects);
            listed.retain(|&l| self.live_object(l).is_some_and(|obj| obj.home == d));
            self.table[d].objects = listed;
        }
        self.table[d].objects.push(o);
        let after = self.table[d].objects.capacity();
        if after != before {
            let n = size_of::<ObjRef>();
            self.resized(d, before * n, after * n);
        }
    }

    /// The end of freeing an object nobody holds, once its declared properties have been
    /// released in their order, then the ones made on it: its place is freed, its generation up by
    /// one so an old name of it never reads it again. Where a destructor or a cycle collection
    /// fell due on the way, the place is freed once the releases owed before it are done.
    fn object_emptied(&mut self, o: ObjRef, props: Vec<Option<Slot>>) {
        let before = self.table_bytes();
        self.prop_bytes -= props.capacity() * size_of::<Option<Slot>>();
        drop(props);
        let after = self.table_bytes();
        self.resized(Home::REQUEST, before, after);
        if self.waits() {
            self.owed.0.push_back(Work::Free(o));
        } else {
            self.free_place(o);
        }
    }

    /// Frees the place of an object whose properties have gone: a closure's block goes with it.
    fn free_place(&mut self, o: ObjRef) {
        self.object_gone(o);
        self.forget_root(collect::Root::Object(o));
        if !self.closures.is_empty()
            && let Some(c) = self.closures.remove(&o.index)
        {
            self.closure_goes(c);
        }
        if !self.generators.is_empty()
            && let Some(g) = self.generators.remove(&o.index)
        {
            self.generator_goes(g);
        }
        if !self.states.is_empty() {
            self.states.remove(&o.index);
        }
        if !self.lent.is_empty() {
            self.lent.remove(&o.index);
        }
        if !self.kept_generations.is_empty() {
            self.kept_generations.remove(&o.index);
        }
        if !self.cleared.is_empty() {
            self.cleared.retain(|&(c, _)| c != o);
        }
        if !self.typed_refs.is_empty() {
            self.typed_refs.retain(|&(_, c, _)| c != o);
        }
        let before = self.table_bytes();
        let obj = self.object_mut(o);
        obj.holders = 0;
        obj.generation = obj.generation.wrapping_add(1);
        self.free_objects.push(o.index);
        if let Some(s) = &mut self.shadow {
            s.free(o.index);
        }
        let after = self.table_bytes();
        self.resized(Home::REQUEST, before, after);
        #[cfg(feature = "count")]
        LIVE_OBJECTS.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// The class of an object.
    pub fn class_of(&self, o: ObjRef) -> &'static Class {
        self.object(o).class
    }

    /// An object's id, as PHP numbers it: its place in the table, plus one.
    pub fn object_id(&self, o: ObjRef) -> i64 {
        self.object(o);
        o.index as i64 + 1
    }

    /// An object's id, as a page prints it: under `whp serve`, one PHP's server gives otherwise,
    /// having never made an object OPcache leaves out, is refused.
    pub fn shown_id(&self, o: ObjRef, line: u32) -> Result<i64, Refusal> {
        if let Some(s) = &self.shadow
            && !s.shows(o.index)
        {
            return Err(Refusal::at(crate::opcache::OBJECT_ID, line));
        }
        Ok(self.object_id(o))
    }

    /// The request is served by `whp serve`, where PHP's server runs a page through OPcache: the
    /// object table that server keeps is kept beside whp's.
    pub fn serve(&mut self) {
        self.shadow = Some(Shadow::default());
    }

    /// Whether the request is served by `whp serve`.
    pub fn served(&self) -> bool {
        self.shadow.is_some()
    }

    /// The object `o`, made last, is one OPcache never makes (`sure`), or may never make, in
    /// PHP's server.
    pub fn opcache_dropped(&mut self, o: ObjRef, sure: bool) {
        if let Some(s) = &mut self.shadow {
            match sure {
                true => s.unmade(o.index),
                false => s.unsure = true,
            }
        }
    }

    /// Something PHP's server, through OPcache, may make or let go of otherwise has run: no id
    /// is sure from now on.
    pub fn opcache_unsure(&mut self) {
        if let Some(s) = &mut self.shadow {
            s.unsure = true;
        }
    }

    /// The `max()` or `min()` about to run is one OPcache may work out while it compiles.
    pub fn fold_next(&mut self) {
        self.fold = true;
    }

    /// Whether the `max()` or `min()` running is one OPcache may work out, asked once.
    pub fn take_fold(&mut self) -> bool {
        std::mem::take(&mut self.fold)
    }

    /// The `min()` about to run is called by its name with two arguments written.
    pub fn pair_next(&mut self) {
        self.pair = true;
    }

    /// Whether the `min()` running is called by its name with two arguments written, asked once.
    pub fn take_pair(&mut self) -> bool {
        std::mem::take(&mut self.pair)
    }

    /// Every property an object holds, in order: its declared ones still set, then those made on
    /// it, each by its name as `(array)` keys it, which marks a protected or a private one.
    pub fn object_props(&self, o: ObjRef) -> Vec<(Key, Slot)> {
        let obj = self.object(o);
        let class: &'static Class = obj.class;
        let mut out: Vec<(Key, Slot)> = obj
            .props
            .iter()
            .zip(&class.info)
            .filter_map(|(s, info)| s.map(|s| (Key::Str(Str::Page(&info.key[..])), s)))
            .collect();
        if let Some(d) = obj.dynamic {
            out.extend(self.slots(d));
        }
        out
    }

    /// The properties `var_dump` shows of an object, in order: its declared ones set, and the
    /// typed ones not yet written, by the type PHP prints for them; then those made on it.
    pub fn dumped_props(&self, o: ObjRef) -> Vec<(Key, Result<Slot, &'static [u8]>)> {
        let obj = self.object(o);
        let class: &'static Class = obj.class;
        let mut out: Vec<(Key, Result<Slot, &'static [u8]>)> = Vec::new();
        for (s, info) in obj.props.iter().zip(&class.info) {
            let key = Key::Str(Str::Page(&info.key[..]));
            match (s, &info.ty) {
                (Some(s), _) => out.push((key, Ok(*s))),
                (None, Some(t)) => out.push((key, Err(&t.shown[..]))),
                (None, None) => {}
            }
        }
        if let Some(d) = obj.dynamic {
            out.extend(self.slots(d).into_iter().map(|(k, s)| (k, Ok(s))));
        }
        out
    }

    /// How many properties an object holds.
    pub fn object_len(&self, o: ObjRef) -> usize {
        let obj = self.object(o);
        let declared = &obj.props[..obj.class.info.len()];
        declared.iter().flatten().count() + obj.dynamic.map_or(0, |d| self.len(d))
    }

    /// Whether a property an object's class declares is unset on it.
    pub fn declared_unset(&self, o: ObjRef) -> bool {
        let obj = self.object(o);
        obj.props[..obj.class.info.len()]
            .iter()
            .any(Option::is_none)
    }

    /// Whether the typed property at place `i` of object `o` was reached by `unset`.
    pub fn cleared(&self, o: ObjRef, i: u32) -> bool {
        self.cleared.contains(&(o, i))
    }

    /// Sets what `__debugInfo` gave for each argument of the printer about to run.
    pub fn set_debug(&mut self, debug: Vec<Option<ArrayRef>>) {
        self.debug = debug;
    }

    /// What `__debugInfo` gave for the printer's argument at `n`, if it has one.
    pub fn debug_of(&self, n: usize) -> Option<ArrayRef> {
        self.debug.get(n).copied().flatten()
    }

    /// Whether the class of object `o` has a `__debugInfo`.
    pub fn debugs(&self, o: ObjRef) -> bool {
        self.class_of(o).method(b"__debuginfo").is_some()
    }

    /// Whether object `o` has a property made on it by this name.
    pub fn has_made_prop(&self, o: ObjRef, name: &[u8]) -> bool {
        self.object(o).dynamic.is_some_and(|d| {
            self.array(d)
                .entries
                .iter()
                .flatten()
                .any(|&(k, _)| matches!(k, Key::Str(s) if self.bytes(s) == name))
        })
    }

    /// The array of the properties made on an object, if any has been made.
    pub fn object_dynamic(&self, o: ObjRef) -> Option<ArrayRef> {
        self.object(o).dynamic
    }

    /// The property at a place of a walk over object `o`, set or not, by its name, and how many
    /// places there are: its declared properties first, then the places of the array of those
    /// made on it, a removed one's place among them.
    pub fn prop_at(&self, o: ObjRef, pos: usize) -> (Option<(Key, Slot)>, usize) {
        let obj = self.object(o);
        let class: &'static Class = obj.class;
        let declared = class.info.len();
        let made = obj.dynamic.map_or(0, |d| self.array(d).entries.len());
        let e = if pos < declared {
            obj.props[pos].map(|s| (Key::Str(Str::Page(&class.props[pos][..])), s))
        } else {
            obj.dynamic
                .and_then(|d| self.array(d).entries.get(pos - declared).copied().flatten())
        };
        (e, declared + made)
    }

    /// Puts `s` in the property `name` of object `o` as it is, giving back what it held. A
    /// property the object's class does not declare is made where the class takes such
    /// properties, and elsewhere with PHP's deprecation.
    fn put_prop(
        &mut self,
        o: ObjRef,
        name: Str,
        s: Slot,
        line: u32,
    ) -> Result<Option<Slot>, Refusal> {
        let obj = self.object(o);
        let (class, home, held) = (obj.class, obj.home, obj.dynamic);
        let key = Key::Str(name);
        if let Some(d) = held
            && self.find(d, key, self.hash_key(key)).is_some()
        {
            return self.set_slot(d, key, s, line);
        }
        // The base's own classes take none, as PHP's `Random` classes do, its throwables too.
        if class.kin.is_readonly
            || class.kin.kind == crate::parse::ClassKind::Enum
            || std::ptr::eq(class, &*crate::compile::CLOSURE_CLASS)
            || std::ptr::eq(class, &*crate::compile::GENERATOR_CLASS)
            || crate::plugin::is_base(class)
            || (crate::throwables::is_own(class) && class.key.starts_with(b"random\\"))
        {
            let mut m = b"Cannot create dynamic property ".to_vec();
            m.extend_from_slice(&class.name);
            m.extend_from_slice(b"::$");
            m.extend_from_slice(self.bytes(name));
            return Err(Refusal::throws(b"Error", m, line));
        }
        if !class.dynamic {
            let shown = |b: &[u8]| b.split(|&c| c == 0).next().unwrap_or(b).to_vec();
            let mut m = b"Creation of dynamic property ".to_vec();
            m.extend(shown(&class.name));
            m.extend_from_slice(b"::$");
            m.extend(shown(self.bytes(name)));
            m.extend_from_slice(b" is deprecated");
            self.note(E_DEPRECATED, m, line);
        }
        let d = match held {
            Some(d) => d,
            None => {
                let d = self.new_array(home);
                let declared = self.object(o).props.len();
                self.made_properties(declared);
                self.object_mut(o).dynamic = Some(d);
                d
            }
        };
        let key = Key::Str(self.settle_str(name, home));
        self.set_slot(d, key, s, line)
    }

    /// Removes the property at `at` of an object, as `unset` does, giving back its slot to
    /// release. A declared one is left unset in its place; a typed one, written or not, is then
    /// one an object's `__get` and its kin answer for.
    pub fn unset_prop(&mut self, at: At) -> Option<Slot> {
        match at {
            At::Declared(o, i) => {
                let s = self.object_mut(o).props[i as usize].take();
                if self.object(o).class.info[i as usize].ty.is_some() && !self.cleared(o, i) {
                    self.cleared.push((o, i));
                }
                s
            }
            At::Prop(o, name) => {
                let d = self.object(o).dynamic?;
                self.remove(d, Key::Str(name))
            }
            _ => unreachable!("a property"),
        }
    }

    /// An array of the properties object `o` holds, in block `d`, keyed as `(array)` keys them:
    /// a name written as a whole decimal int becomes that int. Values are shared, and references
    /// as [`Blocks::copy`] shares them.
    pub fn object_to_array(&mut self, o: ObjRef, d: Home, line: u32) -> Result<ArrayRef, Refusal> {
        let props = self.object_props(o);
        self.props_to_array(props, d, line)
    }

    /// As [`Blocks::object_to_array`], of the properties `get_object_vars` gives: those the
    /// calling code may reach, by the places `reached` says yes to, keyed by their names alone,
    /// and those made on the object.
    pub fn reached_to_array(
        &mut self,
        o: ObjRef,
        reached: &dyn Fn(usize) -> bool,
        d: Home,
        line: u32,
    ) -> Result<ArrayRef, Refusal> {
        let obj = self.object(o);
        let class: &'static Class = obj.class;
        let mut props: Vec<(Key, Slot)> = obj
            .props
            .iter()
            .take(class.info.len())
            .enumerate()
            .filter(|&(i, _)| reached(i))
            .filter_map(|(i, s)| s.map(|s| (Key::Str(Str::Page(&class.props[i][..])), s)))
            .collect();
        // One made on the object by a name the code reaches a declared one by is the declared
        // one's shadow.
        let reached_names: Vec<&[u8]> = (0..class.info.len())
            .filter(|&i| reached(i))
            .map(|i| &class.props[i][..])
            .collect();
        if let Some(made) = obj.dynamic {
            let made = self.slots(made);
            props.extend(made.into_iter().filter(|(k, _)| match k {
                Key::Str(s) => !reached_names.contains(&self.bytes(*s)),
                Key::Int(_) => true,
            }));
        }
        self.props_to_array(props, d, line)
    }

    /// An array in block `d` of properties by their names, as `(array)` keys them.
    fn props_to_array(
        &mut self,
        props: Vec<(Key, Slot)>,
        d: Home,
        line: u32,
    ) -> Result<ArrayRef, Refusal> {
        let a = self.new_array(d);
        for (k, s) in props {
            let k = match k {
                Key::Str(name) => match crate::value::int_key(self.bytes(name)) {
                    Some(i) => Key::Int(i),
                    None => k,
                },
                k => k,
            };
            let s = self.shared_slot(s);
            if let Err(e) = self.set_slot(a, k, s, line) {
                self.release_slot_temp(s);
                return Err(e);
            }
        }
        Ok(a)
    }

    /// A `stdClass` object homed in block `d` holding the elements of array `a` as properties,
    /// an int key's name written in decimal. Values are shared, and references as
    /// [`Blocks::copy`] shares them.
    pub fn array_to_object(&mut self, a: ArrayRef, d: Home, line: u32) -> Result<ObjRef, Refusal> {
        let o = self.new_object(&crate::compile::STD_CLASS, Vec::new(), d);
        if self.len(a) == 0 {
            return Ok(o);
        }
        let props = self.new_array(d);
        self.made_properties(0);
        self.object_mut(o).dynamic = Some(props);
        for (k, s) in self.slots(a) {
            let name = match k {
                Key::Int(i) => self.put(d, crate::value::Text::of_int(i).bytes()),
                Key::Str(s) => s,
            };
            let s = self.shared_slot(s);
            if let Err(e) = self.set_slot(props, Key::Str(name), s, line) {
                self.release_slot_temp(s);
                return Err(e);
            }
        }
        Ok(o)
    }

    /// One more holder of what a slot holds, as a copy of its array holds it: a reference held
    /// elsewhere stays one, and one held only here becomes its value.
    fn shared_slot(&mut self, s: Slot) -> Slot {
        match s {
            Slot::Val(v) => {
                self.share(v);
                Slot::Val(v)
            }
            Slot::Ref(c) if self.cell(c).holders == 1 => {
                let v = self.cell(c).value;
                self.share(v);
                Slot::Val(v)
            }
            Slot::Ref(c) => {
                self.cell_mut(c).holders += 1;
                Slot::Ref(c)
            }
        }
    }

    /// Whether `v` is an object, or an array that holds one, through its elements and the cells
    /// they hold; `met` keeps the arrays already looked in. The arrays still to look in are kept
    /// on a list of the walk's own, never on the thread's stack.
    fn holds_object(&self, v: Value, met: &mut HashSet<ArrayRef>) -> bool {
        let mut todo = vec![v];
        while let Some(v) = todo.pop() {
            match v {
                Value::Object(_) => return true,
                Value::Array(r) if met.insert(r) => {
                    let at = todo.len();
                    todo.extend(self.slots(r).into_iter().map(|(_, s)| self.deref(s)));
                    todo[at..].reverse();
                }
                _ => {}
            }
        }
        false
    }

    // -----------------------------------------------------------------------------------------
    // Cells

    /// The bytes of the request's tables of cells and objects, which its own block holds.
    fn table_bytes(&self) -> usize {
        self.cells.capacity() * size_of::<Cell>()
            + self.free.capacity() * size_of::<u32>()
            + self.objects.capacity() * size_of::<Object>()
            + self.free_objects.capacity() * size_of::<u32>()
            + self.prop_bytes
    }

    fn live_cell(&self, c: CellRef) -> Option<&Cell> {
        self.cells
            .get(c.index as usize)
            .filter(|cell| cell.generation == c.generation && cell.holders > 0)
    }

    fn cell(&self, c: CellRef) -> &Cell {
        match self.cells.get(c.index as usize) {
            Some(cell) if cell.generation == c.generation => cell,
            _ => gone(),
        }
    }

    fn cell_mut(&mut self, c: CellRef) -> &mut Cell {
        match self.cells.get_mut(c.index as usize) {
            Some(cell) if cell.generation == c.generation => cell,
            _ => gone(),
        }
    }

    /// A new cell holding `value`, homed in block `home`, with one holder.
    fn new_cell(&mut self, value: Value, home: Home) -> CellRef {
        let before = self.table_bytes();
        self.made_cell();
        let c = match self.free.pop() {
            Some(i) => {
                let cell = &mut self.cells[i as usize];
                cell.value = value;
                cell.holders = 1;
                cell.home = home;
                CellRef {
                    index: i,
                    generation: cell.generation,
                }
            }
            None => {
                self.cells.push(Cell {
                    value,
                    holders: 1,
                    home,
                    generation: 0,
                });
                CellRef {
                    index: (self.cells.len() - 1) as u32,
                    generation: 0,
                }
            }
        };
        let after = self.table_bytes();
        self.resized(Home::REQUEST, before, after);
        #[cfg(feature = "count")]
        {
            LIVE_CELLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.most_cells = self.most_cells.max(self.cells.len() - self.free.len());
        }
        self.list_home(home, c);
        c
    }

    /// Lists cell `c` among those homed in block `d`. A full list is first tidied of the cells
    /// since freed or moved out.
    fn list_home(&mut self, d: Home, c: CellRef) {
        let before = self.table[d].homed.capacity();
        if self.table[d].homed.len() == before && before >= 8 {
            let mut homed = std::mem::take(&mut self.table[d].homed);
            homed.retain(|&h| self.live_cell(h).is_some_and(|cell| cell.home == d));
            self.table[d].homed = homed;
        }
        self.table[d].homed.push(c);
        let after = self.table[d].homed.capacity();
        if after != before {
            let n = size_of::<CellRef>();
            self.resized(d, before * n, after * n);
        }
    }

    /// Frees a cell: its value is released, and its generation goes up so an old name of it
    /// never reads it again.
    fn free_cell(&mut self, c: CellRef) {
        let v = self.free_cell_place(c);
        self.release_temp(v);
    }

    /// Frees a cell's place, giving back the value it held, for the caller to release.
    fn free_cell_place(&mut self, c: CellRef) -> Value {
        if !self.typed_refs.is_empty() {
            self.typed_refs.retain(|&(held, _, _)| held != c);
        }
        let cell = self.cell_mut(c);
        let v = std::mem::replace(&mut cell.value, Value::Null);
        cell.holders = 0;
        cell.generation = cell.generation.wrapping_add(1);
        let before = self.table_bytes();
        self.free.push(c.index);
        let after = self.table_bytes();
        self.resized(Home::REQUEST, before, after);
        #[cfg(feature = "count")]
        LIVE_CELLS.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        v
    }

    /// A new cell holding `v`, settled into block `home`, with one holder: the caller's. It takes
    /// one holder of `v`.
    pub fn new_ref(&mut self, v: Value, home: Home) -> CellRef {
        let v = self.settle(v, home);
        let c = self.new_cell(v, home);
        // A cell a call makes for an older block is a function's static: the request's table of
        // statics holds it until the request ends.
        #[cfg(feature = "count")]
        if self.younger(self.current_block(), home) {
            self.statics.push(c);
        }
        c
    }

    /// A new cell holding `v`, settled into block `home`, with one holder, the caller's, which
    /// lets go of it before its home goes: a closure's static. It takes one holder of `v`.
    pub fn new_cell_in(&mut self, v: Value, home: Home) -> CellRef {
        let v = self.settle(v, home);
        self.new_cell(v, home)
    }

    /// The block a cell lives as long as.
    pub fn cell_home(&self, c: CellRef) -> Home {
        self.cell(c).home
    }

    /// Puts `v`, which lies in the cell's home already, in cell `c`, giving back the value it
    /// held, for its holder to release.
    pub fn hold_cell(&mut self, c: CellRef, v: Value) -> Value {
        std::mem::replace(&mut self.cell_mut(c).value, v)
    }

    /// One more holder of a cell.
    pub fn share_cell(&mut self, c: CellRef) {
        self.cell_mut(c).holders += 1;
    }

    /// One holder fewer of a cell; one nobody holds is freed. While a destructor is due, the
    /// release is owed. Where the cell stays held, what that does to PHP's roots is not known.
    pub fn release_cell(&mut self, c: CellRef) {
        self.release_from(Slot::Ref(c), self.root(), Kept::Doubt);
    }

    /// As [`Blocks::release_cell`], for a holder PHP lets go of without a word to its collector.
    pub fn release_cell_temp(&mut self, c: CellRef) {
        self.release_from(Slot::Ref(c), self.root(), Kept::Temp);
    }

    /// The value a cell holds.
    pub fn cell_value(&self, c: CellRef) -> Value {
        self.cell(c).value
    }

    /// How many slots hold a cell.
    pub fn holders(&self, c: CellRef) -> u32 {
        self.cell(c).holders
    }

    /// The value a slot holds: its own, or its cell's.
    pub fn deref(&self, s: Slot) -> Value {
        match s {
            Slot::Val(v) => v,
            Slot::Ref(c) => self.cell(c).value,
        }
    }

    // -----------------------------------------------------------------------------------------
    // Slots

    /// What the slot at `at` holds, if it is there.
    pub fn slot(&self, at: At) -> Option<Slot> {
        match at {
            At::Var(d, name) => self.table[d].vars.get(name).copied(),
            At::Named(d, Key::Str(s)) => self.table[d].vars.get(self.bytes(s)).copied(),
            At::Named(d, k) => self.table[d].vars.get(&*self.global_name(k)).copied(),
            At::Elem(r, key) => {
                let pos = self.find(r, key, self.hash_key(key))?;
                self.array(r).entries[pos].map(|(_, s)| s)
            }
            At::Prop(o, name) => self.slot(At::Elem(self.object(o).dynamic?, Key::Str(name))),
            At::Declared(o, i) => self.object(o).props[i as usize],
        }
    }

    /// The block a value written to the slot at `at` lands in: its cell's home, or the slot's
    /// own (its scope's, or its array's block).
    pub fn value_home(&self, at: At) -> Home {
        match self.slot(at) {
            Some(Slot::Ref(c)) => self.cell(c).home,
            _ => self.slot_home(at),
        }
    }

    /// The block a slot lies in: its scope's, its array's, or its object's home.
    fn slot_home(&self, at: At) -> Home {
        match at {
            At::Var(d, _) => d,
            At::Named(d, _) => d,
            At::Elem(r, _) => r.home(),
            At::Prop(o, _) | At::Declared(o, _) => self.object(o).home,
        }
    }

    /// Puts `s` in the slot at `at` as it is, giving back what it held, for its holder to
    /// release.
    fn put_slot(&mut self, at: At, s: Slot, line: u32) -> Result<Option<Slot>, Refusal> {
        match at {
            At::Var(d, name) => Ok(self.put_var(d, Name::Page(name), s)),
            // A variable named `this` by a name made at run time is `$this`, which PHP refuses to
            // write; whp never sets one, so a slot made for it is always a write.
            At::Named(_, Key::Str(n)) if self.bytes(n) == b"this" => {
                Err(Refusal::throws(b"Error", "Cannot re-assign $this", line))
            }
            At::Named(d, k) => {
                let bytes = self.global_name(k).into_boxed_slice();
                let old = match k {
                    Key::Str(Str::Page(name)) => self.put_var(d, Name::Page(name), s),
                    _ => self.put_var(d, Name::Made(bytes.clone()), s),
                };
                // A call lets go of the variables it made by name after its own, in the order made.
                if old.is_none() && d != Home::REQUEST {
                    self.resized(d, 0, bytes.len() + size_of::<Box<[u8]>>());
                    self.table[d].named.push(bytes);
                }
                Ok(old)
            }
            At::Elem(r, key) => self.set_slot(r, key, s, line),
            At::Prop(o, name) => self.put_prop(o, name, s, line),
            At::Declared(o, i) => {
                self.keeps_declaration(o, i as usize, s, line)?;
                if !self.cleared.is_empty() {
                    self.cleared.retain(|&e| e != (o, i));
                }
                if let Slot::Ref(c) = s
                    && self.object(o).class.info[i as usize].ty.is_some()
                    && !self.typed_refs.contains(&(c, o, i))
                {
                    self.typed_refs.push((c, o, i));
                }
                Ok(self.object_mut(o).props[i as usize].replace(s))
            }
        }
    }

    /// The typed properties that hold cell `c` now: each object, the property's place, its type.
    fn ref_types(&self, c: CellRef) -> Vec<(ObjRef, u32, &'static crate::compile::PropType)> {
        self.typed_refs
            .iter()
            .filter(|&&(held, o, i)| {
                held == c
                    && self.live_object(o).is_some_and(
                        |obj| matches!(obj.props[i as usize], Some(Slot::Ref(r)) if r == c),
                    )
            })
            .filter_map(|&(_, o, i)| {
                let class: &'static Class = self.object(o).class;
                class.info[i as usize].ty.as_ref().map(|t| (o, i, t))
            })
            .collect()
    }

    /// `v` as the slot at `at` takes it: where it holds a cell a typed property holds too,
    /// converted as that property's type converts it in the writing code's mode, a string made in
    /// the cell's home; as it is otherwise. What a write there stores, and what the assignment
    /// gives.
    pub fn fit_for(&mut self, at: At, v: Value, line: u32) -> Result<Value, Refusal> {
        match self.slot(at) {
            Some(Slot::Ref(c)) if self.typed_cell(c) => self.fit_cell(c, v, line),
            _ => Ok(v),
        }
    }

    /// What PHP throws where `++` (`inc`) or `--` steps an int past its range through the
    /// reference the slot at `at` holds, which one typed property holds whose type takes no
    /// float; none otherwise.
    pub fn step_misfit(&self, at: At, inc: bool, line: u32) -> Option<Refusal> {
        let Some(Slot::Ref(c)) = self.slot(at) else {
            return None;
        };
        let [(o, i, t)] = self.ref_types(c)[..] else {
            return None;
        };
        if t.has(crate::types::FLOAT | crate::types::MIXED) {
            return None;
        }
        let class = self.object(o).class;
        let info = &class.info[i as usize];
        let mut m = match inc {
            true => b"Cannot increment a reference held by property ".to_vec(),
            false => b"Cannot decrement a reference held by property ".to_vec(),
        };
        m.extend_from_slice(&info.owner_name);
        m.extend_from_slice(b"::$");
        m.extend_from_slice(&class.props[i as usize]);
        m.extend_from_slice(b" of type ");
        m.extend_from_slice(&t.shown);
        m.extend_from_slice(match inc {
            true => b" past its maximal value",
            false => b" past its minimal value",
        });
        Some(Refusal::throws(b"TypeError", m, line))
    }

    /// Whether a typed property holds cell `c`.
    pub fn typed_cell(&self, c: CellRef) -> bool {
        !self.typed_refs.is_empty() && !self.ref_types(c).is_empty()
    }

    /// `v` as every typed property that holds cell `c` takes it, a string made in the cell's
    /// home: converted as a property of its type converts it, in the mode of the code writing.
    /// Where two of them take it converted otherwise, PHP throws.
    pub fn fit_cell(&mut self, c: CellRef, v: Value, line: u32) -> Result<Value, Refusal> {
        let types = self.ref_types(c);
        let home = self.cell(c).home;
        let strict = self.strict;
        // A reference to a property typed with a class is refused before it is made.
        let none = |_: &Blocks, _: &crate::types::Declared, _: Value| crate::types::Other::No;
        let mut fitted: Option<Value> = None;
        for (o, i, t) in types {
            let got = crate::run::fit_value(self, t, v, (home, strict), line, &none)
                .map_err(|r| crate::run::ref_misfit(self, (o, i), v, r))?;
            match fitted {
                None => fitted = Some(got),
                Some(was) if self.same_scalar(was, got) => {}
                Some(_) => {
                    return Err(Refusal::at(
                        "a write through a reference two typed properties convert otherwise, \
                         an error PHP throws",
                        line,
                    ));
                }
            }
        }
        Ok(fitted.unwrap_or(v))
    }

    /// Whether two values are the one scalar: of one kind and one value, a string by its bytes.
    fn same_scalar(&self, a: Value, b: Value) -> bool {
        match (a, b) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Int(x), Value::Int(y)) => x == y,
            (Value::Float(x), Value::Float(y)) => x.to_bits() == y.to_bits(),
            (Value::Str(x), Value::Str(y)) => self.bytes(x) == self.bytes(y),
            _ => false,
        }
    }

    /// Whether slot `s` may go in declared property `i` of object `o` as the machine writes it,
    /// which has converted a value to the property's type and checked who writes it: a
    /// reference never goes in a readonly property, a readonly one is written once, and a typed
    /// one holds a value of its type, its reference's too.
    fn keeps_declaration(&self, o: ObjRef, i: usize, s: Slot, line: u32) -> Result<(), Refusal> {
        let obj = self.object(o);
        let info = &obj.class.info[i];
        if info.ty.is_none() && !info.readonly {
            return Ok(());
        }
        let v = match s {
            Slot::Ref(_) if info.readonly => {
                return Err(Refusal::at("a reference to a readonly property", line));
            }
            Slot::Ref(c) => self.cell(c).value,
            Slot::Val(v) => v,
        };
        if info.readonly && obj.props[i].is_some() {
            return Err(Refusal::at(
                "a write to a readonly property already written, an error PHP throws",
                line,
            ));
        }
        let Some(t) = &info.ty else {
            return Ok(());
        };
        use crate::types::{ARRAY, BOOL, FALSE, FLOAT, INT, MIXED, NULL, OBJECT, STRING, TRUE};
        let has = |k: u16| t.has(k | MIXED);
        let fits = match v {
            Value::Null => has(NULL),
            Value::Int(_) => has(INT),
            Value::Float(_) => has(FLOAT),
            Value::Str(_) => has(STRING),
            Value::Bool(x) => has(BOOL | if x { TRUE } else { FALSE }),
            Value::Array(_) => has(ARRAY),
            Value::Object(_) => has(OBJECT) || t.set.names_classes(),
        };
        match (fits, s) {
            (true, _) => Ok(()),
            (false, Slot::Ref(_)) => Err(Refusal::at(
                "a reference bound to a typed property that does not take its value as it is, \
                 which PHP converts or throws for",
                line,
            )),
            (false, Slot::Val(_)) => Err(Refusal::at(
                "a value a typed property does not take, an error PHP throws",
                line,
            )),
        }
    }

    /// Puts `s` in the variable `name` of the scope whose block is `d`, giving back what it held.
    /// A name made at run time is kept, and counted, only where the variable is new.
    fn put_var(&mut self, d: Home, name: Name, s: Slot) -> Option<Slot> {
        let vars = &mut self.table[d].vars;
        let before = vars.allocation_size();
        let (old, kept) = match vars.get_mut(name.bytes()) {
            Some(held) => (Some(std::mem::replace(held, s)), 0),
            None => {
                let kept = name.held();
                if d == Home::REQUEST && !self.listed.contains(name.bytes()) {
                    let n: Box<[u8]> = name.bytes().into();
                    self.listed.insert(n.clone());
                    self.globals.push(n);
                }
                let vars = &mut self.table[d].vars;
                vars.insert(name, s);
                (None, kept)
            }
        };
        let after = self.table[d].vars.allocation_size() + kept;
        self.resized(d, before, after);
        old
    }

    /// Lists `names` among the request's variables in the order its end walks them, after those
    /// listed already, each not listed already: the names listed now.
    pub fn list_globals<'n>(&mut self, names: impl Iterator<Item = &'n [u8]>) -> Vec<Box<[u8]>> {
        let mut now = Vec::new();
        for n in names {
            if !self.listed.contains(n) {
                let n: Box<[u8]> = n.into();
                self.listed.insert(n.clone());
                self.globals.push(n.clone());
                now.push(n);
            }
        }
        now
    }

    /// Takes those of `names` the request holds no variable by off its list, so one made later
    /// is listed last.
    pub fn unlist_unset_globals(&mut self, names: Vec<Box<[u8]>>) {
        let unset: HashSet<Box<[u8]>> = names
            .into_iter()
            .filter(|n| !self.table[Home::REQUEST].vars.contains_key(&**n))
            .collect();
        if unset.is_empty() {
            return;
        }
        self.globals.retain(|n| !unset.contains(n));
        for n in &unset {
            self.listed.remove(n);
        }
    }

    /// Takes `name` off the list of the request's variables, so that one made later is listed
    /// last.
    pub fn unlist_global(&mut self, name: &[u8]) {
        if self.listed.remove(name) {
            self.globals.retain(|n| **n != *name);
        }
    }

    /// The names of the request's variables in the order its end walks them, from the first.
    pub fn globals_order(&self) -> Vec<Box<[u8]>> {
        self.globals.clone()
    }

    /// `$GLOBALS` read whole: an array in block `d` of the request's variables that are set, in
    /// the order they are listed, keyed by their names as `(array)` keys a property's. Values are
    /// shared, and references as [`Blocks::copy`] shares them.
    pub fn globals_array(&mut self, d: Home, line: u32) -> Result<ArrayRef, Refusal> {
        let mut vars = Vec::new();
        for n in &self.globals {
            if let Some((name, &s)) = self.table[Home::REQUEST].vars.get_key_value(&**n) {
                vars.push((
                    match name {
                        Name::Page(b) => Ok(*b),
                        Name::Made(b) => Err(b.clone()),
                    },
                    s,
                ));
            }
        }
        let props = vars
            .into_iter()
            .map(|(name, s)| {
                let k = match name {
                    Ok(b) => Str::Page(b),
                    Err(b) => self.put(d, &b),
                };
                (Key::Str(k), s)
            })
            .collect();
        self.props_to_array(props, d, line)
    }

    /// Whether the scope whose block is `d` holds a variable `name`.
    pub fn var_set(&self, d: Home, name: &[u8]) -> bool {
        self.table[d].vars.contains_key(name)
    }

    /// Where the request's variable `name` holds an object nothing else holds, releases it,
    /// giving back whether it did.
    pub fn release_sole_object(&mut self, name: &[u8]) -> bool {
        match self.table[Home::REQUEST].vars.get(name) {
            Some(&Slot::Val(Value::Object(o))) if self.object(o).holders == 1 => {
                let s = self.remove_var(Home::REQUEST, name).expect("the variable");
                self.release_slot_held(s);
                true
            }
            _ => false,
        }
    }

    /// The name of the request's variable a key names, as `$GLOBALS[key]` names it: an int key
    /// written out in decimal.
    pub fn global_name(&self, k: Key) -> Vec<u8> {
        match k {
            Key::Int(i) => i.to_string().into_bytes(),
            Key::Str(s) => self.bytes(s).to_vec(),
        }
    }

    /// Puts `v`, which lies in the slot's home already, in the slot at `at` (in its cell, where it
    /// holds one), giving back the value it held, for its holder to release.
    pub fn hold(&mut self, at: At, v: Value, line: u32) -> Result<Option<Value>, Refusal> {
        if let Some(Slot::Ref(c)) = self.slot(at) {
            let v = match self.typed_cell(c) {
                true => self.fit_cell(c, v, line)?,
                false => v,
            };
            return Ok(Some(std::mem::replace(&mut self.cell_mut(c).value, v)));
        }
        Ok(self
            .put_slot(at, Slot::Val(v), line)?
            .map(|old| self.deref(old)))
    }

    /// Writes `v` to the slot at `at`: settled into its home, through its cell where it holds
    /// one, the value it held released, as a slot lets go of it. It takes one holder of `v`.
    pub fn write(&mut self, at: At, v: Value, line: u32) -> Result<(), Refusal> {
        let v = self.settle(v, self.value_home(at));
        if let Some(old) = self.hold(at, v, line)? {
            self.release_held(old);
        }
        Ok(())
    }

    /// The cell the slot at `at` holds, made of the value it holds (null, where it is not there)
    /// if it holds none, with one more holder: the caller's.
    pub fn cell_at(&mut self, at: At, line: u32) -> Result<CellRef, Refusal> {
        let c = match self.slot(at) {
            Some(Slot::Ref(c)) => c,
            s => {
                let v = match s {
                    Some(Slot::Val(v)) => v,
                    _ => Value::Null,
                };
                let c = self.new_cell(v, self.slot_home(at));
                if let Err(e) = self.put_slot(at, Slot::Ref(c), line) {
                    self.free_cell_place(c);
                    return Err(e);
                }
                c
            }
        };
        self.cell_mut(c).holders += 1;
        Ok(c)
    }

    /// Binds the slot at `at` to cell `c`, taking the caller's holder of it: the cell is moved
    /// home to the slot's where that is older, and what the slot held is released.
    pub fn bind(&mut self, at: At, c: CellRef, line: u32) -> Result<(), Refusal> {
        if let Some(Slot::Ref(held)) = self.slot(at)
            && held == c
        {
            self.release_cell_temp(c);
            return Ok(());
        }
        self.settle_cell(c, self.slot_home(at));
        if let Some(old) = self.put_slot(at, Slot::Ref(c), line)? {
            self.release_slot_held(old);
        }
        Ok(())
    }

    /// Appends a slot bound to cell `c` to array `r`, taking the caller's holder of it.
    pub fn push_ref(&mut self, r: ArrayRef, c: CellRef, line: u32) -> Result<(), Refusal> {
        self.settle_cell(c, r.home());
        if let Err(e) = self.push_slot(r, Slot::Ref(c), line) {
            self.release_cell_temp(c);
            return Err(e);
        }
        Ok(())
    }

    // -----------------------------------------------------------------------------------------
    // Variables

    /// The variable `name` of the scope whose block is `d`.
    pub fn var(&self, d: Home, name: &[u8]) -> Option<Value> {
        self.table[d].vars.get(name).map(|s| self.deref(*s))
    }

    pub fn has_var(&self, d: Home, name: &[u8]) -> bool {
        self.table[d].vars.contains_key(name)
    }

    /// Sets a variable, through its cell where it holds one. It takes one holder of `v`.
    pub fn set_var(&mut self, d: Home, name: &'static [u8], v: Value) {
        self.write(At::Var(d, name), v, 0)
            .expect("a variable is always written");
    }

    /// Removes a variable, giving back its slot to release.
    pub fn remove_var(&mut self, d: Home, name: &[u8]) -> Option<Slot> {
        let (name, s) = self.table[d].vars.remove_entry(name)?;
        let kept = name.held();
        if kept > 0 {
            self.resized(d, kept, 0);
        }
        Some(s)
    }

    /// The names of the variables the call whose block is `d` made by a name made while it ran,
    /// in the order made, each once, at the place it was made last.
    pub fn take_named(&mut self, d: Home) -> Vec<Box<[u8]>> {
        let named = std::mem::take(&mut self.table[d].named);
        let mut once: Vec<Box<[u8]>> = Vec::new();
        for (n, name) in named.iter().enumerate() {
            if !named[n + 1..].contains(name) {
                once.push(name.clone());
            }
        }
        once
    }

    /// Whether a variable of the scope whose block is `d` holds an object, or an array that holds
    /// one.
    pub fn vars_hold_object(&self, d: Home) -> bool {
        self.table[d]
            .vars
            .values()
            .any(|&s| self.holds_object(self.deref(s), &mut HashSet::new()))
    }

    /// Releases every variable of a returning call.
    pub fn release_vars(&mut self, d: Home) {
        let vars = std::mem::take(&mut self.table[d].vars);
        for s in vars.values() {
            self.release_slot_held(*s);
        }
    }

    // -----------------------------------------------------------------------------------------
    // Strings

    /// A string's bytes.
    pub fn bytes(&self, s: Str) -> &[u8] {
        match s {
            Str::Page(b) => b,
            Str::Made(s) => {
                let at = s.at as usize;
                &self.block(s.block, s.call).place(Place::of(s.place))[at..at + s.len as usize]
            }
        }
    }

    fn piece_len(p: &Piece) -> usize {
        match p {
            Piece::Str(s) => s.len(),
            Piece::Text(t) => t.bytes().len(),
        }
    }

    /// Room for a string of `len` bytes in block `d`: its place, and where in it.
    fn reserve(&mut self, d: Home, len: usize) -> (Place, u32) {
        let blk = &mut self.table[d];
        if len > OWN {
            blk.chunks.push(Vec::with_capacity(len));
            let i = blk.chunks.len() - 1;
            let room = blk.chunks[i].capacity();
            self.resized(d, 0, room);
            return (Place::Chunk(i), 0);
        }
        if let Some(i) = blk.small
            && blk.chunks[i].capacity() - blk.chunks[i].len() >= len
        {
            return (Place::Chunk(i), blk.chunks[i].len() as u32);
        }
        let size = blk.next_chunk.max(len);
        blk.next_chunk = (blk.next_chunk * 2).min(CHUNK_MOST);
        blk.chunks.push(Vec::with_capacity(size));
        let i = blk.chunks.len() - 1;
        blk.small = Some(i);
        let room = blk.chunks[i].capacity();
        self.resized(d, 0, room);
        (Place::Chunk(i), 0)
    }

    fn span(&self, d: Home, place: Place, at: u32, len: usize) -> Str {
        Str::Made(Span {
            block: d.0,
            call: self.table[d].call,
            place: place.code(),
            at,
            len: len as u32,
        })
    }

    /// Writes `piece` after the bytes of the place `to` in block `d`.
    fn append(&mut self, d: Home, to: Place, piece: &Piece) {
        let before = self.table[d].place(to).capacity();
        match piece {
            Piece::Text(t) => self.table[d].place_mut(to).extend_from_slice(t.bytes()),
            Piece::Str(Str::Page(b)) => self.table[d].place_mut(to).extend_from_slice(b),
            Piece::Str(Str::Made(s)) => {
                let from = Place::of(s.place);
                let range = s.at as usize..s.at as usize + s.len as usize;
                // The two blocks by their places in the table, to borrow one while writing the
                // other.
                let (src_block, d_at) = (s.block as usize, d.0 as usize);
                if src_block == d_at {
                    let blk = &mut self.table[d];
                    if !blk.made_by(s.call) {
                        gone();
                    }
                    if from == to {
                        blk.place_mut(to).extend_from_within(range);
                    } else {
                        let (w, r) = blk.two(to, from);
                        w.extend_from_slice(&r[range]);
                    }
                } else if src_block < d_at {
                    let (outer, inner) = self.table.split_at_mut(d_at);
                    let src = match outer.get(src_block) {
                        Some(b) if b.made_by(s.call) => b,
                        _ => gone(),
                    };
                    inner[0]
                        .place_mut(to)
                        .extend_from_slice(&src.place(from)[range]);
                } else {
                    let n = self.table.len();
                    let (outer, inner) = self.table.split_at_mut(src_block.min(n));
                    let src = match inner.first() {
                        Some(b) if b.made_by(s.call) => b,
                        _ => gone(),
                    };
                    outer[d_at]
                        .place_mut(to)
                        .extend_from_slice(&src.place(from)[range]);
                }
            }
        }
        let after = self.table[d].place(to).capacity();
        if after != before {
            self.resized(d, before, after);
        }
    }

    /// The pieces joined, as one string of block `d`. Where the first is a string that ends where
    /// a growing buffer of block `d` ends, the rest are written after it, in place. Otherwise `.=`
    /// (`grow`) starts a growing buffer with room for as much again, and any other concatenation
    /// makes a string of its own length.
    pub fn concat(
        &mut self,
        d: Home,
        pieces: &[Piece],
        grow: bool,
        line: u32,
    ) -> Result<Str, Refusal> {
        self.concat_with(d, pieces, (grow, grow), line)
    }

    /// The pieces joined as [`Blocks::concat`] joins them for `.=`, as `$s = $s . $t` joins them:
    /// a growing buffer started, and the string a new one in PHP.
    pub fn concat_onto(&mut self, d: Home, pieces: &[Piece], line: u32) -> Result<Str, Refusal> {
        self.concat_with(d, pieces, (true, false), line)
    }

    /// The pieces joined: a growing buffer started where `starts`, a string grown in place
    /// counted as PHP grows it where `grows`, otherwise as a new one.
    fn concat_with(
        &mut self,
        d: Home,
        pieces: &[Piece],
        (starts, grows): (bool, bool),
        line: u32,
    ) -> Result<Str, Refusal> {
        let len: usize = pieces.iter().map(Self::piece_len).sum();
        self.string_fits(len, line)?;
        if len == 0 {
            return Ok(Str::Page(b""));
        }
        if let Some(Piece::Str(Str::Made(s))) = pieces.first()
            && s.home() == d
            && let Place::Buf(i) = Place::of(s.place)
            && self.table[d].made_by(s.call)
            && (s.at + s.len) as usize == self.table[d].bufs[i].len()
        {
            let old = s.len as usize;
            for p in &pieces[1..] {
                self.append(d, Place::Buf(i), p);
            }
            let grown = self.span(d, Place::Buf(i), s.at, len);
            // `.=` grows the string PHP holds; any other concatenation makes PHP a new one.
            if grows {
                self.grew_string(d, old, len, grown);
            } else {
                self.made_string(d, len);
                self.grown(grown);
            }
            return Ok(grown);
        }
        self.made_string(d, len);
        let (to, at) = if starts {
            let room = (2 * len).clamp(32, u32::MAX as usize).max(len);
            let blk = &mut self.table[d];
            blk.bufs.push(Vec::with_capacity(room));
            let i = blk.bufs.len() - 1;
            let room = blk.bufs[i].capacity();
            self.resized(d, 0, room);
            (Place::Buf(i), 0)
        } else {
            self.reserve(d, len)
        };
        for p in pieces {
            self.append(d, to, p);
        }
        let made = self.span(d, to, at, len);
        if starts {
            self.grown(made);
        }
        Ok(made)
    }

    /// `bytes`, which lie outside the blocks, as a string of block `d`.
    fn put(&mut self, d: Home, bytes: &[u8]) -> Str {
        if bytes.is_empty() {
            return Str::Page(b"");
        }
        let (to, at) = self.reserve(d, bytes.len());
        self.table[d].place_mut(to).extend_from_slice(bytes);
        self.made_string(d, bytes.len());
        self.span(d, to, at, bytes.len())
    }

    /// `out`, which a built-in made, as a string of block `d`. A long one becomes a chunk of its
    /// own, without a copy.
    pub fn adopt(&mut self, d: Home, out: Vec<u8>) -> Str {
        if out.len() <= OWN {
            return self.put(d, &out);
        }
        let len = out.len();
        let room = out.capacity();
        let blk = &mut self.table[d];
        blk.chunks.push(out);
        let i = blk.chunks.len() - 1;
        self.resized(d, 0, room);
        self.made_string(d, len);
        self.span(d, Place::Chunk(i), 0, len)
    }

    // -----------------------------------------------------------------------------------------
    // Arrays

    fn array(&self, r: ArrayRef) -> &Array {
        &self.block(r.block, r.call).arrays[r.slot as usize]
    }

    fn array_mut(&mut self, r: ArrayRef) -> &mut Array {
        match self.table.get_mut(r.block as usize) {
            Some(b) if b.made_by(r.call) => &mut b.arrays[r.slot as usize],
            _ => gone(),
        }
    }

    fn adopt_array(&mut self, d: Home, a: Array) -> ArrayRef {
        let bytes = a.bytes();
        self.array_grew(d, 0, &a);
        let blk = &mut self.table[d];
        let before = blk.arrays.capacity() * size_of::<Array>();
        blk.arrays.push(a);
        let slot = blk.arrays.len() - 1;
        let after = blk.arrays.capacity() * size_of::<Array>() + bytes;
        let call = blk.call;
        self.resized(d, before, after);
        ArrayRef {
            block: d.0,
            call,
            slot: slot as u32,
        }
    }

    /// A new, empty array in block `d`, with one holder: whoever made it.
    pub fn new_array(&mut self, d: Home) -> ArrayRef {
        self.adopt_array(d, Array::new(0))
    }

    pub fn len(&self, r: ArrayRef) -> usize {
        self.array(r).len
    }

    /// Whether PHP keeps array `r` with the page's code, as `[]` or an array the code writes out
    /// whole, so that letting go of every holder never frees it.
    pub fn kept_with_code(&self, r: ArrayRef) -> bool {
        matches!(self.array(r).held, Held::Empty | Held::Literal(_))
    }

    pub fn refs(&self, r: ArrayRef) -> u32 {
        self.array(r).refs
    }

    fn hash_key(&self, k: Key) -> u64 {
        match k {
            Key::Int(i) => self.hasher.hash_one((0u8, i)),
            Key::Str(s) => self.hasher.hash_one((1u8, self.bytes(s))),
        }
    }

    fn key_eq(&self, a: Key, b: Key) -> bool {
        match (a, b) {
            (Key::Int(x), Key::Int(y)) => x == y,
            (Key::Str(x), Key::Str(y)) => self.bytes(x) == self.bytes(y),
            _ => false,
        }
    }

    fn find(&self, r: ArrayRef, key: Key, hash: u64) -> Option<usize> {
        let a = self.array(r);
        a.index
            .find(hash, |&p| {
                a.entries[p].is_some_and(|(k, _)| self.key_eq(k, key))
            })
            .copied()
    }

    pub fn get(&self, r: ArrayRef, key: Key) -> Option<Value> {
        self.slot(At::Elem(r, key)).map(|s| self.deref(s))
    }

    /// The entry at a position of a walk, live or not, and how many positions there are.
    pub fn at(&self, r: ArrayRef, pos: usize) -> (Option<(Key, Value)>, usize) {
        let a = self.array(r);
        let e = a.entries.get(pos).copied().flatten();
        (e.map(|(k, s)| (k, self.deref(s))), a.entries.len())
    }

    /// How many live entries lie before position `pos` of a walk: the position the entry at `pos`
    /// takes in a copy, which leaves out the removed ones.
    pub fn live_before(&self, r: ArrayRef, pos: usize) -> usize {
        let a = self.array(r);
        a.entries[..pos.min(a.entries.len())]
            .iter()
            .filter(|e| e.is_some())
            .count()
    }

    /// Every live entry, in order.
    pub fn entries(&self, r: ArrayRef) -> Vec<(Key, Value)> {
        self.array(r)
            .entries
            .iter()
            .flatten()
            .map(|&(k, s)| (k, self.deref(s)))
            .collect()
    }

    /// Every live entry's slot, in order.
    pub fn slots(&self, r: ArrayRef) -> Vec<(Key, Slot)> {
        self.array(r).entries.iter().flatten().copied().collect()
    }

    // -----------------------------------------------------------------------------------------
    // The pointer

    /// The element the array's pointer is on, or none once it is off the array. Where whp cannot
    /// tell where PHP has the pointer, it is refused.
    pub fn current(&self, r: ArrayRef, line: u32) -> Result<Option<(Key, Value)>, Refusal> {
        let a = self.array(r);
        if a.pos == LOST {
            return Err(Refusal::at(LOST_POINTER, line));
        }
        Ok(a.entries
            .get(a.pos)
            .copied()
            .flatten()
            .map(|(k, s)| (k, self.deref(s))))
    }

    /// Moves the array's pointer: to the next or the previous element, where off the array it
    /// stays; or to the first or the last, off an empty array. Gives back the element it is then
    /// on, as [`Blocks::current`] does.
    pub fn step(
        &mut self,
        r: ArrayRef,
        how: Move,
        line: u32,
    ) -> Result<Option<(Key, Value)>, Refusal> {
        let a = self.array_mut(r);
        let end = a.entries.len();
        a.pos = match how {
            Move::First => a.live_from(0),
            Move::Last => (0..end)
                .rev()
                .find(|&p| a.entries[p].is_some())
                .unwrap_or(end),
            _ if a.pos == LOST => return Err(Refusal::at(LOST_POINTER, line)),
            _ if a.off() => end,
            Move::Next => a.live_from(a.pos + 1),
            Move::Prev => (0..a.pos)
                .rev()
                .find(|&p| a.entries[p].is_some())
                .unwrap_or(end),
        };
        self.current(r, line)
    }

    /// Whether the array's pointer is on its first element, or the array has none, so a copy of
    /// it would have its pointer where it is.
    pub fn pointer_at_first(&self, r: ArrayRef) -> bool {
        let a = self.array(r);
        a.pos == a.live_from(0)
    }

    /// Whether PHP surely holds the array as a list numbered from 0 in order with no empty
    /// places.
    pub fn packed(&self, r: ArrayRef) -> bool {
        self.array(r).packed
    }

    /// The int key the next element appended to the array takes, none where it has held no int
    /// key (and so takes 0).
    pub fn next_key(&self, r: ArrayRef) -> Option<i64> {
        self.array(r).next
    }

    /// Puts slot `s` under `key` of array `r` in place of what the key held, as PHP replaces an
    /// element inside its own functions: a reference the key held is let go, never written
    /// through. A value is settled into the array's block and a cell moved home to it; either
    /// takes the caller's holder.
    pub fn replace(&mut self, r: ArrayRef, key: Key, s: Slot, line: u32) -> Result<(), Refusal> {
        let home = r.home();
        let s = match s {
            Slot::Val(v) => Slot::Val(self.settle(v, home)),
            Slot::Ref(c) => {
                self.settle_cell(c, home);
                Slot::Ref(c)
            }
        };
        match self.set_slot(r, key, s, line) {
            Ok(Some(old)) => {
                self.release_slot_held(old);
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(e) => {
                self.release_slot_temp(s);
                Err(e)
            }
        }
    }

    /// Whether an element was removed from the array, or from the one it was made from, so PHP
    /// may hold the empty place it left.
    pub fn removed(&self, r: ArrayRef) -> bool {
        self.array(r).removed
    }

    /// The places PHP holds the array's elements in, each live or empty, in order, up to its
    /// last element: where whp holds the same places.
    pub fn places(&self, r: ArrayRef) -> Option<Vec<bool>> {
        let a = self.array(r);
        if a.unplaced || a.skipped || a.twin {
            return None;
        }
        let end = a
            .entries
            .iter()
            .rposition(|e| e.is_some())
            .map_or(0, |p| p + 1);
        Some(a.entries[..end].iter().map(|e| e.is_some()).collect())
    }

    /// An array made from another's elements, which PHP may hold as that one or as a list of its
    /// own: what PHP may hold of it is carried over, its pointer kept on the first element.
    pub fn held_as(&mut self, r: ArrayRef, from: ArrayRef) {
        let (sparse, used) = (self.array(from).sparse, self.array(from).used);
        let removed = self.array(from).removed;
        let before = Self::array_size(self.array(r));
        let (skipped, unplaced) = (self.array(from).skipped, self.array(from).unplaced);
        let a = self.array_mut(r);
        a.packed = false;
        a.sparse |= sparse;
        a.removed |= removed;
        a.skipped |= skipped;
        a.unplaced |= unplaced || removed;
        a.used = a.used.max(used);
        a.held = Held::Unsure;
        self.array_regrew(r, before);
    }

    /// What PHP holds for array `r`, which may have grown from `before` bytes, counted.
    fn array_regrew(&mut self, r: ArrayRef, before: u64) {
        let ArrayRef { block, call, slot } = r;
        let blk = &self.table[block as usize];
        if !blk.made_by(call) {
            gone();
        }
        let after = Self::array_size(&blk.arrays[slot as usize]);
        if after > before {
            self.made_in(Home(block), after);
        }
    }

    /// Array `r`, nobody else holding it in whp, is about to be written in place. Where PHP shares
    /// it with a copy whp made, PHP may copy it first, and a pointer off the array is no longer
    /// told. One the page's code wrote out whole PHP copies first, so it is the page's own after.
    pub fn writing(&mut self, r: ArrayRef) {
        let a = self.array_mut(r);
        if a.twin && a.off() {
            a.pos = LOST;
        }
        if matches!(a.held, Held::Empty | Held::Literal(_)) {
            a.held = Held::Own;
        }
    }

    /// Says how PHP holds array `r`, made just now: as the page's code writes it out whole, or
    /// in a way whp cannot tell.
    pub fn mark_array(&mut self, r: ArrayRef, held: Held) {
        self.array_mut(r).held = held;
    }

    /// Puts `s` under `key` as it is; the slot it replaces is given back to release. A new key
    /// is settled into the array's block first. A new key past the elements PHP holds in one
    /// array is refused.
    fn set_slot(
        &mut self,
        r: ArrayRef,
        key: Key,
        s: Slot,
        line: u32,
    ) -> Result<Option<Slot>, Refusal> {
        let hash = self.hash_key(key);
        let found = self.find(r, key, hash);
        let key = match (found, key) {
            (None, Key::Str(k)) => Key::Str(self.settle_str(k, r.home())),
            (_, key) => key,
        };
        let php = Self::array_size(self.array(r));
        let a = self.array_mut(r);
        if matches!(a.held, Held::Empty | Held::Literal(_)) {
            a.held = Held::Own;
        }
        let append_key = a.next.unwrap_or(0);
        if let Key::Int(i) = key {
            a.next = Some(match a.next {
                Some(n) => n.max(i.saturating_add(1)),
                None => i.saturating_add(1),
            });
        }
        if let Some(pos) = found {
            let (held, old) = a.entries[pos].expect("a live entry");
            a.entries[pos] = Some((held, s));
            return Ok(Some(old));
        }
        // A pointer off the array lands on the element appended, unless PHP may have moved its
        // elements together first, or put this one elsewhere.
        let appended = matches!(key, Key::Int(i) if i == append_key);
        if a.off() && a.sparse && (a.used >= FIRST_ROOM || !(appended || a.keyed)) {
            a.pos = LOST;
        }
        a.packed &= matches!(key, Key::Int(i) if i == a.len as i64);
        a.keyed |= matches!(key, Key::Str(_));
        if let Key::Int(i) = key {
            a.sparse |= i > append_key;
            a.skipped |= i > append_key;
            let reach = usize::try_from(i).map_or(0, |i| i.saturating_add(1));
            a.used = a.used.max(reach);
        }
        a.used = a.used.max(a.entries.len() + 1);
        let before = a.bytes();
        a.append(hash, key, s);
        let after = a.bytes();
        self.resized(r.home(), before, after);
        self.array_regrew(r, php);
        self.array_grown_fits(r, php, line)?;
        Ok(None)
    }

    /// Sets `key` to `value`, through the element's cell where it holds one; what it held is
    /// released. It takes one holder of `value`.
    pub fn set(&mut self, r: ArrayRef, key: Key, value: Value, line: u32) -> Result<(), Refusal> {
        self.write(At::Elem(r, key), value, line)
    }

    /// Sets `key` of array `to` to the element `key` of array `from` as a copy of the array
    /// takes it, as [`Blocks::copy`] does: a reference another holds stays one, shared.
    pub fn copy_elem(
        &mut self,
        from: ArrayRef,
        key: Key,
        to: ArrayRef,
        line: u32,
    ) -> Result<(), Refusal> {
        match self.slot(At::Elem(from, key)) {
            Some(Slot::Ref(c)) if self.cell(c).holders > 1 => {
                self.settle_cell(c, to.home());
                self.cell_mut(c).holders += 1;
                if let Some(old) = self.set_slot(to, key, Slot::Ref(c), line)? {
                    self.release_slot_temp(old);
                }
                Ok(())
            }
            Some(Slot::Ref(c)) => {
                let v = self.cell(c).value;
                self.share(v);
                self.set_apart(to, key, v, line)
            }
            Some(Slot::Val(v)) => {
                self.share(v);
                self.set_apart(to, key, v, line)
            }
            None => Ok(()),
        }
    }

    /// Sets `key` to `value` in place of what the element held, its holder of a cell let go
    /// where it held one, in an array only whp made. It takes one holder of `value`.
    pub fn set_apart(
        &mut self,
        r: ArrayRef,
        key: Key,
        value: Value,
        line: u32,
    ) -> Result<(), Refusal> {
        if let Some(old) = self.set_slot(r, key, Slot::Val(value), line)? {
            self.release_slot_temp(old);
        }
        Ok(())
    }

    /// Appends `s` under the next int key, and gives that key back.
    fn push_slot(&mut self, r: ArrayRef, s: Slot, line: u32) -> Result<Key, Refusal> {
        let key = self.array(r).next.unwrap_or(0);
        if self.full(r) {
            return Err(full_array(line));
        }
        self.set_slot(r, Key::Int(key), s, line)?;
        Ok(Key::Int(key))
    }

    /// Whether array `r` takes no element under a next int key: it holds the last int key.
    fn full(&self, r: ArrayRef) -> bool {
        self.array(r).next == Some(i64::MAX) && self.get(r, Key::Int(i64::MAX)).is_some()
    }

    /// Appends `value` under the next int key, settled into the array's block, and gives that key
    /// back. It takes one holder of `value`, let go where the array takes no more.
    pub fn push(&mut self, r: ArrayRef, value: Value, line: u32) -> Result<Key, Refusal> {
        if self.full(r) {
            self.release_temp(value);
            return Err(full_array(line));
        }
        let v = self.settle(value, r.home());
        self.push_slot(r, Slot::Val(v), line)
    }

    /// Removes `key`, as `unset` does; its slot is given back to release. A pointer on it moves on
    /// to the next element, or off the array.
    pub fn remove(&mut self, r: ArrayRef, key: Key) -> Option<Slot> {
        let old = self.take(r, key)?;
        let a = self.array_mut(r);
        a.packed = false;
        a.sparse = true;
        a.removed = true;
        Some(old)
    }

    /// Removes `key`, giving back its slot to release; a pointer on it moves on to the next
    /// element, or off the array.
    fn take(&mut self, r: ArrayRef, key: Key) -> Option<Slot> {
        let hash = self.hash_key(key);
        let pos = self.find(r, key, hash)?;
        let a = self.array_mut(r);
        if matches!(a.held, Held::Empty | Held::Literal(_)) {
            a.held = Held::Own;
        }
        if let Ok(e) = a.index.find_entry(hash, |&p| p == pos) {
            e.remove();
        }
        let old = a.entries[pos].take().map(|(_, s)| s);
        a.len -= 1;
        if a.pos == pos {
            a.pos = a.live_from(pos);
        }
        old
    }

    /// Removes the last element, as `array_pop` does, giving back its slot to release, and puts
    /// the pointer on the first element. Where its key is the int just below the next one, the
    /// next append takes that key again.
    pub fn pop(&mut self, r: ArrayRef) -> Option<Slot> {
        let Some(&(key, _)) = self.array(r).entries.iter().rev().flatten().next() else {
            self.array_mut(r).rewind();
            return None;
        };
        let old = self.take(r, key);
        let a = self.array_mut(r);
        if let Key::Int(i) = key
            && i.checked_add(1) == a.next
        {
            a.next = Some(i);
        }
        a.rewind();
        old
    }

    /// Removes the first element, as `array_shift` does, giving back its slot to release; the
    /// int keys after it are numbered again from 0, and the pointer is put on the first element.
    pub fn shift(&mut self, r: ArrayRef) -> Option<Slot> {
        let Some(&(key, _)) = self.array(r).entries.iter().flatten().next() else {
            self.array_mut(r).rewind();
            return None;
        };
        let packed = self.array(r).packed;
        let old = self.take(r, key);
        let ints = self.renumber(r, Vec::new());
        let a = self.array_mut(r);
        a.next = Some(ints);
        a.packed = packed;
        a.sparse |= !packed;
        a.removed |= !packed;
        old
    }

    /// Puts `values` before the elements of `r`, as `array_unshift` does, each settled into the
    /// array's block; the int keys are numbered again from 0, and string keys kept. It takes no
    /// holder of `values`. More elements than PHP holds in one array are refused.
    pub fn unshift(&mut self, r: ArrayRef, values: &[Value], line: u32) -> Result<(), Refusal> {
        self.array_fits((self.len(r) + values.len()) as u64, line)?;
        let mut front = Vec::with_capacity(values.len());
        for &v in values {
            self.share(v);
            front.push(Slot::Val(self.settle(v, r.home())));
        }
        let ints = self.renumber(r, front);
        let a = self.array_mut(r);
        a.next = (ints > 0).then_some(ints);
        a.packed = ints as usize == a.len;
        a.sparse &= !a.packed;
        a.keyed &= !a.packed;
        Ok(())
    }

    /// Makes array `r` again in place: `front` first, under int keys, then its live elements,
    /// every int key numbered from 0 in order and every string key kept, the pointer on the first
    /// element. Its holders stay. Gives back how many int keys it has.
    fn renumber(&mut self, r: ArrayRef, front: Vec<Slot>) -> i64 {
        let items: Vec<(Key, Slot)> = front
            .into_iter()
            .map(|s| (Key::Int(0), s))
            .chain(self.array(r).entries.iter().flatten().copied())
            .collect();
        let mut new = Array::new(items.len());
        let mut ints = 0;
        for (k, s) in items {
            let k = match k {
                Key::Int(_) => {
                    ints += 1;
                    Key::Int(ints - 1)
                }
                k => k,
            };
            new.append(self.hash_key(k), k, s);
        }
        let a = self.array_mut(r);
        new.refs = a.refs;
        new.sparse = a.sparse;
        new.keyed = a.keyed;
        new.used = a.used.max(new.entries.len());
        new.twin = a.twin;
        new.unplaced = a.unplaced;
        let before = a.bytes();
        let after = new.bytes();
        *a = new;
        self.resized(r.home(), before, after);
        self.array_regrew(r, 0);
        ints
    }

    /// Makes array `r` again in place with its live elements in `order`, given as their positions
    /// among the live elements, as the sorts leave it. Where `renumber`, the keys are numbered from
    /// 0 in the new order and the next append follows them; otherwise every key and the next
    /// append's key are kept. The pointer is put on the first element. Its holders stay. An empty
    /// array is left as it is, its pointer off it.
    pub fn reorder(&mut self, r: ArrayRef, order: &[usize], renumber: bool) {
        let live = self.slots(r);
        if live.is_empty() {
            self.array_mut(r).rewind();
            return;
        }
        let mut new = Array::new(live.len());
        for (n, &i) in order.iter().enumerate() {
            let (k, s) = live[i];
            let k = if renumber { Key::Int(n as i64) } else { k };
            new.append(self.hash_key(k), k, s);
        }
        let a = self.array_mut(r);
        new.refs = a.refs;
        new.next = if renumber {
            Some(live.len() as i64)
        } else {
            a.next
        };
        // `sort` and `rsort` leave a list PHP holds whole; the sorts that keep the keys leave
        // one it may not.
        new.packed = renumber;
        new.sparse = a.sparse && !renumber;
        new.removed = a.removed && !renumber;
        new.keyed = a.keyed && !renumber;
        new.used = a.used.max(new.entries.len());
        new.twin = a.twin;
        new.skipped = a.skipped && !renumber;
        new.unplaced = a.unplaced || new.removed;
        let before = a.bytes();
        let after = new.bytes();
        *a = new;
        self.resized(r.home(), before, after);
        self.array_regrew(r, 0);
    }

    /// A copy of the array in block `d`, for a holder to write: it shares every element value
    /// with it, and every reference held elsewhere too. An element whose cell has no other holder
    /// is copied as its value. A copy apart from another holder puts a pointer that is off the
    /// array on its first element; one of an array nobody else holds keeps it off.
    pub fn copy(&mut self, d: Home, r: ArrayRef) -> ArrayRef {
        let apart = self.array(r).refs > 1;
        let a = self.copy_with(d, r, apart);
        if !apart {
            // PHP writes its one array in place: the copy stands for it among PHP's roots.
            self.array_mut(a).held = self.array(r).held;
            self.moved_array(r, a);
            self.writing(a);
        }
        a
    }

    /// A copy of the array in block `d`, as [`Blocks::copy`] makes it, that is always apart from
    /// it, as the result of `+` is.
    pub fn copy_apart(&mut self, d: Home, r: ArrayRef) -> ArrayRef {
        self.copy_with(d, r, true)
    }

    fn copy_with(&mut self, d: Home, r: ArrayRef, apart: bool) -> ArrayRef {
        let src = self.array(r);
        let (next, len) = (src.next, src.len);
        let items = src.items();
        let mut new = Array::new(len);
        for (hash, k, s) in items {
            let s = match s {
                Slot::Val(v) => {
                    self.share(v);
                    Slot::Val(v)
                }
                Slot::Ref(c) if self.cell(c).holders == 1 => {
                    let v = self.cell(c).value;
                    self.share(v);
                    Slot::Val(v)
                }
                Slot::Ref(c) => {
                    self.cell_mut(c).holders += 1;
                    Slot::Ref(c)
                }
            };
            new.append(hash, k, s);
        }
        new.next = next;
        self.array(r).carry_to(&mut new, apart);
        self.adopt_array(d, new)
    }

    /// Adds to array `r` every entry of `from` under a key `r` does not hold, in `from`'s order,
    /// as `+` of two arrays does: values are shared, and references as [`Blocks::copy`] shares
    /// them, each settled into `r`'s block.
    pub fn union_into(&mut self, r: ArrayRef, from: ArrayRef, line: u32) -> Result<(), Refusal> {
        let home = r.home();
        for (hash, k, s) in self.array(from).items() {
            if self.find(r, k, hash).is_some() {
                continue;
            }
            let s = match s {
                Slot::Ref(c) if self.cell(c).holders > 1 => {
                    self.cell_mut(c).holders += 1;
                    self.settle_cell(c, home);
                    Slot::Ref(c)
                }
                s => {
                    let v = self.deref(s);
                    self.share(v);
                    Slot::Val(self.settle(v, home))
                }
            };
            let k = match k {
                Key::Str(s) => Key::Str(self.settle_str(s, home)),
                k => k,
            };
            if let Err(e) = self.set_slot(r, k, s, line) {
                self.release_slot_temp(s);
                return Err(e);
            }
        }
        Ok(())
    }

    /// One more holder of a value.
    pub fn share(&mut self, v: Value) {
        match v {
            Value::Array(r) => self.array_mut(r).refs += 1,
            Value::Object(o) => self.object_mut(o).holders += 1,
            _ => {}
        }
    }

    /// One holder fewer. An array nobody holds lets go of its elements; an object nobody holds
    /// is freed, or, where its class has a destructor that has not run, falls due: the queue
    /// keeps its holder, and every release after it is owed until its destructor has run. Where
    /// the value stays held, what that does to PHP's roots is not known.
    pub fn release(&mut self, v: Value) {
        self.release_from(Slot::Val(v), self.root(), Kept::Doubt);
    }

    /// As [`Blocks::release`], for an operand PHP lets go of without a word to its collector,
    /// or a copy only whp made.
    pub fn release_temp(&mut self, v: Value) {
        self.release_from(Slot::Val(v), self.root(), Kept::Temp);
    }

    /// As [`Blocks::release`], for a variable, an element or a property let go: what it leaves
    /// held becomes one of PHP's roots.
    pub fn release_held(&mut self, v: Value) {
        self.release_from(Slot::Val(v), self.root(), Kept::Root);
    }

    /// Releases what a slot held: its value, or its holder of a cell. Where it stays held, what
    /// that does to PHP's roots is not known.
    pub fn release_slot(&mut self, s: Slot) {
        self.release_from(s, self.root(), Kept::Doubt);
    }

    /// As [`Blocks::release_slot`], for a slot PHP lets go of without a word to its collector.
    pub fn release_slot_temp(&mut self, s: Slot) {
        self.release_from(s, self.root(), Kept::Temp);
    }

    /// As [`Blocks::release_slot`], for a variable, an element or a property let go.
    pub fn release_slot_held(&mut self, s: Slot) {
        self.release_from(s, self.root(), Kept::Root);
    }

    /// Where a release made now starts: at a statement, or inside the destructor running.
    fn root(&self) -> Reach {
        Reach {
            used: self.destructor_bases.last().copied().unwrap_or(0),
            ..Reach::ROOT
        }
    }

    /// What the walks met that PHP cannot do, past its stack, if anything.
    pub fn too_deep(&self) -> Option<&'static str> {
        self.too_deep
    }

    /// Marks that a walk met what PHP cannot do, past its stack.
    fn met_too_deep(&mut self, what: &'static str) {
        self.too_deep.get_or_insert(what);
    }

    /// Whether a release is put off now: a destructor or a cycle collection runs first.
    fn waits(&self) -> bool {
        self.due.is_some() || self.gc.due()
    }

    /// Releases `s`, standing at `at`, and everything it lets go of in turn, in the order the
    /// release meets them: each array's elements in order and each object's declared properties
    /// then the ones made on it, all of one before the next. `kept` says what the first release
    /// does to PHP's roots where it leaves what it releases held; a release of what a freed array,
    /// object or cell held puts it among them. The walk keeps the arrays and objects it is inside
    /// on a list of its own, never on the thread's stack.
    fn release_from(&mut self, s: Slot, at: Reach, kept: Kept) {
        let mut inside = Vec::new();
        self.let_go(s, at, kept, &mut inside);
        loop {
            let next = match inside.last_mut() {
                None => return,
                Some(Freeing::Array {
                    r,
                    next,
                    used,
                    inner,
                }) => {
                    let (r, used, inner) = (*r, *used, *inner);
                    let at = *next;
                    if at < self.array(r).entries.len() {
                        *next += 1;
                        self.array(r).entries[at]
                            .map(|(_, s)| (s, Reach::inside(used, Holder::Array), inner))
                    } else {
                        inside.pop();
                        continue;
                    }
                }
                Some(Freeing::Object {
                    props,
                    next,
                    dynamic,
                    used,
                    ..
                }) => {
                    let at = Reach::inside(*used, Holder::Object);
                    if *next < props.len() {
                        *next += 1;
                        props[*next - 1].map(|s| (s, at, Kept::Root))
                    } else if let Some(d) = dynamic.take() {
                        Some((Slot::Val(Value::Array(d)), at, Kept::Root))
                    } else {
                        let Some(Freeing::Object { o, props, .. }) = inside.pop() else {
                            unreachable!("an object")
                        };
                        self.object_emptied(o, props);
                        continue;
                    }
                }
            };
            if let Some((s, at, kept)) = next {
                self.let_go(s, at, kept, &mut inside);
            }
        }
    }

    /// One holder fewer of what `s` holds, standing at `at`. An array or an object nobody holds
    /// any more is put on `inside`, to let go of what it holds; a cell nobody holds is freed, and
    /// its value let go. What is left held does to PHP's roots what `kept` says.
    fn let_go(&mut self, s: Slot, at: Reach, kept: Kept, inside: &mut Vec<Freeing>) {
        let v = match s {
            Slot::Ref(c) => {
                if self.waits() {
                    self.owed.0.push_back(Work::Release(s, at, kept));
                    return;
                }
                let cell = self.cell_mut(c);
                debug_assert!(cell.holders > 0, "a cell released more often than held");
                cell.holders = cell.holders.saturating_sub(1);
                if cell.holders > 0 {
                    let v = cell.value;
                    self.kept_value(v, kept);
                    return;
                }
                let v = self.free_cell_place(c);
                return self.let_go(
                    Slot::Val(v),
                    Reach {
                        through_cell: true,
                        ..at
                    },
                    Kept::Root,
                    inside,
                );
            }
            Slot::Val(v) => v,
        };
        if self.waits() && matches!(v, Value::Array(_) | Value::Object(_)) {
            self.owed.0.push_back(Work::Release(s, at, kept));
            return;
        }
        match v {
            Value::Array(r) => {
                let a = self.array_mut(r);
                let n = a.refs;
                debug_assert!(n > 0, "an array released more often than shared");
                a.refs = n.saturating_sub(1);
                if n != 1 {
                    self.kept_array(r, kept);
                    return;
                }
                let inner = self.array_freed(r, kept);
                self.array_gone(r);
                let a = self.array(r);
                if a.entries.is_empty() {
                    return;
                }
                let used = at.entered(true);
                if used > self.free_budget {
                    self.met_too_deep(FREEING_TOO_DEEP);
                }
                inside.push(Freeing::Array {
                    r,
                    next: 0,
                    used,
                    inner,
                });
            }
            Value::Object(o) => {
                let sweeping = self.sweeping;
                let stopped = self.destructors_stopped;
                // A generator stopped inside a try statement runs its `finally` as it is
                // closed, as a destructor runs.
                let closes =
                    !self.generators.is_empty() && !self.unclean && self.generator_closes(o);
                let obj = self.object_mut(o);
                let n = obj.holders;
                debug_assert!(n > 0, "an object released more often than shared");
                if n == 1
                    && (obj.class.dtor.is_some() || closes)
                    && !obj.destructed
                    && !sweeping
                    && !stopped
                {
                    obj.destructed = true;
                    self.due = Some(o);
                    self.due_at = at;
                    if at.entered(false).saturating_add(DESTRUCTOR_CALL) > FREE_BUDGET {
                        self.met_too_deep(DESTRUCTOR_TOO_DEEP);
                    }
                    return;
                }
                obj.holders = n.saturating_sub(1);
                if n != 1 {
                    self.kept_value(v, kept);
                    return;
                }
                if self.sweeping {
                    self.cycle_object = true;
                }
                let props = match self.generators.contains_key(&o.index) {
                    true => self.generator_props(o),
                    false => std::mem::take(&mut self.object_mut(o).props),
                };
                let obj = self.object_mut(o);
                let dynamic = obj.dynamic.take();
                if dynamic.is_some() {
                    self.properties_gone(o);
                }
                let used = at.entered(false);
                if used > self.free_budget {
                    self.met_too_deep(FREEING_TOO_DEEP);
                }
                inside.push(Freeing::Object {
                    o,
                    props,
                    next: 0,
                    dynamic,
                    used,
                });
            }
            _ => {}
        }
    }

    /// Lets go of every variable of the request's scope as the request ends, against the stack
    /// PHP's release has then. Nothing falls due: the request's end has run every destructor.
    /// The releases are not PHP's moment for its cycle collection, which is past.
    pub fn release_at_the_end(&mut self) {
        self.gc_ends();
        self.free_budget = FREE_BUDGET_AT_THE_END;
        self.release_vars(Home::REQUEST);
        self.free_budget = FREE_BUDGET;
    }

    // -----------------------------------------------------------------------------------------
    // Deaths

    /// Whether a destructor has fallen due and waits to run.
    pub fn destructor_due(&self) -> bool {
        self.due.is_some()
    }

    /// The object whose destructor is due, with the queue's holder of it, and the releases owed
    /// after it, which wait while the destructor runs.
    pub fn take_due(&mut self) -> Option<(ObjRef, Owed)> {
        let o = self.due.take()?;
        let at = self.due_at;
        self.destructor_bases.push(at.entered(false));
        Some((o, Owed(std::mem::take(&mut self.owed.0), at)))
    }

    /// Object `o`, whose constructor `new` called threw: PHP never runs its destructor.
    pub fn never_destruct(&mut self, o: ObjRef) {
        self.object_mut(o).destructed = true;
    }

    /// Once the destructor of `o` has run and its call has gone: the queue lets go of `o`, which
    /// is freed where nothing else holds it, and then the releases `owed` behind it are done in
    /// order, up to the next destructor that falls due.
    pub fn after_destructor(&mut self, o: ObjRef, owed: Owed) {
        self.destructor_bases.pop();
        self.release_from(Slot::Val(Value::Object(o)), owed.1, Kept::Temp);
        self.owed_before(owed.0);
        self.run_owed();
    }

    /// Puts the releases owed now before `rest`, the ones owed already.
    fn owed_before(&mut self, mut rest: VecDeque<Work>) {
        for w in std::mem::take(&mut self.owed.0).into_iter().rev() {
            rest.push_front(w);
        }
        self.owed.0 = rest;
    }

    /// Does the owed releases in order while no destructor is due. Those a release owes in turn
    /// come before the ones owed already.
    fn run_owed(&mut self) {
        while self.due.is_none() {
            let Some(w) = self.owed.0.pop_front() else {
                return;
            };
            let rest = std::mem::take(&mut self.owed.0);
            match w {
                Work::Release(s, at, kept) => self.release_from(s, at, kept),
                Work::Free(o) => self.free_place(o),
            }
            self.owed_before(rest);
        }
    }

    /// The first object alive at or past place `from` whose destructor has not run, its place,
    /// and the queue's holder of it, with no release owed after it: the request's end runs its
    /// destructor, as it runs every one left, by id. The object is not freed by it.
    pub fn next_destructor(&mut self, from: usize) -> Option<(usize, ObjRef, Owed)> {
        let at = (from..self.objects.len()).find(|&i| {
            let obj = &self.objects[i];
            obj.holders > 0
                && !obj.destructed
                && (obj.class.dtor.is_some() || (!self.unclean && self.generator_open(i)))
        })?;
        let obj = &mut self.objects[at];
        obj.destructed = true;
        obj.holders += 1;
        let o = ObjRef {
            index: at as u32,
            generation: obj.generation,
        };
        self.destructor_bases.push(Reach::ROOT.entered(false));
        Some((at, o, Owed(VecDeque::new(), Reach::ROOT)))
    }

    /// The request's end begins: its releases take the stack PHP's release has then.
    pub fn at_the_end(&mut self) {
        self.gc_ends();
        self.free_budget = FREE_BUDGET_AT_THE_END;
    }

    /// The request's end runs the destructors of the objects left, by place: a new object takes
    /// a new place from now on.
    pub fn new_places_only(&mut self) {
        self.new_places_only = true;
    }

    /// No destructor falls due from now on: the request's end has run them, or an `exit` stopped
    /// it.
    pub fn stop_destructors(&mut self) {
        self.destructors_stopped = true;
    }

    /// A fatal error: no object alive now has its destructor run, ever. Each is given one more
    /// holder, and is given back with the holders it had before.
    pub fn fatal_pins(&mut self) -> Vec<(ObjRef, u32)> {
        self.unclean = true;
        let mut pins = Vec::new();
        for (i, obj) in self.objects.iter_mut().enumerate() {
            if obj.holders == 0 {
                continue;
            }
            obj.destructed = true;
            pins.push((
                ObjRef {
                    index: i as u32,
                    generation: obj.generation,
                },
                obj.holders,
            ));
            obj.holders += 1;
        }
        pins
    }

    /// How many slots hold object `o`.
    pub fn object_holders(&self, o: ObjRef) -> u32 {
        self.object(o).holders
    }

    /// The object whose destructor is due, and the releases owed, as holders, for the audit.
    #[cfg(feature = "count")]
    fn owed_roots(&self) -> impl Iterator<Item = Slot> + '_ {
        self.due
            .map(|o| Slot::Val(Value::Object(o)))
            .into_iter()
            .chain(self.owed.slots())
            .chain(self.gc_parked())
    }
}

/// The holders an audit finds of each array, each cell and each object.
#[cfg(feature = "count")]
struct Tally {
    /// By block, then by the array's place in it.
    arrays: Vec<Vec<u32>>,
    cells: Vec<u32>,
    objects: Vec<u32>,
    /// The first value found naming an array or a cell that is gone.
    stale: Option<String>,
}

#[cfg(feature = "count")]
impl Tally {
    fn hold(&mut self, b: &Blocks, s: Slot, from: &dyn Fn() -> String) {
        match s {
            Slot::Val(Value::Array(r)) => {
                let live = b
                    .table
                    .get(r.block as usize)
                    .filter(|blk| blk.made_by(r.call) && (r.slot as usize) < blk.arrays.len());
                match live {
                    Some(_) => self.arrays[r.block as usize][r.slot as usize] += 1,
                    None => {
                        self.stale.get_or_insert_with(|| {
                            format!("{} holds {r:?}, which is gone", from())
                        });
                    }
                }
            }
            Slot::Val(Value::Object(o)) => {
                if b.live_object(o).is_some() {
                    self.objects[o.index as usize] += 1;
                } else {
                    self.stale
                        .get_or_insert_with(|| format!("{} holds {o:?}, which is gone", from()));
                }
            }
            Slot::Val(_) => {}
            Slot::Ref(c) => {
                let live = b
                    .cells
                    .get(c.index as usize)
                    .is_some_and(|cell| cell.generation == c.generation && cell.holders > 0);
                if live {
                    self.cells[c.index as usize] += 1;
                } else {
                    self.stale
                        .get_or_insert_with(|| format!("{} holds {c:?}, which is gone", from()));
                }
            }
        }
    }
}

#[cfg(feature = "count")]
impl Blocks {
    /// The first holder count that differs from the holders found, in words. The holders are
    /// `roots`, every block's variables, every live array's elements, every live cell's value and
    /// every live object's properties. A property that lies in a block deeper than its object's
    /// home is named too.
    pub fn audit(&self, roots: &[(Slot, &str)]) -> Option<String> {
        let mut t = Tally {
            arrays: self.table.iter().map(|b| vec![0; b.arrays.len()]).collect(),
            cells: vec![0; self.cells.len()],
            objects: vec![0; self.objects.len()],
            stale: None,
        };
        for &(s, from) in roots {
            t.hold(self, s, &|| from.to_string());
        }
        for s in self.owed_roots() {
            t.hold(self, s, &|| "the queue of destructors".to_string());
        }
        for (d, blk) in self.table.iter().enumerate().filter(|(_, b)| !b.freed) {
            for (name, &s) in &blk.vars {
                t.hold(self, s, &|| {
                    format!("${} of block {d}", String::from_utf8_lossy(name.bytes()))
                });
            }
            for (slot, a) in blk.arrays.iter().enumerate() {
                if a.refs == 0 {
                    continue;
                }
                for &(k, s) in a.entries.iter().flatten() {
                    t.hold(self, s, &|| format!("array {d}.{slot}'s element {k:?}"));
                }
            }
        }
        for (i, cell) in self.cells.iter().enumerate() {
            if cell.holders > 0 {
                t.hold(self, Slot::Val(cell.value), &|| format!("cell {i}"));
            }
        }
        for (i, obj) in self.objects.iter().enumerate() {
            if obj.holders == 0 {
                continue;
            }
            // What a closure or a generator holds lies in its own block.
            let home = self
                .own_home(ObjRef {
                    index: i as u32,
                    generation: obj.generation,
                })
                .unwrap_or(obj.home);
            for (n, s) in obj.props.iter().enumerate() {
                if let Some(s) = *s {
                    if let Some(deeper) = self.deeper(s, home) {
                        return Some(format!("object {}'s property {n} holds {deeper}", i + 1));
                    }
                    t.hold(self, s, &|| format!("object {}'s property {n}", i + 1));
                }
            }
            if let Some(d) = obj.dynamic {
                let s = Slot::Val(Value::Array(d));
                if let Some(deeper) = self.deeper(s, obj.home) {
                    return Some(format!("object {}'s properties lie in {deeper}", i + 1));
                }
                t.hold(self, s, &|| format!("object {}'s properties", i + 1));
            }
        }
        if t.stale.is_some() {
            return t.stale;
        }
        for (d, blk) in self.table.iter().enumerate().filter(|(_, b)| !b.freed) {
            for (slot, a) in blk.arrays.iter().enumerate() {
                let found = t.arrays[d][slot];
                if found != a.refs {
                    return Some(format!(
                        "array {d}.{slot} (call {}, {} elements) is held {found} times and counted {}",
                        blk.call, a.len, a.refs
                    ));
                }
            }
        }
        for (i, cell) in self.cells.iter().enumerate() {
            if t.cells[i] != cell.holders {
                return Some(format!(
                    "cell {i} (home {}, holding {:?}) is held {} times and counted {}",
                    cell.home, cell.value, t.cells[i], cell.holders
                ));
            }
        }
        for (i, obj) in self.objects.iter().enumerate() {
            if t.objects[i] != obj.holders {
                return Some(format!(
                    "object {} ({}, home {}) is held {} times and counted {}",
                    i + 1,
                    String::from_utf8_lossy(&obj.class.name),
                    obj.home,
                    t.objects[i],
                    obj.holders
                ));
            }
        }
        None
    }

    /// What a slot holds that lies in a block younger than `h`, deeper on the list of calls, in
    /// words.
    fn deeper(&self, s: Slot, h: Home) -> Option<String> {
        let at = match s {
            Slot::Val(Value::Array(r)) => r.home(),
            Slot::Val(Value::Str(Str::Made(sp))) => sp.home(),
            Slot::Val(Value::Object(o)) => self.objects.get(o.index as usize)?.home,
            Slot::Ref(c) => self.cells.get(c.index as usize)?.home,
            Slot::Val(_) => Home::REQUEST,
        };
        self.younger(at, h)
            .then(|| format!("{s:?}, in block {at}, deeper than {h}"))
    }
}

/// What PHP throws where an element is added to an array under the int key after its last.
pub(crate) fn full_array(line: u32) -> Refusal {
    Refusal::throws(
        b"Error",
        "Cannot add element to the array as the next element is already occupied",
        line,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A class of one declared property, with a destructor where `dtor`; its methods are never
    /// read here.
    fn node(dtor: bool) -> &'static Class {
        Box::leak(Box::new(Class {
            name: b"Node".as_slice().into(),
            key: b"node".as_slice().into(),
            parent: None,
            props: vec![b"next".as_slice().into()],
            info: vec![crate::compile::PropInfo {
                vis: crate::parse::Visibility::Public,
                owner: b"node".as_slice().into(),
                owner_name: b"Node".as_slice().into(),
                root: b"node".as_slice().into(),
                key: b"next".as_slice().into(),
                ty: None,
                readonly: false,
                set_vis: None,
                is_final: false,
            }],
            defaults: Vec::new(),
            dynamic: false,
            methods: Vec::new(),
            table: Vec::new(),
            ctor: None,
            dtor: dtor.then_some(crate::compile::MethodRef {
                class: 0,
                method: 0,
            }),
            consts: Vec::new(),
            statics: Vec::new(),
            hoisted: true,
            early: false,
            is_final: false,
            kin: Default::default(),
            cases: Vec::new(),
        }))
    }

    /// How each object of a chain holds the next.
    #[derive(Clone, Copy)]
    enum Link {
        Property,
        Array,
        Reference,
    }

    /// A chain of `len` objects of `class`, each holding the next as `link` says, the last
    /// holding null; gives back the first, with one holder.
    fn chain(b: &mut Blocks, class: &'static Class, len: usize, link: Link) -> ObjRef {
        let mut next = Value::Null;
        for _ in 0..len {
            let slot = match link {
                Link::Property => Slot::Val(next),
                Link::Array => {
                    let a = b.new_array(Home::REQUEST);
                    b.push(a, next, 0).unwrap();
                    Slot::Val(Value::Array(a))
                }
                Link::Reference => Slot::Ref(b.new_cell(next, Home::REQUEST)),
            };
            next = Value::Object(b.new_object(class, vec![Some(slot)], Home::REQUEST));
        }
        let Value::Object(first) = next else {
            panic!("a chain")
        };
        first
    }

    /// Runs `f` on a thread with a small stack, so a walk left recursive overflows it.
    fn small_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(f)
            .unwrap()
            .join()
            .unwrap()
    }

    /// What freeing a chain of `len` objects linked by `link` meets, at a statement.
    fn free_chain(len: usize, link: Link) -> Option<&'static str> {
        small_stack(move || {
            let mut b = Blocks::new();
            let first = chain(&mut b, node(false), len, link);
            b.release(Value::Object(first));
            assert_eq!(b.free_objects.len(), len);
            b.too_deep()
        })
    }

    #[test]
    fn freeing_a_chain_of_objects_runs_to_phps_depth_and_no_further() {
        for (link, deepest) in [
            (Link::Property, 104_550),
            (Link::Array, 74_650),
            (Link::Reference, 87_125),
        ] {
            assert_eq!(free_chain(deepest, link), None);
            assert_eq!(free_chain(deepest + 1, link), Some(FREEING_TOO_DEEP));
        }
    }

    #[test]
    fn freeing_a_chain_of_objects_as_the_request_ends_runs_to_phps_depth_and_no_further() {
        let at_the_end = |len: usize| {
            small_stack(move || {
                let mut b = Blocks::new();
                let first = chain(&mut b, node(false), len, Link::Property);
                b.set_var(Home::REQUEST, b"h", Value::Object(first));
                b.release_at_the_end();
                b.too_deep()
            })
        };
        assert_eq!(at_the_end(104_600), None);
        assert_eq!(at_the_end(104_601), Some(FREEING_TOO_DEEP));
    }

    #[test]
    fn destructors_down_a_chain_run_to_phps_depth_and_no_further() {
        let destroyed = |len: usize| {
            small_stack(move || {
                let mut b = Blocks::new();
                let first = chain(&mut b, node(true), len, Link::Property);
                b.release(Value::Object(first));
                let mut ran = 0;
                while let Some((o, owed)) = b.take_due() {
                    ran += 1;
                    b.after_destructor(o, owed);
                }
                assert_eq!((ran, b.free_objects.len()), (len, len));
                b.too_deep()
            })
        };
        assert_eq!(destroyed(103_900), None);
        assert_eq!(destroyed(103_901), Some(DESTRUCTOR_TOO_DEEP));
    }

    #[test]
    fn a_copy_for_a_write_shares_a_cell_held_twice_and_copies_one_held_once() {
        let mut b = Blocks::new();
        let a = b.new_array(Home::REQUEST);
        b.push(a, Value::Int(1), 0).unwrap();
        b.push(a, Value::Int(2), 0).unwrap();
        let twice = b.cell_at(At::Elem(a, Key::Int(0)), 0).unwrap();
        b.bind(At::Var(Home::REQUEST, b"r"), twice, 0).unwrap();
        let once = b.cell_at(At::Elem(a, Key::Int(1)), 0).unwrap();
        b.release_cell(once);
        assert_eq!((b.holders(twice), b.holders(once)), (2, 1));
        let c = b.copy(Home::REQUEST, a);
        assert!(matches!(b.slot(At::Elem(c, Key::Int(0))), Some(Slot::Ref(x)) if x == twice));
        assert!(matches!(
            b.slot(At::Elem(c, Key::Int(1))),
            Some(Slot::Val(Value::Int(2)))
        ));
        assert_eq!((b.holders(twice), b.holders(once)), (3, 1));
    }

    #[test]
    fn a_calls_block_going_frees_the_cells_homed_there() {
        let mut b = Blocks::new();
        b.push_call(1);
        let call = b.current_block();
        b.set_var(call, b"x", Value::Int(7));
        let c = b.cell_at(At::Var(call, b"x"), 0).unwrap();
        b.bind(At::Var(call, b"y"), c, 0).unwrap();
        assert_eq!(b.holders(c), 2);
        let a = b.new_array(call);
        b.set_var(call, b"a", Value::Array(a));
        let held = b.cell_at(At::Elem(a, Key::Int(0)), 0).unwrap();
        b.release_cell(held);
        // The block goes with its variables still holding both cells.
        b.pop_call(Value::Null);
        for gone in [c, held] {
            assert!(b.live_cell(gone).is_none());
            assert_ne!(b.cells[gone.index as usize].generation, gone.generation);
        }
        assert_eq!(b.free.len(), b.cells.len());
    }

    /// A string made in a call that has returned, read back after another call took its place.
    fn read_after_the_place_is_taken_again() {
        let mut b = Blocks::new();
        b.push_call(1);
        let call = b.current_block();
        let old = b.concat(call, &[Piece::Str(Str::Page(b"made in call 1"))], false, 0);
        b.pop_call(Value::Null);
        b.push_call(2);
        let call = b.current_block();
        let new = b.concat(call, &[Piece::Str(Str::Page(b"made in call 2"))], false, 0);
        assert_eq!(b.bytes(new.unwrap()), b"made in call 2");
        b.bytes(old.unwrap());
    }

    #[test]
    #[should_panic(expected = "after its block was let go")]
    fn a_string_of_a_returned_call_stops_the_read_once_its_place_is_taken_again() {
        read_after_the_place_is_taken_again();
    }

    #[test]
    #[should_panic(expected = "after its block was let go")]
    fn a_string_of_a_returned_call_stops_the_read_while_its_place_is_free() {
        let mut b = Blocks::new();
        b.push_call(1);
        let call = b.current_block();
        let old = b.concat(call, &[Piece::Str(Str::Page(b"made in call 1"))], false, 0);
        b.pop_call(Value::Null);
        b.bytes(old.unwrap());
    }

    /// Under `scramble` a call's place is drawn, and over a few calls in and out some call's place
    /// is not its depth.
    #[cfg(feature = "scramble")]
    #[test]
    fn a_calls_place_is_drawn() {
        let mut b = Blocks::new();
        let mut differ = 0;
        for call in 1..=8u64 {
            b.push_call(call);
            b.push_call(call + 100);
            differ += usize::from(b.current_block().0 != 2);
            b.pop_call(Value::Null);
            differ += usize::from(b.current_block().0 != 1);
            b.pop_call(Value::Null);
        }
        assert!(differ > 0, "every call's place was its depth");
    }

    #[test]
    fn settle_moves_a_younger_cells_home_outward() {
        let mut b = Blocks::new();
        b.push_call(1);
        let call = b.current_block();
        let s = b.concat(
            call,
            &[Piece::Str(Str::Page(b"made in the call"))],
            false,
            0,
        );
        b.set_var(call, b"x", Value::Str(s.unwrap()));
        let c = b.cell_at(At::Var(call, b"x"), 0).unwrap();
        let a = b.new_array(Home::REQUEST);
        b.push_ref(a, c, 0).unwrap();
        assert_eq!(b.cell(c).home, Home::REQUEST);
        let Value::Str(Str::Made(sp)) = b.cell_value(c) else {
            panic!("a string")
        };
        assert_eq!(sp.home(), Home::REQUEST);
        b.release_vars(call);
        b.pop_call(Value::Null);
        let Some(Slot::Ref(held)) = b.slot(At::Elem(a, Key::Int(0))) else {
            panic!("a reference")
        };
        assert_eq!(b.holders(held), 1);
        assert_eq!(
            b.bytes(match b.cell_value(held) {
                Value::Str(s) => s,
                _ => panic!("a string"),
            }),
            b"made in the call"
        );
    }
}
