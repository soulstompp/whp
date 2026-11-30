// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The calls the machine makes of the methods of PHP's interfaces for an instruction, at PHP's
//! moments and in its order: `offsetGet`, `offsetSet`, `offsetExists` and `offsetUnset` for `[]`
//! on an `ArrayAccess` object; `rewind`, `valid`, `current`, `key` and `next` for `foreach`
//! over an `Iterator`, after `getIterator` for an `IteratorAggregate`; `count` for `count()`;
//! `__toString` where an object is written as text.
//!
//! Each call is a frame like any other. An instruction that needs more than one, or needs to do
//! something with what one returns, leaves a [`Drive`]: once the call has returned, the drive
//! takes its value from the stack and makes the next call, or ends the instruction. What an
//! instruction keeps between its calls stays on the operand stack, under the call's frame.

use super::*;
use crate::compile::Returns;

/// What a call the machine makes for an instruction does with its value: none is such a call;
/// one is kept on the stack, or let go.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Inner {
    No,
    Keep,
    Drop,
}

/// An instruction waiting on a call the machine made for it: the number of frames there were when
/// it began, its call's frame above them, and what comes next.
pub(super) struct Drive {
    pub(super) base: usize,
    pub(super) line: u32,
    then: Then,
}

impl Drive {
    /// Whether the call it waits on is a `__debugInfo` a printer called, out of which PHP lets no
    /// throw go on.
    pub(super) fn debugging(&self) -> bool {
        matches!(self.then, Then::Debug)
    }

    /// Whether the call it waits on is the `__toString` of a throwable no frame caught.
    pub(super) fn uncaught(&self) -> bool {
        matches!(self.then, Then::Uncaught)
    }

    /// Whether the call it waits on is the constructor of an object a plugin's answer made.
    pub(super) fn made(&self) -> bool {
        matches!(self.then, Then::Made)
    }

    /// Whether the call it waits on is a call of a callable a plugin's answer holds.
    pub(super) fn applied(&self) -> bool {
        matches!(self.then, Then::Applied { .. })
    }

    /// Whether the call it waits on is the `generate()` of a page's engine a base's draw made.
    pub(super) fn generated(&self) -> bool {
        matches!(self.then, Then::Generated)
    }

    /// Whether the call it waits on is one `iterator_to_array()`, `iterator_count()` or a
    /// spread makes of an iterator.
    pub(super) fn collecting(&self) -> bool {
        matches!(self.then, Then::Collect(..))
    }

    /// Whether the call it waits on is the error handler's.
    pub(super) fn handled(&self) -> bool {
        matches!(self.then, Then::Handled)
    }

    /// Whether the call it waits on is one a spread makes of an iterator.
    pub(super) fn spreading(&self) -> bool {
        matches!(self.then, Then::Collect(Collecting::Pairs, _))
    }

    /// Whether the call it waits on is one a built-in that calls a callable back makes.
    pub(super) fn backing(&self) -> bool {
        matches!(self.then, Then::Back)
    }

    /// Whether the call it waits on is an exception handler's, taking a throwable no frame
    /// caught.
    pub(super) fn excepted(&self) -> bool {
        matches!(self.then, Then::Excepted)
    }

    /// The generator of a `Whp\` function whose step the call it waits on is part of, where it
    /// is one.
    pub(super) fn native(&self) -> Option<ObjRef> {
        match self.then {
            Then::Native(o) => Some(o),
            _ => None,
        }
    }

    /// Whether the call it waits on is a shutdown function's.
    pub(super) fn shutting(&self) -> bool {
        matches!(self.then, Then::Shutdown)
    }

    /// The built-in whose call of an iterator's method or of a callable it waits on, as a trace
    /// shows it after that call: its name, and where its arguments lie on the stack with how many
    /// there are, and the value of the one after the first where it shows one the stack does not
    /// hold. None where the call it waits on shows no such built-in.
    pub(super) fn shown_call(&self) -> Option<(&'static [u8], usize, usize, Option<Value>)> {
        match self.then {
            Then::Collect(Collecting::Array { given, at, keys }, _) => Some((
                b"iterator_to_array",
                at as usize,
                1,
                given.then_some(Value::Bool(keys)),
            )),
            Then::Collect(Collecting::Count { at }, _) => {
                Some((b"iterator_count", at as usize, 1, None))
            }
            _ => None,
        }
    }
}

/// Where a `foreach` over an `Iterator` puts what each step finds: its variables, by name, or
/// pushed for the places a list or an element takes.
#[derive(Clone, Copy)]
pub(super) enum Puts {
    Vars { key: Option<u32>, value: u32 },
    Push { key: bool },
}

/// A step of a `foreach` over an `Iterator`: where it puts what it finds, and the jump past the
/// loop.
#[derive(Clone, Copy)]
struct Walking {
    into: Puts,
    end: u32,
}

impl Walking {
    fn wants_key(self) -> bool {
        matches!(
            self.into,
            Puts::Vars { key: Some(_), .. } | Puts::Push { key: true }
        )
    }
}

/// What `iterator_to_array()` or `iterator_count()` makes: an array, with the iterator's keys
/// where `keys`, or a count. A spread of an iterator keeps the list of the values it passes,
/// where each goes found as the walk gives it.
/// Where `iterator_to_array()` or `iterator_count()` was given its argument, at `at` on the
/// stack, and whether `iterator_to_array()` was given whether to keep the keys.
#[derive(Clone, Copy)]
pub(super) enum Collecting {
    Array { keys: bool, given: bool, at: u32 },
    Count { at: u32 },
    Pairs,
}

/// What a drive does with the value its call returned.
#[derive(Clone, Copy)]
enum Then {
    /// `offsetExists`'s answer on top, the object and the key under it: where `get`, as `??`,
    /// `empty` and a step of `isset` ask, `offsetGet` is called where it is true, and null pushed
    /// otherwise; else, as the last element `isset` asks after, true or null. Where `hook`, the
    /// answer is `__isset`'s for a property, and `__get` is called.
    Exists {
        get: bool,
        hook: bool,
    },
    /// `offsetExists`'s answer for `??=`, the object and the key under it, the place's `keys`
    /// under those: `offsetGet` called where it is true; or, where `hook`, `__isset`'s and
    /// `__get`.
    CoalesceExists {
        end: u32,
        keys: u32,
        hook: bool,
    },
    /// `offsetGet`'s answer for `??=`, the place's `keys` under it: where it is not null, the
    /// assignment is jumped past with it.
    CoalesceGot {
        end: u32,
        keys: u32,
    },
    /// `offsetGet`'s answer for a compound assignment, the value assigned under it, the object
    /// and the key under that: the result set back by `offsetSet`, and kept where `keep`; or,
    /// where `hook`, `__get`'s and `__set`.
    Compound {
        op: BinOp,
        keep: bool,
        hook: bool,
    },
    /// `__get`'s answer for a `++` or `--`, the object and the property's name under it.
    Step {
        pre: bool,
        inc: bool,
    },
    /// `__get`'s answer for the typed property at place `at` of `class`, which `unset` reached:
    /// the property's type takes it, or PHP throws.
    Got {
        class: &'static Class,
        at: u32,
    },
    /// A `__clone` has returned, the copy on the stack, under the properties `clone()` sets where
    /// `with`.
    Cloned {
        with: bool,
    },
    /// A `__set` that `clone()` called has returned: the properties it sets from place `pos` of
    /// the array on top of the stack, the copy under it.
    CloneWith {
        pos: usize,
    },
    /// `__debugInfo`'s answer, for the next argument of a `var_dump` or `print_r`: the
    /// instruction then runs again.
    Debug,
    /// `count()`'s answer, made an int.
    Count,
    /// `getIterator`'s answer, for a `foreach`.
    Aggregate,
    /// A `foreach`'s `next()` has returned: `valid()` is next.
    Next(Walking),
    Valid(Walking),
    Current(Walking),
    /// `key()`'s answer on top, `current()`'s under it.
    Key(Walking),
    /// A step of `iterator_to_array()` or `iterator_count()`, the iterator on the stack under
    /// what it answered, what is being made under it, and the argument under that.
    Collect(Collecting, Stage),
    /// `__toString`'s answer, which takes the place of its object at `at` on the stack: the
    /// instruction then runs again.
    Text {
        at: usize,
    },
    /// `__toString`'s answer, which takes the place of its object under `key` in the array at
    /// `at` on the stack: the instruction then runs again.
    TextElem {
        at: usize,
        key: Key,
    },
    /// The `__toString` answer of the throwable under it, which no frame caught: PHP prints it.
    Uncaught,
    /// The constructor of an object a plugin's answer made has returned: its late properties
    /// are given their values, and the next one's constructor runs.
    Made,
    /// `jsonSerialize()`'s answer, for the `json_encode` about to run: the instruction then runs
    /// again.
    Json,
    /// A call of a callable a plugin's answer holds has returned: its value takes its place in
    /// the answer's array at the key, and the next call is made.
    Applied {
        array: ArrayRef,
        key: Key,
    },
    /// The `generate()` of a page's engine a base's draw made has returned: the base's call runs
    /// again with what it gave.
    Generated,
    /// The error handler's answer for the message it was called with.
    Handled,
    /// A call of a callable one of PHP's built-ins made has returned, its value on top: the
    /// innermost built-in calling back takes it and goes on.
    Back,
    /// A function `register_shutdown_function()` registered has returned.
    Shutdown,
    /// The exception handler has returned from the throwable no frame caught.
    Excepted,
    /// A call a `Whp\` function's generator made has returned, or its step is due: its step
    /// goes on.
    Native(ObjRef),
}

/// Where `iterator_to_array()` and `iterator_count()` stand: `getIterator`, `rewind` or `next`,
/// `valid`, `current` or `key` has returned.
#[derive(Clone, Copy)]
pub(super) enum Stage {
    Aggregated,
    Moved,
    Valid,
    Current,
    Key,
}

/// What an element of an element of an `ArrayAccess` object meets, which PHP reaches by calling
/// `offsetGet` first.
pub(super) const THROUGH: &str = "an element reached through an element of an ArrayAccess object";
/// What an element of an `ArrayAccess` object meets where whp does not call its methods: taken
/// by reference, or stepped by `++` or `--`, as PHP notices.
const OWN_ELEMENT: &str = "an element of an ArrayAccess object where whp does not call its methods";
/// What `foreach` by reference over a `Traversable` object that is not an `Iterator` meets.
const ITERATOR_BY_REF: &str = "foreach by reference over an IteratorAggregate";
/// What a `getIterator` that gives back no `Traversable` meets.
const NOT_TRAVERSABLE: &str =
    "a getIterator() that returns something not Traversable, an exception PHP throws";

impl<S: Store + ?Sized> Machine<'_, S> {
    /// `v`, where it is an object whose class implements the interface of PHP's lowercased
    /// `key` names.
    pub(super) fn own_object(&self, v: Value, key: &[u8]) -> Option<ObjRef> {
        let Value::Object(o) = v else {
            return None;
        };
        self.blocks
            .class_of(o)
            .kin
            .interfaces
            .iter()
            .any(|(k, _)| **k == *key)
            .then_some(o)
    }

    /// Pushes `v`, with one more holder.
    pub(super) fn dup(&mut self, v: Value) {
        self.blocks.share(v);
        self.stack.push(v);
    }

    /// Leaves what follows `__isset` for a property: `__get` where `get`.
    pub(super) fn after_exists(&mut self, get: bool, line: u32) {
        self.after(Then::Exists { get, hook: true }, line);
    }

    /// Leaves what follows `__get` for a compound assignment, or `offsetGet` where not `hook`.
    pub(super) fn after_compound(&mut self, op: BinOp, keep: bool, hook: bool, line: u32) {
        self.after(Then::Compound { op, keep, hook }, line);
    }

    /// Whether a call the machine made for `clone()` given properties runs: the copy's
    /// `__clone`, or a `__set` it calls. PHP's trace shows `clone()` under it.
    pub(super) fn inside_clone_with(&self) -> bool {
        self.drives
            .iter()
            .any(|d| matches!(d.then, Then::CloneWith { .. } | Then::Cloned { with: true }))
    }

    /// Leaves what follows `__get` for the typed property at place `at` of `class`.
    pub(super) fn after_got(&mut self, class: &'static Class, at: u32, line: u32) {
        self.after(Then::Got { class, at }, line);
    }

    /// Leaves what follows `__get` for a `++` or `--`.
    pub(super) fn after_step(&mut self, pre: bool, inc: bool, line: u32) {
        self.after(Then::Step { pre, inc }, line);
    }

    /// Leaves what follows `__isset` for `??=`, or `offsetExists` where not `hook`.
    pub(super) fn after_coalesce(&mut self, end: u32, keys: u32, hook: bool, line: u32) {
        self.after(Then::CoalesceExists { end, keys, hook }, line);
    }

    /// Leaves what follows `__get` for `??=`.
    pub(super) fn after_coalesce_got(&mut self, end: u32, keys: u32, line: u32) {
        self.after(Then::CoalesceGot { end, keys }, line);
    }

    /// Leaves what follows a `__clone`, or a `__set` that `clone()` called from place `pos` of
    /// its properties where `pos` is given.
    pub(super) fn after_clone(&mut self, with: bool, pos: Option<usize>, line: u32) {
        let then = match pos {
            Some(pos) => Then::CloneWith { pos },
            None => Then::Cloned { with },
        };
        self.after(then, line);
    }

    /// Leaves what follows the `__toString` of a throwable no frame caught.
    pub(super) fn after_uncaught(&mut self, line: u32) {
        self.after(Then::Uncaught, line);
    }

    /// Leaves what follows a `__debugInfo` for a printer's argument.
    pub(super) fn after_debug(&mut self, line: u32) {
        self.after(Then::Debug, line);
    }

    /// Leaves what follows the constructor of an object a plugin's answer made.
    pub(super) fn after_made(&mut self, line: u32) {
        self.after(Then::Made, line);
    }

    /// Leaves what follows a `jsonSerialize()` for the `json_encode` about to run.
    pub(super) fn after_json(&mut self, line: u32) {
        self.after(Then::Json, line);
    }

    /// What the machine does once the call of a callable a plugin's answer holds has returned:
    /// its value set in `array` at `key`.
    pub(super) fn after_applied(&mut self, array: ArrayRef, key: Key, line: u32) {
        self.after(Then::Applied { array, key }, line);
    }

    /// What the machine does once the `generate()` of a page's engine a base's draw made has
    /// returned: the base's call run again.
    pub(super) fn after_generated(&mut self, line: u32) {
        self.after(Then::Generated, line);
    }

    /// Leaves what follows the error handler's call.
    pub(super) fn after_handled(&mut self, line: u32) {
        self.after(Then::Handled, line);
    }

    /// Leaves what follows a call a built-in calling back makes: the built-in goes on.
    pub(super) fn after_back(&mut self, line: u32) {
        self.after(Then::Back, line);
    }

    /// Leaves what follows a shutdown function's call.
    pub(super) fn after_shutdown(&mut self, line: u32) {
        self.after(Then::Shutdown, line);
    }

    /// Leaves what follows the exception handler's call.
    pub(super) fn after_excepted(&mut self, line: u32) {
        self.after(Then::Excepted, line);
    }

    /// What a built-in a call the machine made printed goes out, after what it raised.
    fn put_printed(&mut self, sink: &mut dyn Write, line: u32) -> Result<(), Refusal> {
        if self.printed.is_empty() {
            return Ok(());
        }
        self.put_raised(sink, line)?;
        self.out_bytes += self.printed.len() as u64;
        sink.write_all(&self.printed)
            .map_err(|e| Refusal::at(format!("writing the page out: {e}"), line))?;
        self.wrote();
        self.printed.clear();
        Ok(())
    }

    /// Leaves the next turn of the step of generator `o`, a `Whp\` function's, for once the
    /// call made next has returned, or for the machine's next turn where none is made.
    pub(super) fn after_native(&mut self, o: ObjRef, line: u32) {
        self.after(Then::Native(o), line);
    }

    /// Calls the method lowercased `key` names on the object under its `argc` arguments on the
    /// stack, as the machine calls a method of PHP's interfaces: the call's frame holds the
    /// object in its place, and its value is pushed where `keep`, else let go.
    pub(super) fn call_own(
        &mut self,
        key: &[u8],
        argc: usize,
        keep: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let at = self.stack.len() - argc;
        let Value::Object(o) = self.stack[at - 1] else {
            unreachable!("an object to call a method on")
        };
        // A generator's methods are its own, and resume it.
        if self.blocks.generator(o).is_some() {
            debug_assert_eq!(argc, 0, "an iterator's method takes nothing");
            let base = self.stack.remove(at - 1);
            let done = self.generator_own(o, key, keep, line);
            self.blocks.release_temp(base);
            return done;
        }
        let class = self.blocks.class_of(o);
        let m = class
            .method(key)
            .expect("a method of an interface its class implements");
        let (page, func) = self.func_at(class, m.at);
        // A walk's call of an `InternalIterator` a plugin's class made for it, or of the class's
        // `getIterator()`, PHP makes as no call a trace shows.
        let walking = self.walk_internal && key == b"getiterator";
        let unseen = match (walking, self.internal_walks.iter().find(|w| w.0 == o)) {
            (true, _) => Some(self.walk_collect),
            (false, Some(&(_, collect))) => Some(collect),
            _ => None,
        };
        self.enter(
            page,
            func,
            at,
            Vec::new(),
            false,
            (Some(o), Some(class)),
            None,
            line,
        )?;
        let frame = self.frame();
        frame.unseen = unseen;
        frame.inner = if keep { Inner::Keep } else { Inner::Drop };
        frame.base -= 1;
        let base = self.stack.remove(at - 1);
        self.blocks.release_temp(base);
        Ok(())
    }

    /// Leaves `then` to be done once the call made next has returned.
    fn after(&mut self, then: Then, line: u32) {
        self.drives.push(Drive {
            base: self.frames.len(),
            line,
            then,
        });
    }

    /// `container[key]` read, its operands popped, where the container is an `ArrayAccess`
    /// object: `offsetGet`, or, where `read` asks quietly, `offsetExists` first; for the last
    /// element `isset` asks after (`isset`), `offsetExists` alone. Gives back whether it was one.
    pub(super) fn own_dim(
        &mut self,
        container: Value,
        key: Value,
        read: Read,
        isset: bool,
        line: u32,
    ) -> Result<bool, Refusal> {
        if self.own_object(container, b"arrayaccess").is_none() {
            return Ok(false);
        }
        self.stack.push(container);
        self.stack.push(key);
        if read == Read::Loud {
            self.call_own(b"offsetget", 1, true, line)?;
            return Ok(true);
        }
        self.dup(container);
        self.dup(key);
        self.after(
            Then::Exists {
                get: !isset,
                hook: false,
            },
            line,
        );
        self.call_own(b"offsetexists", 1, true, line)?;
        Ok(true)
    }

    /// The element of a list read by value from the container on top of the stack, where that
    /// is an `ArrayAccess` object: `offsetGet`. Gives back whether it was one.
    pub(super) fn own_list_get(&mut self, key: Value, line: u32) -> Result<bool, Refusal> {
        let container = self.top();
        if self.own_object(container, b"arrayaccess").is_none() {
            return Ok(false);
        }
        self.dup(container);
        self.stack.push(key);
        self.call_own(b"offsetget", 1, true, line)?;
        Ok(true)
    }

    /// The `ArrayAccess` object the place `root[rest…]` writes an element of, and the key it
    /// writes, null for `[]`: where the place's last step is an element of such an object. One
    /// met before that, PHP reaches through `offsetGet`, which whp does not.
    /// The way there is first looked over without a word; only where it ends at such an object
    /// is it taken again with what PHP raises on it, each step's held key first.
    pub(super) fn own_container(
        &mut self,
        root: At,
        rest: &[Value],
        props: u32,
        append: bool,
        line: u32,
    ) -> Result<Option<(ObjRef, Value)>, Refusal> {
        let noted = self.blocks.noted_len();
        match self.own_container_walk(root, rest, props, append, false, line)? {
            None => {
                self.blocks.unnote(noted);
                Ok(None)
            }
            Some(_) => {
                self.blocks.unnote(noted);
                self.own_container_walk(root, rest, props, append, true, line)
            }
        }
    }

    fn own_container_walk(
        &mut self,
        root: At,
        rest: &[Value],
        props: u32,
        append: bool,
        aloud: bool,
        line: u32,
    ) -> Result<Option<(ObjRef, Value)>, Refusal> {
        if !self.array_access || (rest.is_empty() && !append) {
            return Ok(None);
        }
        if !append && prop_bit(props, rest.len() - 1) == 1 {
            return Ok(None);
        }
        let upto = if append { rest.len() } else { rest.len() - 1 };
        let Some(mut v) = self.value_at(root) else {
            return Ok(None);
        };
        for (n, &k) in rest[..upto].iter().enumerate() {
            if prop_bit(props, n) == 0 && self.own_object(v, b"arrayaccess").is_some() {
                return Err(Refusal::at(THROUGH, line));
            }
            if aloud {
                self.held_step_warned(n)?;
            }
            v = match (prop_bit(props, n), v) {
                (1, Value::Object(_)) => self.property(v, k, Read::Quiet, line)?,
                (0, Value::Array(_)) => self.element(v, k, Read::Quiet, line)?,
                _ => return Ok(None),
            };
        }
        let key = if append {
            Value::Null
        } else {
            rest[rest.len() - 1]
        };
        Ok(self.own_object(v, b"arrayaccess").map(|o| (o, key)))
    }

    /// `o[key] = v`: `offsetSet`, `v` kept on the stack as the assignment's value; the stack's
    /// holder of `v` is the assignment's.
    pub(super) fn own_set(
        &mut self,
        o: ObjRef,
        key: Value,
        v: Value,
        line: u32,
    ) -> Result<(), Refusal> {
        self.stack.push(v);
        self.dup(Value::Object(o));
        self.dup(key);
        self.dup(v);
        self.call_own(b"offsetset", 2, false, line)
    }

    /// `unset(o[key])`: `offsetUnset`.
    pub(super) fn own_unset(&mut self, o: ObjRef, key: Value, line: u32) -> Result<(), Refusal> {
        self.dup(Value::Object(o));
        self.dup(key);
        self.call_own(b"offsetunset", 1, false, line)
    }

    /// `o[key] op= v`: `offsetGet`, then `offsetSet` of the result, kept where `keep`; the
    /// stack's holder of `v` is the assignment's.
    pub(super) fn own_compound(
        &mut self,
        (o, key): (ObjRef, Value),
        v: Value,
        (op, keep): (BinOp, bool),
        line: u32,
    ) -> Result<(), Refusal> {
        self.dup(Value::Object(o));
        self.dup(key);
        self.stack.push(v);
        self.dup(Value::Object(o));
        self.dup(key);
        self.after_compound(op, keep, false, line);
        self.call_own(b"offsetget", 1, true, line)
    }

    /// The first half of `o[key] ??= v`, the place's `keys` on the stack: `offsetExists`, then
    /// `offsetGet` where it is true.
    pub(super) fn own_coalesce(
        &mut self,
        (o, key): (ObjRef, Value),
        (end, keys): (u32, u32),
        line: u32,
    ) -> Result<(), Refusal> {
        for _ in 0..2 {
            self.dup(Value::Object(o));
            self.dup(key);
        }
        self.after_coalesce(end, keys, false, line);
        self.call_own(b"offsetexists", 1, true, line)
    }

    /// `o[key]` as an argument passed by value: `offsetGet`, its value the argument.
    pub(super) fn own_arg(&mut self, o: ObjRef, key: Value, line: u32) -> Result<(), Refusal> {
        self.dup(Value::Object(o));
        self.dup(key);
        self.call_own(b"offsetget", 1, true, line)
    }

    /// `foreach` over `v`, popped, where it is a `Traversable` object: an `Iterator` walked
    /// from `rewind()`, or an `IteratorAggregate`'s iterator. Gives back whether it was one.
    pub(super) fn own_walk(&mut self, v: Value, line: u32) -> Result<bool, Refusal> {
        self.own_walk_of(v, None, line)
    }

    /// As [`Machine::own_walk`], where `aggregate` is the `IteratorAggregate` whose
    /// `getIterator()` gave `v`, held by the walk until its first `valid()` has answered.
    fn own_walk_of(
        &mut self,
        v: Value,
        aggregate: Option<Value>,
        line: u32,
    ) -> Result<bool, Refusal> {
        if let Some(o) = self.own_object(v, b"iterator") {
            let keeper = self.keeper_for(o);
            self.walks.push(Walk {
                on: On::Iter(o),
                pos: 0,
                cell: None,
                keeper,
                aggregate,
            });
            self.dup(Value::Object(o));
            self.call_own(b"rewind", 0, false, line)?;
            return Ok(true);
        }
        if self.own_object(v, b"iteratoraggregate").is_some() {
            if let Some(a) = aggregate {
                self.blocks.release_temp(a);
            }
            // The walk holds the aggregate under its call, beside the call's own holder.
            self.stack.push(v);
            self.dup(v);
            self.after(Then::Aggregate, line);
            self.walk_internal = self.plugin_iterates(v);
            self.walk_collect = false;
            self.call_own(b"getiterator", 0, true, line)?;
            return Ok(true);
        }
        if let Some(a) = aggregate {
            self.blocks.release_temp(a);
        }
        Ok(false)
    }

    /// `foreach` by reference over generator `o`, which yields by reference, held by cell `c`:
    /// walked as an `Iterator` is, each value's cell bound to the loop's variable.
    pub(super) fn own_walk_ref(&mut self, c: CellRef, o: ObjRef, line: u32) -> Result<(), Refusal> {
        let keeper = self.keeper_for(o);
        self.walks.push(Walk {
            on: On::Iter(o),
            pos: 0,
            cell: Some(c),
            keeper,
            aggregate: None,
        });
        self.dup(Value::Object(o));
        self.call_own(b"rewind", 0, false, line)
    }

    /// The object PHP makes for a walk over an `Iterator`, once it has the iterator: nothing
    /// reaches it, and it takes an id as any object made does.
    pub(super) fn keeper(&mut self) -> ObjRef {
        let d = self.blocks.current_block();
        self.blocks.new_object(&STD_CLASS, Vec::new(), d)
    }

    /// The object PHP makes for a walk over iterator `it`: none where `it` is the
    /// `InternalIterator` a plugin's class made for the walk, which is that object.
    fn keeper_for(&mut self, it: ObjRef) -> Option<ObjRef> {
        self.walk_internal = false;
        match self.walk_iterator.take() == Some(it) {
            true => {
                // The walks' iterators that have gone are let go of as one is added.
                let mut walks = std::mem::take(&mut self.internal_walks);
                walks.retain(|&(o, _)| self.blocks.is_live(o));
                walks.push((it, self.walk_collect));
                self.internal_walks = walks;
                None
            }
            false => Some(self.keeper()),
        }
    }

    /// What `foreach` by reference over `v` meets where it is a `Traversable` object.
    pub(super) fn own_walk_by_ref(&self, v: Value, line: u32) -> Result<(), Refusal> {
        if let Value::Object(o) = v
            && self.blocks.generator(o).is_some()
        {
            return self.generator_by_ref(o, line);
        }
        if self.own_object(v, b"iterator").is_some() {
            return Err(Refusal::throws(
                ERROR,
                "An iterator cannot be used with foreach by reference",
                line,
            ));
        }
        match self.own_object(v, b"traversable") {
            Some(_) => Err(Refusal::at(ITERATOR_BY_REF, line)),
            None => Ok(()),
        }
    }

    /// The iterator the innermost walk walks, where it walks one.
    pub(super) fn walked_iterator(&self) -> Option<ObjRef> {
        match self.walks.last()?.on {
            On::Iter(o) => Some(o),
            _ => None,
        }
    }

    /// One step of a `foreach` over an `Iterator`: `next()` but on the first, then `valid()`,
    /// `current()` and, where the loop takes one, `key()`.
    pub(super) fn walk_step(&mut self, into: Puts, end: u32, line: u32) -> Result<(), Refusal> {
        let walking = Walking { into, end };
        let w = self.walks.last_mut().expect("a walk");
        let On::Iter(o) = w.on else {
            unreachable!("a walk over an iterator")
        };
        let first = w.pos == 0;
        w.pos = 1;
        self.dup(Value::Object(o));
        if first {
            self.after(Then::Valid(walking), line);
            self.call_own(b"valid", 0, true, line)
        } else {
            self.after(Then::Next(walking), line);
            self.call_own(b"next", 0, false, line)
        }
    }

    /// `count($o)` of a `Countable` object, the object and any other arguments on the stack
    /// from `at`: its `count()`, made an int.
    pub(super) fn own_count(&mut self, at: usize, line: u32) -> Result<bool, Refusal> {
        if self.own_object(self.stack[at], b"countable").is_none() {
            return Ok(false);
        }
        for v in self.stack.split_off(at + 1) {
            self.blocks.release_temp(v);
        }
        self.after(Then::Count, line);
        self.call_own(b"count", 0, true, line)?;
        Ok(true)
    }

    /// `iterator_to_array()` or `iterator_count()`, its arguments on the stack from `at`: over
    /// an array, at once; over a `Traversable` object, through its methods.
    pub(super) fn collect(&mut self, what: bool, at: usize, line: u32) -> Result<(), Refusal> {
        let name = if what {
            "iterator_to_array"
        } else {
            "iterator_count"
        };
        let args: Vec<Value> = self.stack.split_off(at);
        let most = if what { 2 } else { 1 };
        if args.is_empty() || args.len() > most {
            let n = args.len();
            for a in args {
                self.blocks.release_temp(a);
            }
            return Err(Refusal::at(
                format!("{name}() with {n} arguments, an error PHP throws"),
                line,
            ));
        }
        let keys = match args.get(1) {
            None => true,
            Some(Value::Bool(b)) => *b,
            Some(_) => {
                for a in args {
                    self.blocks.release_temp(a);
                }
                return Err(Refusal::at(
                    format!("{name}() given other than a bool to keep its keys"),
                    line,
                ));
            }
        };
        let it = args[0];
        if let Value::Array(a) = it {
            let r = match (what, keys) {
                (true, true) => {
                    self.blocks.share(it);
                    it
                }
                (true, false) => {
                    let to = self.blocks.new_array(self.blocks.current_block());
                    let mut pos = 0;
                    loop {
                        let (entry, n) = self.blocks.at(a, pos);
                        if pos >= n {
                            break;
                        }
                        pos += 1;
                        if let Some((_, v)) = entry {
                            self.blocks.share(v);
                            self.blocks.push(to, v, line)?;
                        }
                    }
                    Value::Array(to)
                }
                (false, _) => Value::Int(self.blocks.len(a) as i64),
            };
            self.blocks.release_temp(it);
            self.stack.push(r);
            return Ok(());
        }
        if self.own_object(it, b"traversable").is_none() {
            self.blocks.release_temp(it);
            return Err(Refusal::at(
                format!("{name}() given something not iterable, an error PHP throws"),
                line,
            ));
        }
        let (made, collecting) = match what {
            true => (
                Value::Array(self.blocks.new_array(self.blocks.current_block())),
                Collecting::Array {
                    keys,
                    given: args.len() > 1,
                    at: at as u32,
                },
            ),
            false => (Value::Int(0), Collecting::Count { at: at as u32 }),
        };
        // The argument is held under what is made until the walk ends, as PHP holds it.
        self.stack.push(it);
        self.stack.push(made);
        self.blocks.share(it);
        self.collect_from(it, collecting, line)
    }

    /// A spread of `it`, a Traversable object, after the call's `plain` arguments: each key and
    /// value its walk gives sent where it goes as it gives it, the values passed once it ends.
    pub(super) fn spread_walk(&mut self, it: Value, plain: u32, line: u32) -> Result<(), Refusal> {
        self.spread_begins(plain);
        let made = self.blocks.new_array(self.blocks.current_block());
        self.stack.push(it);
        self.stack.push(Value::Array(made));
        self.blocks.share(it);
        self.collect_from(it, Collecting::Pairs, line)
    }

    /// The walk of `iterator_to_array()` or `iterator_count()` over `it`, on top of the stack
    /// with what it makes under it: `getIterator()` first where it is an aggregate, else
    /// `rewind()`.
    fn collect_from(&mut self, it: Value, c: Collecting, line: u32) -> Result<(), Refusal> {
        if self.own_object(it, b"iterator").is_some() {
            // The object PHP makes for the walk, under what is being made, goes after the
            // iterator and before the argument.
            let Value::Object(o) = it else {
                unreachable!("an iterator")
            };
            let keeper = self.keeper_for(o).map_or(Value::Null, Value::Object);
            let at = self.stack.len() - 1;
            self.stack.insert(at, keeper);
            self.stack.push(it);
            self.dup(it);
            self.after(Then::Collect(c, Stage::Moved), line);
            return self.call_own(b"rewind", 0, false, line);
        }
        if self.own_object(it, b"iteratoraggregate").is_some() {
            self.stack.push(it);
            self.after(Then::Collect(c, Stage::Aggregated), line);
            self.walk_internal = self.plugin_iterates(it);
            self.walk_collect = true;
            return self.call_own(b"getiterator", 0, true, line);
        }
        self.blocks.release_temp(it);
        Err(Refusal::at(NOT_TRAVERSABLE, line))
    }

    /// Calls `key` on the iterator on top of the stack, keeping it there, and leaves `then`.
    fn call_on_top(
        &mut self,
        key: &[u8],
        keep: bool,
        then: Then,
        line: u32,
    ) -> Result<(), Refusal> {
        let it = self.top();
        self.dup(it);
        self.after(then, line);
        self.call_own(key, 0, keep, line)
    }

    /// The value `??=` read, `v`, the place's `keys` under it: where it is not null, the
    /// assignment is jumped past with it.
    fn coalesce_got(&mut self, v: Value, end: u32, keys: u32) {
        if matches!(v, Value::Null) {
            return;
        }
        let at = self.stack.len() - keys as usize;
        for k in self.stack.split_off(at) {
            self.blocks.release_temp(k);
        }
        self.stack.push(v);
        self.frame().pc = end as usize;
    }

    /// The next part of the instruction whose call has just returned.
    pub(super) fn drive_step(&mut self, sink: &mut dyn Write) -> Result<Flow, Refusal> {
        let Drive { line, then, .. } = self.drives.pop().expect("a drive");
        match then {
            Then::Exists { get, hook: true } => {
                let r = self.pop();
                let exists = truthy(&self.blocks, r, line);
                self.blocks.release_temp(r);
                self.hook_exists(exists?, get, line)?;
            }
            Then::Exists { get, hook: false } => {
                let r = self.pop();
                let exists = truthy(&self.blocks, r, line);
                self.blocks.release_temp(r);
                let exists = exists?;
                if exists && get {
                    self.call_own(b"offsetget", 1, true, line)?;
                } else {
                    let key = self.pop();
                    let o = self.pop();
                    self.blocks.release_temp(key);
                    self.blocks.release_temp(o);
                    self.stack.push(match (exists, get) {
                        (true, false) => Value::Bool(true),
                        _ => Value::Null,
                    });
                }
            }
            Then::CoalesceExists { end, keys, hook } => {
                let r = self.pop();
                let exists = truthy(&self.blocks, r, line);
                self.blocks.release_temp(r);
                if exists? {
                    let n = self.stack.len();
                    let hooked = match (self.stack[n - 2], self.stack[n - 1]) {
                        (Value::Object(o), Value::Str(name)) if hook => {
                            self.hooked(o, name, Hook::Get)
                        }
                        _ => false,
                    };
                    if !hook || hooked {
                        self.after(Then::CoalesceGot { end, keys }, line);
                        match hook {
                            true => self.call_hook(Hook::Get, 1, true, line)?,
                            false => self.call_own(b"offsetget", 1, true, line)?,
                        }
                        return Ok(Flow::Go);
                    }
                    // `__isset` said it is there, and no `__get` is called for it: it is read
                    // as it is.
                    let name = self.pop();
                    let o = self.pop();
                    let v = self.property(o, name, Read::Quiet, line);
                    self.blocks.release_temp(o);
                    let v = v?;
                    self.blocks.share(v);
                    self.coalesce_got(v, end, keys);
                } else {
                    let key = self.pop();
                    let o = self.pop();
                    self.blocks.release_temp(key);
                    self.blocks.release_temp(o);
                }
            }
            Then::CoalesceGot { end, keys } => {
                let v = self.pop();
                self.coalesce_got(v, end, keys);
            }
            Then::Step { pre, inc } => self.hook_stepped(pre, inc, line)?,
            Then::Got { class, at } => {
                let v = self.pop();
                let v = self.got_typed(class, at, v, line)?;
                self.stack.push(v);
            }
            Then::Cloned { with } => self.cloned(with, line)?,
            Then::CloneWith { pos } => self.clone_with(pos, line)?,
            Then::Debug => {
                let r = self.pop();
                self.debugged(r, line)?;
            }
            Then::Compound { op, keep, hook } => {
                let old = self.pop();
                let v = self.pop();
                let r = match op {
                    BinOp::Concat => text_piece(&self.blocks, old, line).and_then(|a| {
                        let b = text_piece(&self.blocks, v, line)?;
                        let d = self.blocks.current_block();
                        Ok(Value::Str(self.blocks.concat(d, &[a, b], false, line)?))
                    }),
                    op => self.binary(op, old, v, line),
                };
                self.blocks.release_temp(old);
                self.blocks.release_temp(v);
                let r = r?;
                if keep {
                    self.blocks.share(r);
                    let at = self.stack.len() - 2;
                    self.stack.insert(at, r);
                }
                self.stack.push(r);
                match hook {
                    true => self.call_hook(Hook::Set, 2, false, line)?,
                    false => self.call_own(b"offsetset", 2, false, line)?,
                }
            }
            Then::Made => self.made_step(line)?,
            Then::Json => {
                let r = self.pop();
                self.json_serialized(r);
            }
            Then::Applied { array, key } => self.applied_step(array, key, line)?,
            Then::Generated => self.generated_step(line)?,
            Then::Handled => {
                let r = self.pop();
                self.handled(r)?;
            }
            Then::Back => {
                let flow = self.back_step(line);
                self.put_printed(sink, line)?;
                return flow;
            }
            Then::Native(o) => {
                let flow = self.native_step(o, line);
                self.put_printed(sink, line)?;
                return flow;
            }
            Then::Shutdown => {
                let r = self.pop();
                self.blocks.release_temp(r);
            }
            Then::Excepted => {
                let r = self.pop();
                self.blocks.release_temp(r);
                self.exception_handler_returned();
            }
            Then::Count => {
                let r = self.pop();
                let n = to_int(&self.blocks, r, line);
                self.blocks.release_temp(r);
                self.stack.push(Value::Int(n?));
            }
            Then::Aggregate => {
                let it = self.pop();
                let aggregate = self.pop();
                if !self.own_walk_of(it, Some(aggregate), line)? {
                    self.blocks.release_temp(it);
                    return Err(Refusal::at(NOT_TRAVERSABLE, line));
                }
            }
            Then::Next(w) => {
                let o = self.walked_iterator().expect("a walk over an iterator");
                self.dup(Value::Object(o));
                self.after(Then::Valid(w), line);
                self.call_own(b"valid", 0, true, line)?;
            }
            Then::Valid(w) => {
                let r = self.pop();
                let valid = truthy(&self.blocks, r, line);
                self.blocks.release_temp(r);
                // An aggregate the walk holds goes once the first `valid()` has answered.
                if let Some(a) = self.walks.last_mut().and_then(|w| w.aggregate.take()) {
                    self.blocks.release_temp(a);
                }
                if !valid? {
                    self.frame().pc = w.end as usize;
                    return Ok(Flow::Go);
                }
                let o = self.walked_iterator().expect("a walk over an iterator");
                self.dup(Value::Object(o));
                self.after(Then::Current(w), line);
                self.call_own(b"current", 0, true, line)?;
            }
            Then::Current(w) if w.wants_key() => {
                let o = self.walked_iterator().expect("a walk over an iterator");
                self.dup(Value::Object(o));
                self.after(Then::Key(w), line);
                self.call_own(b"key", 0, true, line)?;
            }
            Then::Current(w) => {
                let v = self.pop();
                self.walked(w, v, None, line)?;
            }
            Then::Key(w) => {
                let k = self.pop();
                let v = self.pop();
                self.walked(w, v, Some(k), line)?;
            }
            Then::Collect(c, stage) => self.collect_step(c, stage, line)?,
            Then::Text { at } => {
                let s = self.text_returned(line)?;
                let o = std::mem::replace(&mut self.stack[at], s);
                self.blocks.release_temp(o);
            }
            Then::TextElem { at, key } => {
                let s = self.text_returned(line)?;
                let Value::Array(a) = self.stack[at] else {
                    unreachable!("an array whose elements are written as text")
                };
                // The copy's element, not the variable a reference in it reaches.
                self.blocks.set_apart(a, key, s, line)?;
            }
            Then::Uncaught => {
                let s = self.text_returned(line)?;
                let Value::Object(o) = self.pop() else {
                    unreachable!("a throwable no frame caught")
                };
                let Value::Str(text) = s else {
                    unreachable!("a string")
                };
                let text = self.blocks.bytes(text).to_vec();
                self.blocks.release_temp(s);
                return self.uncaught_printed(o, &text, line, sink);
            }
        }
        Ok(Flow::Go)
    }

    /// What one step of a `foreach` over an `Iterator` found, its value and key, put where the
    /// loop takes them: its variables, the value first, or pushed, the key first.
    fn walked(&mut self, w: Walking, v: Value, k: Option<Value>, line: u32) -> Result<(), Refusal> {
        match w.into {
            Puts::Vars { key, value } => {
                let f = *self.frames.last().expect("a frame");
                let name = |i: u32| -> &'static [u8] { &f.page.names[i as usize] };
                // By reference over a generator: the variable is bound to the cell it yielded.
                let by_ref = self
                    .walks
                    .last()
                    .filter(|w| w.cell.is_some())
                    .and_then(|w| match w.on {
                        On::Iter(o) => self.blocks.generator_slot(o, crate::block::VALUE),
                        _ => None,
                    });
                match by_ref {
                    Some(Slot::Ref(c)) => {
                        self.blocks.release_temp(v);
                        self.blocks.share_cell(c);
                        self.blocks.bind(At::Var(f.scope, name(value)), c, line)?;
                    }
                    _ => self.blocks.write(At::Var(f.scope, name(value)), v, line)?,
                }
                if let (Some(key), Some(k)) = (key, k) {
                    self.blocks.write(At::Var(f.scope, name(key)), k, line)?;
                }
            }
            Puts::Push { .. } => {
                if let Some(k) = k {
                    self.stack.push(k);
                }
                self.stack.push(v);
            }
        }
        Ok(())
    }

    /// One step of `iterator_to_array()` or `iterator_count()`, the iterator on the stack under
    /// what its call answered, what is being made under it, and the argument under that.
    fn collect_step(&mut self, c: Collecting, stage: Stage, line: u32) -> Result<(), Refusal> {
        match stage {
            Stage::Aggregated => {
                let it = self.pop();
                self.collect_from(it, c, line)
            }
            Stage::Moved => self.call_on_top(b"valid", true, Then::Collect(c, Stage::Valid), line),
            Stage::Valid => {
                let r = self.pop();
                let valid = truthy(&self.blocks, r, line);
                self.blocks.release_temp(r);
                if !valid? {
                    // The iterator goes, then the object PHP made for the walk, then the
                    // argument, and what was made is the answer.
                    let it = self.pop();
                    self.blocks.release_temp(it);
                    let made = self.pop();
                    let keeper = self.pop();
                    self.blocks.release_temp(keeper);
                    let arg = self.pop();
                    self.blocks.release_temp(arg);
                    // A spread passes what the walk gave.
                    if let (Collecting::Pairs, Value::Array(values)) = (c, made) {
                        self.spread_walked(values);
                        self.blocks.release_temp(made);
                        return Ok(());
                    }
                    self.stack.push(made);
                    return Ok(());
                }
                match c {
                    Collecting::Count { .. } => {
                        let at = self.stack.len() - 2;
                        let Value::Int(n) = self.stack[at] else {
                            unreachable!("a count")
                        };
                        self.stack[at] = Value::Int(n + 1);
                        self.call_on_top(b"next", false, Then::Collect(c, Stage::Moved), line)
                    }
                    Collecting::Array { .. } | Collecting::Pairs => {
                        self.call_on_top(b"current", true, Then::Collect(c, Stage::Current), line)
                    }
                }
            }
            Stage::Current => {
                if let Collecting::Array { keys: true, .. } | Collecting::Pairs = c {
                    let it = self.stack[self.stack.len() - 2];
                    self.dup(it);
                    self.after(Then::Collect(c, Stage::Key), line);
                    return self.call_own(b"key", 0, true, line);
                }
                let v = self.pop();
                let Value::Array(a) = self.stack[self.stack.len() - 2] else {
                    unreachable!("an array being made")
                };
                self.blocks.push(a, v, line)?;
                self.call_on_top(b"next", false, Then::Collect(c, Stage::Moved), line)
            }
            Stage::Key => {
                let k = self.pop();
                let v = self.pop();
                if let Collecting::Pairs = c {
                    let Value::Array(a) = self.stack[self.stack.len() - 2] else {
                        unreachable!("the values being kept")
                    };
                    let r = self.spread_one(k, v, a, line);
                    self.blocks.release_temp(k);
                    r?;
                    return self.call_on_top(b"next", false, Then::Collect(c, Stage::Moved), line);
                }
                let key = match k {
                    Value::Int(_) | Value::Str(_) => to_key(&self.blocks, k, line),
                    _ => Err(Refusal::at(
                        "iterator_to_array() of a key neither an int nor a string",
                        line,
                    )),
                };
                let Value::Array(a) = self.stack[self.stack.len() - 2] else {
                    unreachable!("an array being made")
                };
                let set = key.and_then(|key| self.blocks.set(a, key, v, line));
                self.blocks.release_temp(k);
                set?;
                self.call_on_top(b"next", false, Then::Collect(c, Stage::Moved), line)
            }
        }
    }

    /// Where the value `depth` places under the top of the stack is an object with
    /// `__toString`, written as text: its `__toString` called, its answer to take the object's
    /// place, and the instruction running to be run again. Gives back whether it was one.
    pub(super) fn own_text(&mut self, depth: usize, line: u32) -> Result<bool, Refusal> {
        let at = self.stack.len() - 1 - depth;
        let v = self.stack[at];
        if self.own_object(v, b"stringable").is_none() {
            return Ok(false);
        }
        self.frame().pc -= 1;
        self.dup(v);
        self.after(Then::Text { at }, line);
        self.call_own(b"__tostring", 0, true, line)?;
        Ok(true)
    }

    /// What `__toString` returned, popped: a string. A scalar is converted as a return type
    /// outside strict types converts it, and anything else PHP throws for.
    fn text_returned(&mut self, line: u32) -> Result<Value, Refusal> {
        match self.pop() {
            s @ Value::Str(_) => Ok(s),
            v @ (Value::Int(_) | Value::Float(_) | Value::Bool(_)) => {
                Ok(match text_piece(&self.blocks, v, line)? {
                    Piece::Str(s) => Value::Str(s),
                    Piece::Text(t) => {
                        let d = self.blocks.current_block();
                        Value::Str(self.blocks.adopt(d, t.bytes().to_vec()))
                    }
                })
            }
            v => {
                self.blocks.release_temp(v);
                Err(Refusal::at(
                    "a __toString that returns no string, an error PHP throws",
                    line,
                ))
            }
        }
    }

    /// Where the array at place `at` on the stack holds an object with `__toString` before any
    /// element loosely equal to `stop`: that object's `__toString` called, its answer to take its
    /// place in the array (a copy of it, made first, where it is not one already), and the
    /// instruction running to be run again. Gives back whether it was one.
    pub(super) fn own_text_elem(
        &mut self,
        at: usize,
        stop: Option<Value>,
        line: u32,
    ) -> Result<bool, Refusal> {
        let Value::Array(a) = self.stack[at] else {
            return Ok(false);
        };
        let mut found = None;
        // Only asked here: the call itself raises what its comparisons meet.
        let noted = self.blocks.noted_len();
        for (k, v) in self.blocks.entries(a) {
            if let Value::Object(o) = v
                && crate::value::stringable(&self.blocks, o)
            {
                found = Some((k, v));
                break;
            }
            if let Some(n) = stop
                && matches!(loose_equal(&self.blocks, n, v, line), Ok(true))
            {
                break;
            }
        }
        self.blocks.unnote(noted);
        let Some((k, v)) = found else {
            return Ok(false);
        };
        if !self.texting.contains(&a) {
            let copy = self.blocks.copy_apart(self.blocks.current_block(), a);
            let old = std::mem::replace(&mut self.stack[at], Value::Array(copy));
            self.blocks.release_temp(old);
            self.texting.push(copy);
        }
        self.frame().pc -= 1;
        self.dup(v);
        self.after(Then::TextElem { at, key: k }, line);
        self.call_own(b"__tostring", 0, true, line)?;
        Ok(true)
    }

    /// Before a call of PHP's built-in `key`, its `argc` arguments on the stack: where PHP takes
    /// one with `__toString` as a string, its `__toString` called as [`Machine::own_text`] calls
    /// it, the arguments in order: those a string parameter takes, the elements of what `implode`
    /// joins, those `sprintf` and `printf` write with `%s`, and those `in_array` and
    /// `array_search` compare with a string until one is found. Gives back whether it was one.
    pub(super) fn own_text_args(
        &mut self,
        key: &[u8],
        argc: usize,
        line: u32,
    ) -> Result<bool, Refusal> {
        if !matches!(
            self.pending.last(),
            Some(Pending {
                callee: Callee::Builtin(_)
                    | Callee::ByRef(
                        builtins::ByRef::Out { .. } | builtins::ByRef::Refs { .. },
                        _
                    ),
                ..
            })
        ) {
            return Ok(false);
        }
        // Under strict types an object is no string; the call's checks meet it.
        if self.frames.last().is_some_and(|f| f.page.strict) {
            return Ok(false);
        }
        let at = self.stack.len() - argc;
        let depth = |p: usize| argc - 1 - p;
        // PHP reads a built-in's arguments in order, and calls no `__toString` past one it
        // throws for.
        let texts = builtins::text_params(key);
        if !matches!(texts, builtins::Texts::Args(_)) && self.misfit_before(key, argc, usize::MAX) {
            return Ok(false);
        }
        match texts {
            builtins::Texts::None => Ok(false),
            builtins::Texts::Args(ps) => {
                for &p in ps.iter().filter(|&&p| p < argc) {
                    if self.misfit_before(key, argc, p) {
                        return Ok(false);
                    }
                    if self.own_text(depth(p), line)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            builtins::Texts::Joined => {
                if argc == 2 && self.own_text(depth(0), line)? {
                    return Ok(true);
                }
                let pieces = if argc == 2 { at + 1 } else { at };
                if argc == 0 || argc > 2 {
                    return Ok(false);
                }
                self.own_text_elem(pieces, None, line)
            }
            builtins::Texts::Format => {
                if argc == 0 || self.own_text(depth(0), line)? {
                    return Ok(argc > 0);
                }
                let Value::Str(f) = self.stack[at] else {
                    return Ok(false);
                };
                let Some(specs) = builtins::format_specs(self.blocks.bytes(f)) else {
                    return Ok(false);
                };
                for (i, spec) in specs.into_iter().enumerate() {
                    if i + 1 < argc && spec == b's' && self.own_text(depth(i + 1), line)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            builtins::Texts::Search => {
                if argc < 2 {
                    return Ok(false);
                }
                // Only asked here: the call itself raises what its argument meets.
                let noted = self.blocks.noted_len();
                let strict = match self.stack.get(at + 2) {
                    Some(&v) => truthy(&self.blocks, v, line).unwrap_or(true),
                    None => false,
                };
                self.blocks.unnote(noted);
                let needle = self.stack[at];
                if strict || !matches!(needle, Value::Str(_)) {
                    return Ok(false);
                }
                self.own_text_elem(at + 1, Some(needle), line)
            }
        }
    }

    /// Where `op` compares an object with `__toString` and a string, the two on top of the stack:
    /// as [`Machine::own_text`], for the object.
    pub(super) fn own_compared(&mut self, op: BinOp, line: u32) -> Result<bool, Refusal> {
        let compares = matches!(
            op,
            BinOp::Equal
                | BinOp::NotEqual
                | BinOp::Less
                | BinOp::LessOrEqual
                | BinOp::Greater
                | BinOp::GreaterOrEqual
                | BinOp::Spaceship
        );
        if !compares {
            return Ok(false);
        }
        let n = self.stack.len();
        match (self.stack[n - 2], self.stack[n - 1]) {
            (Value::Object(_), Value::Str(_)) => self.own_text(1, line),
            (Value::Str(_), Value::Object(_)) => self.own_text(0, line),
            _ => Ok(false),
        }
    }

    /// As [`Machine::own_text`], for the `n` values on top of the stack, the deepest first.
    pub(super) fn own_text_among(&mut self, n: usize, line: u32) -> Result<bool, Refusal> {
        for depth in (0..n).rev() {
            if self.own_text(depth, line)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// What object `o` used as an array meets where whp does not call its methods: PHP throws
    /// for an object of a class that does not implement `ArrayAccess`; an offset of one whose
    /// class answers for its members, reached as a place, is refused by name.
    pub(super) fn as_array(&self, o: ObjRef, line: u32) -> Refusal {
        let class = self.blocks.class_of(o);
        if class.kin.answers {
            return super::answers::through(&class.name, line);
        }
        match self.own_object(Value::Object(o), b"arrayaccess") {
            Some(_) => Refusal::at(OWN_ELEMENT, line),
            None => {
                let mut m = b"Cannot use object of type ".to_vec();
                m.extend_from_slice(&self.blocks.class_of(o).name);
                m.extend_from_slice(b" as array");
                Refusal::throws(ERROR, m, line)
            }
        }
    }

    /// Whether the value on top of the stack, which a method returns, is of its return type.
    pub(super) fn check_return(&mut self, returns: Returns, line: u32) -> Result<(), Refusal> {
        let v = self.top();
        // A string return type takes a scalar converted, as a return outside strict types does.
        if returns == Returns::Str && matches!(v, Value::Int(_) | Value::Float(_) | Value::Bool(_))
        {
            if self.frames.last().is_some_and(|f| f.page.strict) {
                return Err(Refusal::at(
                    "a value converted to a method's return type under strict types",
                    line,
                ));
            }
            let s = self.text_returned(line)?;
            self.stack.push(s);
            return Ok(());
        }
        let fits = match returns {
            Returns::Bool => matches!(v, Value::Bool(_)),
            Returns::Int => matches!(v, Value::Int(_)),
            Returns::Str => matches!(v, Value::Str(_)),
            Returns::Iface(key) => self.own_object(v, key).is_some(),
            _ => true,
        };
        match fits {
            true => Ok(()),
            false => Err(Refusal::at(
                "a value its method's return type does not take, which PHP converts or throws for",
                line,
            )),
        }
    }
}
