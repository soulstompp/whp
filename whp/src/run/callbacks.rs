// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's built-ins that call a callable back: `array_map`, `array_filter`, `array_reduce`,
//! `array_walk`, `array_walk_recursive`, `usort`, `uasort`, `uksort`, `preg_replace_callback` and
//! `preg_replace_callback_array`; the functions `register_shutdown_function()` registers, run as
//! the request's end begins; and the handler `set_exception_handler()` sets, which takes a
//! throwable no frame caught.
//!
//! Each call of a callable is a frame like any other, made as the machine makes the calls of an
//! instruction ([`super::drive`]): the built-in's arguments stay on the operand stack, with what
//! it is making above them, and where it stands is kept until its callable's call returns. So a
//! callable that waits stops the request there, and a throw out of it unwinds into the frame
//! that called the built-in.
//!
//! A sort takes a comparison callback only where the callback writes nothing outside itself,
//! prints nothing and calls only what does neither, judged from its code, and where its answers
//! over every ordered pair of the array form an order: the array is then put in that order,
//! equal elements as they stood.

use super::*;
use crate::compile::{Op, Root, Via};

/// What a sort meets whose comparison callback may write, print or call something that does.
pub(super) const NOT_SILENT: &str =
    "a comparison callback that is not silent: it writes outside itself, prints, or calls what may";
/// What a sort meets whose comparison callback's answers are not an order.
const NOT_AN_ORDER: &str = "a comparison callback whose answers are not an order";
/// What a sort meets whose comparison callback throws or raises a message while whp asks it.
pub(super) const CHECKED_SPEAKS: &str =
    "a comparison callback that throws or raises a message while whp checks its answers";
/// What a sort meets whose comparison callback answers with a bool, which PHP deprecates.
const BOOL_ANSWER: &str = "a comparison callback answering with a bool, which PHP deprecates";
/// The most elements a sort takes with a callback: past them, checking every pair costs more
/// than the round has priced.
const MOST_SORTED: usize = 256;

/// A function `register_shutdown_function()` registered: the callable as the page gave it and
/// its arguments, and what it calls, found where it was registered: the function, the name it
/// was found by, the object under the call's arguments, and the `$this` a method named through
/// `::` takes from the scope that registered it, which it holds.
#[derive(Clone)]
pub(super) struct Shutdown {
    given: Value,
    args: Vec<Value>,
    callee: Callee,
    name: &'static [u8],
    base: Option<Value>,
    this: Option<ObjRef>,
}

/// The built-ins that call a callable back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Back {
    Map,
    Filter,
    Reduce,
    Walk,
    WalkRecursive,
    Usort,
    Uasort,
    Uksort,
    Replace,
    ReplaceArray,
}

impl Back {
    /// The one PHP's lowercased `key` names.
    pub(super) fn named(key: &[u8]) -> Option<Back> {
        Some(match key {
            b"array_map" => Back::Map,
            b"array_filter" => Back::Filter,
            b"array_reduce" => Back::Reduce,
            b"array_walk" => Back::Walk,
            b"array_walk_recursive" => Back::WalkRecursive,
            b"usort" => Back::Usort,
            b"uasort" => Back::Uasort,
            b"uksort" => Back::Uksort,
            b"preg_replace_callback" => Back::Replace,
            b"preg_replace_callback_array" => Back::ReplaceArray,
            _ => return None,
        })
    }

    pub(super) fn name(self) -> &'static [u8] {
        match self {
            Back::Map => b"array_map",
            Back::Filter => b"array_filter",
            Back::Reduce => b"array_reduce",
            Back::Walk => b"array_walk",
            Back::WalkRecursive => b"array_walk_recursive",
            Back::Usort => b"usort",
            Back::Uasort => b"uasort",
            Back::Uksort => b"uksort",
            Back::Replace => b"preg_replace_callback",
            Back::ReplaceArray => b"preg_replace_callback_array",
        }
    }

    /// The position of the variable it takes by reference.
    fn by_ref_at(self) -> Option<u32> {
        match self {
            Back::Walk | Back::WalkRecursive | Back::Usort | Back::Uasort | Back::Uksort => Some(0),
            Back::Replace => Some(4),
            Back::ReplaceArray => Some(3),
            Back::Map | Back::Filter | Back::Reduce => None,
        }
    }

    /// Whether it takes position `n` by reference.
    pub(super) fn takes(self, n: u32) -> bool {
        self.by_ref_at() == Some(n)
    }

    fn sorts(self) -> bool {
        matches!(self, Back::Usort | Back::Uasort | Back::Uksort)
    }
}

/// `register_shutdown_function()`, `set_exception_handler()` and `restore_exception_handler()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Handlers {
    Shutdown,
    Set,
    Restore,
}

impl Handlers {
    pub(super) fn named(key: &[u8]) -> Option<Handlers> {
        Some(match key {
            b"register_shutdown_function" => Handlers::Shutdown,
            b"set_exception_handler" => Handlers::Set,
            b"restore_exception_handler" => Handlers::Restore,
            _ => return None,
        })
    }
}

/// Where a built-in calling back stands. Its arguments lie on the stack from `at`, `argc` of
/// them, and what it makes lies above them: the array it makes, the carry it reduces, the array
/// it sorts held while it is asked about, or the list of matches it replaces.
pub(super) struct Backing {
    back: Back,
    /// The frames there were when it began: its callable's frames are above them.
    pub(super) base: usize,
    at: usize,
    argc: usize,
    /// The variable it took by reference, and whether it holds it (a walk holds its own).
    cell: Option<CellRef>,
    holds_cell: bool,
    /// The next position of each array it walks, and the key of the element whose call is
    /// under way.
    poss: Vec<usize>,
    key: Option<Key>,
    /// How many calls it has made, and how many it will make where it knows.
    made: usize,
    calls: usize,
    /// `array_filter`'s mode.
    mode: i64,
    /// The walks over arrays it holds, `array_walk_recursive`'s inner ones among them.
    walks: usize,
    /// A sort's elements, or keys for `uksort`, and the answers to each ordered pair, by the
    /// first's place times their count and the second's.
    things: Vec<Value>,
    answers: Vec<i8>,
    /// A replacing's subject, what it has made of it, the spans of its matches, how far into
    /// the subject it has come, how many it replaced, and the pattern it is on.
    subject: Vec<u8>,
    out: Vec<u8>,
    spans: Vec<(usize, usize)>,
    upto: usize,
    count: usize,
    pattern: usize,
    /// Whether a `Whp\` old name gave way to it.
    pub(super) whp: bool,
}

impl Backing {
    fn new(back: Back, base: usize, at: usize, argc: usize) -> Self {
        Backing {
            whp: false,
            back,
            base,
            at,
            argc,
            cell: None,
            holds_cell: false,
            poss: Vec::new(),
            key: None,
            made: 0,
            calls: 0,
            mode: 0,
            walks: 0,
            things: Vec::new(),
            answers: Vec::new(),
            subject: Vec::new(),
            out: Vec::new(),
            spans: Vec::new(),
            upto: 0,
            count: 0,
            pattern: 0,
        }
    }

    /// Whether it is a sort asking its callback about its elements.
    fn checking(&self) -> bool {
        self.back.sorts() && self.calls > 0
    }
}

/// What a trace shows beside a call PHP's own code made: no line for the call, and, for one a
/// built-in made, the built-in after it, with its arguments.
pub(super) enum ShownBy {
    Internal,
    Builtin(&'static [u8], Vec<Value>),
}

/// The built-ins a comparison callback may call: none writes or prints.
const SILENT_BUILTINS: &[&[u8]] = &[
    b"abs",
    b"array_key_first",
    b"array_key_last",
    b"array_keys",
    b"array_product",
    b"array_search",
    b"array_slice",
    b"array_sum",
    b"array_values",
    b"bin2hex",
    b"boolval",
    b"ceil",
    b"chr",
    b"count",
    b"crc32",
    b"dechex",
    b"explode",
    b"floatval",
    b"floor",
    b"fmod",
    b"gettype",
    b"hexdec",
    b"implode",
    b"in_array",
    b"intdiv",
    b"intval",
    b"is_array",
    b"is_bool",
    b"is_float",
    b"is_int",
    b"is_null",
    b"is_numeric",
    b"is_object",
    b"is_scalar",
    b"is_string",
    b"join",
    b"lcfirst",
    b"levenshtein",
    b"ltrim",
    b"max",
    b"mb_strlen",
    b"mb_strtolower",
    b"mb_strtoupper",
    b"mb_substr",
    b"md5",
    b"min",
    b"ord",
    b"pow",
    b"round",
    b"rtrim",
    b"sha1",
    b"sizeof",
    b"sprintf",
    b"sqrt",
    b"str_contains",
    b"str_ends_with",
    b"str_pad",
    b"str_repeat",
    b"str_starts_with",
    b"strcasecmp",
    b"strcmp",
    b"stripos",
    b"strlen",
    b"strnatcasecmp",
    b"strnatcmp",
    b"strncasecmp",
    b"strncmp",
    b"strpos",
    b"strrev",
    b"strrpos",
    b"strtolower",
    b"strtoupper",
    b"strval",
    b"substr",
    b"trim",
    b"ucfirst",
    b"version_compare",
];

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Whether a sort is asking its comparison callback about its elements, with frames above
    /// `depth` of them: a call made there, or a throw or a message there, is the callback's.
    pub(super) fn checking_above(&self, depth: usize) -> bool {
        self.backs.iter().any(|b| b.checking() && depth > b.base)
    }

    /// What a trace shows of the call at depth `i`, one PHP's own code made: a built-in's
    /// calling back, or an iterator's method `iterator_to_array()` or `iterator_count()` calls,
    /// with that built-in after it; a shutdown function's or the exception handler's, alone.
    pub(super) fn called_by(&self, i: usize) -> Option<ShownBy> {
        let n = self.drives.iter().position(|d| d.base == i)?;
        let d = &self.drives[n];
        if d.backing() {
            let k = self.drives[..=n].iter().filter(|d| d.backing()).count() - 1;
            let b = self.backs.get(k)?;
            let mut args = self.stack[b.at..b.at + b.argc].to_vec();
            if let (Some(c), Some(p)) = (b.cell, b.back.by_ref_at())
                && let Some(s) = args.get_mut(p as usize)
            {
                *s = self.blocks.cell_value(c);
            }
            return Some(ShownBy::Builtin(b.back.name(), args));
        }
        if let Some((name, at, argc, extra)) = d.shown_call() {
            let mut args = self.stack[at..at + argc].to_vec();
            args.extend(extra);
            return Some(ShownBy::Builtin(name, args));
        }
        if d.excepted() || d.shutting() {
            return Some(ShownBy::Internal);
        }
        None
    }

    /// The trace's entry for the built-in `by` names, called from frame `caller`.
    pub(super) fn back_entry(
        &mut self,
        trace: ArrayRef,
        caller: Option<Frame>,
        by: ShownBy,
        ignore_args: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let ShownBy::Builtin(name, given) = by else {
            return Ok(());
        };
        let d = self.blocks.current_block();
        let key = |k: &'static [u8]| Key::Str(Str::Page(k));
        let entry = self.blocks.new_array(d);
        if let Some(c) = caller {
            let at = c.code.lines[c.pc.saturating_sub(1)];
            self.blocks.set(
                entry,
                key(b"file"),
                Value::Str(Str::Page(&c.page.path)),
                line,
            )?;
            self.blocks
                .set(entry, key(b"line"), Value::Int(at as i64), line)?;
        }
        self.blocks
            .set(entry, key(b"function"), Value::Str(Str::Page(name)), line)?;
        if !ignore_args {
            let args = self.blocks.new_array(d);
            for v in given {
                self.blocks.share(v);
                self.blocks.push(args, v, line)?;
            }
            self.blocks
                .set(entry, key(b"args"), Value::Array(args), line)?;
        }
        self.blocks
            .push(trace, Value::Array(entry), line)
            .map(|_| ())
    }

    // -----------------------------------------------------------------------------------------
    // The built-ins calling back

    /// What PHP throws for a built-in's arguments, thrown inside its call, its arguments on the
    /// stack from `at` and the variable it took by reference, `cell`, let go.
    fn back_throws(
        &mut self,
        back: Back,
        at: usize,
        cell: Option<CellRef>,
        m: String,
        class: &'static [u8],
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let mut shown: Vec<Value> = self.stack[at..].to_vec();
        if let (Some(c), Some(p)) = (cell, back.by_ref_at())
            && let Some(s) = shown.get_mut(p as usize)
        {
            *s = self.blocks.cell_value(c);
        }
        self.throw_named(
            Refusal::throws(class, m, line),
            Some((None, back.name(), &shown)),
            line,
        )?;
        if let Some(c) = cell {
            self.blocks.release_cell_temp(c);
        }
        for v in self.stack.split_off(at) {
            self.blocks.release_temp(v);
        }
        Ok(None)
    }

    /// Why `v` is no callback, in PHP's words, where it is none.
    fn not_callback(&self, v: Value, line: u32) -> Result<Option<String>, Refusal> {
        self.callable_reason(v, line)
    }

    /// The call of built-in `back`, its arguments on the stack from `at`, the variables it takes
    /// by reference in `cells`: its arguments checked, and its first callable's call made.
    pub(super) fn back_begins(
        &mut self,
        back: Back,
        at: usize,
        cells: Vec<(u32, CellRef)>,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let argc = self.stack.len() - at;
        let name = String::from_utf8_lossy(back.name()).into_owned();
        let cell = back
            .by_ref_at()
            .and_then(|p| cells.iter().find(|&&(n, _)| n == p).map(|&(_, c)| c));
        for &(n, c) in &cells {
            if Some(c) != cell || back.by_ref_at() != Some(n) {
                self.blocks.release_cell_temp(c);
            }
        }
        let (least, most) = match back {
            Back::Map => (2, usize::MAX),
            Back::Filter => (1, 3),
            Back::Reduce => (2, 3),
            Back::Walk | Back::WalkRecursive => (2, 3),
            Back::Usort | Back::Uasort | Back::Uksort => (2, 2),
            Back::Replace => (3, 6),
            Back::ReplaceArray => (2, 5),
        };
        if argc < least || argc > most {
            let (how, n) = match (least == most, argc < least) {
                (true, _) => ("exactly", least),
                (false, true) => ("at least", least),
                (false, false) => ("at most", most),
            };
            let s = if n == 1 { "" } else { "s" };
            let m = format!("{name}() expects {how} {n} argument{s}, {argc} given");
            return self.back_throws(back, at, cell, m, b"ArgumentCountError", line);
        }
        if back.by_ref_at().is_some_and(|p| (p as usize) < argc) && cell.is_none() {
            for v in self.stack.split_off(at) {
                self.blocks.release_temp(v);
            }
            return Err(Refusal::at(
                format!("{name}() given the variable it takes by reference other than by its name"),
                line,
            ));
        }
        let arg = |m: &Self, n: usize| m.stack[at + n];
        // The callable, and whether it may be null.
        let (cb_at, nullable) = match back {
            Back::Map => (Some(0), true),
            Back::Filter => (Some(1).filter(|&n| n < argc), true),
            Back::Reduce
            | Back::Walk
            | Back::WalkRecursive
            | Back::Usort
            | Back::Uasort
            | Back::Uksort
            | Back::Replace => (Some(1), false),
            Back::ReplaceArray => (None, false),
        };
        // The array it walks: given, or in the variable it takes.
        let array_at = match back {
            Back::Map => 1,
            Back::Replace | Back::ReplaceArray => usize::MAX,
            _ => 0,
        };
        // The arguments are checked in their order: the callable first where it comes first.
        let callback_first = cb_at.is_some_and(|n| n < array_at);
        for callback_now in [callback_first, !callback_first] {
            if !callback_now && array_at != usize::MAX {
                let v = match cell {
                    Some(c) if array_at == 0 && back.by_ref_at() == Some(0) => {
                        self.blocks.cell_value(c)
                    }
                    _ => arg(self, array_at),
                };
                if let Value::Object(_) = v
                    && matches!(back, Back::Walk | Back::WalkRecursive)
                {
                    if let Some(c) = cell {
                        self.blocks.release_cell_temp(c);
                    }
                    for v in self.stack.split_off(at) {
                        self.blocks.release_temp(v);
                    }
                    return Err(Refusal::at(
                        format!("{name}() over an object's properties"),
                        line,
                    ));
                }
                if !matches!(v, Value::Array(_)) {
                    let m = format!(
                        "{name}(): Argument #{} ($array) must be of type array, {} given",
                        array_at + 1,
                        String::from_utf8_lossy(&crate::types::given(&self.blocks, v))
                    );
                    return self.back_throws(back, at, cell, m, TYPE_ERROR, line);
                }
            }
            if let Some(n) = cb_at.filter(|_| callback_now) {
                let cb = arg(self, n);
                if !(nullable && matches!(cb, Value::Null))
                    && let Some(why) = self.not_callback(cb, line)?
                {
                    let or_null = if nullable { " or null" } else { "" };
                    let m = format!(
                        "{name}(): Argument #{} ($callback) must be a valid callback{or_null}, {why}",
                        n + 1
                    );
                    return self.back_throws(back, at, cell, m, TYPE_ERROR, line);
                }
            }
        }
        // `array_map`'s arrays after the first.
        if back == Back::Map {
            for n in 2..argc {
                let v = arg(self, n);
                if !matches!(v, Value::Array(_)) {
                    let m = format!(
                        "array_map(): Argument #{} must be of type array, {} given",
                        n + 1,
                        String::from_utf8_lossy(&crate::types::given(&self.blocks, v))
                    );
                    return self.back_throws(back, at, cell, m, TYPE_ERROR, line);
                }
            }
        }
        let mut b = Backing::new(back, self.frames.len(), at, argc);
        b.whp = self.forwarding;
        b.cell = cell;
        b.holds_cell = cell.is_some();
        let begun = match back {
            Back::Map => self.map_begins(&mut b, line),
            Back::Filter => self.filter_begins(&mut b, line),
            Back::Reduce => {
                let initial = if argc > 2 { arg(self, 2) } else { Value::Null };
                self.dup(initial);
                b.poss = vec![0];
                Ok(true)
            }
            Back::Walk | Back::WalkRecursive => self.walk_begins(&mut b, line),
            Back::Usort | Back::Uasort | Back::Uksort => self.sort_begins(&mut b, line),
            Back::Replace | Back::ReplaceArray => self.replace_begins(&mut b, line),
        };
        let calls = match begun {
            Ok(calls) => calls,
            Err(r) => {
                self.release_backing(b);
                return Err(r);
            }
        };
        self.backs.push(b);
        if !calls {
            return self.back_done(line).map(|()| None);
        }
        match self.back_next(line)? {
            Flow::Wait(w) => Ok(Some(w)),
            _ => Ok(None),
        }
    }

    /// Lets go of what a built-in calling back holds besides the stack: its variable.
    fn release_backing(&mut self, b: Backing) {
        if let (Some(c), true) = (b.cell, b.holds_cell) {
            self.blocks.release_cell_temp(c);
        }
        for _ in 0..b.walks {
            if let Some(w) = self.walks.pop() {
                self.end_walk(w);
            }
        }
    }

    /// Gives up the innermost built-in calling back, whose call a throw or an `exit` left; the
    /// stack it kept goes with the frame that called it.
    pub(super) fn give_up_back(&mut self) {
        if let Some(b) = self.backs.pop()
            && let (Some(c), true) = (b.cell, b.holds_cell)
        {
            self.blocks.release_cell_temp(c);
        }
    }

    /// `array_map`: its answer at once where it calls nothing, or the array it makes pushed.
    /// Gives back whether it calls its callable.
    fn map_begins(&mut self, b: &mut Backing, line: u32) -> Result<bool, Refusal> {
        let arrays: Vec<ArrayRef> = (1..b.argc)
            .map(|n| match self.stack[b.at + n] {
                Value::Array(a) => a,
                _ => unreachable!("an array, checked"),
            })
            .collect();
        let home = self.blocks.current_block();
        // With no callback, one array is its own answer, and several are zipped into lists.
        if matches!(self.stack[b.at], Value::Null) {
            if let [a] = arrays[..] {
                self.dup(Value::Array(a));
                return Ok(false);
            }
            let n = arrays
                .iter()
                .map(|&a| self.blocks.len(a))
                .max()
                .unwrap_or(0);
            let made = self.blocks.new_array(home);
            let lists: Vec<Vec<Value>> = arrays
                .iter()
                .map(|&a| self.blocks.entries(a).into_iter().map(|(_, v)| v).collect())
                .collect();
            for i in 0..n {
                let list = self.blocks.new_array(home);
                for values in &lists {
                    let v = values.get(i).copied().unwrap_or(Value::Null);
                    self.blocks.share(v);
                    self.blocks.push(list, v, line)?;
                }
                self.blocks.push(made, Value::Array(list), line)?;
            }
            self.stack.push(Value::Array(made));
            return Ok(false);
        }
        b.poss = vec![0; arrays.len()];
        b.calls = arrays
            .iter()
            .map(|&a| self.blocks.len(a))
            .max()
            .unwrap_or(0);
        let made = self.blocks.new_array(home);
        self.stack.push(Value::Array(made));
        Ok(b.calls > 0)
    }

    /// `array_filter`: with no callback, its answer at once; else the array it makes pushed.
    fn filter_begins(&mut self, b: &mut Backing, line: u32) -> Result<bool, Refusal> {
        let Value::Array(a) = self.stack[b.at] else {
            unreachable!("an array, checked")
        };
        let home = self.blocks.current_block();
        let made = self.blocks.new_array(home);
        let cb = if b.argc > 1 {
            self.stack[b.at + 1]
        } else {
            Value::Null
        };
        if matches!(cb, Value::Null) {
            for (k, v) in self.blocks.entries(a) {
                if truthy(&self.blocks, v, line)? {
                    self.blocks.copy_elem(a, k, made, line)?;
                }
            }
            self.stack.push(Value::Array(made));
            return Ok(false);
        }
        b.mode = match self.stack.get(b.at + 2) {
            None => 0,
            Some(&Value::Int(m)) => m,
            Some(_) => {
                self.blocks.release_temp(Value::Array(made));
                return Err(Refusal::at(
                    "array_filter() given a mode that is not an int",
                    line,
                ));
            }
        };
        b.poss = vec![0];
        self.stack.push(Value::Array(made));
        Ok(self.blocks.len(a) > 0)
    }

    /// `array_walk` and `array_walk_recursive`: the walk over the variable's array begun, by
    /// reference, holding the variable.
    fn walk_begins(&mut self, b: &mut Backing, _line: u32) -> Result<bool, Refusal> {
        let c = b.cell.expect("the variable walked");
        let Value::Array(a) = self.blocks.cell_value(c) else {
            unreachable!("an array, checked")
        };
        // The walk holds the variable now.
        b.holds_cell = false;
        self.walks.push(Walk {
            on: On::Array(a),
            pos: 0,
            cell: Some(c),
            keeper: None,
            aggregate: None,
        });
        b.walks = 1;
        self.stack.push(Value::Null);
        Ok(true)
    }

    /// `usort`, `uasort` and `uksort`: the array held while its callback is asked about every
    /// ordered pair of its elements, once the callback is judged silent. One of fewer than two
    /// elements is sorted at once, its callback never called.
    fn sort_begins(&mut self, b: &mut Backing, line: u32) -> Result<bool, Refusal> {
        let c = b.cell.expect("the variable sorted");
        let Value::Array(a) = self.blocks.cell_value(c) else {
            unreachable!("an array, checked")
        };
        let by_key = b.back == Back::Uksort;
        b.things = self
            .blocks
            .slots(a)
            .into_iter()
            .map(|(k, s)| {
                if by_key {
                    k.value()
                } else {
                    self.blocks.deref(s)
                }
            })
            .collect();
        let n = b.things.len();
        if n < 2 {
            self.stack.push(Value::Null);
            return Ok(false);
        }
        if n > MOST_SORTED {
            return Err(Refusal::at(
                format!(
                    "{}() of more than {MOST_SORTED} elements, whose answers whp does not check yet",
                    String::from_utf8_lossy(b.back.name())
                ),
                line,
            ));
        }
        if !self.silent(self.stack[b.at + 1], line) {
            return Err(Refusal::at(NOT_SILENT, line));
        }
        b.answers = vec![0; n * n];
        b.calls = n * (n - 1);
        self.dup(Value::Array(a));
        Ok(true)
    }

    /// `preg_replace_callback()` and `preg_replace_callback_array()`: the first pattern's
    /// matches found, their list pushed; none where there are none.
    fn replace_begins(&mut self, b: &mut Backing, line: u32) -> Result<bool, Refusal> {
        let name = String::from_utf8_lossy(b.back.name()).into_owned();
        let subject_at = if b.back == Back::Replace { 2 } else { 1 };
        b.subject = match self.stack[b.at + subject_at] {
            Value::Array(_) => {
                return Err(Refusal::at(
                    format!("{name}() given an array of subjects"),
                    line,
                ));
            }
            v => match text_piece(&self.blocks, v, line)? {
                Piece::Str(s) => self.blocks.bytes(s).to_vec(),
                Piece::Text(t) => t.bytes().to_vec(),
            },
        };
        let int_at = |m: &Self, n: usize, default: i64| -> Result<i64, Refusal> {
            match m.stack.get(b.at + n) {
                None => Ok(default),
                Some(&Value::Int(i)) => Ok(i),
                Some(_) => Err(Refusal::at(
                    format!("{name}() given a limit or flags not an int"),
                    line,
                )),
            }
        };
        let (limit_at, flags_at) = if b.back == Back::Replace {
            (3, 5)
        } else {
            (2, 4)
        };
        b.mode = int_at(self, flags_at, 0)?;
        let limit = int_at(self, limit_at, -1)?;
        b.made = usize::try_from(limit).unwrap_or(usize::MAX);
        match b.back {
            Back::Replace => {
                if matches!(self.stack[b.at], Value::Array(_)) {
                    return Err(Refusal::at(
                        format!("{name}() given an array of patterns"),
                        line,
                    ));
                }
            }
            _ => {
                let Value::Array(pairs) = self.stack[b.at] else {
                    return Err(Refusal::at(
                        format!("{name}() given patterns not in an array"),
                        line,
                    ));
                };
                for (k, cb) in self.blocks.entries(pairs) {
                    if !matches!(k, Key::Str(_)) || self.not_callback(cb, line)?.is_some() {
                        return Err(Refusal::at(
                            format!("{name}() given a pattern or a callback PHP does not take"),
                            line,
                        ));
                    }
                }
            }
        }
        self.stack.push(Value::Null);
        self.next_pattern(b, line)
    }

    /// The matches of the next pattern a replacing has, in the subject as it stands: their list
    /// in place of the last pattern's. Gives back whether there is one to call back for.
    fn next_pattern(&mut self, b: &mut Backing, line: u32) -> Result<bool, Refusal> {
        loop {
            let pattern = match b.back {
                Back::Replace if b.pattern == 0 => Some(self.stack[b.at]),
                Back::Replace => None,
                _ => {
                    let Value::Array(pairs) = self.stack[b.at] else {
                        unreachable!("an array, checked")
                    };
                    self.blocks
                        .entries(pairs)
                        .get(b.pattern)
                        .map(|&(k, _)| k.value())
                }
            };
            let Some(pattern) = pattern else {
                return Ok(false);
            };
            b.pattern += 1;
            let pattern = match text_piece(&self.blocks, pattern, line)? {
                Piece::Str(s) => self.blocks.bytes(s).to_vec(),
                Piece::Text(t) => t.bytes().to_vec(),
            };
            let limit = (b.made != usize::MAX).then_some(b.made);
            let subject = std::mem::take(&mut b.subject);
            let found = builtins::callback_matches(
                &mut self.blocks,
                (&pattern, &subject),
                limit,
                b.mode,
                line,
            );
            b.subject = subject;
            let Some((list, spans)) = found? else {
                return Err(Refusal::at(
                    format!(
                        "{}() of a subject PHP's PCRE does not take",
                        String::from_utf8_lossy(b.back.name())
                    ),
                    line,
                ));
            };
            let top = self.stack.len() - 1;
            let old = std::mem::replace(&mut self.stack[top], Value::Array(list));
            self.blocks.release_temp(old);
            b.count += spans.len();
            b.calls = spans.len();
            b.spans = spans;
            b.poss = vec![0];
            b.upto = 0;
            b.out.clear();
            if b.calls > 0 {
                return Ok(true);
            }
        }
    }

    /// The innermost built-in calling back makes its next call, or ends.
    fn back_next(&mut self, line: u32) -> Result<Flow, Refusal> {
        let mut b = self.backs.pop().expect("a built-in calling back");
        let next = self.back_args(&mut b, line);
        let next = match next {
            Ok(next) => next,
            Err(r) => {
                self.backs.push(b);
                return Err(r);
            }
        };
        let cb = match b.back {
            Back::Map => b.at,
            Back::ReplaceArray => usize::MAX,
            _ => b.at + 1,
        };
        let callable = match b.back {
            Back::ReplaceArray => {
                let Value::Array(pairs) = self.stack[b.at] else {
                    unreachable!("an array, checked")
                };
                self.blocks.entries(pairs)[b.pattern - 1].1
            }
            _ => self.stack[cb],
        };
        self.backs.push(b);
        let Some((args, cells)) = next else {
            return self.back_done(line).map(|()| Flow::Go);
        };
        self.back_call(callable, args, cells, line)
    }

    /// The arguments of the next call of the built-in `b`, with the cells it passes by
    /// reference; none where it has made its last.
    #[allow(clippy::type_complexity)]
    fn back_args(
        &mut self,
        b: &mut Backing,
        line: u32,
    ) -> Result<Option<(Vec<Value>, Vec<(u32, CellRef)>)>, Refusal> {
        match b.back {
            Back::Map if b.argc == 2 => {
                let Value::Array(a) = self.stack[b.at + 1] else {
                    unreachable!("an array, checked")
                };
                let Some((k, v)) = self.next_entry(a, &mut b.poss[0]) else {
                    return Ok(None);
                };
                b.key = Some(k);
                Ok(Some((vec![v], Vec::new())))
            }
            Back::Map => {
                if b.made >= b.calls {
                    return Ok(None);
                }
                b.made += 1;
                let mut args = Vec::with_capacity(b.argc - 1);
                for n in 1..b.argc {
                    let Value::Array(a) = self.stack[b.at + n] else {
                        unreachable!("an array, checked")
                    };
                    let v = self
                        .next_entry(a, &mut b.poss[n - 1])
                        .map_or(Value::Null, |e| e.1);
                    args.push(v);
                }
                Ok(Some((args, Vec::new())))
            }
            Back::Filter | Back::Reduce => {
                let Value::Array(a) = self.stack[b.at] else {
                    unreachable!("an array, checked")
                };
                let Some((k, v)) = self.next_entry(a, &mut b.poss[0]) else {
                    return Ok(None);
                };
                b.key = Some(k);
                let args = match (b.back, b.mode) {
                    (Back::Reduce, _) => vec![self.stack[b.at + b.argc], v],
                    (_, 2) => vec![k.value()],
                    (_, 1) => vec![v, k.value()],
                    _ => vec![v],
                };
                Ok(Some((args, Vec::new())))
            }
            Back::Walk | Back::WalkRecursive => loop {
                if b.walks == 0 {
                    return Ok(None);
                }
                let Some((k, element)) = self.step_ref_cell(line)? else {
                    let w = self.walks.pop().expect("a walk");
                    self.end_walk(w);
                    b.walks -= 1;
                    continue;
                };
                if b.back == Back::WalkRecursive
                    && let Value::Array(inner) = self.blocks.cell_value(element)
                {
                    self.walks.push(Walk {
                        on: On::Array(inner),
                        pos: 0,
                        cell: Some(element),
                        keeper: None,
                        aggregate: None,
                    });
                    b.walks += 1;
                    continue;
                }
                let mut args = vec![Value::Null, k.value()];
                if b.argc > 2 {
                    args.push(self.stack[b.at + 2]);
                }
                return Ok(Some((args, vec![(0, element)])));
            },
            Back::Usort | Back::Uasort | Back::Uksort => {
                let n = b.things.len();
                // The ordered pairs in turn, each element with every other.
                loop {
                    if b.made >= n * n {
                        return Ok(None);
                    }
                    let (i, j) = (b.made / n, b.made % n);
                    b.made += 1;
                    if i != j {
                        b.poss = vec![i, j];
                        return Ok(Some((vec![b.things[i], b.things[j]], Vec::new())));
                    }
                }
            }
            Back::Replace | Back::ReplaceArray => {
                let i = b.poss[0];
                if i >= b.calls {
                    return Ok(None);
                }
                let Value::Array(list) = self.stack[b.at + b.argc] else {
                    unreachable!("the matches' list")
                };
                let m = self.blocks.get(list, Key::Int(i as i64)).expect("a match");
                Ok(Some((vec![m], Vec::new())))
            }
        }
    }

    /// The live entry of `a` at or after position `pos`, which moves past it.
    fn next_entry(&self, a: ArrayRef, pos: &mut usize) -> Option<(Key, Value)> {
        loop {
            let (entry, n) = self.blocks.at(a, *pos);
            if *pos >= n {
                return None;
            }
            *pos += 1;
            if entry.is_some() {
                return entry;
            }
        }
    }

    /// Calls `callable` with `args` for the innermost built-in calling back, those at the
    /// positions `cells` names passed by reference: the call is made as a call of a value is,
    /// and the built-in goes on once it has returned. One taking by reference what the built-in
    /// passes by value PHP warns about, so whp refuses it.
    fn back_call(
        &mut self,
        callable: Value,
        args: Vec<Value>,
        cells: Vec<(u32, CellRef)>,
        line: u32,
    ) -> Result<Flow, Refusal> {
        let release = |m: &mut Self, cells: &[(u32, CellRef)]| {
            for &(_, c) in cells {
                m.blocks.release_cell(c);
            }
        };
        self.dup(callable);
        // Found as the built-in found it to check it, `call_user_func()`'s way, its arguments
        // passed as the built-in passes them.
        if let Err(r) = self.find_value(Via::CallUserFunc, line) {
            release(self, &cells);
            return Err(r);
        }
        if let Some(p) = self.pending.last_mut() {
            p.by_value = false;
        }
        let argc = args.len();
        let passed_by_value = |m: &Self, n: usize| {
            m.takes_ref(n as u32) && !cells.iter().any(|&(p, _)| p as usize == n)
        };
        if (0..argc).any(|n| passed_by_value(self, n)) {
            release(self, &cells);
            let b = self.backs.last().expect("a built-in calling back");
            return Err(Refusal::at(
                format!(
                    "a callback taking by reference what {}() passes by value, a warning PHP prints",
                    String::from_utf8_lossy(b.back.name())
                ),
                line,
            ));
        }
        let mut passed = Vec::new();
        for (n, v) in args.into_iter().enumerate() {
            match cells.iter().find(|&&(p, _)| p as usize == n) {
                Some(&(_, c)) if self.takes_ref(n as u32) => {
                    self.stack.push(Value::Null);
                    passed.push((n as u32, c));
                }
                Some(&(_, c)) => {
                    let v = self.blocks.cell_value(c);
                    self.dup(v);
                    self.blocks.release_cell(c);
                }
                None => self.dup(v),
            }
        }
        self.pending
            .last_mut()
            .expect("a found call")
            .cells
            .extend(passed);
        let frames = self.frames.len();
        self.after_back(line);
        let called = self.called_back(argc, line)?;
        if self.frames.len() > frames {
            self.frame().inner = Inner::Keep;
        }
        Ok(match called {
            Some(w) => Flow::Wait(w),
            None => Flow::Go,
        })
    }

    /// Calls what the innermost call found, given `argc` arguments, as PHP's own code calls it.
    fn called_back(&mut self, argc: usize, line: u32) -> Result<Option<Wait>, Refusal> {
        self.entering.by_builtin = true;
        let name = self.found_name();
        let called = self.call(name, argc, false, false, line);
        self.entering.by_builtin = false;
        called
    }

    /// The call the innermost built-in calling back made has returned, its value on top.
    pub(super) fn back_step(&mut self, line: u32) -> Result<Flow, Refusal> {
        let r = self.pop();
        let mut b = self.backs.pop().expect("a built-in calling back");
        let took = self.back_took(&mut b, r, line);
        self.backs.push(b);
        took?;
        self.back_next(line)
    }

    /// What the built-in `b` makes of `r`, the value its callable's call returned.
    fn back_took(&mut self, b: &mut Backing, r: Value, line: u32) -> Result<(), Refusal> {
        let made_at = b.at + b.argc;
        match b.back {
            Back::Map => {
                let Value::Array(made) = self.stack[made_at] else {
                    unreachable!("the array made")
                };
                match (b.argc, b.key.take()) {
                    (2, Some(k)) => self.blocks.set(made, k, r, line)?,
                    _ => {
                        self.blocks.push(made, r, line)?;
                    }
                }
            }
            Back::Filter => {
                let keep = truthy(&self.blocks, r, line);
                self.blocks.release_temp(r);
                let k = b.key.take().expect("the element's key");
                if keep? {
                    let Value::Array(a) = self.stack[b.at] else {
                        unreachable!("an array, checked")
                    };
                    let Value::Array(made) = self.stack[made_at] else {
                        unreachable!("the array made")
                    };
                    self.blocks.copy_elem(a, k, made, line)?;
                }
            }
            Back::Reduce => {
                let old = std::mem::replace(&mut self.stack[made_at], r);
                self.blocks.release_temp(old);
            }
            Back::Walk | Back::WalkRecursive => self.blocks.release_temp(r),
            Back::Usort | Back::Uasort | Back::Uksort => {
                let answer = match r {
                    Value::Bool(_) => Err(Refusal::at(BOOL_ANSWER, line)),
                    v => to_int(&self.blocks, v, line),
                };
                self.blocks.release_temp(r);
                let n = b.things.len();
                b.answers[b.poss[0] * n + b.poss[1]] = answer?.signum() as i8;
            }
            Back::Replace | Back::ReplaceArray => {
                let text = match r {
                    Value::Array(_) => Err(Refusal::at(
                        "a replacement callback returning an array, which PHP warns about",
                        line,
                    )),
                    v => text_piece(&self.blocks, v, line).map(|p| match p {
                        Piece::Str(s) => self.blocks.bytes(s).to_vec(),
                        Piece::Text(t) => t.bytes().to_vec(),
                    }),
                };
                self.blocks.release_temp(r);
                let text = text?;
                let i = b.poss[0];
                let (x, y) = b.spans[i];
                b.out.extend_from_slice(&b.subject[b.upto..x]);
                b.out.extend_from_slice(&text);
                b.upto = y;
                b.poss[0] = i + 1;
                // A pattern done: the next works on what it made.
                if i + 1 == b.calls {
                    let mut out = std::mem::take(&mut b.out);
                    out.extend_from_slice(&b.subject[b.upto..]);
                    b.subject = out;
                    if b.back == Back::ReplaceArray {
                        self.next_pattern(b, line)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// The innermost built-in calling back has made its last call: what it made is its answer,
    /// its arguments let go.
    fn back_done(&mut self, line: u32) -> Result<(), Refusal> {
        let b = self.backs.pop().expect("a built-in calling back");
        let made = self.pop();
        let answer = match b.back {
            Back::Map | Back::Filter | Back::Reduce => Ok(made),
            Back::Walk | Back::WalkRecursive => {
                for _ in 0..b.walks {
                    let w = self.walks.pop().expect("a walk");
                    self.end_walk(w);
                }
                Ok(Value::Bool(true))
            }
            Back::Usort | Back::Uasort | Back::Uksort => {
                self.blocks.release_temp(made);
                self.sorted(&b, line).map(|()| Value::Bool(true))
            }
            Back::Replace | Back::ReplaceArray => {
                self.blocks.release_temp(made);
                if let Some(c) = b.cell {
                    let old = self.blocks.hold_cell(c, Value::Int(b.count as i64));
                    self.blocks.release(old);
                }
                let home = self.blocks.current_block();
                Ok(match b.subject.is_empty() {
                    true => Value::Str(Str::Page(b"")),
                    false => Value::Str(self.blocks.adopt(home, b.subject.clone())),
                })
            }
        };
        if let (Some(c), true) = (b.cell, b.holds_cell) {
            self.blocks.release_cell_temp(c);
        }
        for v in self.stack.split_off(b.at) {
            self.blocks.release_temp(v);
        }
        self.stack.push(answer?);
        Ok(())
    }

    /// The sort's answers read as an order, and the variable's array put in it: each element
    /// before those it answered it comes before, those it answered equal to it in the order they
    /// stood. Answers that are not an order are refused.
    fn sorted(&mut self, b: &Backing, line: u32) -> Result<(), Refusal> {
        let n = b.things.len();
        let answer = |i: usize, j: usize| b.answers[i * n + j];
        // Each element's rank, how many it answered it comes after; the answers are an order
        // where each one compares the two elements' ranks.
        let rank: Vec<usize> = (0..n)
            .map(|i| (0..n).filter(|&j| j != i && answer(i, j) > 0).count())
            .collect();
        for x in 0..n {
            for y in (0..n).filter(|&y| y != x) {
                if answer(x, y) != (rank[x] as i64 - rank[y] as i64).signum() as i8 {
                    return Err(Refusal::at(NOT_AN_ORDER, line));
                }
            }
        }
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&i| (rank[i], i));
        let c = b.cell.expect("the variable sorted");
        let Value::Array(a) = self.blocks.cell_value(c) else {
            return Err(Refusal::at(
                "a sort's variable changed while its callback ran",
                line,
            ));
        };
        if self.walks.iter().any(|w| w.cell == Some(c)) {
            return Err(Refusal::at(REORDERING_A_WALK, line));
        }
        let a = self.writable_in(c, a);
        self.blocks.reorder(a, &order, b.back == Back::Usort);
        Ok(())
    }

    // -----------------------------------------------------------------------------------------
    // Whether a comparison callback is silent

    /// Whether callable `v` writes nothing outside itself, prints nothing and calls only what
    /// does neither, judged from its code.
    fn silent(&self, v: Value, line: u32) -> bool {
        let Ok(found) = self.resolve(v, Via::Value, line) else {
            return false;
        };
        let mut seen = Vec::new();
        match found.callee {
            Callee::Closure(page, func, _)
            | Callee::Own(page, func)
            | Callee::Method(page, func)
            | Callee::Static { page, func, .. } => self.silent_code(page, func, &mut seen),
            Callee::Builtin(_) => SILENT_BUILTINS.contains(&found.name),
            _ => false,
        }
    }

    /// Whether the code of `func` on `page` is silent, as [`Machine::silent`] judges, each
    /// function it calls judged once.
    pub(super) fn silent_code(
        &self,
        page: &'static Page,
        func: &'static Function,
        seen: &mut Vec<*const Function>,
    ) -> bool {
        if seen.contains(&std::ptr::from_ref(func)) {
            return true;
        }
        seen.push(std::ptr::from_ref(func));
        if func.generator || func.returns_ref || func.by_ref.iter().any(|&r| r) {
            return false;
        }
        // The variables bound to a variable outside: what it takes by reference.
        let outside: Vec<u32> = func
            .closure
            .as_ref()
            .map(|c| c.captures.iter().filter(|c| c.1).map(|c| c.0).collect())
            .unwrap_or_default();
        let own = |var: &u32| !outside.contains(var);
        let place = |p: &crate::compile::Path| p.root == Root::Var && p.props == 0 && own(&p.var);
        let calls = |key: u32| -> bool {
            let name: &[u8] = &page.names[key as usize];
            match self.functions.get(name) {
                Some(&(p, f)) => self.silent_code(p, f, &mut seen.clone()),
                None => SILENT_BUILTINS.contains(&name),
            }
        };
        func.code.ops.iter().all(|op| match *op {
            Op::Store(var) | Op::IncDec { var, .. } | Op::Compound { var, .. } => own(&var),
            Op::IterNext { key, value, .. } => own(&value) && key.is_none_or(|k| own(&k)),
            Op::StoreDim(p)
            | Op::Unset(p)
            | Op::CompoundDim { place: p, .. }
            | Op::IncDecDim { place: p, .. }
            | Op::CoalesceDim { place: p, .. } => place(&p),
            Op::Find { key, .. } => calls(key),
            Op::FindOrGlobal { key, global, .. } => match self.functions.contains_key(&page.names[key as usize][..]) {
                true => calls(key),
                false => calls(global),
            },
            Op::Lit(_)
            | Op::Load(_)
            | Op::LoadQuiet(_)
            | Op::LoadAsked(_)
            | Op::Reread(_)
            | Op::KeyVar(..)
            | Op::Dim
            | Op::DimQuiet
            | Op::DimAsk
            | Op::DimIsset
            | Op::CheckReturn(_)
            | Op::NotNull
            | Op::Pop
            | Op::Dup
            | Op::Put(_)
            | Op::Bin(_)
            | Op::BinUnsure(_)
            | Op::Unary(_)
            | Op::Cast(_)
            | Op::ToBool
            | Op::Concat(_)
            | Op::Jump(_)
            | Op::JumpIfFalse(_)
            | Op::JumpIfTrue(_)
            | Op::JumpIfTruthyKeep(_)
            | Op::JumpIfNotNullKeep(_)
            | Op::JumpIfBound(..)
            | Op::JumpIfNull(_)
            | Op::CheckParam(_)
            | Op::Returned(_)
            | Op::OffTheEnd(_)
            | Op::NoThis
            | Op::NeedThis
            | Op::Const { .. }
            | Op::ConstOrGlobal { .. }
            // A place passed is bound by reference only to a function taking it so, and none
            // judged silent takes one.
            | Op::Arg { .. }
            | Op::LateArg { .. }
            | Op::JumpIfByRef { .. }
            | Op::ArgProp(_)
            | Op::ArgValue { .. }
            | Op::ArgCall(_)
            | Op::Spread(_)
            | Op::NameArg { .. }
            | Op::PassNamed
            | Op::Settle
            | Op::Call { .. }
            | Op::Return
            | Op::Refuse(_)
            | Op::Throw
            | Op::Catch { .. }
            | Op::Caught
            | Op::Rethrow
            | Op::FastCall { .. }
            | Op::FastRet(_)
            | Op::FastDiscard(_)
            | Op::NewArray
            | Op::MarkArray(_)
            | Op::ArrayPush
            | Op::ArraySet
            | Op::IterInit
            | Op::IterList { .. }
            | Op::PopIter
            | Op::Raise(_)
            | Op::ListGet
            | Op::ListEnd { .. }
            | Op::InstanceOf(_)
            | Op::ClassConst { .. }
            | Op::ClassName(_)
            | Op::StaticProp { .. }
            | Op::Prop
            | Op::PropQuiet
            | Op::PropAsk
            | Op::PropIsset
            | Op::PropEmpty
            | Op::PipeArg => true,
            _ => false,
        })
    }

    // -----------------------------------------------------------------------------------------
    // Shutdown functions and the exception handler

    /// `register_shutdown_function()`, `set_exception_handler()` or
    /// `restore_exception_handler()`, its arguments on the stack from `at`.
    pub(super) fn handlers_call(
        &mut self,
        h: Handlers,
        at: usize,
        line: u32,
    ) -> Result<(), Refusal> {
        let mut args = self.stack.split_off(at);
        let let_go = |m: &mut Self, args: Vec<Value>| {
            for v in args {
                m.blocks.release_temp(v);
            }
        };
        let (name, nullable): (&'static [u8], bool) = match h {
            Handlers::Shutdown => (b"register_shutdown_function", false),
            Handlers::Set => (b"set_exception_handler", true),
            Handlers::Restore => (b"restore_exception_handler", false),
        };
        let (least, most) = match h {
            Handlers::Shutdown => (1, usize::MAX),
            Handlers::Set => (1, 1),
            Handlers::Restore => (0, 0),
        };
        if args.len() < least || args.len() > most {
            let n = args.len();
            let_go(self, args);
            return Err(Refusal::at(
                format!(
                    "{}() with {n} arguments, an error PHP throws",
                    String::from_utf8_lossy(name)
                ),
                line,
            ));
        }
        if let Some(&cb) = args.first()
            && !(nullable && matches!(cb, Value::Null))
            && let Some(why) = self.not_callback(cb, line)?
        {
            let or_null = if nullable { " or null" } else { "" };
            let m = format!(
                "{}(): Argument #1 ($callback) must be a valid callback{or_null}, {why}",
                String::from_utf8_lossy(name)
            );
            let r = self.throw_named(
                Refusal::throws(TYPE_ERROR, m, line),
                Some((None, name, &args)),
                line,
            );
            let_go(self, args);
            return r;
        }
        match h {
            Handlers::Shutdown => {
                // PHP finds what the callable calls here, in the scope registering it.
                let (callee, found_name, base) = match self.resolve_registered(args[0], line) {
                    Ok(found) => found,
                    Err(r) => {
                        let_go(self, args);
                        return Err(r);
                    }
                };
                let cb = args.remove(0);
                let given = args
                    .into_iter()
                    .map(|v| self.blocks.settle(v, Home::REQUEST))
                    .collect();
                let cb = self.blocks.settle(cb, Home::REQUEST);
                let this = match callee {
                    Callee::Static { this: Some(t), .. } => Some(t),
                    _ => None,
                };
                if let Some(t) = this {
                    self.blocks.share(Value::Object(t));
                }
                self.shutdowns.push(Shutdown {
                    given: cb,
                    args: given,
                    callee,
                    name: found_name,
                    base,
                    this,
                });
                self.stack.push(Value::Null);
            }
            Handlers::Set => {
                let cb = self.blocks.settle(args[0], Home::REQUEST);
                let before = std::mem::replace(&mut self.exception_handler, cb);
                self.blocks.share(before);
                self.handlers.push(before);
                self.stack.push(before);
            }
            Handlers::Restore => {
                let back = self.handlers.pop().unwrap_or(Value::Null);
                let gone = std::mem::replace(&mut self.exception_handler, back);
                self.blocks.release(gone);
                self.stack.push(Value::Bool(true));
            }
        }
        Ok(())
    }

    /// The next shutdown function, called with its arguments as a frame with none under it.
    pub(super) fn shutdown_next(&mut self, line: u32) -> Result<Flow, Refusal> {
        self.shutting = true;
        // The function and its arguments stay registered until the request's last phase.
        let s = self.shutdowns[self.shut].clone();
        self.shut += 1;
        if matches!(
            s.callee,
            Callee::Plugin(_) | Callee::PluginMethod | Callee::Added(..)
        ) {
            return Err(Refusal::at(
                "a plugin's function or method called through a value",
                line,
            ));
        }
        self.push_kept(s.callee, s.name, s.base);
        let args = s.args;
        let argc = args.len();
        for v in args {
            self.dup(v);
        }
        let frames = self.frames.len();
        self.after_shutdown(line);
        let called = self.called_back(argc, line)?;
        if self.frames.len() > frames {
            self.frame().inner = Inner::Keep;
        }
        Ok(match called {
            Some(w) => Flow::Wait(w),
            None => Flow::Go,
        })
    }

    /// The calls of shutdown functions and of the exception handler made with no frame under
    /// them, which an `exit` leaves: none returns.
    pub(super) fn give_up_unframed(&mut self) {
        let mut kept = Vec::with_capacity(self.drives.len());
        for d in std::mem::take(&mut self.drives) {
            match d.base == 0 && (d.excepted() || d.shutting()) {
                true if d.excepted() => {
                    if let Some(h) = self.handling.pop() {
                        self.blocks.release(h);
                    }
                }
                true => {}
                false => kept.push(d),
            }
        }
        self.drives = kept;
    }

    /// No shutdown function not run yet runs: an `exit` or a throw no frame caught in one ended
    /// them.
    pub(super) fn end_shutdowns(&mut self) {
        self.shut = self.shutdowns.len();
    }

    /// The request's last phase lets go of the shutdown functions and their arguments, and of
    /// the exception handlers, with no destructor run.
    pub(super) fn release_handlers(&mut self) {
        for s in std::mem::take(&mut self.shutdowns) {
            self.blocks.release(s.given);
            for v in s.args {
                self.blocks.release(v);
            }
            if let Some(t) = s.this {
                self.blocks.release(Value::Object(t));
            }
        }
        self.shut = 0;
        let h = std::mem::replace(&mut self.exception_handler, Value::Null);
        self.blocks.release(h);
        for h in std::mem::take(&mut self.handlers) {
            self.blocks.release(h);
        }
    }

    /// What follows a throwable no frame caught once it is printed: the page's own run goes,
    /// the request's end following; in a shutdown function, the shutdown functions end; once
    /// the request's end had begun, its last phase.
    pub(super) fn after_uncaught_throw(&mut self) {
        match self.frames.first_mut() {
            Some(main) => main.unwinding = true,
            None if self.shutting && self.ending.is_none() => self.end_shutdowns(),
            None => self.stopped = true,
        }
    }

    /// Where an exception handler is set, it takes the throwable no frame caught, called as a
    /// frame, the handler unset while it runs and kept where `restore_exception_handler()` takes
    /// it back. A handler that threw is done first: the throwable it threw goes to the handler
    /// it set, or is printed.
    pub(super) fn handler_takes(&mut self, line: u32) -> Result<bool, Refusal> {
        // The shutdown function or the handler the throw left is done.
        let mut done = None;
        while let Some(d) = self.drives.last()
            && (d.excepted() || d.shutting())
            && d.base >= self.frames.len()
        {
            if d.excepted() {
                done = self.handling.pop();
            }
            self.drives.pop();
        }
        if let Some(h) = done {
            self.blocks.release(h);
        }
        let handler = self.exception_handler;
        if matches!(handler, Value::Null) {
            return Ok(false);
        }
        self.silences_left(0);
        self.exception_handler = Value::Null;
        self.blocks.share(handler);
        self.handlers.push(handler);
        self.handling.push(handler);
        let o = self.throws.pop().expect("a throw").obj;
        self.dup(handler);
        if let Err(r) = self.find_value(Via::Value, line) {
            self.blocks.release(Value::Object(o));
            return Err(r);
        }
        self.stack.push(Value::Object(o));
        let frames = self.frames.len();
        self.after_excepted(line);
        if self.called_back(1, line)?.is_some() {
            return Err(Refusal::at("an exception handler that waits", line));
        }
        if self.frames.len() > frames {
            self.frame().inner = Inner::Keep;
        }
        Ok(true)
    }

    /// The exception handler has returned, or its call was given up: where none is set, the
    /// one `restore_exception_handler()` would take back is set, and the request goes on to its
    /// end as after a throwable printed.
    pub(super) fn exception_handler_returned(&mut self) {
        let Some(h) = self.handling.pop() else {
            return;
        };
        self.blocks.release(h);
        if matches!(self.exception_handler, Value::Null) {
            self.exception_handler = self.handlers.pop().unwrap_or(Value::Null);
        }
        if let Some(main) = self.frames.first_mut()
            && main.kind == FrameKind::Main
            && main.unwound
        {
            main.unwinding = true;
        }
    }

    /// What the shutdown functions and the exception handlers hold, for the audit.
    #[cfg(feature = "count")]
    pub(super) fn handlers_held(&self) -> Vec<(Slot, &'static str)> {
        let mut out = Vec::new();
        for s in &self.shutdowns {
            out.push((Slot::Val(s.given), "a shutdown function"));
            out.extend(
                s.args
                    .iter()
                    .map(|&v| (Slot::Val(v), "a shutdown function's argument")),
            );
            if let Some(t) = s.this {
                out.push((Slot::Val(Value::Object(t)), "a shutdown function's $this"));
            }
        }
        out.extend(
            self.fatal_trace
                .map(|t| (Slot::Val(t), "a fatal error's trace")),
        );
        out.extend(
            self.errors_trace()
                .map(|t| (Slot::Val(t), "the trace error_get_last() gives")),
        );
        out.extend(self.fatal_kept.iter().map(|&o| {
            (
                Slot::Val(Value::Object(o)),
                "what a frame a fatal error left held",
            )
        }));
        if let Some((pins, _)) = &self.fatal_end {
            out.extend(pins.iter().map(|&(o, _)| {
                (
                    Slot::Val(Value::Object(o)),
                    "an object pinned after a fatal error",
                )
            }));
        }
        out.push((Slot::Val(self.exception_handler), "the exception handler"));
        out.extend(
            self.handlers
                .iter()
                .map(|&v| (Slot::Val(v), "an exception handler set before")),
        );
        out.extend(
            self.handling
                .iter()
                .map(|&v| (Slot::Val(v), "an exception handler running")),
        );
        for b in &self.backs {
            if let (Some(c), true) = (b.cell, b.holds_cell) {
                out.push((Slot::Ref(c), "a built-in calling back"));
            }
        }
        out
    }
}
