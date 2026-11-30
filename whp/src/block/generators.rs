// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Generators. A generator is an object of the class `Generator`, counted as every object is,
//! with a record beside it and a block of its own: the block of the call that made it, which left
//! the list of calls at the call's end but stays in the table. It holds the generator's
//! variables and everything its body makes, and goes when the object does. While the generator
//! runs its block is on the list again, the innermost, and the calls it makes are younger.
//!
//! The object's slots hold what the generator gives and keeps besides its variables: the value
//! and key it yielded last, the value it returned, the generator it delegates to, the closure it
//! runs, then what its frame held while it is suspended (its operands, what its loops walk, the
//! cells of the calls whose arguments were running), in the order a free lets go of them.

use std::any::Any;
use std::mem::size_of;

use super::{Blocks, CellRef, Home, ObjRef, Slot};
use crate::compile::{Function, GENERATOR_CLASS, Page};
use crate::value::{Str, Value};

/// The places among a generator's slots of what it yielded last, its value then its key; of the
/// value it returned; of the generator it delegates to; of the closure it runs; and how many
/// come before what its frame holds while it is suspended.
pub const VALUE: u32 = 0;
pub const KEY: u32 = 1;
pub const RETURN: u32 = 2;
pub const DELEGATE: u32 = 3;
pub const CLOSURE: u32 = 4;
pub const FIXED: usize = 5;

/// Where a generator stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Made, its body not yet begun.
    Unstarted,
    /// Stopped at a `yield`.
    Suspended,
    /// Its frame on the machine's stacks.
    Running,
    /// Returned, thrown out of, or closed.
    Finished,
}

/// A generator: the function it runs and the page that declares it, none for one of the `Whp\`
/// functions', which runs in Rust; its own block, by place and the number it was made with, none
/// once it finished holding nothing a block keeps; where it stands; the key a `yield` without one
/// gives next; whether it is suspended inside a try statement whose `finally` its close runs; how
/// many of what its frame holds go before its variables when it is freed; and what the machine
/// kept of its frame while it is suspended, or the state of a `Whp\` function's.
pub struct Generator {
    pub code: Option<(&'static Page, &'static Function)>,
    pub block: Option<(Home, u32)>,
    pub state: State,
    pub next_key: i64,
    pub closes: bool,
    pub lead: u32,
    pub saved: Option<Box<dyn Any + Send>>,
    /// Whether it has gone on past its first `yield`, after which it may not be rewound; and
    /// whether it returned, so that `getReturn()` has its value.
    pub past_first: bool,
    pub returned: bool,
    /// What its frame takes of PHP's memory, which the generator holds until it finishes.
    pub frame: u64,
    /// The objects of the `new`s whose arguments it stopped inside, which go with no destructor
    /// to run where it is freed stopped.
    pub newing: Vec<ObjRef>,
}

impl Blocks {
    /// What object `o` is as a generator, where it is one.
    pub fn generator(&self, o: ObjRef) -> Option<&Generator> {
        self.object(o);
        self.generators.get(&o.index)
    }

    pub fn generator_mut(&mut self, o: ObjRef) -> Option<&mut Generator> {
        self.object(o);
        self.generators.get_mut(&o.index)
    }

    /// Whether the request has a generator alive.
    pub fn has_generators(&self) -> bool {
        !self.generators.is_empty()
    }

    /// The block what a closure or a generator holds lies in, where `o` is one that does not hold
    /// it where its object lies.
    pub fn own_home(&self, o: ObjRef) -> Option<Home> {
        if let Some(d) = self.closure_home(o) {
            return Some(d);
        }
        self.generators
            .get(&o.index)
            .map(|g| g.block.map_or(Home::REQUEST, |(d, _)| d))
    }

    /// Whether the request's end, in its turn for object `o` by id, closes it as a generator not
    /// finished whose close has not run.
    pub(super) fn generator_open(&self, o: usize) -> bool {
        self.generators
            .get(&(o as u32))
            .is_some_and(|g| matches!(g.state, State::Unstarted | State::Suspended))
    }

    /// The block what generator `o` holds lies in: its own, or the request's.
    pub fn generator_home(&self, o: ObjRef) -> Home {
        self.generators
            .get(&o.index)
            .and_then(|g| g.block)
            .map_or(Home::REQUEST, |(d, _)| d)
    }

    /// The innermost call, of `func` on `page`, has taken its arguments: its block becomes the
    /// new generator's own and leaves the list. What its variables hold is copied into it, a
    /// reference's cell moved home to the request's block. Gives back the generator, with one
    /// holder, homed in the caller's block.
    pub fn generator_made(&mut self, page: &'static Page, func: &'static Function) -> ObjRef {
        let d = self.current_block();
        let call = self.table[d].call;
        self.table[d].owned = true;
        let names: Vec<Vec<u8>> = self.table[d]
            .vars
            .keys()
            .map(|n| n.bytes().to_vec())
            .collect();
        for name in names {
            match self.table[d].vars.get(&name[..]).copied() {
                Some(Slot::Val(v)) => {
                    let v = self.settle(v, d);
                    if let Some(s) = self.table[d].vars.get_mut(&name[..]) {
                        *s = Slot::Val(v);
                    }
                }
                Some(Slot::Ref(c)) => self.settle_cell(c, Home::REQUEST),
                None => {}
            }
        }
        let place = self.list.pop().expect("a call's block");
        debug_assert_eq!(place, d.0);
        if let Some(&(call_place, owned)) = self.running.last()
            && call_place == place
        {
            self.running.pop();
            self.table[owned].rank = u32::MAX;
        }
        self.table[d].rank = u32::MAX;
        let home = self.current_block();
        let o = self.new_object(&GENERATOR_CLASS, vec![None; FIXED], home);
        let frame = self.made_generator(FIXED);
        self.generators.insert(
            o.index,
            Generator {
                code: Some((page, func)),
                block: Some((d, call)),
                state: State::Unstarted,
                next_key: 0,
                closes: false,
                lead: 0,
                saved: None,
                past_first: false,
                returned: false,
                frame,
                newing: Vec::new(),
            },
        );
        o
    }

    /// A new generator of one of the `Whp\` functions, with `held` slots after the fixed ones
    /// for what it holds, and `state`, its own: a block of its own, numbered `call`, on no list,
    /// what enters it copied there. Its frame takes `frame` bytes of PHP's memory. Gives back the
    /// generator, with one holder, homed in the innermost block.
    pub fn native_made(
        &mut self,
        held: usize,
        state: Box<dyn Any + Send>,
        call: u64,
        frame: u64,
    ) -> ObjRef {
        let d = self.closure_block(call);
        let home = self.current_block();
        let props = FIXED + held;
        let o = self.new_object(&GENERATOR_CLASS, vec![None; props], home);
        self.made_native(props, frame);
        self.generators.insert(
            o.index,
            Generator {
                code: None,
                block: Some((d, call as u32)),
                state: State::Unstarted,
                next_key: 0,
                closes: false,
                lead: 0,
                saved: Some(state),
                past_first: false,
                returned: false,
                frame,
                newing: Vec::new(),
            },
        );
        o
    }

    /// Whether `o` is a generator of one of the `Whp\` functions.
    pub fn is_native(&self, o: ObjRef) -> bool {
        self.generators
            .get(&o.index)
            .is_some_and(|g| g.code.is_none())
    }

    /// Generator `o`, of a `Whp\` function, runs its own step: its block is the innermost on
    /// the list, as a generator's is while its frame runs.
    pub fn native_lists(&mut self, o: ObjRef) {
        let (d, _) = self.generators[&o.index]
            .block
            .expect("a generator's block");
        if self.list.last() == Some(&d.0) {
            return;
        }
        self.table[d].rank = self.list.len() as u32;
        self.list.push(d.0);
    }

    /// Generator `o`, of a `Whp\` function, hands what it found to the frame that asked: its
    /// block leaves the list.
    pub fn native_unlists(&mut self, o: ObjRef) {
        let Some((d, _)) = self.generators[&o.index].block else {
            return;
        };
        if self.list.last() == Some(&d.0) {
            self.list.pop();
            self.table[d].rank = u32::MAX;
        }
    }

    /// Takes slot `n` of generator `o`, which a `Whp\` function's generator lets go of.
    pub fn take_generator_slot(&mut self, o: ObjRef, n: u32) -> Option<Slot> {
        self.object_mut(o).props[n as usize].take()
    }

    /// Generator `o` runs: its block is the innermost on the list.
    pub fn generator_resumes(&mut self, o: ObjRef) {
        let (d, _) = self.generators[&o.index]
            .block
            .expect("a generator's block");
        self.table[d].rank = self.list.len() as u32;
        self.list.push(d.0);
        self.generators
            .get_mut(&o.index)
            .expect("a generator")
            .state = State::Running;
    }

    /// Generator `o`, running, stops at a `yield`: its block leaves the list.
    pub fn generator_suspends(&mut self, o: ObjRef) {
        let (d, _) = self.generators[&o.index]
            .block
            .expect("a generator's block");
        let place = self.list.pop().expect("a generator's block");
        debug_assert_eq!(place, d.0);
        self.table[d].rank = u32::MAX;
        self.generators
            .get_mut(&o.index)
            .expect("a generator")
            .state = State::Suspended;
    }

    /// Generator `o`, running, has ended, its variables let go, having returned `rv` where it
    /// returned: its block leaves the list and goes, what it yielded last and `rv` kept in a
    /// block of their own, numbered `call`, where they need one. It takes one holder of `rv`.
    pub fn generator_finishes(&mut self, o: ObjRef, rv: Option<Value>, call: u64) {
        let (d, made) = self.generators[&o.index]
            .block
            .expect("a generator's block");
        if self.list.last() == Some(&d.0) {
            self.list.pop();
        }
        self.table[d].rank = u32::MAX;
        self.generators
            .get_mut(&o.index)
            .expect("a generator")
            .returned = rv.is_some();
        self.keep_finished(o, (d, made), rv, call);
    }

    /// Generator `o`, whose block has been let go of what its frame held: what it yielded last,
    /// and `rv` where given, are kept in a block of their own, numbered `call`, where they need
    /// one, and its block goes.
    fn keep_finished(&mut self, o: ObjRef, (d, made): (Home, u32), rv: Option<Value>, call: u64) {
        let needs = |v: &Option<Slot>| {
            matches!(
                v,
                Some(Slot::Val(Value::Str(Str::Made(_)) | Value::Array(_)))
            )
        };
        let kept: Vec<Option<Slot>> = [VALUE, KEY]
            .iter()
            .map(|&n| self.object(o).props[n as usize])
            .collect();
        let rv_slot = rv.map(Slot::Val);
        let new = if kept.iter().any(needs) || needs(&rv_slot) {
            Some(self.closure_block(call))
        } else {
            None
        };
        let to = new.unwrap_or(Home::REQUEST);
        for (n, s) in [VALUE, KEY].into_iter().zip(kept) {
            if let Some(Slot::Val(v)) = s {
                let v = self.settle(v, to);
                self.object_mut(o).props[n as usize] = Some(Slot::Val(v));
            }
        }
        if let Some(rv) = rv {
            let rv = self.settle(rv, to);
            if let Some(old) = self.object_mut(o).props[RETURN as usize].replace(Slot::Val(rv)) {
                self.release_slot_held(old);
            }
        }
        for n in [DELEGATE, CLOSURE] {
            if let Some(Slot::Val(v)) = self.object(o).props[n as usize] {
                let v = self.settle(v, to);
                self.object_mut(o).props[n as usize] = Some(Slot::Val(v));
            }
        }
        self.owned_goes(d, made);
        let block = new.map(|h| (h, self.table[h].call));
        let g = self.generators.get_mut(&o.index).expect("a generator");
        g.block = block;
        g.state = State::Finished;
        g.closes = false;
        g.saved = None;
    }

    /// Slot `n` of generator `o`.
    pub fn generator_slot(&self, o: ObjRef, n: u32) -> Option<Slot> {
        self.object(o).props.get(n as usize).copied().flatten()
    }

    /// Puts `v` in slot `n` of generator `o`, settled into what the generator holds lies in, the
    /// slot's old value let go. It takes one holder of `v`.
    pub fn set_generator_slot(&mut self, o: ObjRef, n: u32, v: Option<Slot>) {
        let home = self.generator_home(o);
        let v = match v {
            Some(Slot::Val(v)) => Some(Slot::Val(self.settle(v, home))),
            Some(Slot::Ref(c)) => {
                self.settle_cell(c, Home::REQUEST);
                Some(Slot::Ref(c))
            }
            None => None,
        };
        let old = std::mem::replace(&mut self.object_mut(o).props[n as usize], v);
        if let Some(old) = old {
            self.release_slot_held(old);
        }
    }

    /// Keeps `held`, what the frame of generator `o` holds as it stops, in its slots after the
    /// fixed ones, the holders theirs: the first `lead` go before its variables when it is freed.
    /// Each lies in the generator's block or the request's already.
    pub fn keep_held(&mut self, o: ObjRef, held: Vec<Slot>, lead: u32) {
        let before = self.table_bytes();
        let obj = self.object_mut(o);
        let cap = obj.props.capacity();
        obj.props.truncate(FIXED);
        obj.props.extend(held.into_iter().map(Some));
        let grown = obj.props.capacity();
        self.prop_bytes =
            self.prop_bytes + grown * size_of::<Option<Slot>>() - cap * size_of::<Option<Slot>>();
        let after = self.table_bytes();
        self.resized(Home::REQUEST, before, after);
        self.generators.get_mut(&o.index).expect("a generator").lead = lead;
    }

    /// Takes back what generator `o`'s frame held when it stopped, with the holders.
    pub fn take_held(&mut self, o: ObjRef) -> Vec<Slot> {
        let obj = self.object_mut(o);
        obj.props.drain(FIXED..).flatten().collect()
    }

    /// Whether the last holder of object `o` going closes a generator suspended inside a try
    /// statement whose `finally` runs first, as a destructor runs.
    pub fn generator_closes(&self, o: ObjRef) -> bool {
        self.generators
            .get(&o.index)
            .is_some_and(|g| g.closes && g.state == State::Suspended)
    }

    /// What a generator nobody holds lets go of as it is freed, in PHP's order: unfinished, the
    /// generator it delegates to and what a `yield from` walks, its variables in its code's
    /// order, then the rest of what its frame held, then the closure it runs, what it yielded
    /// last and its key, and what it returned. Its variables are taken from its block.
    pub(super) fn generator_props(&mut self, o: ObjRef) -> Vec<Option<Slot>> {
        let before = self.table_bytes();
        let props = std::mem::take(&mut self.object_mut(o).props);
        let cap = props.capacity();
        let g = self.generators.get_mut(&o.index).expect("a generator");
        for n in std::mem::take(&mut g.newing) {
            if self.live_object(n).is_some() {
                self.never_destruct(n);
            }
        }
        let g = &self.generators[&o.index];
        let (lead, code) = (g.lead as usize, g.code);
        let running_vars = !matches!(g.state, State::Finished);
        let block = g.block;
        let mut out: Vec<Option<Slot>> = Vec::with_capacity(props.len() + 8);
        if running_vars && code.is_none() {
            // A `Whp\` function's generator holds its variables, then what its walk holds, in
            // its slots after the fixed ones, in the order a free lets them go.
            out.push(props[DELEGATE as usize]);
            out.extend(props.iter().skip(FIXED).copied());
        } else if running_vars
            && let Some((d, _)) = block
            && let Some((page, func)) = code
        {
            out.push(props[DELEGATE as usize]);
            out.extend(
                props[FIXED..FIXED + lead.min(props.len() - FIXED)]
                    .iter()
                    .copied(),
            );
            out.extend(self.take_vars(d, page, func).into_iter().map(Some));
            out.extend(props.iter().skip(FIXED + lead).copied());
        } else {
            out.push(props[DELEGATE as usize]);
        }
        for n in [CLOSURE, VALUE, KEY, RETURN] {
            out.push(props[n as usize]);
        }
        let g = self.generators.get_mut(&o.index).expect("a generator");
        g.state = State::Finished;
        g.closes = false;
        self.prop_bytes = self.prop_bytes + out.capacity() * size_of::<Option<Slot>>()
            - cap * size_of::<Option<Slot>>();
        let after = self.table_bytes();
        self.resized(Home::REQUEST, before, after);
        out
    }

    /// What the variables of generator `o` hold while it has not finished, in its code's order,
    /// then those named by a name made while it ran, then any other by name: none for one of a
    /// `Whp\` function's, which holds its own in its slots.
    pub(super) fn generator_vars(&self, o: ObjRef) -> Vec<Slot> {
        let Some(g) = self.generators.get(&o.index) else {
            return Vec::new();
        };
        let (Some((d, _)), Some((page, func))) = (g.block, g.code) else {
            return Vec::new();
        };
        if g.state == State::Finished {
            return Vec::new();
        }
        let vars = &self.table[d].vars;
        let mut seen: Vec<&[u8]> = Vec::new();
        let mut out = Vec::new();
        for &n in &func.code.vars {
            let name = &page.names[n as usize][..];
            if let Some(&s) = vars.get(name) {
                seen.push(name);
                out.push(s);
            }
        }
        for name in &self.table[d].named {
            if !seen.contains(&&name[..])
                && let Some(&s) = vars.get(&name[..])
            {
                seen.push(name);
                out.push(s);
            }
        }
        let mut rest: Vec<(&[u8], Slot)> = vars
            .iter()
            .map(|(n, &s)| (n.bytes(), s))
            .filter(|(n, _)| !seen.contains(n))
            .collect();
        rest.sort_by(|a, b| a.0.cmp(b.0));
        out.extend(rest.into_iter().map(|(_, s)| s));
        out
    }

    /// The variables of block `d`, a call of `func` on `page`, taken out in the order a return
    /// lets them go: those its code names, then those named by a name made while it ran, then
    /// any other, then `$this`.
    fn take_vars(&mut self, d: Home, page: &'static Page, func: &'static Function) -> Vec<Slot> {
        let mut out = Vec::new();
        let this = self.remove_var(d, b"this");
        for &n in &func.code.vars {
            if let Some(s) = self.remove_var(d, &page.names[n as usize]) {
                out.push(s);
            }
        }
        for name in self.take_named(d) {
            if let Some(s) = self.remove_var(d, &name) {
                out.push(s);
            }
        }
        let rest: Vec<Vec<u8>> = self.table[d]
            .vars
            .keys()
            .map(|n| n.bytes().to_vec())
            .collect();
        for name in rest {
            if let Some(s) = self.remove_var(d, &name) {
                out.push(s);
            }
        }
        out.extend(this);
        out
    }

    /// The request's end closes generator `o`, unfinished, at once, no `finally` of its running:
    /// what it delegates to, its variables and what its frame held are let go in a free's order,
    /// its object left alive with what it yielded last.
    pub fn generator_dispose(&mut self, o: ObjRef) {
        let props = self.generator_props(o);
        let kept_from = props.len() - 4;
        let mut back: Vec<Option<Slot>> = vec![None; FIXED];
        back[CLOSURE as usize] = props[kept_from];
        back[VALUE as usize] = props[kept_from + 1];
        back[KEY as usize] = props[kept_from + 2];
        back[RETURN as usize] = props[kept_from + 3];
        let before = self.table_bytes();
        let gone = props.capacity() * size_of::<Option<Slot>>();
        let cap = back.capacity() * size_of::<Option<Slot>>();
        self.object_mut(o).props = back;
        self.prop_bytes = self.prop_bytes + cap - gone;
        let after = self.table_bytes();
        self.resized(Home::REQUEST, before, after);
        let g = self.generators.get_mut(&o.index).expect("a generator");
        g.saved = None;
        for s in props[..kept_from].iter().flatten() {
            self.release_slot_held(*s);
        }
    }

    /// The object of generator `g` has gone, what it held let go: its block goes with it.
    pub(super) fn generator_goes(&mut self, g: Generator) {
        if let Some((d, call)) = g.block {
            self.owned_goes(d, call);
        }
    }

    /// As the request goes, what the closures and generators still alive hold by reference is
    /// given up, the cells in their slots and the references their blocks' arrays hold, as the
    /// request's own arrays give theirs up: a cycle through one, `use (&$f)` holding its own
    /// closure, lets go of its cells as the request's end lets go of it.
    #[cfg(feature = "count")]
    pub(super) fn release_owned_cells(&mut self) {
        let owners: Vec<u32> = self
            .closures
            .keys()
            .chain(self.generators.keys())
            .copied()
            .collect();
        for i in owners {
            let Some(obj) = self.objects.get(i as usize).filter(|x| x.holders > 0) else {
                continue;
            };
            let o = ObjRef {
                index: i,
                generation: obj.generation,
            };
            if let Some(d) = self.own_home(o)
                && d != Home::REQUEST
            {
                self.release_arrays(d);
            }
            let mut n = 0;
            while self.live_object(o).is_some() && n < self.object(o).props.len() {
                if let Some(Slot::Ref(c)) = self.object(o).props[n] {
                    self.object_mut(o).props[n] = None;
                    self.release_cell_temp(c);
                }
                n += 1;
            }
        }
    }

    /// Cell `c`, which a stopped generator's frame holds, homed in block `d`, the generator's, or
    /// else in the request's, which outlives the generator.
    pub fn keep_cell(&mut self, c: CellRef, d: Home) {
        if self.cell(c).home != d {
            self.settle_cell(c, Home::REQUEST);
        }
    }

    /// Whether the value `v` lies in block `d` or the request's, as what a generator keeps must.
    pub fn lies_in(&self, v: Value, d: Home) -> bool {
        let at = match v {
            Value::Array(r) => r.home(),
            Value::Str(Str::Made(sp)) => sp.home(),
            _ => return true,
        };
        at == d || at == Home::REQUEST
    }
}
