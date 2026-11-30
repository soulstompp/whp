// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The hooks PHP calls for what an object does not have, or has out of the running code's reach:
//! `__get`, `__set`, `__isset` and `__unset` for a property, `__call` and `__callStatic` for a
//! method. A property's hook is called for one not there, one unset (a typed one unset after it
//! was written, not one never written), and one the running code may not reach; while it runs
//! for a property of an object, the same hook reaches that property of that object as it is.

use super::*;
use crate::family::{self, Method, Prop};

/// A hook PHP calls for a property.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Hook {
    Get,
    Set,
    Isset,
    Unset,
}

impl Hook {
    /// The lowercased name of the method it calls.
    pub(super) fn key(self) -> &'static [u8] {
        match self {
            Hook::Get => b"__get",
            Hook::Set => b"__set",
            Hook::Isset => b"__isset",
            Hook::Unset => b"__unset",
        }
    }
}

/// How a read of a property asks after it, as the hooks PHP calls for it differ: as an
/// expression reads it; quietly, as `??` and a step of `isset` or `empty` read it; as the last
/// property `isset` asks after; as the last `empty` asks after.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Asking {
    Loud,
    Quiet,
    Isset,
    Empty,
}

/// What a write, a reference or a step into a property that `__get` gives meets: PHP gives it the
/// value `__get` returns and notices that the write goes nowhere, unless that value is an object.
pub(super) const INSIDE_HOOKED: &str =
    "a write inside a property __get gives, a notice PHP prints unless it gives an object";

/// What a reference to a property that `__get` gives meets.
pub(super) const HOOKED_REF: &str = "a reference to a property __get gives, a notice PHP prints";

/// What a compound assignment or `++`/`--` meets on a property `__get` gives where no `__set`
/// takes it back.
const HALF_HOOKED: &str = "a compound assignment to a property __get gives and no __set takes";

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Whether the running code reaching property `name` of object `o` calls `hook`: the object's
    /// class has it, the property is not there, unset, or out of the running code's reach, and
    /// that hook is not running for that property of that object.
    pub(super) fn hooked(&self, o: ObjRef, name: Str, hook: Hook) -> bool {
        let class = self.blocks.class_of(o);
        if class.method(hook.key()).is_none() {
            return false;
        }
        let bytes = self.blocks.bytes(name);
        let running = self.frames.iter().any(|f| {
            matches!(f.hook, Some((g, n, h)) if g == o && h == hook && self.blocks.bytes(n) == bytes)
        });
        if running {
            return false;
        }
        let find = |k: &[u8]| self.declared_class(k);
        match family::find_prop(&find, self.scope_class(), class, bytes) {
            Prop::Declared(i) => {
                self.blocks.slot(At::Declared(o, i as u32)).is_none()
                    && (class.info[i].ty.is_none() || self.blocks.cleared(o, i as u32))
            }
            Prop::Made => self.blocks.slot(At::Prop(o, name)).is_none(),
            Prop::Hidden(_) => true,
            Prop::Static => false,
        }
    }

    /// Where `__get`, about to be called for property `name` of object `o`, answers for a typed
    /// property its class declares, which `unset` reached: what it returns is held to the
    /// property's type once it has returned.
    fn check_got(&mut self, o: ObjRef, name: Str, line: u32) {
        let class = self.blocks.class_of(o);
        let find = |k: &[u8]| self.declared_class(k);
        if let Prop::Declared(i) =
            family::find_prop(&find, self.scope_class(), class, self.blocks.bytes(name))
            && class.info[i].ty.is_some()
        {
            self.after_got(class, i as u32, line);
        }
    }

    /// Calls `hook` on the object under its `argc` arguments, the property's name the first of
    /// them, as [`Machine::call_own`] calls a method: its value pushed where `keep`.
    pub(super) fn call_hook(
        &mut self,
        hook: Hook,
        argc: usize,
        keep: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let at = self.stack.len() - argc;
        let (Value::Object(o), Value::Str(n)) = (self.stack[at - 1], self.stack[at]) else {
            unreachable!("a hook's object and the property's name")
        };
        self.call_own(hook.key(), argc, keep, line)?;
        self.frame().hook = Some((o, n, hook));
        Ok(())
    }

    /// `base->name` read as `asking` reads it, its operands popped, where PHP calls a hook for it:
    /// read as an expression reads it, `__get`; quietly, `__isset`, then `__get` where it says
    /// the property is there, or `__get` alone where there is no `__isset`; as the last property
    /// `empty` asks after, `__isset`, then `__get`; as the last `isset` asks after, `__isset`
    /// alone. Gives back whether it was one.
    pub(super) fn hook_read(
        &mut self,
        base: Value,
        name: Value,
        asking: Asking,
        line: u32,
    ) -> Result<bool, Refusal> {
        let Value::Object(o) = base else {
            return Ok(false);
        };
        let class = self.blocks.class_of(o);
        if class.method(b"__get").is_none() && class.method(b"__isset").is_none() {
            return Ok(false);
        }
        // The hook is given a name PHP throws for only where none is called.
        let n = match asking {
            Asking::Loud => self.prop_text(name, line)?,
            _ => self.prop_text(name, line).map_err(Refusal::unthrown)?,
        };
        let hook = match asking {
            Asking::Loud => Hook::Get,
            Asking::Quiet if !self.hooked(o, n, Hook::Isset) => Hook::Get,
            _ => Hook::Isset,
        };
        if !self.hooked(o, n, hook) {
            return Ok(false);
        }
        self.blocks.release_temp(name);
        self.stack.push(base);
        self.stack.push(Value::Str(n));
        if hook == Hook::Get {
            self.check_got(o, n, line);
            return self.call_hook(Hook::Get, 1, true, line).map(|()| true);
        }
        self.dup(base);
        self.dup(Value::Str(n));
        self.after_exists(asking != Asking::Isset, line);
        self.call_hook(Hook::Isset, 1, true, line)?;
        Ok(true)
    }

    /// Once `__isset` has said whether property `name` of object `o` is there, the two left on the
    /// stack: where it is and `get`, `__get` called for it, or the property read quietly where
    /// `__get` is not called; otherwise null, or true where it is and not `get`.
    pub(super) fn hook_exists(
        &mut self,
        exists: bool,
        get: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let n = self.stack.len();
        let (Value::Object(o), Value::Str(name)) = (self.stack[n - 2], self.stack[n - 1]) else {
            unreachable!("a hook's object and the property's name")
        };
        if exists && get && self.hooked(o, name, Hook::Get) {
            self.check_got(o, name, line);
            return self.call_hook(Hook::Get, 1, true, line);
        }
        let name = self.pop();
        let base = self.pop();
        let v = match (exists, get) {
            (true, true) => {
                let v = self.property(base, name, Read::Quiet, line);
                v.inspect(|&v| self.blocks.share(v))
            }
            (true, false) => Ok(Value::Bool(true)),
            (false, _) => Ok(Value::Null),
        };
        self.blocks.release_temp(base);
        let v = v?;
        self.stack.push(v);
        Ok(())
    }

    /// The object and the property's name where the place `root[rest…]` ends in a property PHP
    /// calls `hook` for. A property met on the way that `__get` gives, PHP writes through the
    /// value it returns, which whp does not; where `quietly`, as `??=` reaches it, one `__isset`
    /// asks after too. The way there is first looked over without a word; only where it ends at
    /// such a property is it taken again with what PHP raises on it, each step's held key first.
    pub(super) fn hook_target(
        &mut self,
        root: At,
        rest: &[Value],
        props: u32,
        append: bool,
        hook: Hook,
        line: u32,
    ) -> Result<Option<(ObjRef, Str)>, Refusal> {
        let noted = self.blocks.noted_len();
        match self.hook_target_walk(root, rest, props, (append, hook), false, line)? {
            None => {
                self.blocks.unnote(noted);
                Ok(None)
            }
            Some(_) => {
                self.blocks.unnote(noted);
                self.hook_target_walk(root, rest, props, (append, hook), true, line)
            }
        }
    }

    fn hook_target_walk(
        &mut self,
        root: At,
        rest: &[Value],
        props: u32,
        (append, hook): (bool, Hook),
        aloud: bool,
        line: u32,
    ) -> Result<Option<(ObjRef, Str)>, Refusal> {
        if rest.is_empty() || props == 0 {
            return Ok(None);
        }
        let Some(mut v) = self.value_at(root) else {
            return Ok(None);
        };
        let quietly = hook == Hook::Isset;
        for (n, &k) in rest.iter().enumerate() {
            let last = n + 1 == rest.len() && !append;
            if aloud && !last {
                self.held_step_warned(n)?;
            }
            if prop_bit(props, n) == 0 {
                v = match v {
                    Value::Array(_) => self.element(v, k, Read::Quiet, line)?,
                    _ => return Ok(None),
                };
                continue;
            }
            let Value::Object(o) = v else {
                return Ok(None);
            };
            if last {
                // The hook is given a name PHP throws for only where none is called.
                let text = match quietly {
                    true => self.prop_text(k, line).map_err(Refusal::unthrown)?,
                    false => self.prop_text(k, line)?,
                };
                // Quietly, `__get` is called where there is no `__isset`.
                let hooked =
                    self.hooked(o, text, hook) || (quietly && self.hooked(o, text, Hook::Get));
                if hooked {
                    return Ok(Some((o, text)));
                }
            }
            let name = match quietly {
                true => self.prop_name(k, line).map_err(Refusal::unthrown)?,
                false => self.prop_name(k, line)?,
            };
            if last {
                return Ok(None);
            }
            if self.hooked(o, name, Hook::Get) || (quietly && self.hooked(o, name, Hook::Isset)) {
                return Err(Refusal::at(INSIDE_HOOKED, line));
            }
            v = self.property(v, Value::Str(name), Read::Quiet, line)?;
        }
        Ok(None)
    }

    /// `o->name = v`: `__set`, `v` kept on the stack as the assignment's value; the stack's
    /// holder of `v` is the assignment's.
    pub(super) fn hook_set(
        &mut self,
        o: ObjRef,
        name: Str,
        v: Value,
        line: u32,
    ) -> Result<(), Refusal> {
        self.stack.push(v);
        self.dup(Value::Object(o));
        self.stack.push(Value::Str(name));
        self.dup(v);
        self.call_hook(Hook::Set, 2, false, line)
    }

    /// `unset(o->name)`: `__unset`.
    pub(super) fn hook_unset(&mut self, o: ObjRef, name: Str, line: u32) -> Result<(), Refusal> {
        self.dup(Value::Object(o));
        self.stack.push(Value::Str(name));
        self.call_hook(Hook::Unset, 1, false, line)
    }

    /// Whether a compound assignment or `++`/`--` to `o->name` calls hooks: `__get`, then `__set`
    /// for the result. One `__get` serves alone is refused.
    pub(super) fn hooks_both(&self, o: ObjRef, name: Str, line: u32) -> Result<(), Refusal> {
        match self.hooked(o, name, Hook::Set) {
            true => Ok(()),
            false => Err(Refusal::at(HALF_HOOKED, line)),
        }
    }

    /// `o->name op= v`: `__get`, then `__set` of the result, kept where `keep`; the stack's holder
    /// of `v` is the assignment's.
    pub(super) fn hook_compound(
        &mut self,
        (o, name): (ObjRef, Str),
        v: Value,
        (op, keep): (BinOp, bool),
        line: u32,
    ) -> Result<(), Refusal> {
        self.hooks_both(o, name, line)?;
        self.dup(Value::Object(o));
        self.stack.push(Value::Str(name));
        self.stack.push(v);
        self.dup(Value::Object(o));
        self.stack.push(Value::Str(name));
        self.after_compound(op, keep, true, line);
        self.call_hook(Hook::Get, 1, true, line)
    }

    /// `++` or `--` on `o->name`: `__get`, then `__set` of the value stepped; the value before or
    /// after the step pushed.
    pub(super) fn hook_step(
        &mut self,
        (o, name): (ObjRef, Str),
        (pre, inc): (bool, bool),
        line: u32,
    ) -> Result<(), Refusal> {
        self.hooks_both(o, name, line)?;
        self.dup(Value::Object(o));
        self.stack.push(Value::Str(name));
        self.dup(Value::Object(o));
        self.stack.push(Value::Str(name));
        self.after_step(pre, inc, line);
        self.call_hook(Hook::Get, 1, true, line)
    }

    /// Once `__get` has given the value a `++` or `--` steps, on top of the stack, the object and
    /// the name under it: the result pushed under those, and `__set` called with the value
    /// stepped.
    pub(super) fn hook_stepped(&mut self, pre: bool, inc: bool, line: u32) -> Result<(), Refusal> {
        let old = self.pop();
        let new = self.step_of(old, inc, line);
        let new = match new {
            Ok(v) => v,
            Err(e) => {
                self.blocks.release_temp(old);
                return Err(e);
            }
        };
        let at = self.stack.len() - 2;
        if pre {
            self.blocks.share(new);
            self.stack.insert(at, new);
            self.blocks.release_temp(old);
        } else {
            self.stack.insert(at, old);
        }
        self.stack.push(new);
        self.call_hook(Hook::Set, 2, false, line)
    }

    /// The first half of `o->name ??= v`, the place's `keys` on the stack: `__isset`, then
    /// `__get` where it says the property is there; `__get` alone where there is no `__isset`.
    pub(super) fn hook_coalesce(
        &mut self,
        (o, name): (ObjRef, Str),
        (end, keys): (u32, u32),
        line: u32,
    ) -> Result<(), Refusal> {
        if !self.hooked(o, name, Hook::Isset) {
            self.dup(Value::Object(o));
            self.stack.push(Value::Str(name));
            self.after_coalesce_got(end, keys, line);
            return self.call_hook(Hook::Get, 1, true, line);
        }
        for _ in 0..2 {
            self.dup(Value::Object(o));
            self.stack.push(Value::Str(name));
        }
        self.after_coalesce(end, keys, true, line);
        self.call_hook(Hook::Isset, 1, true, line)
    }

    /// The method a `->` call finds where the object on top of the stack has none of its name,
    /// or one the running code may not reach: its class's `__call`, given the name `given`.
    pub(super) fn missing_method(&self, spelled: Str, given: Str) -> Option<Callee> {
        let Value::Object(o) = self.top() else {
            return None;
        };
        let class = self.blocks.class_of(o);
        let key = self.blocks.bytes(spelled).to_ascii_lowercase();
        let find = |k: &[u8]| self.declared_class(k);
        if let Method::Found(_) = family::find_method(&find, self.scope_class(), class, &key) {
            return None;
        }
        let m = class.method(b"__call")?;
        let (page, func) = self.func_at(class, m.at);
        Some(Callee::Hooked {
            page,
            func,
            name: given,
            this: Some(o),
            called: class,
            under: true,
        })
    }

    /// The method a `C::name()` call finds in frame `f` where `class`, named as `spec` names it,
    /// has none of lowercased name `key`, or one the code may not reach: `__call` with the
    /// frame's `$this` where that is an object of `class`, its object's own, else
    /// `__callStatic`, given the name `spelled`, `self` and `parent` passing on the class
    /// called. An abstract `__callStatic` PHP throws for, naming the method called.
    pub(super) fn missing_static(
        &self,
        f: &Frame,
        spec: ClassSpec,
        class: &'static Class,
        key: &[u8],
        spelled: Str,
        line: u32,
    ) -> Option<Result<Callee, Refusal>> {
        let find = |k: &[u8]| self.declared_class(k);
        if class.kin.kind == ClassKind::Trait {
            return None;
        }
        if let Method::Found(_) = family::find_static_method(&find, f.class, class, key) {
            return None;
        }
        let this = match self.blocks.var(f.scope, b"this") {
            Some(Value::Object(o))
                if f.class.is_some()
                    && family::is_a(&find, self.blocks.class_of(o), &class.key) =>
            {
                Some(o)
            }
            _ => None,
        };
        if let Some(o) = this
            && class.method(b"__call").is_some()
        {
            let of = self.blocks.class_of(o);
            let m = of
                .method(b"__call")
                .expect("an object of a class with __call has one");
            let (page, func) = self.func_at(of, m.at);
            return Some(Ok(Callee::Hooked {
                page,
                func,
                name: spelled,
                this: Some(o),
                called: of,
                under: false,
            }));
        }
        let m = class.method(b"__callstatic")?;
        if m.is_abstract {
            let mut s = b"Cannot call abstract method ".to_vec();
            s.extend_from_slice(&super::members::member(
                &class.name,
                b"::",
                self.blocks.bytes(spelled),
            ));
            s.extend_from_slice(b"()");
            return Some(Err(Refusal::throws(ERROR, s, line)));
        }
        let (page, func) = self.func_at(class, m.at);
        let called = match (spec, f.called) {
            (ClassSpec::Own | ClassSpec::Parent, Some(c)) => c,
            _ => class,
        };
        Some(Ok(Callee::Hooked {
            page,
            func,
            name: spelled,
            this: None,
            called,
            under: false,
        }))
    }

    /// Before a call of PHP's `var_dump` or `print_r`, its `argc` arguments on the stack, where
    /// one it prints has a `__debugInfo`: that is called before its argument is printed, the
    /// instruction to run again once it has returned. `var_dump` writes each argument to `sink`
    /// as its turn comes, after the `__debugInfo` of each before it, and the call is done here.
    /// Gives back whether it was one.
    pub(super) fn debug_due(
        &mut self,
        key: &[u8],
        argc: usize,
        sink: &mut dyn Write,
        line: u32,
    ) -> Result<bool, Refusal> {
        let printed = match key {
            b"var_dump" => argc,
            b"print_r" => argc.min(1),
            _ => return Ok(false),
        };
        // Inside a destructor an `unset` of a declared property began, PHP still counts that
        // property on its object.
        let frames = &self.frames;
        self.unsetting.retain(|&d| {
            frames
                .get(d..)
                .is_some_and(|up| up.iter().any(|f| f.kind == FrameKind::Destructor))
        });
        if !self.unsetting.is_empty() {
            return Err(Refusal::at(
                "var_dump() or print_r() inside a destructor an unset of a declared property began",
                line,
            ));
        }
        if !matches!(
            self.pending.last(),
            Some(Pending {
                callee: Callee::Builtin(_),
                ..
            })
        ) {
            return Ok(false);
        }
        // PHP throws for the arguments before it prints anything.
        if self.misfit_before(key, argc, usize::MAX) {
            return Ok(false);
        }
        let at = self.stack.len() - argc;
        let wants =
            |m: &Self, n: usize| matches!(m.stack[at + n], Value::Object(o) if m.blocks.debugs(o));
        let depth = self.frames.len();
        let mine = self.debugged.last().is_some_and(|d| d.depth == depth);
        if !mine {
            if !(0..printed).any(|n| wants(self, n)) {
                return Ok(false);
            }
            self.debugged.push(Debugging {
                depth,
                printed: 0,
                given: None,
            });
        }
        loop {
            let d = self.debugged.last().expect("a printer's arguments");
            let (n, given) = (d.printed, d.given);
            if n == printed {
                // `print_r` runs as a built-in, with what `__debugInfo` gave.
                if key == b"print_r" {
                    return Ok(false);
                }
                self.debugged.pop();
                for v in self.stack.split_off(at) {
                    self.blocks.release_temp(v);
                }
                self.pending.pop();
                self.stack.push(Value::Null);
                return Ok(true);
            }
            if given.is_none() && wants(self, n) {
                self.frame().pc -= 1;
                let v = self.stack[at + n];
                self.dup(v);
                self.after_debug(line);
                self.call_own(b"__debuginfo", 0, true, line)?;
                return Ok(true);
            }
            if key == b"print_r" {
                self.debugged
                    .last_mut()
                    .expect("a printer's arguments")
                    .printed = n + 1;
                continue;
            }
            let shown = match given {
                Some(Value::Array(a)) => Some(a),
                _ => None,
            };
            // What it shows of a closure or an object of the base's inside it is made now, as
            // its turn comes.
            let mut inner = vec![self.stack[at + n]];
            inner.extend(shown.map(Value::Array));
            if (self.blocks.has_closures() || self.blocks.has_states())
                && let Err(r) = self.show_closures(&inner, line)
            {
                self.blocks.unshow_closures();
                return Err(r);
            }
            let mut out = Vec::new();
            let dumped = builtins::dump(&self.blocks, self.stack[at + n], shown, &mut out, line);
            self.blocks.unshow_closures();
            dumped?;
            self.out_bytes += out.len() as u64;
            sink.write_all(&out)
                .map_err(|e| Refusal::at(format!("writing the page out: {e}"), line))?;
            self.wrote();
            if let Some(v) = given {
                self.blocks.release_temp(v);
            }
            let d = self.debugged.last_mut().expect("a printer's arguments");
            d.printed = n + 1;
            d.given = None;
        }
    }

    /// What `__debugInfo` returned, `r`, for the next argument of the printer about to run.
    pub(super) fn debugged(&mut self, r: Value, line: u32) -> Result<(), Refusal> {
        if !matches!(r, Value::Array(_)) {
            self.blocks.release_temp(r);
            return Err(Refusal::at(
                "a __debugInfo that returns no array, which PHP takes or stops for",
                line,
            ));
        }
        self.debugged
            .last_mut()
            .expect("a printer's arguments")
            .given = Some(r);
        Ok(())
    }

    /// What `__debugInfo` gave for the argument of the `print_r` the running frame calls now,
    /// handed to the blocks for it to print, with the machine's holder of it.
    pub(super) fn take_debugged(&mut self) -> Option<Value> {
        let depth = self.frames.len();
        if self.debugged.last().is_none_or(|d| d.depth != depth) {
            return None;
        }
        let d = self.debugged.pop().expect("a printer's arguments");
        if let Some(Value::Array(a)) = d.given {
            self.blocks.set_debug(vec![Some(a)]);
        }
        d.given
    }

    /// Lets go of what `__debugInfo` gave once its printer has run.
    pub(super) fn drop_debugged(&mut self, held: Value) {
        self.blocks.set_debug(Vec::new());
        self.blocks.release_temp(held);
    }
}

/// A `var_dump` or `print_r` whose arguments' `__debugInfo` are being called: the number of
/// frames there were at its call, how many of its arguments it has printed, and what the
/// `__debugInfo` of the next gave, with the machine's holder of it.
pub(super) struct Debugging {
    pub(super) depth: usize,
    pub(super) printed: usize,
    pub(super) given: Option<Value>,
}
