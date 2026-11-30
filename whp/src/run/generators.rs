// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Generators. A call of a generator's function takes its arguments, then gives a Generator that
//! holds the call's frame and runs nothing. Each time it is asked for more, its frame is pushed
//! back onto the machine's stacks, with what it held, and runs as the innermost frame until its
//! next `yield`, where it is popped back into its record, or until it ends. A generator that
//! delegates by `yield from` to another is resumed with every generator of the chain pushed in
//! turn, the innermost running, so a chain of any length is a list of frames.
//!
//! Its last holder going while it is stopped inside a try statement runs the try's `finally` as
//! a destructor runs, the frame pushed in a closing mode where a `yield` is refused; stopped
//! anywhere else, it is freed at once, what it held let go in PHP's order.

use super::*;
use crate::block::{DELEGATE, GEN_CLOSURE, KEY, RETURN, State, VALUE};

/// `Generator`'s own methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GenMethod {
    Current,
    Key,
    Next,
    Valid,
    Send,
    Throw,
    Rewind,
    GetReturn,
}

impl GenMethod {
    /// The method by its lowercased name.
    pub(super) fn of(key: &[u8]) -> Option<GenMethod> {
        Some(match key {
            b"current" => GenMethod::Current,
            b"key" => GenMethod::Key,
            b"next" => GenMethod::Next,
            b"valid" => GenMethod::Valid,
            b"send" => GenMethod::Send,
            b"throw" => GenMethod::Throw,
            b"rewind" => GenMethod::Rewind,
            b"getreturn" => GenMethod::GetReturn,
            _ => return None,
        })
    }

    /// Its name as PHP shows it.
    fn shown(self) -> &'static [u8] {
        match self {
            GenMethod::Current => b"current",
            GenMethod::Key => b"key",
            GenMethod::Next => b"next",
            GenMethod::Valid => b"valid",
            GenMethod::Send => b"send",
            GenMethod::Throw => b"throw",
            GenMethod::Rewind => b"rewind",
            GenMethod::GetReturn => b"getReturn",
        }
    }
}

/// The names of `Generator`'s methods as `get_class_methods` lists them, and every one
/// `method_exists` finds.
pub(crate) const METHODS: [&[u8]; 9] = [
    b"rewind",
    b"valid",
    b"current",
    b"key",
    b"next",
    b"send",
    b"throw",
    b"getReturn",
    b"__debugInfo",
];

/// What the frame under a generator's wants once the generator stops: the value it yielded,
/// its key, whether it goes on, null, or nothing; to resume it again with what it was given once
/// it has begun; the value it returned, once `getReturn()` has begun it; or, under the frame of
/// a generator delegating to it, that generator's turn; or, for a close its last holder's going
/// ran, the queue of destructors' turn.
#[derive(Clone, Copy)]
pub(super) enum Want {
    Current,
    Key,
    Valid,
    Null,
    Nothing,
    NextLater,
    NextQuietLater,
    SendLater(Value),
    ThrowLater(ObjRef),
    ReturnLater,
    Delegated,
    Close,
}

/// A generator's frame: its generator, what the frame under it wants, whether it is closing, and
/// the method of `Generator` that resumed it, with its argument, which a trace shows; or whether
/// `iterator_to_array()` or `iterator_count()` resumed it.
#[derive(Clone, Copy)]
pub(super) struct GenRun {
    pub(super) obj: ObjRef,
    pub(super) want: Want,
    pub(super) closing: bool,
    pub(super) via: Option<(&'static [u8], Option<Value>)>,
    pub(super) collected: bool,
}

/// What a generator resumed is given: nothing, to begin; null, for the `yield` it stopped at; a
/// value sent; a throwable thrown in; the return value of the generator it delegated to; PHP's
/// throw for one it delegated to that ended without returning; or its close.
pub(super) enum Input {
    Start,
    Next,
    Send(Value),
    Throw(ObjRef),
    Complete(Value),
    Closed,
    Close,
}

/// What the machine keeps of a generator's frame while it is stopped. The holders of its values
/// are the generator's slots.
struct Saved {
    frame: Frame,
    stack: Vec<Value>,
    walks: Vec<Walk>,
    pending: Vec<Pending>,
    fasts: Vec<throwing::Fast>,
    extra: Option<Vec<Value>>,
}

/// What a page meets where a generator stops inside something whp does not keep for it.
const STOPS_INSIDE: &str = "a yield inside a list, a clone, a printer's call or a call the machine makes for an instruction";

impl<S: Store + ?Sized> Machine<'_, S> {
    /// `Op::Generate`: the innermost call, of a generator's function, gives its generator.
    pub(super) fn generate(&mut self) -> Result<(), Refusal> {
        let depth = self.frames.len();
        let f = self.frames.pop().expect("a generator's call");
        let (func, _) = f.func.expect("a function's call");
        debug_assert!(func.generator, "a generator's function");
        let extra = match self.extra_args.last() {
            Some(&(n, _)) if n == depth => Some(self.extra_args.pop().expect("its arguments").1),
            _ => None,
        };
        let o = self.blocks.generator_made(f.page, func);
        // The call's hold on its closure is the generator's now.
        if let Some(c) = f.closure {
            self.blocks
                .set_generator_slot(o, GEN_CLOSURE, Some(Slot::Val(Value::Object(c))));
        }
        // What it was given past its parameters it holds as it holds what its frame holds when
        // it stops, let go after its variables.
        if let Some(e) = &extra {
            self.blocks
                .keep_held(o, e.iter().map(|&v| Slot::Val(v)).collect(), 0);
        }
        let saved = Saved {
            frame: f,
            stack: Vec::new(),
            walks: Vec::new(),
            pending: Vec::new(),
            fasts: Vec::new(),
            extra,
        };
        self.blocks.generator_mut(o).expect("a generator").saved = Some(Box::new(saved));
        self.live_calls -= 1;
        match f.inner {
            Inner::Drop => self.blocks.release_temp(Value::Object(o)),
            _ => self.stack.push(Value::Object(o)),
        }
        Ok(())
    }

    /// The value a generator gives as what it yielded last, through the generators it delegates
    /// to: its slot `n`, the value or the key. Where the last of them has ended since, the
    /// value is the one it gave last, the key the one delegating to it gave.
    pub(super) fn yielded(&self, o: ObjRef, n: u32) -> Value {
        let mut at = o;
        loop {
            match self.blocks.generator_slot(at, DELEGATE) {
                Some(Slot::Val(Value::Object(i)))
                    if self
                        .blocks
                        .generator(i)
                        .is_some_and(|g| g.state != State::Finished) =>
                {
                    at = i;
                }
                Some(Slot::Val(Value::Object(i)))
                    if n == VALUE
                        && !self.blocks.is_native(at)
                        && self.blocks.generator(i).is_some() =>
                {
                    at = i;
                    break;
                }
                _ => break,
            }
        }
        if self
            .blocks
            .generator(at)
            .is_some_and(|g| g.state == State::Finished)
            && at == o
        {
            return Value::Null;
        }
        self.blocks
            .generator_slot(at, n)
            .map_or(Value::Null, |s| self.blocks.deref(s))
    }

    /// Whether generator `o`, stopped, delegates through the generators it delegates to to one
    /// that ended without returning, so that whatever reads it next resumes it to be thrown at.
    fn aborted_below(&self, o: ObjRef) -> bool {
        let mut at = o;
        while !self.blocks.is_native(at)
            && let Some(Slot::Val(Value::Object(i))) = self.blocks.generator_slot(at, DELEGATE)
        {
            match self.blocks.generator(i) {
                Some(g) if g.state == State::Finished => return !g.returned,
                Some(g) if g.state == State::Suspended => at = i,
                _ => return false,
            }
        }
        false
    }

    /// Generator `outer`'s `yield from` of `d`, which has ended, is over: what `d` gave last is
    /// what `outer` gives until it yields again, to the generators delegating to it.
    fn delegate_over(&mut self, outer: ObjRef, d: ObjRef) {
        self.value_taken(outer, d);
        self.blocks.set_generator_slot(outer, DELEGATE, None);
    }

    /// Generator `outer` gives what `d`, which it delegated to and which has ended, gave last.
    fn value_taken(&mut self, outer: ObjRef, d: ObjRef) {
        let v = self
            .blocks
            .generator_slot(d, VALUE)
            .map(|s| self.blocks.deref(s));
        if let Some(v) = v {
            self.blocks.share(v);
            self.blocks
                .set_generator_slot(outer, VALUE, Some(Slot::Val(v)));
        }
    }

    /// Pushes `v`, read from a generator, copied into the innermost block.
    fn push_read(&mut self, v: Value) {
        self.blocks.share(v);
        let d = self.blocks.current_block();
        let v = self.blocks.settle(v, d);
        self.stack.push(v);
    }

    pub(super) fn finished(&self, o: ObjRef) -> bool {
        self.blocks
            .generator(o)
            .is_none_or(|g| g.state == State::Finished)
    }

    /// What the frame under generator `o` wants, once it has stopped or ended, given it.
    pub(super) fn answer(&mut self, r: GenRun, line: u32) -> Result<(), Refusal> {
        let o = r.obj;
        match r.want {
            Want::Current => {
                let v = self.yielded(o, VALUE);
                self.push_read(v);
            }
            Want::Key => {
                let v = self.yielded(o, KEY);
                self.push_read(v);
            }
            Want::Valid => self.stack.push(Value::Bool(!self.finished(o))),
            Want::Null => self.stack.push(Value::Null),
            Want::Nothing => {}
            Want::NextLater => match self.finished(o) {
                true => self.stack.push(Value::Null),
                false => self.resume(o, Input::Next, Want::Null, r.via, line)?,
            },
            Want::NextQuietLater => {
                if !self.finished(o) {
                    self.resume(o, Input::Next, Want::Nothing, r.via, line)?;
                }
            }
            Want::SendLater(v) => match self.finished(o) {
                true => {
                    self.blocks.release_temp(v);
                    self.stack.push(Value::Null);
                }
                false => self.resume(o, Input::Send(v), Want::Current, r.via, line)?,
            },
            Want::ThrowLater(t) => match self.finished(o) {
                true => self.raise(t),
                false => self.resume(o, Input::Throw(t), Want::Current, r.via, line)?,
            },
            Want::ReturnLater => self.give_return(o, line)?,
            Want::Delegated | Want::Close => unreachable!("answered where the frame goes"),
        }
        Ok(())
    }

    /// Resumes generator `o` with `input`, the frame under it wanting `want`: every generator it
    /// delegates to is pushed in turn, the innermost given `input`; a finished one gives its
    /// answer at once.
    fn resume(
        &mut self,
        o: ObjRef,
        input: Input,
        want: Want,
        via: Option<(&'static [u8], Option<Value>)>,
        line: u32,
    ) -> Result<(), Refusal> {
        let state = self.blocks.generator(o).expect("a generator").state;
        if state == State::Running {
            let r = Refusal::throws(ERROR, "Cannot resume an already running generator", line);
            let thrown = match via {
                Some((name, arg)) => {
                    let args: Vec<Value> = arg.into_iter().collect();
                    self.throw_named(r, Some((Some((b"Generator", b"->")), name, &args)), line)
                }
                None => self.throw_named(r, None, line),
            };
            match input {
                Input::Send(v) | Input::Complete(v) => self.blocks.release_temp(v),
                Input::Throw(t) => self.blocks.release(Value::Object(t)),
                _ => {}
            }
            return thrown;
        }
        if state == State::Finished {
            match input {
                Input::Send(v) | Input::Complete(v) => self.blocks.release_temp(v),
                Input::Throw(t) => {
                    self.raise(t);
                    return Ok(());
                }
                _ => {}
            }
            let r = GenRun {
                obj: o,
                want,
                closing: false,
                via,
                collected: false,
            };
            return self.answer(r, line);
        }
        // A `Whp\` function's generator runs its own step.
        if self.blocks.is_native(o) {
            return self.native_resume(o, input, want, via, line);
        }
        // The chain of generators delegated to, down to the one that runs.
        let mut path = vec![o];
        let mut input = input;
        // A close closes this generator alone: what it delegates to goes as its walks do, as
        // the close leaves the `yield from`.
        if matches!(input, Input::Close) {
            self.push_frame(o, want, via, true)?;
            self.blocks.set_generator_slot(o, DELEGATE, None);
            let f = *self.frames.last().expect("a frame");
            return self.close_from(f.pc.saturating_sub(1) as u32, f.code.tries.len(), line);
        }
        loop {
            let last = *path.last().expect("a generator");
            let Some(Slot::Val(Value::Object(i))) = self.blocks.generator_slot(last, DELEGATE)
            else {
                break;
            };
            match self.blocks.generator(i).map(|g| (g.state, g.returned)) {
                // What it delegated to has ended without returning: its `yield from` is thrown
                // at, and what came is let go.
                Some((State::Finished, false)) => {
                    match input {
                        Input::Send(v) => self.blocks.release_temp(v),
                        Input::Throw(t) => self.blocks.release(Value::Object(t)),
                        _ => {}
                    }
                    self.delegate_over(last, i);
                    input = Input::Closed;
                    break;
                }
                // What it delegated to has returned: a throw goes on into its `yield from`, which
                // is otherwise given that one's return value, and what came is let go.
                Some((State::Finished, true)) => {
                    if let Input::Throw(_) = input {
                        self.delegate_over(last, i);
                        break;
                    }
                    if let Input::Send(v) = input {
                        self.blocks.release_temp(v);
                    }
                    let rv = self
                        .blocks
                        .generator_slot(i, RETURN)
                        .map_or(Value::Null, |s| self.blocks.deref(s));
                    self.blocks.share(rv);
                    self.value_taken(last, i);
                    input = Input::Complete(rv);
                    break;
                }
                Some((State::Running, _)) => {
                    return Err(Refusal::at(
                        "a generator resumed through one delegating to a generator already running",
                        line,
                    ));
                }
                _ => path.push(i),
            }
        }
        let inner = *path.last().expect("a generator");
        let started = self.blocks.generator(inner).expect("a generator").state == State::Suspended;
        let closing = matches!(input, Input::Close);
        for (n, &g) in path.iter().enumerate() {
            let (w, v) = match n {
                0 => (want, via),
                _ => (Want::Delegated, None),
            };
            self.push_frame(g, w, v, closing)?;
        }
        if started && !closing {
            self.blocks
                .generator_mut(inner)
                .expect("a generator")
                .past_first = true;
        }
        match input {
            Input::Start => {}
            Input::Next => {
                if started {
                    self.stack.push(Value::Null);
                }
            }
            Input::Send(v) => {
                let d = self.blocks.current_block();
                let v = self.blocks.settle(v, d);
                self.stack.push(v);
            }
            Input::Throw(t) => self.raise(t),
            Input::Closed => {
                let f = *self.frames.last().expect("a frame");
                let at = f.code.lines[f.pc.saturating_sub(1)];
                let r = Refusal::throws(
                    b"ClosedGeneratorException",
                    "Generator yielded from aborted, no return value available",
                    at,
                );
                self.throw_named(r, None, at)?;
            }
            Input::Complete(rv) => {
                self.blocks.set_generator_slot(inner, DELEGATE, None);
                let d = self.blocks.current_block();
                let rv = self.blocks.settle(rv, d);
                self.stack.push(rv);
            }
            Input::Close => {
                let f = *self.frames.last().expect("a frame");
                self.close_from(f.pc.saturating_sub(1) as u32, f.code.tries.len(), line)?;
            }
        }
        Ok(())
    }

    /// Pushes generator `o`'s frame back onto the machine's stacks, with what it held.
    fn push_frame(
        &mut self,
        o: ObjRef,
        want: Want,
        via: Option<(&'static [u8], Option<Value>)>,
        closing: bool,
    ) -> Result<(), Refusal> {
        let collected = self.drives.last().is_some_and(|d| d.collecting());
        let g = self.blocks.generator_mut(o).expect("a generator");
        let saved = g.saved.take().expect("a generator's frame");
        g.newing.clear();
        let saved: Box<Saved> = saved.downcast().expect("a generator's frame");
        // The slots' holders are the frame's again.
        let _ = self.blocks.take_held(o);
        self.blocks.generator_resumes(o);
        if !matches!(want, Want::Close) {
            self.blocks.share(Value::Object(o));
        }
        if let Some((_, Some(v))) = via {
            self.blocks.share(v);
        }
        self.live_calls += 1;
        let Saved {
            mut frame,
            stack,
            walks,
            pending,
            fasts,
            extra,
        } = *saved;
        let base = self.stack.len();
        let walks_at = self.walks.len();
        let marks = self.marks();
        self.stack.extend(stack);
        self.walks.extend(walks);
        for mut p in pending {
            p.at += base;
            self.pending.push(p);
        }
        let fi = self.frames.len();
        self.restore_fasts(fasts, fi);
        if let Some(extra) = extra {
            self.extra_args.push((fi + 1, extra));
        }
        frame.base = base;
        frame.walks = walks_at;
        frame.marks = marks;
        frame.generating = Some(GenRun {
            obj: o,
            want,
            closing,
            via,
            collected,
        });
        self.frames.push(frame);
        Ok(())
    }

    /// The innermost frame, a generator's, stops at a `yield`: it is popped back into its
    /// record, and the frames of the generators delegating to it after it, and the frame under
    /// them is given what it wants. Where `through`, the innermost walk is a `yield from`'s.
    fn suspend(&mut self, through: bool, line: u32) -> Result<(), Refusal> {
        let mut through = through;
        loop {
            let r = self.suspend_one(through, line)?;
            through = false;
            match r.want {
                Want::Delegated => {
                    self.release_run(&r);
                }
                _ => {
                    self.answer(r, line)?;
                    self.release_run(&r);
                    return Ok(());
                }
            }
        }
    }

    /// The machine's holds on generator frame `r`'s generator and its method's argument go.
    pub(super) fn release_run(&mut self, r: &GenRun) {
        if let Some((_, Some(v))) = r.via {
            self.blocks.release_temp(v);
        }
        if !matches!(r.want, Want::Close) {
            self.blocks.release_temp(Value::Object(r.obj));
        }
    }

    /// Pops the innermost frame, a generator's, back into its record.
    fn suspend_one(&mut self, through: bool, line: u32) -> Result<GenRun, Refusal> {
        let fi = self.frames.len() - 1;
        let f = self.frames[fi];
        let r = f.generating.expect("a generator's frame");
        let o = r.obj;
        let m = f.marks;
        if self.lists.len() > m.lists as usize
            || self.cloning.len() > m.cloning as usize
            || self.debugged.len() > m.debugged as usize
            || self.jsoned.len() > m.jsoned as usize
            || self.texting.len() > m.texting as usize
            || self.drives.iter().any(|d| d.base > fi)
            || self.returned.is_some()
        {
            return Err(Refusal::at(STOPS_INSIDE, line));
        }
        let home = self.blocks.generator_home(o);
        let newing = self.news_above(f.base);
        let stack: Vec<Value> = self
            .stack
            .split_off(f.base)
            .into_iter()
            .map(|v| self.blocks.settle(v, home))
            .collect();
        let mut pending = self.pending.split_off(m.pending as usize);
        for p in &mut pending {
            p.at = p.at.saturating_sub(f.base);
            for &(_, c) in &p.cells {
                self.blocks.keep_cell(c, home);
            }
        }
        let walks = self.walks.split_off(f.walks);
        for w in &walks {
            if let Some(c) = w.cell {
                self.blocks.keep_cell(c, home);
            }
            match w.on {
                On::Array(a) if w.cell.is_none() && !self.blocks.lies_in(Value::Array(a), home) => {
                    return Err(Refusal::at(
                        "a generator stopped inside a foreach over an array of a call that may end first",
                        line,
                    ));
                }
                On::Object(o2, _) | On::Iter(o2) if w.cell.is_none() => {
                    self.blocks.settle(Value::Object(o2), home);
                }
                _ => {}
            }
            if let Some(a) = w.aggregate {
                self.blocks.settle(a, home);
            }
            if let Some(k) = w.keeper {
                self.blocks.settle(Value::Object(k), home);
            }
        }
        let mut fasts = self.take_fasts(fi);
        for x in &mut fasts {
            let blocks = &mut self.blocks;
            x.settle_value(|v| blocks.settle(v, home));
        }
        let extra = match self.extra_args.last() {
            Some(&(n, _)) if n == fi + 1 => Some(self.extra_args.pop().expect("its arguments").1),
            _ => None,
        };
        // What the frame holds, in the order a free lets go of it: a `yield from`'s walk first,
        // then (after the variables) the arguments of the calls under way, what the loops walk,
        // the outermost first, the other operands, and what the `finally`s running keep.
        let walk_slots = |w: &Walk| -> Vec<Slot> {
            let mut out: Vec<Slot> = match (w.cell, w.on) {
                (Some(c), _) => vec![Slot::Ref(c)],
                (None, On::Array(a)) => vec![Slot::Val(Value::Array(a))],
                (None, On::Object(o, _) | On::Iter(o)) => vec![Slot::Val(Value::Object(o))],
                (None, On::Nothing) => Vec::new(),
            };
            out.extend(w.aggregate.map(Slot::Val));
            out.extend(w.keeper.map(|k| Slot::Val(Value::Object(k))));
            out
        };
        let mut held: Vec<Slot> = Vec::new();
        let (lead_walk, other_walks) = match (through, walks.split_last()) {
            (true, Some((last, rest))) => (Some(last), rest),
            _ => (None, &walks[..]),
        };
        if let Some(w) = lead_walk {
            held.extend(walk_slots(w));
        }
        let mut lead = held.len() as u32;
        let args_from = pending
            .iter()
            .map(|p| p.at)
            .min()
            .unwrap_or(stack.len())
            .min(stack.len());
        held.extend(stack[args_from..].iter().map(|&v| Slot::Val(v)));
        for p in &pending {
            held.extend(p.cells.iter().map(|&(_, c)| Slot::Ref(c)));
        }
        // Through OPcache, PHP's server lets go of the arguments of the calls under way before
        // the variables.
        if self.cached(f.page) {
            lead = held.len() as u32;
        }
        for w in other_walks {
            held.extend(walk_slots(w));
        }
        held.extend(stack[..args_from].iter().map(|&v| Slot::Val(v)));
        for x in &fasts {
            held.extend(x.held().into_iter().map(Slot::Val));
        }
        if let Some(e) = &extra {
            held.extend(e.iter().map(|&v| Slot::Val(v)));
        }
        let at = f.pc.saturating_sub(1) as u32;
        let closes = f
            .code
            .tries
            .iter()
            .any(|t| t.finally.is_some() && at >= t.start && at < t.end);
        self.blocks.keep_held(o, held, lead);
        self.blocks.generator_suspends(o);
        self.frames.pop();
        self.live_calls -= 1;
        let mut frame = f;
        frame.generating = None;
        let g = self.blocks.generator_mut(o).expect("a generator");
        g.closes = closes;
        g.newing = newing;
        g.saved = Some(Box::new(Saved {
            frame,
            stack,
            walks,
            pending,
            fasts,
            extra,
        }));
        Ok(r)
    }

    /// `yield`, its value on top of the stack and its key under it where `has_key`; or, where
    /// `through`, a step of `yield from` over an array or a Traversable, whose key counts for
    /// nothing.
    pub(super) fn yield_op(
        &mut self,
        has_key: bool,
        through: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let v = self.pop();
        let k = has_key.then(|| self.pop());
        let r = self
            .frames
            .last()
            .and_then(|f| f.generating)
            .expect("a generator's frame");
        if r.closing {
            self.blocks.release_temp(v);
            if let Some(k) = k {
                self.blocks.release_temp(k);
            }
            return Err(Refusal::throws(
                ERROR,
                "Cannot yield from finally in a force-closed generator",
                line,
            ));
        }
        self.yielding(r.obj, Slot::Val(v), k, through, line)
    }

    /// `yield` of `c`, a place's cell, by a generator that yields by reference, its key on top
    /// of the stack where `has_key`.
    pub(super) fn yield_cell(
        &mut self,
        c: CellRef,
        has_key: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let k = has_key.then(|| self.pop());
        let r = self
            .frames
            .last()
            .and_then(|f| f.generating)
            .expect("a generator's frame");
        if r.closing {
            self.blocks.release_cell_temp(c);
            if let Some(k) = k {
                self.blocks.release_temp(k);
            }
            return Err(Refusal::throws(
                ERROR,
                "Cannot yield from finally in a force-closed generator",
                line,
            ));
        }
        self.yielding(r.obj, Slot::Ref(c), k, false, line)
    }

    /// Generator `o` yields `v` under `k`, or under the next key where none is given, and stops.
    fn yielding(
        &mut self,
        o: ObjRef,
        v: Slot,
        k: Option<Value>,
        through: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let g = self.blocks.generator_mut(o).expect("a generator");
        let key = match k {
            Some(k) => {
                if !through
                    && let Value::Int(i) = k
                    && i >= g.next_key
                {
                    g.next_key = i.saturating_add(1);
                }
                k
            }
            None => {
                let n = g.next_key;
                g.next_key = n.saturating_add(1);
                Value::Int(n)
            }
        };
        self.blocks.set_generator_slot(o, VALUE, Some(v));
        self.blocks.set_generator_slot(o, KEY, Some(Slot::Val(key)));
        self.suspend(through, line)
    }

    /// `yield from` of the value on top of the stack, at the instruction before `end`: a
    /// generator is delegated to, the instruction at `end` given its return value; an array or a
    /// Traversable is walked by the instructions after.
    pub(super) fn yield_from(&mut self, end: u32, line: u32) -> Result<(), Refusal> {
        let v = self.pop();
        let r = self
            .frames
            .last()
            .and_then(|f| f.generating)
            .expect("a generator's frame");
        if r.closing {
            self.blocks.release_temp(v);
            return Err(Refusal::throws(
                ERROR,
                "Cannot use \"yield from\" in a force-closed generator",
                line,
            ));
        }
        if let Value::Object(i) = v
            && self.blocks.is_native(i)
        {
            self.blocks.release_temp(v);
            return Err(Refusal::at(super::lazy::DELEGATED, line));
        }
        if let Value::Object(i) = v
            && self.blocks.generator(i).is_some()
        {
            let state = self.blocks.generator(i).expect("a generator").state;
            if i == r.obj || state == State::Running {
                self.blocks.release_temp(v);
                return Err(Refusal::throws(
                    ERROR,
                    "Impossible to yield from the Generator being currently run",
                    line,
                ));
            }
            if state == State::Finished {
                self.blocks.release_temp(v);
                return Err(Refusal::throws(
                    ERROR,
                    "Generator passed to yield from was aborted without proper return and is unable to continue",
                    line,
                ));
            }
            self.frame().pc = end as usize;
            self.blocks
                .set_generator_slot(r.obj, DELEGATE, Some(Slot::Val(v)));
            return match state {
                // One not begun runs to its first `yield`, the generators delegating to it then
                // stopping with it.
                State::Unstarted => self.push_frame(i, Want::Delegated, None, false),
                // One stopped already gives what it yielded last at once.
                _ => self.suspend(false, line),
            };
        }
        match v {
            Value::Array(a) => {
                self.walks.push(Walk {
                    on: On::Array(a),
                    pos: 0,
                    cell: None,
                    keeper: None,
                    aggregate: None,
                });
                Ok(())
            }
            Value::Object(_) if self.own_object(v, b"traversable").is_some() => {
                if !self.own_walk(v, line)? {
                    return Err(Refusal::at(
                        "yield from a Traversable whp cannot walk",
                        line,
                    ));
                }
                Ok(())
            }
            _ => {
                self.blocks.release_temp(v);
                Err(Refusal::throws(
                    ERROR,
                    "Can use \"yield from\" only with arrays and Traversables",
                    line,
                ))
            }
        }
    }

    /// The innermost frame, a generator's, has gone: returned (`rv`), thrown out of or unwound
    /// (`thrown`). The generator ends, and the frame under it is given what it wants.
    pub(super) fn generator_left(
        &mut self,
        f: &Frame,
        rv: Option<Value>,
        thrown: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let r = f.generating.expect("a generator's frame");
        let o = r.obj;
        let rv = match r.closing {
            true => {
                if let Some(v) = rv {
                    self.blocks.release_temp(v);
                }
                None
            }
            false => rv,
        };
        self.calls += 1;
        self.blocks.generator_finishes(o, rv, self.calls);
        match r.want {
            Want::Close => {
                self.release_run(&r);
                let (d, owed) = self.dying.pop().expect("a running destructor");
                self.blocks.after_destructor(d, owed);
            }
            Want::Delegated => {
                // The generator delegating to it goes on, given its return value where it
                // returned; a throw goes on into it.
                let outer = self
                    .frames
                    .last()
                    .and_then(|x| x.generating)
                    .expect("a generator delegating")
                    .obj;
                self.delegate_over(outer, o);
                if !thrown {
                    let rv = self
                        .blocks
                        .generator_slot(o, RETURN)
                        .map_or(Value::Null, |s| self.blocks.deref(s));
                    self.push_read(rv);
                }
                self.release_run(&r);
            }
            _ if thrown => {
                match r.want {
                    Want::SendLater(v) => self.blocks.release_temp(v),
                    Want::ThrowLater(t) => self.blocks.release(Value::Object(t)),
                    _ => {}
                }
                self.release_run(&r);
            }
            _ => {
                self.answer(r, line)?;
                self.release_run(&r);
            }
        }
        Ok(())
    }

    /// A close goes on from the instruction at `at` of the innermost frame, a generator's:
    /// the `finally` of the innermost try statement around it among the first `below` runs, what
    /// the frame holds above the statement let go first; with none left, the generator returns.
    pub(super) fn close_from(&mut self, at: u32, below: usize, line: u32) -> Result<(), Refusal> {
        let fi = self.frames.len() - 1;
        let f = self.frames[fi];
        for (ri, t) in f.code.tries.iter().enumerate().take(below).rev() {
            if !t.holds(at) {
                continue;
            }
            if let Some((start, _)) = t.finally {
                if at < t.end {
                    // A `finally` running around it, PHP's throw pending in it, PHP goes on
                    // with once the close's `finally` has run.
                    let inside_finally = f
                        .code
                        .tries
                        .iter()
                        .take(below)
                        .any(|u| u.holds(at) && u.finally.is_some_and(|(s, _)| at >= s));
                    if inside_finally {
                        return Err(Refusal::at(
                            "a generator closed while stopped in a try statement inside a finally",
                            line,
                        ));
                    }
                    self.cut_frame(&f, t.stack as usize, t.walks as usize);
                    self.close_fast(fi, ri as u32, t.start);
                    self.frame().pc = start as usize;
                    return Ok(());
                }
                if at >= start {
                    self.close_discard(fi, ri as u32, line)?;
                }
            }
        }
        self.stack.push(Value::Null);
        self.ret(None, line).map(|_| ())
    }

    /// Runs the close of generator `o`, whose last holder went, or which the request's end
    /// closes, as a destructor: the queue keeps its holder of `o`, and `owed`, until it has
    /// ended. One stopped where no `finally` runs is let go of at once.
    pub(super) fn close_generator(
        &mut self,
        o: ObjRef,
        owed: crate::block::Owed,
        line: u32,
    ) -> Result<(), Refusal> {
        if !self
            .blocks
            .generator(o)
            .is_some_and(|g| g.closes && g.state == State::Suspended)
        {
            self.blocks.generator_dispose(o);
            self.blocks.after_destructor(o, owed);
            return Ok(());
        }
        self.dying.push((o, owed));
        self.resume(o, Input::Close, Want::Close, None, line)
    }

    /// A call of `Generator`'s method `m` on the object under its arguments, from `at`.
    pub(super) fn generator_call(
        &mut self,
        m: GenMethod,
        at: usize,
        line: u32,
    ) -> Result<(), Refusal> {
        let args: Vec<Value> = self.stack.split_off(at);
        let base = self.pop();
        let Value::Object(o) = base else {
            unreachable!("a generator to call a method of")
        };
        let takes = matches!(m, GenMethod::Send | GenMethod::Throw) as usize;
        if args.len() != takes {
            let args_n = args.len();
            for a in args {
                self.blocks.release_temp(a);
            }
            self.blocks.release_temp(base);
            return Err(Refusal::at(
                format!(
                    "Generator::{}() given {} arguments, an error PHP throws",
                    String::from_utf8_lossy(m.shown()),
                    args_n
                ),
                line,
            ));
        }
        let arg = args.first().copied();
        let via = Some((m.shown(), arg));
        let state = self.blocks.generator(o).expect("a generator").state;
        // One delegating to a generator that ended without returning is thrown at first, as one
        // not begun is begun first.
        let closed = state == State::Suspended && self.aborted_below(o);
        let inside = |m: GenMethod| -> throwing::Inside<'static> {
            (Some((b"Generator", b"->")), m.shown(), &[])
        };
        let done = match m {
            GenMethod::Current | GenMethod::Key | GenMethod::Valid => {
                let want = match m {
                    GenMethod::Current => Want::Current,
                    GenMethod::Key => Want::Key,
                    _ => Want::Valid,
                };
                match state {
                    State::Unstarted => self.resume(o, Input::Start, want, via, line),
                    _ if closed => self.resume(o, Input::Closed, want, via, line),
                    _ => self.answer(
                        GenRun {
                            obj: o,
                            want,
                            closing: false,
                            via,
                            collected: false,
                        },
                        line,
                    ),
                }
            }
            GenMethod::Next => match state {
                State::Unstarted => self.resume(o, Input::Start, Want::NextLater, via, line),
                _ if closed => self.resume(o, Input::Closed, Want::NextLater, via, line),
                State::Finished => {
                    self.stack.push(Value::Null);
                    Ok(())
                }
                _ => self.resume(o, Input::Next, Want::Null, via, line),
            },
            GenMethod::Send => {
                let v = arg.expect("a value sent");
                match state {
                    State::Unstarted => self.resume(o, Input::Start, Want::SendLater(v), via, line),
                    _ if closed => self.resume(o, Input::Closed, Want::SendLater(v), via, line),
                    _ => self.resume(o, Input::Send(v), Want::Current, via, line),
                }
            }
            GenMethod::Throw => {
                let t = match arg {
                    Some(Value::Object(t))
                        if crate::throwables::is_throwable(self.blocks.class_of(t)) =>
                    {
                        t
                    }
                    _ => {
                        for a in args {
                            self.blocks.release_temp(a);
                        }
                        self.blocks.release_temp(base);
                        return Err(Refusal::at(
                            "Generator::throw() given something not Throwable, an error PHP throws",
                            line,
                        ));
                    }
                };
                match state {
                    State::Unstarted => {
                        self.resume(o, Input::Start, Want::ThrowLater(t), via, line)
                    }
                    _ if closed => self.resume(o, Input::Closed, Want::ThrowLater(t), via, line),
                    _ => self.resume(o, Input::Throw(t), Want::Current, via, line),
                }
            }
            GenMethod::Rewind => {
                let past = self.blocks.generator(o).expect("a generator").past_first;
                match state {
                    State::Unstarted => self.resume(o, Input::Start, Want::Null, via, line),
                    _ if past => {
                        let r = Refusal::throws(
                            b"Exception",
                            "Cannot rewind a generator that was already run",
                            line,
                        );
                        self.throw_named(r, Some(inside(m)), line)
                    }
                    _ => {
                        self.stack.push(Value::Null);
                        Ok(())
                    }
                }
            }
            GenMethod::GetReturn => match state {
                // One not begun runs to its first `yield` or its end first.
                State::Unstarted => self.resume(o, Input::Start, Want::ReturnLater, via, line),
                State::Running => Err(Refusal::at("getReturn() of a generator that runs", line)),
                _ => self.give_return(o, line),
            },
        };
        // What was sent or thrown in is the generator's now; the stack's hold on the object
        // goes.
        if !matches!(m, GenMethod::Send | GenMethod::Throw) {
            for a in args {
                self.blocks.release_temp(a);
            }
        }
        self.blocks.release_temp(base);
        done
    }

    /// `getReturn()` of generator `o`, begun: the value it returned, or, where it has not
    /// returned, PHP's exception.
    fn give_return(&mut self, o: ObjRef, line: u32) -> Result<(), Refusal> {
        let g = self.blocks.generator(o).expect("a generator");
        if g.state == State::Finished && g.returned {
            let v = self
                .blocks
                .generator_slot(o, RETURN)
                .map_or(Value::Null, |s| self.blocks.deref(s));
            self.push_read(v);
            return Ok(());
        }
        let r = Refusal::throws(
            b"Exception",
            "Cannot get return value of a generator that hasn't returned",
            line,
        );
        let inside: throwing::Inside<'static> = (
            Some((b"Generator", b"->")),
            GenMethod::GetReturn.shown(),
            &[],
        );
        self.throw_named(r, Some(inside), line)
    }

    /// A call the machine makes for an instruction of the method `key` of generator `o`, as of
    /// an `Iterator`'s: its value pushed where `keep`. A walk over one that has ended, or has
    /// gone on past its first `yield`, is what PHP throws for.
    pub(super) fn generator_own(
        &mut self,
        o: ObjRef,
        key: &[u8],
        keep: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let g = self.blocks.generator(o).expect("a generator");
        let (state, past) = (g.state, g.past_first);
        let closed = state == State::Suspended && self.aborted_below(o);
        let quiet = if keep { Want::Null } else { Want::Nothing };
        let run = |want| GenRun {
            obj: o,
            want,
            closing: false,
            via: None,
            collected: false,
        };
        match key {
            b"rewind" => match state {
                State::Finished => Err(Refusal::throws(
                    b"Exception",
                    "Cannot traverse an already closed generator",
                    line,
                )),
                _ if past => Err(Refusal::throws(
                    b"Exception",
                    "Cannot rewind a generator that was already run",
                    line,
                )),
                State::Unstarted => self.resume(o, Input::Start, quiet, None, line),
                _ => self.answer(run(quiet), line),
            },
            b"valid" | b"current" | b"key" => {
                let want = match (keep, key) {
                    (false, _) => Want::Nothing,
                    (true, b"valid") => Want::Valid,
                    (true, b"current") => Want::Current,
                    _ => Want::Key,
                };
                match state {
                    State::Unstarted => self.resume(o, Input::Start, want, None, line),
                    _ if closed => self.resume(o, Input::Closed, want, None, line),
                    _ => self.answer(run(want), line),
                }
            }
            b"next" => match state {
                State::Unstarted => self.resume(o, Input::Start, Want::NextLater, None, line),
                _ if closed && keep => self.resume(o, Input::Closed, Want::NextLater, None, line),
                _ if closed => self.resume(o, Input::Closed, Want::NextQuietLater, None, line),
                State::Finished => self.answer(run(quiet), line),
                _ => self.resume(o, Input::Next, quiet, None, line),
            },
            _ => Err(Refusal::at(
                "a generator's method whp does not call for an instruction",
                line,
            )),
        }
    }

    /// `foreach` by reference over generator `o`: PHP throws for one that does not yield by
    /// reference.
    pub(super) fn generator_by_ref(&self, o: ObjRef, line: u32) -> Result<(), Refusal> {
        let g = self.blocks.generator(o).expect("a generator");
        if !g.code.is_some_and(|(_, func)| func.yields_ref) {
            return Err(Refusal::throws(
                b"Exception",
                "You can only iterate a generator by-reference if it declared that it yields by-reference",
                line,
            ));
        }
        Ok(())
    }

    /// `Generator`'s method of lowercased `key` on the object on top of the stack, where it is a
    /// generator.
    pub(super) fn generator_method(&self, key: &[u8]) -> Option<Callee> {
        let Value::Object(o) = self.top() else {
            return None;
        };
        self.blocks.generator(o)?;
        GenMethod::of(key).map(Callee::GeneratorOwn)
    }

    /// The machine's holds a generator's frames keep, for the audit: the generator, the argument
    /// of the method that resumed it, and what it is to be given once it begins.
    #[cfg(feature = "count")]
    pub(super) fn generator_roots(&self) -> Vec<Value> {
        let mut out = Vec::new();
        for f in &self.frames {
            let Some(r) = f.generating else { continue };
            if !matches!(r.want, Want::Close) {
                out.push(Value::Object(r.obj));
            }
            if let Some((_, Some(v))) = r.via {
                out.push(v);
            }
            match r.want {
                Want::SendLater(v) => out.push(v),
                Want::ThrowLater(t) => out.push(Value::Object(t)),
                _ => {}
            }
        }
        out.extend(self.native_roots());
        out
    }

    /// Whether a throwable made now would be made inside a generator a spread walks, whose
    /// trace whp does not give.
    pub(super) fn inside_collected(&self) -> bool {
        self.frames
            .iter()
            .any(|f| f.generating.is_some_and(|g| g.collected))
            && self
                .drives
                .iter()
                .any(|d| d.spreading() && d.base < self.frames.len())
    }

    /// What `var_dump` and `print_r` show of generator `o`: the function it runs.
    pub(super) fn generator_shown(&mut self, o: ObjRef, line: u32) -> Result<ArrayRef, Refusal> {
        let g = self.blocks.generator(o).expect("a generator");
        let Some((_, func)) = g.code else {
            return Err(Refusal::at(super::lazy::PRINTED, line));
        };
        let name: Vec<u8> = match &func.class {
            Some(c) if func.closure.is_none() => [&c[..], b"::", &func.name[..]].concat(),
            _ => func.name.to_vec(),
        };
        let d = self.blocks.current_block();
        let a = self.blocks.new_array(d);
        let v = Value::Str(self.blocks.adopt(d, name));
        self.blocks
            .set(a, Key::Str(Str::Page(b"function")), v, line)?;
        Ok(a)
    }
}
