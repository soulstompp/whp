// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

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

use std::hash::BuildHasher;
use std::mem::size_of;

use hashbrown::{DefaultHashBuilder, HashMap, HashTable};

use crate::Refusal;
use crate::value::{ARRAY_LIMIT, ArrayRef, Key, Piece, STRING_LIMIT, Span, Str, Value, int_text};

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

/// An array: an ordered map from keys to values, shared between its holders and copied before a
/// holder writes to it. `refs` counts its holders.
pub struct Array {
    refs: u32,
    /// Every entry in order; a removed one leaves its position empty.
    entries: Vec<Option<(Key, Value)>>,
    /// The hash of each position's key.
    hashes: Vec<u64>,
    /// The positions of the live entries, by their keys' hashes.
    index: HashTable<usize>,
    len: usize,
    /// The key the next appended element takes; none until an int key has been used.
    next: Option<i64>,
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
        }
    }

    /// The bytes the array holds beyond its own place in its block.
    fn bytes(&self) -> usize {
        self.entries.capacity() * size_of::<Option<(Key, Value)>>()
            + self.hashes.capacity() * size_of::<u64>()
            + self.index.allocation_size()
    }

    /// Appends an entry whose key the array does not hold.
    fn append(&mut self, hash: u64, key: Key, value: Value) {
        let pos = self.entries.len();
        self.entries.push(Some((key, value)));
        self.hashes.push(hash);
        let Array { index, hashes, .. } = self;
        index.insert_unique(hash, pos, |&p| hashes[p]);
        self.len += 1;
    }
}

struct Block {
    /// The call that made the block; 0 for the request's own.
    call: u32,
    /// The call's variables; the request's own are the page's.
    vars: HashMap<&'static [u8], Value>,
    chunks: Vec<Vec<u8>>,
    /// The chunk short strings go into.
    small: Option<usize>,
    /// The room of the next chunk for short strings.
    next_chunk: usize,
    bufs: Vec<Vec<u8>>,
    arrays: Vec<Array>,
    /// The bytes the block holds.
    held: usize,
}

impl Block {
    fn new(call: u32) -> Self {
        Block {
            call,
            vars: HashMap::new(),
            chunks: Vec::new(),
            small: None,
            next_chunk: CHUNK_FIRST,
            bufs: Vec::new(),
            arrays: Vec::new(),
            held: 0,
        }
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

/// The bytes every block of the process still holds, across all its requests: 0 once every
/// request has ended.
#[cfg(feature = "count")]
pub fn live_block_bytes() -> usize {
    LIVE.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(feature = "count")]
impl Drop for Block {
    fn drop(&mut self) {
        LIVE.fetch_sub(self.held, std::sync::atomic::Ordering::Relaxed);
    }
}

/// A request's blocks, and the count of the bytes they hold.
pub struct Blocks {
    list: Vec<Block>,
    hasher: DefaultHashBuilder,
    /// The bytes the live blocks hold, and the most they held at once.
    live: usize,
    peak: usize,
    /// The bytes the largest block of a call held when it was let go.
    call_max: usize,
}

impl Blocks {
    /// A request's blocks: its own, and no call yet.
    pub fn new() -> Self {
        Blocks {
            list: vec![Block::new(0)],
            hasher: DefaultHashBuilder::default(),
            live: 0,
            peak: 0,
            call_max: 0,
        }
    }

    /// The block what is made now goes into: the innermost call's, or the request's (0).
    pub fn depth(&self) -> usize {
        self.list.len() - 1
    }

    /// The bytes the request's own block holds.
    pub fn request_bytes(&self) -> usize {
        self.list[0].held
    }

    /// The most bytes the blocks held at once.
    pub fn peak_bytes(&self) -> usize {
        self.peak
    }

    /// The bytes the largest block of a call held.
    pub fn call_block_max(&self) -> usize {
        self.call_max
    }

    fn resized(&mut self, d: usize, before: usize, after: usize) {
        let b = &mut self.list[d];
        if after >= before {
            let n = after - before;
            b.held += n;
            self.live += n;
            self.peak = self.peak.max(self.live);
            #[cfg(feature = "count")]
            LIVE.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
        } else {
            let n = before - after;
            b.held -= n;
            self.live -= n;
            #[cfg(feature = "count")]
            LIVE.fetch_sub(n, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// The block `block` names, if the call that made it is still in progress.
    fn block(&self, block: u32, call: u32) -> &Block {
        match self.list.get(block as usize) {
            Some(b) if b.call == call => b,
            _ => gone(),
        }
    }

    /// A new block for a call, numbered `call` among the request's calls.
    pub fn push_call(&mut self, call: u64) {
        self.list.push(Block::new(call as u32));
    }

    /// Lets the innermost call's block go, with `v`, what the call gives back, copied out of it
    /// first.
    pub fn pop_call(&mut self, v: Value) -> Value {
        let left = self.list.pop().expect("a call's block");
        let d = self.list.len();
        let v = self.evacuate(&left, d, v);
        self.live -= left.held;
        self.call_max = self.call_max.max(left.held);
        drop(left);
        v
    }

    /// `v`, with whatever of it lies in `left`, the block at depth `d`, copied into the current
    /// block. An array of an enclosing block that the call wrote while it alone held it is
    /// rewritten in place.
    fn evacuate(&mut self, left: &Block, d: usize, v: Value) -> Value {
        match v {
            Value::Str(s) => Value::Str(self.evacuate_str(left, d, s)),
            Value::Array(r) if r.block as usize == d => {
                if r.call != left.call {
                    gone();
                }
                let src = &left.arrays[r.slot as usize];
                let mut new = Array::new(src.len);
                for (pos, e) in src.entries.iter().enumerate() {
                    if let Some((k, e)) = *e {
                        let k = self.evacuate_key(left, d, k);
                        let e = self.evacuate(left, d, e);
                        new.append(src.hashes[pos], k, e);
                    }
                }
                new.next = src.next;
                Value::Array(self.adopt_array(new))
            }
            Value::Array(r) => {
                let n = self.array(r).entries.len();
                for pos in 0..n {
                    if let Some((k, e)) = self.array(r).entries[pos] {
                        let k = self.evacuate_key(left, d, k);
                        let e = self.evacuate(left, d, e);
                        self.array_mut(r).entries[pos] = Some((k, e));
                    }
                }
                v
            }
            v => v,
        }
    }

    fn evacuate_str(&mut self, left: &Block, d: usize, s: Str) -> Str {
        match s {
            Str::Made(sp) if sp.block as usize == d => {
                if sp.call != left.call {
                    gone();
                }
                let at = sp.at as usize;
                self.put(&left.place(Place::of(sp.place))[at..at + sp.len as usize])
            }
            s => s,
        }
    }

    fn evacuate_key(&mut self, left: &Block, d: usize, k: Key) -> Key {
        match k {
            Key::Str(s) => Key::Str(self.evacuate_str(left, d, s)),
            k => k,
        }
    }

    // -----------------------------------------------------------------------------------------
    // Variables

    /// The variable `name` of the scope whose block is at depth `d`.
    pub fn var(&self, d: usize, name: &[u8]) -> Option<Value> {
        self.list[d].vars.get(name).copied()
    }

    pub fn has_var(&self, d: usize, name: &[u8]) -> bool {
        self.list[d].vars.contains_key(name)
    }

    /// Sets a variable, giving back what it held, for its holder to release.
    pub fn set_var(&mut self, d: usize, name: &'static [u8], v: Value) -> Option<Value> {
        let vars = &mut self.list[d].vars;
        let before = vars.allocation_size();
        let old = vars.insert(name, v);
        let after = vars.allocation_size();
        self.resized(d, before, after);
        old
    }

    pub fn remove_var(&mut self, d: usize, name: &[u8]) -> Option<Value> {
        self.list[d].vars.remove(name)
    }

    /// Releases every variable of a returning call.
    pub fn release_vars(&mut self, d: usize) {
        let vars = std::mem::take(&mut self.list[d].vars);
        for v in vars.values() {
            self.release(*v);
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

    fn piece_len(p: Piece) -> usize {
        match p {
            Piece::Str(s) => s.len(),
            Piece::Int(i) => int_text(i, &mut [0; 20]).len(),
        }
    }

    /// Room for a string of `len` bytes in the current block: its place, and where in it.
    fn reserve(&mut self, len: usize) -> (Place, u32) {
        let d = self.depth();
        let blk = &mut self.list[d];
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

    fn span(&self, d: usize, place: Place, at: u32, len: usize) -> Str {
        Str::Made(Span {
            block: d as u32,
            call: self.list[d].call,
            place: place.code(),
            at,
            len: len as u32,
        })
    }

    /// Writes `piece` after the bytes of the place `to` in block `d`, the current block.
    fn append(&mut self, d: usize, to: Place, piece: Piece) {
        let before = self.list[d].place(to).capacity();
        match piece {
            Piece::Int(i) => {
                let mut text = [0; 20];
                let text = int_text(i, &mut text);
                self.list[d].place_mut(to).extend_from_slice(text);
            }
            Piece::Str(Str::Page(b)) => self.list[d].place_mut(to).extend_from_slice(b),
            Piece::Str(Str::Made(s)) => {
                let from = Place::of(s.place);
                let range = s.at as usize..s.at as usize + s.len as usize;
                if s.block as usize == d {
                    let blk = &mut self.list[d];
                    if blk.call != s.call {
                        gone();
                    }
                    if from == to {
                        blk.place_mut(to).extend_from_within(range);
                    } else {
                        let (w, r) = blk.two(to, from);
                        w.extend_from_slice(&r[range]);
                    }
                } else {
                    let (outer, inner) = self.list.split_at_mut(d);
                    let src = match outer.get(s.block as usize) {
                        Some(b) if b.call == s.call => b,
                        _ => gone(),
                    };
                    inner[0]
                        .place_mut(to)
                        .extend_from_slice(&src.place(from)[range]);
                }
            }
        }
        let after = self.list[d].place(to).capacity();
        if after != before {
            self.resized(d, before, after);
        }
    }

    /// The pieces joined, as one string. Where the first is a string that ends where a growing
    /// buffer of the current block ends, the rest are written after it, in place. Otherwise `.=`
    /// (`grow`) starts a growing buffer with room for as much again, and any other concatenation
    /// makes a string of its own length.
    pub fn concat(&mut self, pieces: &[Piece], grow: bool, line: u32) -> Result<Str, Refusal> {
        let len: usize = pieces.iter().map(|p| Self::piece_len(*p)).sum();
        crate::value::string_fits(len, line)?;
        if len == 0 {
            return Ok(Str::Page(b""));
        }
        let d = self.depth();
        if let Some(Piece::Str(Str::Made(s))) = pieces.first()
            && s.block as usize == d
            && let Place::Buf(i) = Place::of(s.place)
            && self.list[d].call == s.call
            && (s.at + s.len) as usize == self.list[d].bufs[i].len()
        {
            for p in &pieces[1..] {
                self.append(d, Place::Buf(i), *p);
            }
            return Ok(self.span(d, Place::Buf(i), s.at, len));
        }
        let (to, at) = if grow {
            let room = (2 * len).clamp(32, STRING_LIMIT).max(len);
            let blk = &mut self.list[d];
            blk.bufs.push(Vec::with_capacity(room));
            let i = blk.bufs.len() - 1;
            let room = blk.bufs[i].capacity();
            self.resized(d, 0, room);
            (Place::Buf(i), 0)
        } else {
            self.reserve(len)
        };
        for p in pieces {
            self.append(d, to, *p);
        }
        Ok(self.span(d, to, at, len))
    }

    /// `bytes`, which lie outside the blocks, as a string of the current block.
    fn put(&mut self, bytes: &[u8]) -> Str {
        if bytes.is_empty() {
            return Str::Page(b"");
        }
        let (to, at) = self.reserve(bytes.len());
        let d = self.depth();
        self.list[d].place_mut(to).extend_from_slice(bytes);
        self.span(d, to, at, bytes.len())
    }

    /// `out`, which a built-in made, as a string of the current block. A long one becomes a
    /// chunk of its own, without a copy.
    pub fn adopt(&mut self, out: Vec<u8>) -> Str {
        if out.len() <= OWN {
            return self.put(&out);
        }
        let d = self.depth();
        let len = out.len();
        let room = out.capacity();
        let blk = &mut self.list[d];
        blk.chunks.push(out);
        let i = blk.chunks.len() - 1;
        self.resized(d, 0, room);
        self.span(d, Place::Chunk(i), 0, len)
    }

    // -----------------------------------------------------------------------------------------
    // Arrays

    fn array(&self, r: ArrayRef) -> &Array {
        &self.block(r.block, r.call).arrays[r.slot as usize]
    }

    fn array_mut(&mut self, r: ArrayRef) -> &mut Array {
        match self.list.get_mut(r.block as usize) {
            Some(b) if b.call == r.call => &mut b.arrays[r.slot as usize],
            _ => gone(),
        }
    }

    fn adopt_array(&mut self, a: Array) -> ArrayRef {
        let d = self.depth();
        let bytes = a.bytes();
        let blk = &mut self.list[d];
        let before = blk.arrays.capacity() * size_of::<Array>();
        blk.arrays.push(a);
        let slot = blk.arrays.len() - 1;
        let after = blk.arrays.capacity() * size_of::<Array>() + bytes;
        let call = blk.call;
        self.resized(d, before, after);
        ArrayRef {
            block: d as u32,
            call,
            slot: slot as u32,
        }
    }

    /// A new, empty array in the current block, with one holder: whoever made it.
    pub fn new_array(&mut self) -> ArrayRef {
        self.adopt_array(Array::new(0))
    }

    pub fn len(&self, r: ArrayRef) -> usize {
        self.array(r).len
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
        let pos = self.find(r, key, self.hash_key(key))?;
        self.array(r).entries[pos].map(|(_, v)| v)
    }

    /// The entry at a position of a walk, live or not, and how many positions there are.
    pub fn at(&self, r: ArrayRef, pos: usize) -> (Option<(Key, Value)>, usize) {
        let a = self.array(r);
        (a.entries.get(pos).copied().flatten(), a.entries.len())
    }

    /// Every live entry, in order.
    pub fn entries(&self, r: ArrayRef) -> Vec<(Key, Value)> {
        self.array(r).entries.iter().flatten().copied().collect()
    }

    /// Sets `key` to `value`, which the array now holds; an old value is given back to release.
    /// A new key past the elements PHP holds in one array is refused.
    pub fn set(
        &mut self,
        r: ArrayRef,
        key: Key,
        value: Value,
        line: u32,
    ) -> Result<Option<Value>, Refusal> {
        let hash = self.hash_key(key);
        let found = self.find(r, key, hash);
        let a = self.array_mut(r);
        if found.is_none() && a.len >= ARRAY_LIMIT {
            return Err(Refusal::at(
                "an array with more elements than PHP's memory_limit holds",
                line,
            ));
        }
        if let Key::Int(i) = key {
            a.next = Some(match a.next {
                Some(n) => n.max(i.saturating_add(1)),
                None => i.saturating_add(1),
            });
        }
        if let Some(pos) = found {
            let (held, old) = a.entries[pos].expect("a live entry");
            a.entries[pos] = Some((held, value));
            return Ok(Some(old));
        }
        let before = a.bytes();
        a.append(hash, key, value);
        let after = a.bytes();
        self.resized(r.block as usize, before, after);
        Ok(None)
    }

    /// Appends `value` under the next int key.
    pub fn push(&mut self, r: ArrayRef, value: Value, line: u32) -> Result<(), Refusal> {
        let key = self.array(r).next.unwrap_or(0);
        if key == i64::MAX && self.get(r, Key::Int(key)).is_some() {
            return Err(Refusal::at("an array that has run out of int keys", line));
        }
        self.set(r, Key::Int(key), value, line)?;
        Ok(())
    }

    /// Removes `key`; its value is given back to release.
    pub fn remove(&mut self, r: ArrayRef, key: Key) -> Option<Value> {
        let hash = self.hash_key(key);
        let pos = self.find(r, key, hash)?;
        let a = self.array_mut(r);
        if let Ok(e) = a.index.find_entry(hash, |&p| p == pos) {
            e.remove();
        }
        let old = a.entries[pos].take().map(|(_, v)| v);
        a.len -= 1;
        old
    }

    /// A copy of the array in the current block, which shares every element value with it.
    pub fn copy(&mut self, r: ArrayRef) -> ArrayRef {
        let src = self.array(r);
        let mut new = Array::new(src.len);
        for (pos, e) in src.entries.iter().enumerate() {
            if let Some((k, v)) = *e {
                new.append(src.hashes[pos], k, v);
            }
        }
        new.next = src.next;
        for e in new.entries.iter().flatten() {
            self.share(e.1);
        }
        self.adopt_array(new)
    }

    /// One more holder of a value.
    pub fn share(&mut self, v: Value) {
        if let Value::Array(r) = v {
            self.array_mut(r).refs += 1;
        }
    }

    /// One holder fewer. An array nobody holds lets go of its elements.
    pub fn release(&mut self, v: Value) {
        if let Value::Array(r) = v {
            let a = self.array_mut(r);
            let n = a.refs;
            debug_assert!(n > 0, "an array released more often than shared");
            a.refs = n.saturating_sub(1);
            if n == 1 {
                for pos in 0..a.entries.len() {
                    if let Some((_, e)) = self.array(r).entries[pos] {
                        self.release(e);
                    }
                }
            }
        }
    }
}
