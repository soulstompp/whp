// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The `Whp\` functions. `Whp\map($f)`, `Whp\filter($f)` and `Whp\take($n)` each give a closure
//! that, given an iterable, gives a generator of its stage over it, so a page writes
//! `$rows |> filter($paid) |> map($total) |> take(10)`. `Whp\array_map()` and
//! `Whp\array_filter()` are PHP's own built-ins wherever those give an answer, and the generator
//! of `map` or `filter` only where they refuse: a lone iterable that is not an array.
//!
//! Each generator is a `Generator` like any other, its state a Rust value in its own block, and
//! the machine steps it: a turn of its step is a call the machine makes for an instruction
//! ([`super::drive`]). To give its callable an element it pushes the call as a frame, and to take
//! an element from an object it walks, a generator among them, it calls the object's methods as
//! `foreach` does, each as a frame; each goes on once the call has returned. So a callable that
//! waits stops the request there, and a chain of stages is a list of pending turns.
//!
//! They make the objects the plain-PHP twin in `php/` makes, at the same moments: `map($f)`
//! one `Closure`, its call one `Generator`, and the walk over an object one more, as `foreach`
//! makes one; what each holds goes in the order the twin lets it go.

use super::*;
use crate::block::{GEN_CLOSURE, GEN_FIXED, KEY, Lazy, State, Target, VALUE};
use crate::compile::Via;
use generators::{Input, Want};

/// What a page meets printing, exporting or serializing a closure or a generator a `Whp\`
/// function made, which stock PHP describes by the file the twin is installed in.
pub(crate) const PRINTED: &str = "printing a value a Whp\\ function returned";
/// What a throwable made inside a `Whp\` function's work meets: stock PHP gives its file, line
/// and trace through the twin's code.
pub(super) const MADE_INSIDE: &str = "a throwable made inside a Whp\\ function's call, whose trace PHP gives through the twin's code";
/// What a throw out of a callable a `Whp\` function's generator called meets.
pub(super) const THROWN_OUT: &str = "a throw out through a generator a Whp\\ function made";
/// What `Generator::throw()` into one meets.
const THROWN_IN: &str = "a throwable thrown into a generator a Whp\\ function made";
/// What `yield from` one meets.
pub(super) const DELEGATED: &str = "yield from a generator a Whp\\ function made";
/// What an `exit` inside a callable one calls meets.
pub(super) const EXITED: &str = "an exit inside a callable a Whp\\ function's generator calls";
/// What binding one of their closures meets.
pub(super) const BOUND: &str = "binding a closure a Whp\\ function returned";
/// What a named argument to `Whp\map()`, `Whp\filter()`, `Whp\take()` or their closures meets.
pub(super) const NAMED: &str = "a named argument to a Whp\\ function";
/// What a walk of one over an object of a plugin's class that iterates meets.
const PLUGIN_WALK: &str = "a Whp\\ function's generator over a plugin's class that iterates";

/// The `Whp\` functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WhpFn {
    Map,
    Filter,
    Take,
    ArrayMap,
    ArrayFilter,
}

/// Every `Whp\` function's name, lowercased.
pub(crate) const NAMES: [&[u8]; 5] = [
    b"whp\\map",
    b"whp\\filter",
    b"whp\\take",
    b"whp\\array_map",
    b"whp\\array_filter",
];

impl WhpFn {
    /// The one lowercased `key` names.
    pub(super) fn named(key: &[u8]) -> Option<WhpFn> {
        Some(match key {
            b"whp\\map" => WhpFn::Map,
            b"whp\\filter" => WhpFn::Filter,
            b"whp\\take" => WhpFn::Take,
            b"whp\\array_map" => WhpFn::ArrayMap,
            b"whp\\array_filter" => WhpFn::ArrayFilter,
            _ => return None,
        })
    }

    /// PHP's built-in an old name gives way to.
    pub(super) fn builtin(self) -> Option<&'static [u8]> {
        match self {
            WhpFn::ArrayMap => Some(b"array_map"),
            WhpFn::ArrayFilter => Some(b"array_filter"),
            _ => None,
        }
    }

    /// Its name as PHP shows it.
    fn shown(self) -> &'static str {
        match self {
            WhpFn::Map => "Whp\\map",
            WhpFn::Filter => "Whp\\filter",
            WhpFn::Take => "Whp\\take",
            WhpFn::ArrayMap => "Whp\\array_map",
            WhpFn::ArrayFilter => "Whp\\array_filter",
        }
    }

    /// The line of the twin's `functions.php` that throws where its callable is out of the
    /// twin's reach: the function's own line, where its `callable` parameter refuses it; for an
    /// old name, the line that hands its arguments to PHP's built-in.
    fn twin_line(self) -> u32 {
        match self {
            WhpFn::Map => TWIN_LINES[0],
            WhpFn::Filter => TWIN_LINES[1],
            WhpFn::ArrayMap => TWIN_LINES[2],
            WhpFn::ArrayFilter | WhpFn::Take => TWIN_LINES[3],
        }
    }
}

/// The lines of the twin's `php/functions.php` that throw for a callable out of its reach:
/// `function map(`, `function filter(`, and the `return \array_map(...$args);` and
/// `return \array_filter(...$args);` of its old names.
pub(crate) const TWIN_LINES: [u32; 4] = [18, 28, 68, 86];

/// The lowercased name `key`, as [`NAMES`] keeps it, where it names a `Whp\` function.
pub(crate) fn key(key: &[u8]) -> Option<&'static [u8]> {
    NAMES.iter().copied().find(|&n| n == key)
}

/// Where a generator's own slots hold its variables, in the twin's order (what it walks, its
/// callable or count, the element's key and value), then what its walk holds: the object or
/// array walked, the aggregate that gave the iterator until its first `valid()` has answered,
/// and the object PHP makes for a walk over an iterator.
const SRC: u32 = GEN_FIXED as u32;
const CB: u32 = SRC + 1;
const K: u32 = SRC + 2;
const V: u32 = SRC + 3;
const WALK: u32 = SRC + 4;
const AGG: u32 = SRC + 5;
const KEEPER: u32 = SRC + 6;
const HELD: usize = 7;

/// The bytes PHP's frame of the twin's generator takes: four variables and the places its code
/// keeps.
const FRAME_VARS: usize = 4;
const FRAME_TEMPS: usize = 8;

/// Where a generator's step stands: not begun; stopped at its `yield` and asked for more; or
/// waiting on the call it made: `getIterator()`, `rewind()`, `valid()`, `current()`, `key()`,
/// `next()` of what it walks, or its callable.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Begin,
    Resumed,
    Aggregated,
    Rewound,
    Valid,
    Current,
    Key,
    Moved,
    Called,
}

/// A `Whp\` function's generator: its stage, `filter`'s mode, how many `take` gives still, where
/// it stands in an array it walks and in its step, and, while it runs, what the frame that
/// resumed it wants.
struct Native {
    lazy: Lazy,
    mode: i64,
    left: i64,
    pos: usize,
    step: Step,
    run: Option<GenRun>,
}

impl<S: Store + ?Sized> Machine<'_, S> {
    fn native(&mut self, o: ObjRef) -> &mut Native {
        self.blocks
            .generator_mut(o)
            .and_then(|g| g.saved.as_mut())
            .and_then(|s| s.downcast_mut::<Native>())
            .expect("a Whp\\ function's generator")
    }

    fn slot_value(&self, o: ObjRef, n: u32) -> Value {
        self.blocks
            .generator_slot(o, n)
            .map_or(Value::Null, |s| self.blocks.deref(s))
    }

    /// Puts `v`, one holder of it, in slot `n` of generator `o`, copied into its block.
    fn hold(&mut self, o: ObjRef, n: u32, v: Value) {
        self.blocks.set_generator_slot(o, n, Some(Slot::Val(v)));
    }

    /// Lets go of what the call's arguments from `at` held.
    fn whp_release(&mut self, args: Vec<Value>) {
        for a in args {
            self.blocks.release_temp(a);
        }
    }

    /// Whether `v` is something a stage walks: an array, or a `Traversable` object.
    fn walkable(&self, v: Value) -> bool {
        matches!(v, Value::Array(_)) || self.own_object(v, b"traversable").is_some()
    }

    /// Whether `v` is callable, from code on `line`.
    fn whp_callable(&self, v: Value, line: u32) -> Result<bool, Refusal> {
        Ok(self.callable_reason(v, line)?.is_none())
    }

    /// Why `v`, callable where the page calls a `Whp\` function, is no callable in the twin's
    /// own code, a function of the namespace `Whp` with no class in scope: a method only the
    /// caller's class reaches. None where the twin can call it too. What whp refuses it refuses
    /// on `line`.
    fn twin_unreached(&mut self, v: Value, line: u32) -> Result<Option<String>, Refusal> {
        self.unscoped = true;
        let why = self.callable_reason(v, line);
        self.unscoped = false;
        why
    }

    /// The twin's `functions.php`, as the page required it: beside the one `whp.php` the request
    /// has included.
    fn twin_file(&self) -> Option<Vec<u8>> {
        let mut loaders = self.included.iter().filter(|p| p.ends_with(b"/whp.php"));
        let loader = loaders.next()?;
        if loaders.next().is_some() {
            return None;
        }
        let dir = &loader[..loader.len() - b"whp.php".len()];
        Some([dir, b"functions.php"].concat())
    }

    /// The `TypeError` the twin throws for the call of `w` given `args`, a callable among them
    /// only the caller's class reaches, with `message`: thrown at the line of the twin's code
    /// that throws it, and, where `inner` names it, inside the call of PHP's built-in that line
    /// makes with the same arguments.
    fn twin_throws(
        &mut self,
        w: WhpFn,
        args: Vec<Value>,
        message: Vec<u8>,
        inner: Option<&'static [u8]>,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let Some(twin) = self.twin_file() else {
            self.whp_release(args);
            return Err(Refusal::at(
                format!(
                    "{}() given a callable only the caller's class reaches, which the twin throws \
                     for, where whp does not know the file the twin is installed in",
                    w.shown()
                ),
                line,
            ));
        };
        let at = w.twin_line();
        let class = crate::throwables::class(b"typeerror").expect("PHP's TypeError");
        let o = self.instantiate(class, line)?;
        if let Err(r) = self.made_throwable(o, Some((None, w.shown().as_bytes(), &args)), line) {
            self.whp_release(args);
            self.blocks.release(Value::Object(o));
            return Err(r);
        }
        let d = self.blocks.current_block();
        let key = |k: &'static [u8]| Key::Str(Str::Page(k));
        if let Some(name) = inner {
            // The twin's line calls the built-in, whose frame comes first.
            let entry = self.blocks.new_array(d);
            let path = Value::Str(self.blocks.adopt(d, twin.clone()));
            self.blocks.set(entry, key(b"file"), path, line)?;
            self.blocks
                .set(entry, key(b"line"), Value::Int(i64::from(at)), line)?;
            self.blocks
                .set(entry, key(b"function"), Value::Str(Str::Page(name)), line)?;
            if !self.setting_on(b"zend.exception_ignore_args") {
                let given = self.blocks.new_array(d);
                for &v in &args {
                    self.blocks.share(v);
                    self.blocks.push(given, v, line)?;
                }
                self.blocks
                    .set(entry, key(b"args"), Value::Array(given), line)?;
            }
            let trace = self.blocks.new_array(d);
            self.blocks.push(trace, Value::Array(entry), line)?;
            if let Value::Array(old) = self.own_prop(o, crate::throwables::TRACE) {
                for (_, e) in self.blocks.entries(old) {
                    self.blocks.share(e);
                    self.blocks.push(trace, e, line)?;
                }
            }
            self.blocks.write(
                At::Declared(o, crate::throwables::TRACE),
                Value::Array(trace),
                line,
            )?;
        }
        let file = Value::Str(self.blocks.adopt(d, twin));
        self.blocks
            .write(At::Declared(o, crate::throwables::FILE), file, line)?;
        self.blocks.write(
            At::Declared(o, crate::throwables::LINE),
            Value::Int(i64::from(at)),
            line,
        )?;
        let message = Value::Str(self.blocks.adopt(d, message));
        self.blocks
            .write(At::Declared(o, crate::throwables::MESSAGE), message, line)?;
        self.whp_release(args);
        self.raise(o);
        Ok(None)
    }

    /// Where the old name `w`, its arguments on the stack from `at`, is given a callable only
    /// the caller's class reaches: the twin hands its arguments to PHP's built-in, which checks
    /// the callable in the twin's scope, and the message of the `TypeError` it throws there.
    fn twin_refuses(
        &mut self,
        w: WhpFn,
        at: usize,
        argc: usize,
        line: u32,
    ) -> Result<Option<Vec<u8>>, Refusal> {
        let (place, fits) = match w {
            WhpFn::ArrayMap => (0, argc >= 2),
            _ => (1, (2..=3).contains(&argc)),
        };
        let Some(&f) = self.stack.get(at + place).filter(|_| fits) else {
            return Ok(None);
        };
        if matches!(f, Value::Null) || !self.whp_callable(f, line)? {
            return Ok(None);
        }
        let Some(why) = self.twin_unreached(f, line)? else {
            return Ok(None);
        };
        let callback = |n: u32| {
            format!(
                "{}(): Argument #{n} ($callback) must be a valid callback or null, {why}",
                String::from_utf8_lossy(w.builtin().unwrap_or_default())
            )
            .into_bytes()
        };
        Ok(Some(match (w, self.stack[at]) {
            (WhpFn::ArrayMap, _) => callback(1),
            (_, Value::Array(_)) => callback(2),
            // `array_filter()` reads its array first.
            (_, Value::Object(o)) => {
                let class = &self.blocks.class_of(o).name;
                [
                    &b"array_filter(): Argument #1 ($array) must be of type array, "[..],
                    class,
                    b" given",
                ]
                .concat()
            }
            _ => return Ok(None),
        }))
    }

    /// What the twin's `callable` parameter says of `v`, given to `w` on `line`: `array given`
    /// and where the call was made.
    fn twin_param_message(&self, w: WhpFn, v: Value, line: u32) -> Vec<u8> {
        let ty: &[u8] = if w == WhpFn::Filter {
            b"?callable"
        } else {
            b"callable"
        };
        let given: &[u8] = match v {
            Value::Array(_) => b"array",
            _ => b"string",
        };
        let page = self.frames.last().map_or(&b""[..], |f| &f.page.path[..]);
        [
            w.shown().as_bytes(),
            b"(): Argument #1 ($f) must be of type ",
            ty,
            b", ",
            given,
            b" given, called in ",
            page,
            b" on line ",
            line.to_string().as_bytes(),
        ]
        .concat()
    }

    /// A call of `Whp\` function `w`, its arguments on the stack from `at`.
    pub(super) fn whp_call(
        &mut self,
        w: WhpFn,
        at: usize,
        cells: Vec<(u32, CellRef)>,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let given = |m: &Self, n: usize| m.stack.get(at + n).copied();
        let refused = |m: &mut Self, why: String| {
            let args = m.stack.split_off(at);
            m.whp_release(args);
            Err(Refusal::at(why, line))
        };
        let argc = self.stack.len() - at;
        let args_refused = |what: &str| {
            format!(
                "{}() given {what}, which PHP throws for through the twin",
                w.shown()
            )
        };
        match w {
            WhpFn::Map | WhpFn::Filter | WhpFn::Take => {
                for (_, c) in cells {
                    self.blocks.release_cell_temp(c);
                }
                let lazy = match w {
                    WhpFn::Map => Lazy::Map,
                    WhpFn::Filter => Lazy::Filter,
                    _ => Lazy::Take,
                };
                // A callable the twin's `callable` parameter cannot reach from its namespace.
                if let (Lazy::Map | Lazy::Filter, Some(f)) = (lazy, given(self, 0))
                    && !matches!(f, Value::Null)
                    && self.whp_callable(f, line)?
                    && self.twin_unreached(f, line)?.is_some()
                {
                    let message = self.twin_param_message(w, f, line);
                    let args = self.stack.split_off(at);
                    return self.twin_throws(w, args, message, None, line);
                }
                let option = match (lazy, given(self, 0)) {
                    (Lazy::Map, Some(f)) if self.whp_callable(f, line)? => f,
                    (Lazy::Filter, None) => Value::Null,
                    (Lazy::Filter, Some(Value::Null)) => Value::Null,
                    (Lazy::Filter, Some(f)) if self.whp_callable(f, line)? => f,
                    (Lazy::Take, Some(n @ Value::Int(_))) => n,
                    (_, None) => return refused(self, args_refused("too few arguments")),
                    (Lazy::Take, Some(_)) => {
                        return refused(self, args_refused("something other than an int"));
                    }
                    (_, Some(_)) => return refused(self, args_refused("something not callable")),
                };
                self.blocks.share(option);
                let args = self.stack.split_off(at);
                self.whp_release(args);
                self.calls += 1;
                let made = self.calls;
                let d = self.blocks.closure_block(made);
                let v = self.blocks.settle(option, d);
                let c = crate::block::Closure {
                    target: Target::Whp(lazy),
                    block: Some((d, made as u32)),
                    scope: None,
                    called: None,
                    captures: 1,
                    statics: 0,
                    this: false,
                };
                let home = self.blocks.current_block();
                let o = self.blocks.new_closure(c, vec![Some(Slot::Val(v))], home);
                self.stack.push(Value::Object(o));
                Ok(None)
            }
            WhpFn::ArrayMap | WhpFn::ArrayFilter
                if let Some(message) = self.twin_refuses(w, at, argc, line)? =>
            {
                for (_, c) in cells {
                    self.blocks.release_cell_temp(c);
                }
                let args = self.stack.split_off(at);
                self.twin_throws(w, args, message, w.builtin(), line)
            }
            WhpFn::ArrayMap => {
                let lazy = argc == 2
                    && given(self, 0).is_some_and(|f| !matches!(f, Value::Null))
                    && matches!(given(self, 1), Some(Value::Object(_)))
                    && given(self, 1).is_some_and(|v| self.walkable(v))
                    && self.whp_callable(given(self, 0).expect("a callable"), line)?;
                if !lazy {
                    return self.forward(callbacks::Back::Map, at, cells, line);
                }
                for (_, c) in cells {
                    self.blocks.release_cell_temp(c);
                }
                let mut args = self.stack.split_off(at);
                let (f, it) = (args[0], args[1]);
                args.clear();
                self.native_over(Lazy::Map, it, f, 0, 0, None, line)?;
                Ok(None)
            }
            WhpFn::ArrayFilter => {
                let lazy = (1..=3).contains(&argc)
                    && matches!(given(self, 0), Some(Value::Object(_)))
                    && given(self, 0).is_some_and(|v| self.walkable(v))
                    && match given(self, 1) {
                        None | Some(Value::Null) => true,
                        Some(f) => self.whp_callable(f, line)?,
                    }
                    && matches!(given(self, 2), None | Some(Value::Int(_)));
                if !lazy {
                    return self.forward(callbacks::Back::Filter, at, cells, line);
                }
                for (_, c) in cells {
                    self.blocks.release_cell_temp(c);
                }
                let args = self.stack.split_off(at);
                let it = args[0];
                let f = args.get(1).copied().unwrap_or(Value::Null);
                let mode = match args.get(2) {
                    Some(&Value::Int(m)) => m,
                    _ => 0,
                };
                self.native_over(Lazy::Filter, it, f, mode, 0, None, line)?;
                Ok(None)
            }
        }
    }

    /// An old name's call that PHP's built-in answers: the built-in's own, made inside the twin.
    fn forward(
        &mut self,
        back: callbacks::Back,
        at: usize,
        cells: Vec<(u32, CellRef)>,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        self.forwarding = true;
        let r = self.back_begins(back, at, cells, line);
        self.forwarding = false;
        r
    }

    /// A call of closure `c`, which `Whp\map()`, `Whp\filter()` or `Whp\take()` made, its
    /// arguments on the stack from `at`, the closure under them, which stays there where `keep`.
    pub(super) fn whp_apply(
        &mut self,
        c: ObjRef,
        at: usize,
        keep: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let args = self.stack.split_off(at);
        let shown = "a Whp\\ function's closure given";
        let why = match args.first() {
            None => Some(format!(
                "{shown} no iterable, which PHP throws for through the twin"
            )),
            Some(&v) if !self.walkable(v) => Some(format!(
                "{shown} something not iterable, which PHP throws for through the twin"
            )),
            _ => None,
        };
        if let Some(why) = why {
            self.whp_release(args);
            return Err(Refusal::at(why, line));
        }
        let Some(Target::Whp(lazy)) = self.blocks.closure(c).map(|x| x.target) else {
            unreachable!("a Whp\\ function's closure")
        };
        let option = self
            .blocks
            .closure_slot(c, 0)
            .map_or(Value::Null, |s| self.blocks.deref(s));
        let mut args = args.into_iter();
        let it = args.next().expect("an iterable");
        self.whp_release(args.collect());
        let left = match option {
            Value::Int(n) if lazy == Lazy::Take => n,
            _ => 0,
        };
        self.blocks.share(option);
        self.native_over(lazy, it, option, 0, left, Some(c), line)?;
        if !keep {
            let at = self.stack.len() - 2;
            let base = self.stack.remove(at);
            self.blocks.release_temp(base);
        }
        Ok(())
    }

    /// Pushes a new generator of `lazy` over `it` with `option` (its callable, or its count),
    /// one holder of each: `filter`'s `mode`, `take`'s `left`, and the closure it runs where one
    /// made it.
    #[allow(clippy::too_many_arguments)]
    fn native_over(
        &mut self,
        lazy: Lazy,
        it: Value,
        option: Value,
        mode: i64,
        left: i64,
        closure: Option<ObjRef>,
        line: u32,
    ) -> Result<(), Refusal> {
        if self.plugin_iterates(it) {
            self.blocks.release_temp(it);
            self.blocks.release_temp(option);
            return Err(Refusal::at(PLUGIN_WALK, line));
        }
        let state = Native {
            lazy,
            mode,
            left,
            pos: 0,
            step: Step::Begin,
            run: None,
        };
        self.calls += 1;
        let frame = crate::block::frame_memory(0, FRAME_VARS, FRAME_TEMPS);
        let o = self
            .blocks
            .native_made(HELD, Box::new(state), self.calls, frame);
        self.hold(o, SRC, it);
        self.hold(o, CB, option);
        if let Some(c) = closure {
            self.blocks.share(Value::Object(c));
            self.hold(o, GEN_CLOSURE, Value::Object(c));
        }
        self.stack.push(Value::Object(o));
        Ok(())
    }

    /// Resumes generator `o`, a `Whp\` function's, not running and not finished, with `input`,
    /// the frame under it wanting `want`: its step runs as the machine's next turn.
    pub(super) fn native_resume(
        &mut self,
        o: ObjRef,
        input: Input,
        want: Want,
        via: Option<(&'static [u8], Option<Value>)>,
        line: u32,
    ) -> Result<(), Refusal> {
        match input {
            Input::Throw(t) => {
                self.blocks.release(Value::Object(t));
                return Err(Refusal::at(THROWN_IN, line));
            }
            // What is sent in, the twin's `yield` lets go.
            Input::Send(v) | Input::Complete(v) => self.blocks.release_temp(v),
            Input::Close | Input::Closed | Input::Start | Input::Next => {}
        }
        let collected = self.drives.last().is_some_and(|d| d.collecting());
        self.blocks.share(Value::Object(o));
        if let Some((_, Some(v))) = via {
            self.blocks.share(v);
        }
        let g = self.blocks.generator_mut(o).expect("a generator");
        if g.state == State::Suspended {
            g.past_first = true;
        }
        g.state = State::Running;
        self.native(o).run = Some(GenRun {
            obj: o,
            want,
            closing: false,
            via,
            collected,
        });
        self.after_native(o, line);
        Ok(())
    }

    /// A turn of generator `o`'s step: what the call it waited on gave is on the stack.
    pub(super) fn native_step(&mut self, o: ObjRef, line: u32) -> Result<Flow, Refusal> {
        self.blocks.native_lists(o);
        let step = self.native(o).step;
        match step {
            Step::Begin => {
                let n = self.native(o);
                if n.lazy == Lazy::Take && n.left <= 0 {
                    return self.native_finish(o, line);
                }
                let it = self.slot_value(o, SRC);
                self.blocks.share(it);
                match it {
                    Value::Array(_) => {
                        self.hold(o, WALK, it);
                        self.native_pull(o, line)
                    }
                    _ => self.native_walk(o, it, line),
                }
            }
            Step::Resumed => {
                let n = self.native(o);
                if n.lazy == Lazy::Take {
                    n.left -= 1;
                    if n.left <= 0 {
                        return self.native_finish(o, line);
                    }
                }
                match self.slot_value(o, WALK) {
                    Value::Array(_) => self.native_pull(o, line),
                    _ => self.native_ask(o, b"next", false, Step::Moved, line),
                }
            }
            Step::Aggregated => {
                let it = self.pop();
                if self.own_object(it, b"iterator").is_none() {
                    self.blocks.release_temp(it);
                    return Err(Refusal::at(
                        "a Whp\\ function's generator over an IteratorAggregate whose getIterator() gives no Iterator",
                        line,
                    ));
                }
                self.native_walk(o, it, line)
            }
            Step::Rewound | Step::Moved => match self.slot_value(o, WALK) {
                // A generator answers `valid()`, `current()` and `key()` from what it yielded
                // last, as its own methods do, so they are read at once.
                Value::Object(g) if self.blocks.generator(g).is_some() => {
                    if let Some(s) = self.blocks.take_generator_slot(o, AGG) {
                        self.blocks.release_slot_temp(s);
                    }
                    if self.finished(g) {
                        return self.native_finish(o, line);
                    }
                    let (v, k) = (self.yielded(g, VALUE), self.yielded(g, KEY));
                    self.blocks.share(v);
                    self.hold(o, V, v);
                    self.blocks.share(k);
                    let v = self.slot_value(o, V);
                    self.blocks.share(v);
                    self.native_element(o, k, v, line)
                }
                _ => self.native_ask(o, b"valid", true, Step::Valid, line),
            },
            Step::Valid => {
                let r = self.pop();
                let valid = truthy(&self.blocks, r, line);
                self.blocks.release_temp(r);
                // The aggregate that gave the iterator is let go once its first `valid()` has
                // answered.
                if let Some(s) = self.blocks.take_generator_slot(o, AGG) {
                    self.blocks.release_slot_temp(s);
                }
                match valid? {
                    true => self.native_ask(o, b"current", true, Step::Current, line),
                    false => self.native_finish(o, line),
                }
            }
            Step::Current => {
                let v = self.pop();
                self.hold(o, V, v);
                self.native_ask(o, b"key", true, Step::Key, line)
            }
            Step::Key => {
                let k = self.pop();
                let v = self.slot_value(o, V);
                self.blocks.share(v);
                self.native_element(o, k, v, line)
            }
            Step::Called => {
                let r = self.pop();
                match self.native(o).lazy {
                    Lazy::Filter => {
                        let keep = truthy(&self.blocks, r, line);
                        self.blocks.release_temp(r);
                        match keep? {
                            true => {
                                let (k, v) = (self.slot_value(o, K), self.slot_value(o, V));
                                self.blocks.share(k);
                                self.blocks.share(v);
                                self.native_yield(o, k, v, line)
                            }
                            false => self.native_next(o, line),
                        }
                    }
                    _ => {
                        let k = self.slot_value(o, K);
                        self.blocks.share(k);
                        self.native_yield(o, k, r, line)
                    }
                }
            }
        }
    }

    /// The walk of generator `o` over object `it`, one holder of it: an iterator from
    /// `rewind()`, with the object PHP makes for the walk; an aggregate's iterator first.
    fn native_walk(&mut self, o: ObjRef, it: Value, line: u32) -> Result<Flow, Refusal> {
        if self.plugin_iterates(it) {
            self.blocks.release_temp(it);
            return Err(Refusal::at(PLUGIN_WALK, line));
        }
        if self.own_object(it, b"iterator").is_some() {
            self.hold(o, WALK, it);
            let keeper = self.keeper();
            self.hold(o, KEEPER, Value::Object(keeper));
            return self.native_ask(o, b"rewind", false, Step::Rewound, line);
        }
        // An aggregate: the walk holds it until its iterator's first `valid()` has answered.
        self.hold(o, AGG, it);
        self.dup(it);
        self.native(o).step = Step::Aggregated;
        self.after_native(o, line);
        self.call_own(b"getiterator", 0, true, line)?;
        Ok(Flow::Go)
    }

    /// Calls method `key` of what generator `o` walks, its value kept where `keep`, and goes on
    /// at `then` once it has returned.
    fn native_ask(
        &mut self,
        o: ObjRef,
        key: &[u8],
        keep: bool,
        then: Step,
        line: u32,
    ) -> Result<Flow, Refusal> {
        let it = self.slot_value(o, WALK);
        self.dup(it);
        self.native(o).step = then;
        self.after_native(o, line);
        self.call_own(key, 0, keep, line)?;
        Ok(Flow::Go)
    }

    /// Generator `o` takes the next element of the array it walks, or ends.
    fn native_pull(&mut self, o: ObjRef, line: u32) -> Result<Flow, Refusal> {
        let Value::Array(a) = self.slot_value(o, WALK) else {
            unreachable!("an array walked")
        };
        let mut pos = self.native(o).pos;
        let next = loop {
            let (entry, n) = self.blocks.at(a, pos);
            if pos >= n {
                break None;
            }
            pos += 1;
            if let Some(e) = entry {
                break Some(e);
            }
        };
        self.native(o).pos = pos;
        match next {
            None => self.native_finish(o, line),
            Some((k, v)) => {
                self.blocks.share(v);
                self.hold(o, V, v);
                let v = self.slot_value(o, V);
                self.blocks.share(v);
                self.native_element(o, k.value(), v, line)
            }
        }
    }

    /// Generator `o` takes the next element of what it walks.
    fn native_next(&mut self, o: ObjRef, line: u32) -> Result<Flow, Refusal> {
        match self.slot_value(o, WALK) {
            Value::Array(_) => self.native_pull(o, line),
            _ => self.native_ask(o, b"next", false, Step::Moved, line),
        }
    }

    /// Generator `o` has an element, `k` and `v`, one holder of each: its stage gives it on,
    /// calls its callable, or yields it.
    fn native_element(
        &mut self,
        o: ObjRef,
        k: Value,
        v: Value,
        line: u32,
    ) -> Result<Flow, Refusal> {
        self.hold(o, K, k);
        self.blocks.release_temp(v);
        let (k, v) = (self.slot_value(o, K), self.slot_value(o, V));
        let f = self.slot_value(o, CB);
        let (lazy, mode) = {
            let n = self.native(o);
            (n.lazy, n.mode)
        };
        match lazy {
            Lazy::Take => {
                self.blocks.share(k);
                self.blocks.share(v);
                self.native_yield(o, k, v, line)
            }
            Lazy::Filter if matches!(f, Value::Null) => {
                if truthy(&self.blocks, v, line)? {
                    self.blocks.share(k);
                    self.blocks.share(v);
                    self.native_yield(o, k, v, line)
                } else {
                    self.native_next(o, line)
                }
            }
            Lazy::Filter => {
                let args = match mode {
                    2 => vec![k],
                    1 => vec![v, k],
                    _ => vec![v],
                };
                self.native_call(o, f, args, line)
            }
            Lazy::Map => self.native_call(o, f, vec![v], line),
        }
    }

    /// Calls `callable` with `args` for generator `o`, as the twin's `$f($v)` calls it: a call of
    /// a value, its arguments passed by value; the step goes on once it has returned.
    fn native_call(
        &mut self,
        o: ObjRef,
        callable: Value,
        args: Vec<Value>,
        line: u32,
    ) -> Result<Flow, Refusal> {
        self.dup(callable);
        self.find_value(Via::Value, line)?;
        let argc = args.len();
        if (0..argc).any(|n| self.takes_ref(n as u32)) {
            return Err(Refusal::at(
                "a callable taking by reference what a Whp\\ function's generator passes it",
                line,
            ));
        }
        for v in args {
            self.dup(v);
        }
        self.native(o).step = Step::Called;
        let frames = self.frames.len();
        self.after_native(o, line);
        self.entering.by_builtin = true;
        let name = self.found_name();
        let called = self.call(name, argc, false, false, line);
        self.entering.by_builtin = false;
        let called = called?;
        if self.frames.len() > frames {
            self.frame().inner = Inner::Keep;
        }
        Ok(match called {
            Some(w) => Flow::Wait(w),
            None => Flow::Go,
        })
    }

    /// Generator `o` yields `v` under `k`, one holder of each, and stops: the frame that resumed
    /// it is given what it wants.
    fn native_yield(&mut self, o: ObjRef, k: Value, v: Value, line: u32) -> Result<Flow, Refusal> {
        self.hold(o, VALUE, v);
        self.hold(o, KEY, k);
        self.blocks.native_unlists(o);
        self.blocks.generator_mut(o).expect("a generator").state = State::Suspended;
        let n = self.native(o);
        n.step = Step::Resumed;
        let r = n.run.take().expect("what the frame that resumed it wants");
        self.answer(r, line)?;
        self.release_run(&r);
        Ok(Flow::Go)
    }

    /// Generator `o` ends: what its walk holds goes, then its variables, in the twin's order, and
    /// the frame that resumed it is given what it wants.
    fn native_finish(&mut self, o: ObjRef, line: u32) -> Result<Flow, Refusal> {
        let r = self
            .native(o)
            .run
            .take()
            .expect("what the frame that resumed it wants");
        for n in [WALK, AGG, KEEPER] {
            if let Some(s) = self.blocks.take_generator_slot(o, n) {
                self.blocks.release_slot_temp(s);
            }
        }
        for n in [SRC, CB, K, V] {
            if let Some(s) = self.blocks.take_generator_slot(o, n) {
                self.blocks.release_slot_held(s);
            }
        }
        self.calls += 1;
        self.blocks
            .generator_finishes(o, Some(Value::Null), self.calls);
        self.answer(r, line)?;
        self.release_run(&r);
        Ok(Flow::Go)
    }

    /// The step of generator `o` waited on a call a throw or an `exit` left: the generator
    /// stops where it stood, and the machine lets go of its holds.
    pub(super) fn give_up_native(&mut self, o: ObjRef) {
        self.blocks.native_unlists(o);
        if let Some(g) = self.blocks.generator_mut(o) {
            g.state = State::Suspended;
        }
        if let Some(r) = self.native(o).run.take() {
            self.release_run(&r);
        }
    }

    /// The machine's holds the `Whp\` functions' generators running keep, for the audit: each
    /// generator, the argument of the method that resumed it, and what it is to be given once it
    /// begins.
    #[cfg(feature = "count")]
    pub(super) fn native_roots(&self) -> Vec<Value> {
        let mut out = Vec::new();
        for d in &self.drives {
            let Some(o) = d.native() else { continue };
            let Some(r) = self
                .blocks
                .generator(o)
                .and_then(|g| g.saved.as_ref())
                .and_then(|s| s.downcast_ref::<Native>())
                .and_then(|n| n.run)
            else {
                continue;
            };
            out.push(Value::Object(r.obj));
            if let Some((_, Some(v))) = r.via {
                out.push(v);
            }
            match r.want {
                Want::SendLater(v) => out.push(v),
                Want::ThrowLater(t) => out.push(Value::Object(t)),
                _ => {}
            }
        }
        out
    }

    /// Whether a `Whp\` function's work is under way: a generator's step waiting on a call, or
    /// an old name's built-in.
    pub(super) fn inside_whp(&self) -> bool {
        self.forwarding
            || self.drives.iter().any(|d| d.native().is_some())
            || self.backs.iter().any(|b| b.whp)
    }

    /// Whether value `v` is a closure or a generator a `Whp\` function made, or a first-class
    /// callable of one.
    pub(super) fn is_whp_value(&self, v: Value) -> bool {
        is_whp_value(&self.blocks, v)
    }
}

/// Whether value `v` is a closure or a generator a `Whp\` function made, or a first-class callable
/// of one, which PHP describes by the file the twin is installed in.
pub(crate) fn is_whp_value(b: &Blocks, v: Value) -> bool {
    let Value::Object(o) = v else {
        return false;
    };
    if b.is_native(o) {
        return true;
    }
    match b.closure(o).map(|c| c.target) {
        Some(Target::Whp(_)) => true,
        Some(Target::Builtin(name)) => key(name).is_some(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::TWIN_LINES;

    #[test]
    fn the_twins_throwing_lines_are_where_its_code_has_them() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../php/functions.php");
        let src = std::fs::read_to_string(path).unwrap();
        let line = |n: u32| src.lines().nth(n as usize - 1).unwrap_or_default().trim();
        assert!(line(TWIN_LINES[0]).starts_with("function map("));
        assert!(line(TWIN_LINES[1]).starts_with("function filter("));
        assert_eq!(line(TWIN_LINES[2]), "return \\array_map(...$args);");
        assert_eq!(line(TWIN_LINES[3]), "return \\array_filter(...$args);");
    }
}
