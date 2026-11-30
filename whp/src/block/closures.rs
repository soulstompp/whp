// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Closures. A closure is an object of the class `Closure`, counted as every object is, with a
//! record beside it: what it calls, the class its code runs in and the class `static` names
//! there, and its own block. The block is named in the request's table but on no list of calls:
//! it holds what the closure took when it was made and its statics' values, and goes when the
//! object does. The object keeps its slots after its (no) declared properties, as a plugin's
//! object keeps what it holds: the variables it took, then its statics, then its `$this`.
//!
//! A first-class callable, `f(...)`, is a closure with no block of its own: it holds at most its
//! `$this`, which lies where its object lies.

use super::{ArrayRef, Block, Blocks, Home, ObjRef, Settle, Slot};
use crate::compile::{CLOSURE_CLASS, Class, Function, Page};

/// What a closure calls.
#[derive(Clone, Copy, Debug)]
pub enum Target {
    /// A closure's own code: `function () use (…) { … }` or `fn () => …`.
    Code(&'static Page, &'static Function),
    /// A first-class callable of a function or a method a page declares.
    Function(&'static Page, &'static Function),
    /// A first-class callable of one of PHP's functions, by its lowercased name.
    Builtin(&'static [u8]),
    /// What `Whp\map()`, `Whp\filter()` or `Whp\take()` gives: given an iterable, the generator
    /// of that stage over it, with the option its slot holds.
    Whp(Lazy),
}

/// The stages of the `Whp\` functions: each element's value given to a callable, each element
/// kept where a callable or its own truth says, or the first elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lazy {
    Map,
    Filter,
    Take,
}

/// A closure: what it calls; its own block, by place and the number it was made with, none for
/// a first-class callable; the class its code runs in and the class `static` names there; and how
/// many of its object's slots are the variables it took, then its statics, and whether a `$this`
/// follows them.
#[derive(Clone, Copy, Debug)]
pub struct Closure {
    pub target: Target,
    pub block: Option<(Home, u32)>,
    pub scope: Option<&'static Class>,
    pub called: Option<&'static Class>,
    pub captures: u32,
    pub statics: u32,
    pub this: bool,
}

impl Closure {
    /// The place among its object's slots of its `$this`, where it has one.
    pub fn this_at(&self) -> Option<u32> {
        self.this.then_some(self.captures + self.statics)
    }
}

impl Blocks {
    /// A new block for a closure, numbered `call` among the request's blocks: on no list, ranked
    /// past every call, in the place freed last or a new one.
    pub fn closure_block(&mut self, call: u64) -> Home {
        let mut b = Block::new(call as u32, u32::MAX);
        b.owned = true;
        let place = match self.take_freed() {
            Some(p) => {
                self.table[p as usize] = b;
                p
            }
            None => {
                self.table.push(b);
                (self.table.len() - 1) as u32
            }
        };
        Home(place)
    }

    /// A new closure, `c`, homed in block `home`, its slots `slots`, which lie in its own block
    /// already, with one holder: whoever made it.
    pub fn new_closure(&mut self, c: Closure, slots: Vec<Option<Slot>>, home: Home) -> ObjRef {
        let props = slots.len();
        let o = self.new_object(&CLOSURE_CLASS, slots, home);
        self.made_closure(props, (c.captures + c.statics) as usize);
        self.closures.insert(o.index, c);
        o
    }

    /// What object `o` is as a closure, where it is one.
    pub fn closure(&self, o: ObjRef) -> Option<&Closure> {
        self.object(o);
        self.closures.get(&o.index)
    }

    /// The block of closure `o`, where it has one of its own.
    pub fn closure_home(&self, o: ObjRef) -> Option<Home> {
        self.closures.get(&o.index)?.block.map(|(d, _)| d)
    }

    /// Slot `n` of closure `o`.
    pub fn closure_slot(&self, o: ObjRef, n: u32) -> Option<Slot> {
        self.object(o).props.get(n as usize).copied().flatten()
    }

    /// Puts `s` in slot `n` of closure `o`, which was empty: a static made the first time its
    /// statement runs. `s` lies in the closure's block already.
    pub fn set_closure_slot(&mut self, o: ObjRef, n: u32, s: Slot) {
        let slot = &mut self.object_mut(o).props[n as usize];
        debug_assert!(slot.is_none(), "a closure's slot set twice");
        *slot = Some(s);
    }

    /// Whether closures `p` and `q` are two first-class callables of one function, with one
    /// `$this`, one class and one class `static` names.
    pub fn closures_alike(&self, p: ObjRef, q: ObjRef) -> bool {
        let (Some(a), Some(b)) = (self.closure(p), self.closure(q)) else {
            return false;
        };
        let same_target = match (a.target, b.target) {
            (Target::Function(_, f), Target::Function(_, g)) => std::ptr::eq(f, g),
            (Target::Builtin(f), Target::Builtin(g)) => f == g,
            _ => false,
        };
        let this = |o: ObjRef, c: &Closure| match c.this_at().and_then(|n| self.closure_slot(o, n))
        {
            Some(Slot::Val(crate::value::Value::Object(t))) => Some(t),
            _ => None,
        };
        same_target
            && this(p, a) == this(q, b)
            && a.scope.map(|c| c as *const Class) == b.scope.map(|c| c as *const Class)
            && a.called.map(|c| c as *const Class) == b.called.map(|c| c as *const Class)
    }

    /// Whether the request has a closure alive.
    pub fn has_closures(&self) -> bool {
        !self.closures.is_empty()
    }

    /// What `var_dump` and `print_r` show of closure `o`, where it was made for them; of an
    /// object whose class answers for its members, what the class showed.
    pub fn closure_shown(&self, o: ObjRef) -> Option<ArrayRef> {
        self.shown.get(&o.index).copied()
    }

    /// Keeps `a`, with its holder, as what `var_dump` and `print_r` show of closure `o`, or of
    /// an object whose class answers for its members.
    pub fn show_closure(&mut self, o: ObjRef, a: ArrayRef) {
        self.shown.insert(o.index, a);
    }

    /// Lets go of what `var_dump` and `print_r` were to show of every closure.
    pub fn unshow_closures(&mut self) {
        let shown: Vec<ArrayRef> = self.shown.drain().map(|(_, a)| a).collect();
        for a in shown {
            self.release_temp(crate::value::Value::Array(a));
        }
    }

    /// A call of closure `o` begins, its block just pushed: where none of its calls is in
    /// progress, its block ranks as this call's from now until the call returns.
    pub fn enter_closure(&mut self, o: ObjRef) {
        let Some(d) = self.closure_home(o) else {
            return;
        };
        if self.table[d].rank != u32::MAX {
            return;
        }
        let call = *self.list.last().expect("the closure's call");
        self.table[d].rank = (self.list.len() - 1) as u32;
        self.running.push((call, d));
    }

    /// A closure's object has gone, what it held let go: its block goes. An object still homed
    /// there and still held is held from elsewhere, and moves home to the request's block with
    /// what it holds; an array of the block still held gives up its references, and every cell
    /// still homed there is freed with it.
    pub(super) fn closure_goes(&mut self, c: Closure) {
        if let Some((d, call)) = c.block {
            self.owned_goes(d, call);
        }
    }

    /// A block of a closure's or a generator's own, `d`, made with number `call`, goes, its
    /// object gone: what is still held from it moves to the request's block, as a closure's does.
    pub(super) fn owned_goes(&mut self, d: Home, call: u32) {
        if !self.table[d].made_by(call) {
            return;
        }
        let objects = std::mem::take(&mut self.table[d].objects);
        for o in objects {
            if let Some(obj) = self.live_object(o)
                && obj.home == d
            {
                self.settle_walk(Settle::Object(o), Home::REQUEST);
            }
        }
        let sweeping = std::mem::replace(&mut self.sweeping, true);
        self.release_arrays(d);
        let homed = std::mem::take(&mut self.table[d].homed);
        for cell in homed {
            if self.live_cell(cell).is_some_and(|x| x.home == d) {
                #[cfg(feature = "count")]
                {
                    self.swept_held += 1;
                }
                self.free_cell(cell);
            }
        }
        self.sweeping = sweeping;
        self.block_counted_goes(d);
        self.block_goes(d);
        let mut freed = Block::new(call, u32::MAX);
        freed.freed = true;
        freed.owned = true;
        let left = std::mem::replace(&mut self.table[d], freed);
        self.free_blocks.push(d.0);
        self.live -= left.held;
        #[cfg(feature = "count")]
        self.held_bytes.sub(left.held);
        drop(left);
    }
}
