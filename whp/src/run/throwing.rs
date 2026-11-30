// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Throwing and catching, as the machine runs them: a throwable made with its file, its line and
//! its trace; a throw unwinding the frames, each frame's variables let go as it is left, to the
//! catch or the `finally` that takes it; and the `finally`s a return, a jump or a throw passes.

use super::*;
use crate::compile::{PRELUDE_CLASS, PropType};
use crate::family;
use crate::throwables::{self, Intrinsic};
use crate::types;

/// A built-in call a throwable is made inside: the class of a method PHP gives it, where it is
/// one, with the way it was called (`::` for a static method, `->` for one of an object), the
/// function's name, and its arguments.
pub(super) type Inside<'a> = (
    Option<(&'static [u8], &'static [u8])>,
    &'static [u8],
    &'a [Value],
);

/// What a trace of a call meets whose variadic parameter was given another value than its array.
const VARIADIC_REPLACED: &str =
    "a trace of a call whose variadic parameter was given another value";

/// The status PHP's process ends with once a throwable went uncaught.
const UNCAUGHT_STATUS: u8 = 255;

/// A throwable thrown and not caught yet, which the machine holds one holder of: the depth of
/// the frames it is at, and where it lands in the innermost frame once what that frame held
/// above its try statement is let go.
pub(super) struct Thrown {
    pub(super) obj: ObjRef,
    depth: usize,
    landing: Option<Landing>,
}

/// Where a throw lands: the try statement's region, at its catches or at its `finally`.
#[derive(Clone, Copy)]
struct Landing {
    region: u32,
    catch: bool,
}

/// A `finally` running: its frame, by its place, its try statement's region, where it goes when
/// it ends, and the value a return keeps through it, one holder of which the record holds.
pub(super) struct Fast {
    frame: usize,
    region: u32,
    then: FastThen,
    value: Option<Value>,
}

/// Where a `finally` goes when it ends: back to an instruction, or on with a throw, one holder
/// of which the record holds; or on closing a generator, from the try statement that begins at
/// the instruction it names.
enum FastThen {
    Back(usize),
    Throw(ObjRef),
    Close(u32),
}

impl Fast {
    /// What the record holds, for a generator's slots while its frame is stopped.
    pub(super) fn held(&self) -> Vec<Value> {
        let mut out: Vec<Value> = self.value.into_iter().collect();
        if let FastThen::Throw(o) = self.then {
            out.push(Value::Object(o));
        }
        out
    }

    /// The value a return keeps through it, settled with `f`.
    pub(super) fn settle_value(&mut self, f: impl FnOnce(Value) -> Value) {
        if let Some(v) = self.value.take() {
            self.value = Some(f(v));
        }
    }
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Takes out the `finally`s running in frame `fi`, for a generator's frame that stops.
    pub(super) fn take_fasts(&mut self, fi: usize) -> Vec<Fast> {
        let (mine, others): (Vec<Fast>, Vec<Fast>) = std::mem::take(&mut self.fasts)
            .into_iter()
            .partition(|f| f.frame == fi);
        self.fasts = others;
        mine
    }

    /// Puts back the `finally`s of a generator's frame that runs again, as the frame `fi`.
    pub(super) fn restore_fasts(&mut self, fasts: Vec<Fast>, fi: usize) {
        for mut f in fasts {
            f.frame = fi;
            self.fasts.push(f);
        }
    }

    /// A generator's frame `fi`, closing, runs the `finally` of try statement `region`, which
    /// begins at `start`: once it ends, the close goes on from there.
    pub(super) fn close_fast(&mut self, fi: usize, region: u32, start: u32) {
        self.fasts.push(Fast {
            frame: fi,
            region,
            then: FastThen::Close(start),
            value: None,
        });
    }

    /// Discards the `finally` of `region` running in frame `fi`, its close passing out of it.
    pub(super) fn close_discard(
        &mut self,
        fi: usize,
        region: u32,
        line: u32,
    ) -> Result<(), Refusal> {
        self.fast_discard(fi, region, None, line)
    }

    /// How long the lists of what instructions have under way are now.
    pub(super) fn marks(&self) -> Marks {
        Marks {
            pending: self.pending.len() as u32,
            lists: self.lists.len() as u32,
            cloning: self.cloning.len() as u32,
            debugged: self.debugged.len() as u32,
            jsoned: self.jsoned.len() as u32,
            nulled: self.nulled.len() as u32,
            texting: self.texting.len() as u32,
            silences: self.silences.len() as u32,
        }
    }

    /// What instructions had under way since `m` let go: the calls whose arguments were running,
    /// the lists being written, the copies `clone` and the printers were making; and the `@`s
    /// begun since end.
    fn cut_to(&mut self, m: Marks) {
        self.silences_left(m.silences as usize);
        for p in self.pending.split_off(m.pending as usize) {
            for (_, c) in p.cells {
                self.blocks.release_cell_temp(c);
            }
        }
        for c in self.lists.split_off(m.lists as usize) {
            self.blocks.release_cell_temp(c);
        }
        self.cloning.truncate(m.cloning as usize);
        for d in self.debugged.split_off(m.debugged as usize) {
            if let Some(v) = d.given {
                self.blocks.release_temp(v);
            }
        }
        for j in self.jsoned.split_off(m.jsoned as usize) {
            for (_, v) in j.given {
                self.blocks.release_temp(v);
            }
        }
        self.nulled.truncate(m.nulled as usize);
        self.texting.truncate(m.texting as usize);
        if let Some(c) = self.returned.take() {
            self.blocks.release_cell_temp(c);
        }
    }

    /// The values the machine holds for throws and `finally`s, for the audit.
    #[cfg(feature = "count")]
    pub(super) fn throw_roots(&self) -> Vec<Value> {
        let mut out: Vec<Value> = self.throws.iter().map(|t| Value::Object(t.obj)).collect();
        out.extend(self.caught.map(Value::Object));
        for f in &self.fasts {
            out.extend(f.value);
            if let FastThen::Throw(o) = f.then {
                out.push(Value::Object(o));
            }
        }
        out
    }

    /// `o`, a throwable whose holder the caller gives, thrown at the frames' depth now.
    pub(super) fn raise(&mut self, o: ObjRef) {
        self.throws.push(Thrown {
            obj: o,
            depth: self.frames.len(),
            landing: None,
        });
    }

    /// Whether a throw is at the innermost frame, which handles it before its next instruction.
    pub(super) fn throw_here(&self) -> bool {
        self.throws
            .last()
            .is_some_and(|t| t.depth == self.frames.len())
    }

    /// The last throw raised, moved to the frame the innermost one returns to: thrown there as
    /// the innermost frame goes.
    pub(super) fn throw_goes_back(&mut self) {
        let t = self.throws.last_mut().expect("a throw");
        t.depth = t.depth.saturating_sub(1);
    }

    /// Two throws at one depth: one thrown in a destructor while another unwound, now out of the
    /// destructor. The later replaces the earlier, which becomes the end of its chain of previous
    /// throwables.
    fn merge_throws(&mut self, line: u32) -> Result<(), Refusal> {
        while let [.., a, b] = &self.throws[..]
            && a.depth == b.depth
        {
            // At the request's end PHP prints the later alone, which whp does not hold.
            if self.ending.is_some() {
                return Err(Refusal::at(
                    "a destructor's throw while another's unwinds at the request's end",
                    line,
                ));
            }
            let newer = self.throws.pop().expect("a throw");
            let older = self.throws.pop().expect("a throw");
            self.chain(newer.obj, older.obj, line)?;
            self.throws.push(Thrown {
                landing: None,
                ..newer
            });
        }
        Ok(())
    }

    /// `older` set as the previous throwable at the end of `newer`'s chain, the holder the caller
    /// gives going with it; where the two chains share a throwable, it is let go.
    fn chain(&mut self, newer: ObjRef, older: ObjRef, line: u32) -> Result<(), Refusal> {
        let previous = |b: &Blocks, o: ObjRef| match b.slot(At::Declared(o, throwables::PREVIOUS)) {
            Some(s) => match b.deref(s) {
                Value::Object(p) => Some(p),
                _ => None,
            },
            None => None,
        };
        let links = |b: &Blocks, from: ObjRef| {
            let mut seen = vec![from];
            while let Some(p) = previous(b, *seen.last().expect("a throwable")) {
                if seen.contains(&p) {
                    break;
                }
                seen.push(p);
            }
            seen
        };
        let theirs = links(&self.blocks, newer);
        if links(&self.blocks, older)
            .iter()
            .any(|o| theirs.contains(o))
        {
            self.blocks.release(Value::Object(older));
            return Ok(());
        }
        let mut last = newer;
        while let Some(p) = previous(&self.blocks, last) {
            last = p;
        }
        self.blocks.write(
            At::Declared(last, throwables::PREVIOUS),
            Value::Object(older),
            line,
        )
    }

    /// A throwable made: its file and line, where `new` ran, and its trace, the calls in progress
    /// with their arguments as they stand, the innermost first. Where `call` names a built-in
    /// function, or a class and a static method PHP gives it, and its arguments, it was made
    /// inside that call, the trace's first entry.
    pub(super) fn made_throwable(
        &mut self,
        o: ObjRef,
        call: Option<Inside<'_>>,
        line: u32,
    ) -> Result<(), Refusal> {
        let Some(top) = self.frames.len().checked_sub(1) else {
            return Err(Refusal::at(
                "a throwable one of PHP's built-ins made with no frame of the page's running",
                line,
            ));
        };
        if self.inside_collected() {
            return Err(Refusal::at(
                "a throwable made inside a generator a spread walks, whose trace whp does not give",
                line,
            ));
        }
        if self.inside_whp() {
            return Err(Refusal::at(super::lazy::MADE_INSIDE, line));
        }
        if self.inside_clone_with() {
            return Err(Refusal::at(super::cloning::CLONE_WITH_TRACE, line));
        }
        if self.entering.user_call
            || self
                .frames
                .iter()
                .any(|f| f.user_call && !f.leaving && !f.unwound)
        {
            return Err(Refusal::at(super::USER_CALL_TRACE, line));
        }
        if self.frames.iter().any(|f| f.unseen == Some(true)) {
            return Err(Refusal::at(
                "a throwable made inside a built-in's walk over a plugin's class that iterates, whose trace whp does not give",
                line,
            ));
        }
        let (page, at) = self.thrown_at(top, line);
        let d = self.blocks.current_block();
        let trace = self.blocks.new_array(d);
        let key = |k: &'static [u8]| Key::Str(Str::Page(k));
        // Under `zend.exception_ignore_args` a call's entry holds no arguments; an include's
        // still names its page.
        let ignore_args = self.setting_on(b"zend.exception_ignore_args");
        if let Some((class, name, given)) = call {
            // A built-in that one of PHP's built-ins called back shows no line, and the built-in
            // calling it after it.
            let by = self.called_by(self.frames.len());
            let entry = self.blocks.new_array(d);
            if by.is_none() {
                self.blocks
                    .set(entry, key(b"file"), Value::Str(Str::Page(&page.path)), line)?;
                self.blocks
                    .set(entry, key(b"line"), Value::Int(at as i64), line)?;
            }
            self.blocks
                .set(entry, key(b"function"), Value::Str(Str::Page(name)), line)?;
            if let Some((class, how)) = class {
                self.blocks
                    .set(entry, key(b"class"), Value::Str(Str::Page(class)), line)?;
                self.blocks
                    .set(entry, key(b"type"), Value::Str(Str::Page(how)), line)?;
            }
            if !ignore_args {
                let args = self.blocks.new_array(d);
                // An argument PHP hides shows as a `SensitiveParameterValue`.
                let mut named = class.map_or(Vec::new(), |(c, _)| [c, b"::"].concat());
                named.extend_from_slice(name);
                named.make_ascii_lowercase();
                for (i, &v) in given.iter().enumerate() {
                    if throwables::sensitive(&named, i) {
                        self.push_hidden(args, line)?;
                        continue;
                    }
                    self.blocks.share(v);
                    self.blocks.push(args, v, line)?;
                }
                self.blocks
                    .set(entry, key(b"args"), Value::Array(args), line)?;
            }
            self.blocks.push(trace, Value::Array(entry), line)?;
            if let Some(by) = by {
                let caller = Some(self.frames[top]);
                self.back_entry(trace, caller, by, ignore_args, line)?;
            }
        }
        for i in (0..=top).rev() {
            let fr = self.frames[i];
            // A page `auto_prepend_file` or `auto_append_file` names runs as a page of its own,
            // as the entry page does.
            let own = fr.kind == FrameKind::Include && fr.included.is_none();
            if fr.kind == FrameKind::Main || own || fr.leaving || fr.unwound || fr.unseen.is_some()
            {
                continue;
            }
            let caller = (0..i).rev().map(|c| self.frames[c]).find(|c| {
                !c.leaving && !(c.unwound && c.kind != FrameKind::Main) && c.unseen.is_none()
            });
            let entry = self.blocks.new_array(d);
            // A `jsonSerialize()` that `json_encode` called shows no line, and the
            // `json_encode` beside it the line it was called on; so does a generator one of its
            // own methods resumed, beside that method. A `generate()` a randomizer's draw called
            // shows no line either.
            let json = self.json_call_at(i).map(<[Value]>::to_vec);
            let via = fr.generating.and_then(|g| g.via);
            // A call one of PHP's built-ins made, calling back, shows no line either, and the
            // built-in beside it the line it was called on.
            let by = self.called_by(i);
            // An error handler called for the deprecation of a null a built-in is passed shows
            // the built-in's line, or none where the built-in shows as a frame of its own beside
            // it.
            let nulled = self
                .nulled_call_at(i)
                .map(|(call, at)| (call.map(|(k, given)| (k, given.to_vec())), at));
            // So does an error handler called for a message raised inside a built-in's call,
            // the call beside it.
            let inside = self.raised_in_at(i);
            if let Some(c) = caller
                && json.is_none()
                && !self.generated_at(i)
                && via.is_none()
                && by.is_none()
                && nulled.as_ref().is_none_or(|(call, _)| call.is_none())
                && inside.is_none()
            {
                let at = match nulled {
                    Some((_, at)) => at,
                    None => c.code.lines[c.pc.saturating_sub(1)],
                };
                self.blocks.set(
                    entry,
                    key(b"file"),
                    Value::Str(Str::Page(&c.page.path)),
                    line,
                )?;
                self.blocks
                    .set(entry, key(b"line"), Value::Int(at as i64), line)?;
            }
            if let Some(kind) = fr.included {
                let name: &'static [u8] = match kind {
                    IncludeKind::Include => b"include",
                    IncludeKind::IncludeOnce => b"include_once",
                    IncludeKind::Require => b"require",
                    IncludeKind::RequireOnce => b"require_once",
                };
                // A run of a page the throwable was not made in shows the page it runs.
                if i != top {
                    let args = self.blocks.new_array(d);
                    self.blocks
                        .push(args, Value::Str(Str::Page(&fr.page.path)), line)?;
                    self.blocks
                        .set(entry, key(b"args"), Value::Array(args), line)?;
                }
                self.blocks
                    .set(entry, key(b"function"), Value::Str(Str::Page(name)), line)?;
            } else if let Some((func, _)) = fr.func {
                self.blocks.set(
                    entry,
                    key(b"function"),
                    Value::Str(Str::Page(&func.name)),
                    line,
                )?;
                if let Some(class) = fr.class {
                    self.blocks.set(
                        entry,
                        key(b"class"),
                        Value::Str(Str::Page(&class.name)),
                        line,
                    )?;
                    // A closure's frame shows `->` where it is bound to an object.
                    let is_static = match fr.closure {
                        Some(_) => {
                            !matches!(self.blocks.var(fr.scope, b"this"), Some(Value::Object(_)))
                        }
                        None => func.is_static,
                    };
                    let kind: &'static [u8] = if is_static { b"::" } else { b"->" };
                    self.blocks
                        .set(entry, key(b"type"), Value::Str(Str::Page(kind)), line)?;
                }
            }
            if let Some((func, argc)) = fr.func
                && fr.included.is_none()
                && !ignore_args
            {
                let fixed = func.params.len() - usize::from(func.variadic);
                let args = self.blocks.new_array(d);
                // An argument PHP hides shows as a `SensitiveParameterValue`: PHP's own methods'
                // frames are the only ones whose names its list holds.
                let mut named = fr
                    .class
                    .map_or(Vec::new(), |c| [&c.name[..], b"::"].concat());
                named.extend_from_slice(&func.name);
                named.make_ascii_lowercase();
                for (at, &p) in func.params[..(argc as usize).min(fixed)].iter().enumerate() {
                    if throwables::sensitive(&named, at) {
                        self.push_hidden(args, line)?;
                        continue;
                    }
                    let v = self
                        .blocks
                        .var(fr.scope, &fr.page.names[p as usize])
                        .unwrap_or(Value::Null);
                    self.blocks.share(v);
                    self.blocks.push(args, v, line)?;
                }
                // A variadic parameter's arguments show one by one, those it collected by name
                // under their names.
                if func.variadic {
                    let name = &fr.page.names[func.params[fixed] as usize];
                    match self.blocks.var(fr.scope, name) {
                        Some(Value::Array(a)) => {
                            for (i, (k, v)) in self.blocks.entries(a).into_iter().enumerate() {
                                if matches!(k, Key::Int(_))
                                    && throwables::sensitive(&named, fixed + i)
                                {
                                    self.push_hidden(args, line)?;
                                    continue;
                                }
                                self.blocks.share(v);
                                match k {
                                    Key::Int(_) => {
                                        self.blocks.push(args, v, line)?;
                                    }
                                    Key::Str(_) => self.blocks.set(args, k, v, line)?,
                                }
                            }
                        }
                        Some(_) => return Err(Refusal::at(VARIADIC_REPLACED, line)),
                        None => {}
                    }
                } else if argc as usize > func.params.len() {
                    // The arguments past those it names show after them.
                    let extras = self
                        .extra_args
                        .iter()
                        .rev()
                        .find(|&&(n, _)| n == i + 1)
                        .map(|(_, given)| given.clone())
                        .unwrap_or_default();
                    for v in extras {
                        self.blocks.share(v);
                        self.blocks.push(args, v, line)?;
                    }
                }
                self.blocks
                    .set(entry, key(b"args"), Value::Array(args), line)?;
            }
            self.blocks.push(trace, Value::Array(entry), line)?;
            if let Some(via) = via {
                self.via_entry(trace, caller, via, ignore_args, line)?;
            }
            if let Some(by) = by {
                self.back_entry(trace, caller, by, ignore_args, line)?;
            }
            if let Some(given) = json {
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
                self.blocks.set(
                    entry,
                    key(b"function"),
                    Value::Str(Str::Page(b"json_encode")),
                    line,
                )?;
                if !ignore_args {
                    let args = self.blocks.new_array(d);
                    for v in given {
                        self.blocks.share(v);
                        self.blocks.push(args, v, line)?;
                    }
                    self.blocks
                        .set(entry, key(b"args"), Value::Array(args), line)?;
                }
                self.blocks.push(trace, Value::Array(entry), line)?;
            }
            if let Some((Some((name, given)), at)) = nulled {
                self.nulled_entry(trace, caller, (name, &given[..], at), ignore_args, line)?;
            }
            // A built-in PHP's own code called shows no line, and the built-in calling it back,
            // where one did, after it.
            if let Some((name, given, at, by, user_call)) = inside {
                if user_call {
                    return Err(Refusal::at(super::USER_CALL_TRACE, line));
                }
                let from = caller.filter(|_| by.is_none());
                self.nulled_entry(trace, from, (name, &given[..], at), ignore_args, line)?;
                if let Some(Some((name, given))) = by {
                    let by = super::callbacks::ShownBy::Builtin(name, given);
                    self.back_entry(trace, caller, by, ignore_args, line)?;
                }
            }
        }
        let file = Value::Str(Str::Page(&page.path));
        self.blocks
            .write(At::Declared(o, throwables::FILE), file, line)?;
        self.blocks.write(
            At::Declared(o, throwables::LINE),
            Value::Int(at as i64),
            line,
        )?;
        self.blocks.write(
            At::Declared(o, throwables::TRACE),
            Value::Array(trace),
            line,
        )
    }

    /// A new `SensitiveParameterValue` pushed onto a trace entry's arguments `args`, in place of
    /// an argument PHP hides.
    fn push_hidden(&mut self, args: ArrayRef, line: u32) -> Result<(), Refusal> {
        let hidden =
            throwables::class(b"sensitiveparametervalue").expect("PHP's SensitiveParameterValue");
        let h = self.instantiate(hidden, line)?;
        self.blocks.push(args, Value::Object(h), line).map(|_| ())
    }

    /// A trace's entry for the built-in whose deprecation of a null it is passed called the error
    /// handler whose entry is the trace's last: its name, its arguments and the line it was
    /// called on from frame `caller`.
    fn nulled_entry(
        &mut self,
        trace: ArrayRef,
        caller: Option<Frame>,
        (name, given, at): (&'static [u8], &[Value], u32),
        ignore_args: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let d = self.blocks.current_block();
        let key = |k: &'static [u8]| Key::Str(Str::Page(k));
        let entry = self.blocks.new_array(d);
        if let Some(c) = caller {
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
            for &v in given {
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

    /// A trace's entry for the method of `Generator` that resumed the generator whose entry is the
    /// trace's last, `via`, called from frame `caller`.
    fn via_entry(
        &mut self,
        trace: ArrayRef,
        caller: Option<Frame>,
        (name, arg): (&'static [u8], Option<Value>),
        ignore_args: bool,
        line: u32,
    ) -> Result<(), Refusal> {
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
        self.blocks.set(
            entry,
            key(b"class"),
            Value::Str(Str::Page(b"Generator")),
            line,
        )?;
        self.blocks
            .set(entry, key(b"type"), Value::Str(Str::Page(b"->")), line)?;
        if !ignore_args {
            let args = self.blocks.new_array(d);
            if let Some(v) = arg {
                self.blocks.share(v);
                let v = self.blocks.settle(v, d);
                self.blocks.push(args, v, line)?;
            }
            self.blocks
                .set(entry, key(b"args"), Value::Array(args), line)?;
        }
        self.blocks
            .push(trace, Value::Array(entry), line)
            .map(|_| ())
    }

    /// What PHP's own code throws on `line`, which refusal `r` names: an object of its class, made
    /// where the innermost frame is (inside the built-in call `call` names, given its arguments,
    /// where it names one), its message set, thrown there.
    pub(super) fn throw_named(
        &mut self,
        r: Refusal,
        call: Option<Inside<'_>>,
        line: u32,
    ) -> Result<(), Refusal> {
        let t = r.thrown.as_deref().expect("a throw");
        let class =
            throwables::class(&t.class.to_ascii_lowercase()).expect("one of PHP's throwables");
        let o = self.instantiate(class, line)?;
        self.made_throwable(o, call, line)?;
        let d = self.blocks.current_block();
        let message = self.blocks.adopt(d, t.message.clone());
        self.blocks.write(
            At::Declared(o, throwables::MESSAGE),
            Value::Str(message),
            line,
        )?;
        if t.code != 0 {
            self.blocks
                .write(At::Declared(o, throwables::CODE), Value::Int(t.code), line)?;
        }
        self.raise(o);
        Ok(())
    }

    /// The line and the page a step of the page of throwables reports at: the innermost frame
    /// that is not that page's, as PHP reports what its own code meets at its caller's.
    fn caller_at(&self, line: u32) -> (u32, &'static [u8]) {
        let prelude = throwables::page();
        self.frames
            .iter()
            .rev()
            .find(|f| !std::ptr::eq(f.page, prelude))
            .map_or((line, b"" as &[u8]), |f| {
                (f.code.lines[f.pc.saturating_sub(1)], &f.page.path)
            })
    }

    /// One of whp's own steps the page of throwables calls.
    pub(super) fn intrinsic(&mut self, step: Intrinsic, line: u32) -> Result<(), Refusal> {
        let (at, file) = self.caller_at(line);
        let refuse = |what: &str| Err(Refusal::at(what, at).in_file(file));
        let (t, shown): (PropType, &[u8]) = match step {
            Intrinsic::TraceText | Intrinsic::Text | Intrinsic::Message => {
                let scope = self.frames.last().expect("a frame").scope;
                let Some(Value::Object(this)) = self.blocks.var(scope, b"this") else {
                    unreachable!("a throwable's method")
                };
                let mut out = Vec::new();
                let made = match step {
                    Intrinsic::TraceText => {
                        self.trace_text(this, &mut out);
                        Ok(())
                    }
                    Intrinsic::Text => self.throwable_text(this, &mut out, at),
                    _ => self.message_text(this, at).map(|m| out = m),
                };
                if let Err(r) = made {
                    return Err(r.in_file(file));
                }
                let d = self.blocks.current_block();
                let s = self.blocks.adopt(d, out);
                if step == Intrinsic::Text {
                    self.blocks.write(
                        At::Declared(this, throwables::STRING),
                        Value::Str(s),
                        line,
                    )?;
                }
                self.stack.push(Value::Str(s));
                return Ok(());
            }
            Intrinsic::Hidden => {
                return refuse(
                    "the value a SensitiveParameterValue hides, which whp does not keep: it makes one only in a trace's arguments",
                );
            }
            Intrinsic::Argc => {
                let given = self
                    .frames
                    .last()
                    .and_then(|f| f.func)
                    .map_or(0, |(_, n)| n);
                self.stack.push(Value::Int(given as i64));
                return Ok(());
            }
            Intrinsic::SetPrevious => {
                let v = self.pop();
                let scope = self.frames.last().expect("a frame").scope;
                let Some(Value::Object(this)) = self.blocks.var(scope, b"this") else {
                    unreachable!("a throwable's constructor")
                };
                self.blocks
                    .write(At::Declared(this, throwables::PREVIOUS), v, line)?;
                self.stack.push(Value::Null);
                return Ok(());
            }
            Intrinsic::Str => (PropType::of(types::STRING, b"string"), b"string"),
            Intrinsic::Int => (PropType::of(types::INT, b"int"), b"int"),
            Intrinsic::NullableStr => (
                PropType::of(types::STRING | types::NULL, b"?string"),
                b"?string",
            ),
            Intrinsic::NullableInt => (PropType::of(types::INT | types::NULL, b"?int"), b"?int"),
            Intrinsic::Previous => (
                PropType::class(b"throwable", true, b"?Throwable"),
                b"?Throwable",
            ),
        };
        let nullable = t.has(types::NULL);
        let Value::Int(n) = self.pop() else {
            unreachable!("a parameter's position")
        };
        let v = self.pop();
        if matches!(v, Value::Null) && !nullable {
            return refuse("null given to a throwable's constructor, a deprecation PHP prints");
        }
        let d = self.blocks.current_block();
        // The arguments are taken in the mode of the code that called the constructor.
        let strict = self.frames.last().is_some_and(|f| f.strict_call);
        match self.fit(&t, v, d, strict, line) {
            Ok(v) => {
                self.stack.push(v);
                Ok(())
            }
            Err(r) if r.what == typed::NOT_ITS_TYPE => {
                self.not_taken(v, n as usize, shown, (at, file), line)
            }
            Err(r) => Err(r.in_file(file)),
        }
    }

    /// What PHP throws where the constructor of PHP's throwable running is given `v` at the
    /// parameter in position `n`, which takes the type `shown`: thrown inside the constructor,
    /// from where it was called, `at` in `file`.
    fn not_taken(
        &mut self,
        v: Value,
        n: usize,
        shown: &[u8],
        (at, file): (u32, &'static [u8]),
        line: u32,
    ) -> Result<(), Refusal> {
        let f = *self.frames.last().expect("a frame");
        let (func, _) = f.func.expect("a throwable's constructor");
        let param = &f.page.names[func.params[n - 1] as usize];
        let mut m = func.shown().into_bytes();
        m.extend_from_slice(format!("(): Argument #{n} ($").as_bytes());
        m.extend_from_slice(param);
        m.extend_from_slice(b") must be of type ");
        m.extend_from_slice(shown);
        m.extend_from_slice(b", ");
        m.extend(value_shown(&self.blocks, v));
        m.extend_from_slice(b" given");
        self.blocks.release_temp(v);
        self.throw_named(Refusal::throws(b"TypeError", m, at), None, line)?;
        let o = self.throws.last().expect("a throw").obj;
        self.blocks.write(
            At::Declared(o, throwables::FILE),
            Value::Str(Str::Page(file)),
            line,
        )?;
        self.blocks.write(
            At::Declared(o, throwables::LINE),
            Value::Int(at as i64),
            line,
        )
    }

    /// `throw`: the value on top of the stack thrown, where it is a throwable.
    pub(super) fn throw_op(&mut self, line: u32) -> Result<(), Refusal> {
        match self.pop() {
            Value::Object(o) if throwables::is_throwable(self.blocks.class_of(o)) => {
                self.raise(o);
                Ok(())
            }
            v => {
                self.blocks.release_temp(v);
                let m: &[u8] = match v {
                    Value::Object(_) => b"Cannot throw objects that do not implement Throwable",
                    _ => b"Can only throw objects",
                };
                Err(Refusal::throws(ERROR, m, line))
            }
        }
    }

    /// `catch`'s test: whether the throwable caught is of the class lowercased `key` names.
    pub(super) fn caught_is(&self, key: &[u8]) -> bool {
        let o = self.caught.expect("a throwable caught");
        let find = |k: &[u8]| self.declared_class(k);
        family::is_a(&find, self.blocks.class_of(o), key)
    }

    /// The throwable caught, pushed, or, where `on`, thrown on.
    pub(super) fn take_caught(&mut self, on: bool) {
        let o = self.caught.take().expect("a throwable caught");
        match on {
            true => self.raise(o),
            false => self.stack.push(Value::Object(o)),
        }
    }

    /// A `finally` run from the frame now, coming back to `back`; where `value`, the value on top
    /// of the stack kept through it.
    pub(super) fn fast_call(&mut self, region: u32, back: usize, value: bool) {
        let value = value.then(|| self.pop());
        self.fasts.push(Fast {
            frame: self.frames.len() - 1,
            region,
            then: FastThen::Back(back),
            value,
        });
    }

    /// The end of a `finally`: back where it was run from, its value pushed again, or its throw
    /// thrown on.
    pub(super) fn fast_ret(&mut self, region: u32, line: u32) -> Result<(), Refusal> {
        let f = self.fasts.pop().expect("a finally running");
        debug_assert!(f.region == region && f.frame == self.frames.len() - 1);
        match f.then {
            FastThen::Back(pc) => {
                if let Some(v) = f.value {
                    self.stack.push(v);
                }
                self.frame().pc = pc;
            }
            FastThen::Throw(o) => self.raise(o),
            FastThen::Close(start) => {
                return self.close_from(start, region as usize, line);
            }
        }
        Ok(())
    }

    /// A `finally` left for good, by a return or by a throw from inside it: what it ran for is
    /// let go, and where that was a throw and `over` is thrown now, it ends `over`'s chain.
    fn fast_discard(
        &mut self,
        frame: usize,
        region: u32,
        over: Option<ObjRef>,
        line: u32,
    ) -> Result<(), Refusal> {
        let Some(n) = self
            .fasts
            .iter()
            .rposition(|f| f.frame == frame && f.region == region)
        else {
            return Ok(());
        };
        let f = self.fasts.remove(n);
        if let Some(v) = f.value {
            self.blocks.release_temp(v);
        }
        if let FastThen::Throw(o) = f.then {
            match over {
                Some(newer) => self.chain(newer, o, line)?,
                None => self.blocks.release(Value::Object(o)),
            }
        }
        Ok(())
    }

    /// `FastDiscard`: the innermost frame's `finally` of `region` left by a return.
    pub(super) fn fast_leave(&mut self, region: u32, line: u32) -> Result<(), Refusal> {
        self.fast_discard(self.frames.len() - 1, region, None, line)
    }

    /// One step of a throw at the innermost frame: where the frame has a try statement around
    /// the instruction that threw, what the frame holds above the statement is let go and the
    /// throw lands at its catches or its `finally`; where it has none, the frame is unwound and
    /// left, its variables let go in the order a return lets them go.
    pub(super) fn catch_step(&mut self, line: u32, sink: &mut dyn Write) -> Result<Flow, Refusal> {
        self.merge_throws(line)?;
        // A comparison callback whp checks the answers of throws nothing.
        let depth = self.throws.last().map_or(0, |t| t.depth);
        if self.checking_above(depth + 1) {
            return Err(Refusal::at(callbacks::CHECKED_SPEAKS, line));
        }
        let Some(fi) = self.frames.len().checked_sub(1) else {
            return self.uncaught(line, sink);
        };
        let f = self.frames[fi];
        if f.unwound {
            if f.kind == FrameKind::Main {
                return self.uncaught(line, sink);
            }
            return self.throw_out(line);
        }
        let landing = self.throws.last().expect("a throw").landing;
        if let Some(l) = landing {
            let t = self.throws.pop().expect("a throw");
            let r = f.code.tries[l.region as usize];
            if l.catch {
                self.caught = Some(t.obj);
                self.frame().pc = r.catches.expect("catches") as usize;
            } else {
                self.fasts.push(Fast {
                    frame: fi,
                    region: l.region,
                    then: FastThen::Throw(t.obj),
                    value: None,
                });
                self.frame().pc = r.finally.expect("a finally").0 as usize;
            }
            return Ok(Flow::Go);
        }
        // The calls the machine was making for the instruction that threw are given up.
        while let Some(d) = self.drives.last()
            && d.base >= self.frames.len()
        {
            if d.debugging() {
                return Err(Refusal::at(
                    "a throw out of __debugInfo, which PHP makes a fatal error",
                    line,
                ));
            }
            if d.native().is_some() {
                return Err(Refusal::at(super::lazy::THROWN_OUT, line));
            }
            self.give_up_drive();
        }
        // A throw out of what a return lets go of outside every try statement it is in passes
        // them all.
        if f.returning {
            return self.unwind_for_throw(fi, line);
        }
        let at = f.pc.saturating_sub(1) as u32;
        let obj = self.throws.last().expect("a throw").obj;
        for (ri, r) in f.code.tries.iter().enumerate().rev() {
            if !r.holds(at) || f.code.left.contains(&(at, ri as u32)) {
                continue;
            }
            let in_body = at < r.catches.unwrap_or(r.end);
            let catch = in_body && r.catches.is_some();
            if catch || (at < r.end && r.finally.is_some()) {
                self.cut_frame(&f, r.stack as usize, r.walks as usize);
                self.throws.last_mut().expect("a throw").landing = Some(Landing {
                    region: ri as u32,
                    catch,
                });
                return Ok(Flow::Go);
            }
            if r.finally.is_some_and(|(start, _)| at >= start) {
                // The throw leaves a `finally` running, which ends there.
                self.fast_discard(fi, ri as u32, Some(obj), line)?;
            }
        }
        self.unwind_for_throw(fi, line)
    }

    /// What frame `f` holds above `stack` operands and `walks` walks of its own let go, and what
    /// its instructions had under way; the object of a `new` whose arguments it cuts short with
    /// no destructor to run.
    pub(super) fn cut_frame(&mut self, f: &Frame, stack: usize, walks: usize) {
        for o in self.news_above(f.base + stack) {
            self.blocks.never_destruct(o);
        }
        let held: Vec<Value> = self
            .stack
            .drain((f.base + stack).min(self.stack.len())..)
            .collect();
        for v in held {
            self.blocks.release_temp(v);
        }
        while self.walks.len() > f.walks + walks {
            let w = self.walks.pop().expect("a walk");
            self.end_walk(w);
        }
        self.cut_to(f.marks);
    }

    /// The first step of leaving frame `fi`, which has no try statement to take the throw: what
    /// it holds is let go, a call's variables in the order a return lets them go. A constructor
    /// that `new` called leaves its object with no destructor to run.
    fn unwind_for_throw(&mut self, fi: usize, line: u32) -> Result<Flow, Refusal> {
        let f = self.frames[fi];
        match f.kind {
            FrameKind::Main => {
                // What the page's own run holds above its variables goes before PHP prints the
                // throwable.
                self.frame().unwound = true;
                self.cut_frame(&f, 0, 0);
                return Ok(Flow::Go);
            }
            FrameKind::Collected => {
                return Err(Refusal::at("a cycle collection PHP runs on its own", line));
            }
            _ => {}
        }
        self.frame().unwound = true;
        self.frame().kept = None;
        self.cut_frame(&f, 0, 0);
        if let Some(c) = f.kept {
            self.blocks.release_cell(c);
        }
        if f.kind == FrameKind::Include {
            for (_, c) in self.page_statics.pop().expect("a page's run") {
                self.blocks.release_cell(c);
            }
            return Ok(Flow::Go);
        }
        self.opcache_lets_go(&f, line)?;
        let this = self.blocks.remove_var(f.scope, b"this");
        if let (Some(s), Some((func, _)), Some(caller)) = (this, f.func, fi.checked_sub(1)) {
            let c = self.frames[caller];
            if *func.key == *b"__construct"
                && matches!(
                    c.code.ops.get(c.pc.wrapping_sub(1)),
                    Some(Op::CallMethod { keep: true, .. })
                )
                && let Value::Object(o) = self.blocks.deref(s)
            {
                self.blocks.never_destruct(o);
            }
        }
        for &n in &f.code.vars {
            if let Some(s) = self.blocks.remove_var(f.scope, &f.page.names[n as usize]) {
                self.blocks.release_slot_held(s);
            }
        }
        for name in self.blocks.take_named(f.scope) {
            if let Some(s) = self.blocks.remove_var(f.scope, &name) {
                self.blocks.release_slot_held(s);
            }
        }
        if self.blocks.vars_hold_object(f.scope) {
            return Err(Refusal::at(UNKNOWN_ORDER, line));
        }
        self.blocks.release_vars(f.scope);
        self.release_extra_args(fi + 1);
        if let Some(this) = this {
            match f.kind {
                FrameKind::Destructor => self.blocks.release_slot_temp(this),
                _ => self.blocks.release_slot_held(this),
            }
        }
        Ok(Flow::Go)
    }

    /// The last step of leaving a frame a throw unwound: it goes, and the throw is at its caller,
    /// settled into the caller's block where the frame was a call's.
    fn throw_out(&mut self, line: u32) -> Result<Flow, Refusal> {
        let f = self.frames.pop().expect("a frame");
        let n = self.frames.len();
        while self.fasts.last().is_some_and(|x| x.frame >= n) {
            let x = self.fasts.pop().expect("a finally");
            if let Some(v) = x.value {
                self.blocks.release_temp(v);
            }
            if let FastThen::Throw(o) = x.then {
                self.blocks.release(Value::Object(o));
            }
        }
        match f.kind {
            FrameKind::Include => self.include_ends(f.page),
            // A throw out of a generator's frame ends the generator, and goes on into the frame
            // under it.
            FrameKind::Function if f.generating.is_some() => {
                self.live_calls -= 1;
                self.generator_left(&f, None, true, line)?;
            }
            FrameKind::Function | FrameKind::Destructor | FrameKind::Collected => {
                self.live_calls -= 1;
                let t = self.throws.last().expect("a throw").obj;
                let v = self.blocks.pop_call(Value::Object(t));
                let Value::Object(t) = v else {
                    unreachable!("a throwable")
                };
                self.throws.last_mut().expect("a throw").obj = t;
                self.call_gone(&f);
                if f.kind == FrameKind::Destructor {
                    let (o, owed) = self.dying.pop().expect("a running destructor");
                    self.blocks.after_destructor(o, owed);
                }
            }
            FrameKind::Main => unreachable!("the page's own frame"),
        }
        self.throw_left(line)
    }

    /// A throw out of the innermost frame, which went: it is at the caller.
    pub(super) fn throw_left(&mut self, line: u32) -> Result<Flow, Refusal> {
        let t = self.throws.last_mut().expect("a throw");
        t.depth -= 1;
        t.landing = None;
        self.merge_throws(line)?;
        Ok(Flow::Go)
    }

    /// A call returning while a throw is at its frame, out of a destructor its variables' release
    /// ran: once it has gone, its value let go, the throw is at its caller.
    pub(super) fn left_throwing(&mut self, f: Frame, v: Value, line: u32) -> Result<Flow, Refusal> {
        self.blocks.release_temp(v);
        if let Some(c) = f.kept {
            self.blocks.release_cell(c);
        }
        let t = self.throws.last().expect("a throw").obj;
        let Value::Object(t) = self.blocks.pop_call(Value::Object(t)) else {
            unreachable!("a throwable")
        };
        self.throws.last_mut().expect("a throw").obj = t;
        self.call_gone(&f);
        match f.kind {
            FrameKind::Destructor => {
                let (o, owed) = self.dying.pop().expect("a running destructor");
                self.blocks.after_destructor(o, owed);
            }
            FrameKind::Collected => {
                return Err(Refusal::at("a cycle collection PHP runs on its own", line));
            }
            _ => {}
        }
        self.throw_left(line)
    }

    /// A throw that no frame took, every frame it passed left: PHP prints it, as its own
    /// `__toString` writes it where its class has one, called first. Then the request goes on to
    /// its end with status 255; thrown once that end had begun, no destructor runs after it.
    fn uncaught(&mut self, line: u32, sink: &mut dyn Write) -> Result<Flow, Refusal> {
        if self.drives.last().is_some_and(|d| d.uncaught()) {
            return Err(Refusal::at(
                "a throw out of the __toString of a throwable no frame caught",
                line,
            ));
        }
        // The exception handler takes it, where there is one: one that threw is done.
        if self.handler_takes(line)? {
            return Ok(Flow::Go);
        }
        let o = self.throws.pop().expect("a throw").obj;
        let class = self.blocks.class_of(o);
        let m = class
            .method(b"__tostring")
            .expect("a throwable's __toString");
        let (page, _) = self.func_at(class, m.at);
        if std::ptr::eq(page, throwables::page()) {
            let mut text = Vec::new();
            self.throwable_text(o, &mut text, line)?;
            return self.uncaught_printed(o, &text, line, sink);
        }
        self.stack.push(Value::Object(o));
        self.dup(Value::Object(o));
        self.after_uncaught(line);
        self.call_own(b"__tostring", 0, true, line)?;
        Ok(Flow::Go)
    }

    /// Throwable `o`, uncaught, printed as PHP prints it with `text` as its text, and the holder
    /// its throw kept let go. The page's own run then goes, and the request's end follows; where
    /// that end had begun, its last phase.
    pub(super) fn uncaught_printed(
        &mut self,
        o: ObjRef,
        text: &[u8],
        line: u32,
        sink: &mut dyn Write,
    ) -> Result<Flow, Refusal> {
        use super::traces::Form;
        // The throw left every `@` under way.
        self.silences_left(0);
        let (file, at) = self.uncaught_at(o);
        let at = at.and_then(|l| u32::try_from(l).ok()).unwrap_or(0);
        self.uncaught_recorded(text, file, at);
        // An uncaught throwable is a fatal error: shown, logged, or neither, as the errors'
        // settings say now. PHP's server answers 500 for one not shown, reported or not, before
        // any of the page went out.
        let display = self.display_errors();
        if display == Display::Off {
            self.server_error = !self.headers_sent();
        }
        if self.reported(crate::ini::E_ERROR) {
            if self.setting_on(b"log_errors") {
                let mut logged = self.uncaught_text(o, text, Form::Logged);
                if logged.last() == Some(&b'\n') {
                    logged.pop();
                }
                self.log(logged, line)?;
            }
            match display {
                Display::Off => {}
                // PHP's server shows an error on stderr in the page, as on stdout.
                Display::Stderr if !self.html_errors && !self.is_served() => {
                    let shown = self.uncaught_text(o, text, Form::Stderr);
                    self.shown_on_stderr(shown);
                }
                Display::Stdout | Display::Stderr => {
                    let form = if self.html_errors {
                        Form::Html
                    } else {
                        Form::Plain
                    };
                    let around = |name: &[u8]| self.setting(name).unwrap_or_default().to_vec();
                    let mut out = around(b"error_prepend_string");
                    out.extend_from_slice(&self.uncaught_text(o, text, form));
                    out.extend_from_slice(&around(b"error_append_string"));
                    self.shown(out, sink, line)?;
                }
            }
        }
        self.status = UNCAUGHT_STATUS;
        self.blocks.release(Value::Object(o));
        self.after_uncaught_throw();
        Ok(Flow::Go)
    }

    /// `exit` lets go of every throw and every `finally` under way: none of them runs.
    pub(super) fn drop_throws(&mut self) {
        for t in std::mem::take(&mut self.throws) {
            self.blocks.release(Value::Object(t.obj));
        }
        if let Some(o) = self.caught.take() {
            self.blocks.release(Value::Object(o));
        }
        for f in std::mem::take(&mut self.fasts) {
            if let Some(v) = f.value {
                self.blocks.release(v);
            }
            if let FastThen::Throw(o) = f.then {
                self.blocks.release(Value::Object(o));
            }
        }
    }

    /// The method a class's table names, and the page that declares it: one of PHP's throwables'
    /// where the class inherits it from one.
    pub(super) fn prelude_func(
        at: crate::compile::MethodRef,
    ) -> Option<(&'static Page, &'static Function)> {
        if at.class == crate::compile::OWN_CLASS {
            return None;
        }
        let k = at.class.checked_sub(PRELUDE_CLASS)? as usize;
        let page = throwables::page();
        Some((page, &page.classes[k].methods[at.method as usize]))
    }
}
