// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! Closures and callables. A closure is made where its expression runs: it takes the variables it
//! takes into a block of its own (a reference's cell homed in the request's block), its `$this`
//! and its class from the code making it. A call of it is a call, holding the closure while it
//! runs, its variables starting as what the closure took. A value called, `$f()`, finds what it
//! calls before its arguments run: a function by its name, a method by `'C::m'` or an array, an
//! object's `__invoke`, or a closure. A first-class callable, `f(...)`, is a closure of what it
//! names.

use super::*;
use crate::block::{Closure, Target};
use crate::compile::{CLOSURE_CLASS, Via};

/// What a call about to be entered runs besides its function.
#[derive(Clone, Copy, Default)]
pub(super) struct Entering {
    /// The closure, with the class its code runs in.
    pub closure: Option<(ObjRef, Option<&'static Class>)>,
    /// Whether the call is a call of a value, which a trace shows as a frame of its own.
    pub of_value: bool,
}

/// `Closure`'s own methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Own {
    Bind,
    BindTo,
    Call,
    FromCallable,
}

/// What a page meets binding a closure in a way PHP warns on.
const BIND_WARNS: &str = "binding a closure in a way PHP warns on";

/// What a callable resolves to: what it calls, the name it was found by (lowercased, for one of
/// PHP's functions), and the object a method is called on or the closure, left under the call's
/// arguments.
struct Found {
    callee: Callee,
    name: &'static [u8],
    base: Option<Value>,
}

/// What PHP's `call_user_func()`, `call_user_func_array()` and `set_error_handler()` say of a
/// callable they cannot call.
fn not_a_callback(via: Via, why: &[u8]) -> Refusal {
    let name: &[u8] = match via {
        Via::CallUserFuncArray => b"call_user_func_array(): Argument #1 ($callback) must be a valid callback, ",
        Via::ErrorHandler => b"set_error_handler(): Argument #1 ($callback) must be a valid callback or null, ",
        _ => b"call_user_func(): Argument #1 ($callback) must be a valid callback, ",
    };
    let mut m = name.to_vec();
    m.extend_from_slice(why);
    Refusal::throws(TYPE_ERROR, m, 0)
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// `function () use (…) { … }` or `fn () => …` reached in frame `f`: a closure of the page's
    /// function `n`, its block made, what it takes copied into it from the frame's scope (a
    /// variable not set warned of and taken as null), a reference's cell moved home to the
    /// request's block, its statics that start as literals made, then its `$this`.
    pub(super) fn make_closure(&mut self, f: &Frame, n: u32, line: u32) -> Result<(), Refusal> {
        let page = f.page;
        let func = &page.functions[n as usize];
        let def = func.closure.as_ref().expect("a closure's code");
        // A variable its `use` takes by value that is not set is warned of on its own line, and
        // taken as null.
        let mut unset = vec![false; def.captures.len()];
        for (i, &(name, by_ref)) in def.captures.iter().enumerate() {
            let name = &page.names[name as usize];
            if !by_ref && !def.arrow && self.blocks.var(f.scope, name).is_none() {
                unset[i] = true;
                let at = def.use_lines.get(i).copied().unwrap_or(line);
                let text = [&b"Undefined variable $"[..], name].concat();
                self.raise_error(errors::E_WARNING, &text, at)?;
            }
        }
        self.calls += 1;
        let made = self.calls;
        let d = self.blocks.closure_block(made);
        let mut slots: Vec<Option<Slot>> = Vec::new();
        for (i, &(name, by_ref)) in def.captures.iter().enumerate() {
            let name = &page.names[name as usize];
            if unset[i] {
                slots.push(Some(Slot::Val(Value::Null)));
                continue;
            }
            if by_ref {
                let c = self.blocks.cell_at(At::Var(f.scope, name), line)?;
                self.blocks.settle_cell(c, Home::REQUEST);
                slots.push(Some(Slot::Ref(c)));
                continue;
            }
            match self.blocks.var(f.scope, name) {
                Some(v) => {
                    self.blocks.share(v);
                    let v = self.blocks.settle(v, d);
                    slots.push(Some(Slot::Val(v)));
                }
                None => slots.push(None),
            }
        }
        for &(_, _, starts) in &def.statics {
            slots.push(starts.map(|l| {
                let v = lit(&page.lits[l as usize]);
                Slot::Ref(self.blocks.new_cell_in(v, d))
            }));
        }
        let this = match self.blocks.var(f.scope, b"this") {
            Some(Value::Object(t)) if !def.is_static => Some(t),
            _ => None,
        };
        if let Some(t) = this {
            self.blocks.share(Value::Object(t));
            let v = self.blocks.settle(Value::Object(t), d);
            slots.push(Some(Slot::Val(v)));
        }
        let c = Closure {
            target: Target::Code(page, func),
            block: Some((d, made as u32)),
            scope: f.class,
            called: f.called,
            captures: def.captures.len() as u32,
            statics: def.statics.len() as u32,
            this: this.is_some(),
        };
        let home = self.blocks.current_block();
        let o = self.blocks.new_closure(c, slots, home);
        self.stack.push(Value::Object(o));
        Ok(())
    }

    /// A call of closure `o` begins in block `scope`: each variable the closure took starts as
    /// what it took, the value itself, or bound to the cell it took by reference.
    pub(super) fn bind_captures(
        &mut self,
        o: ObjRef,
        page: &'static Page,
        func: &'static Function,
        scope: Home,
        line: u32,
    ) -> Result<(), Refusal> {
        let def = func.closure.as_ref().expect("a closure's code");
        for (i, &(name, _)) in def.captures.iter().enumerate() {
            let name = &page.names[name as usize];
            match self.blocks.closure_slot(o, i as u32) {
                Some(Slot::Val(v)) => {
                    self.blocks.share(v);
                    self.blocks.set_var(scope, name, v);
                }
                Some(Slot::Ref(c)) => {
                    self.blocks.share_cell(c);
                    self.blocks.bind(At::Var(scope, name), c, line)?;
                }
                None => {}
            }
        }
        Ok(())
    }

    /// The closure frame `f` runs and its slot of the static numbered `id`, where `f` runs a
    /// closure's own code.
    pub(super) fn closure_static(&self, f: &Frame, id: u32) -> Option<(ObjRef, u32)> {
        let o = f.closure?;
        let (func, _) = f.func?;
        let def = func.closure.as_ref()?;
        let at = def.statics.iter().position(|&(s, _, _)| s == id)?;
        Some((o, (def.captures.len() + at) as u32))
    }

    /// A call's frame went: the closure it ran is let go, and what was kept of its arguments.
    pub(super) fn call_gone(&mut self, f: &Frame) {
        self.release_extra_args(self.frames.len() + 1);
        if let Some(o) = f.closure {
            self.blocks.release_held(Value::Object(o));
        }
    }

    /// Lets go of the arguments kept past those its function names of the call that began with
    /// `depth` frames.
    pub(super) fn release_extra_args(&mut self, depth: usize) {
        if self.extra_args.last().is_some_and(|&(n, _)| n == depth) {
            let (_, given) = self.extra_args.pop().expect("a call's arguments");
            for v in given {
                self.blocks.release_temp(v);
            }
        }
    }

    /// The name the innermost call found was found by.
    pub(super) fn found_name(&self) -> &'static [u8] {
        self.pending.last().map_or(b"", |p| p.name)
    }

    /// What callable `v` calls, or what PHP throws where it calls nothing: a closure, an object's
    /// `__invoke`, a function by its name, a static method by `'C::m'`, or a method by
    /// `[$object, 'm']` or `['C', 'm']`.
    fn resolve(&self, v: Value, via: Via, line: u32) -> Result<Found, Refusal> {
        let not_callable = || {
            let mut m = b"Value of type ".to_vec();
            m.extend_from_slice(&type_shown(&self.blocks, v));
            m.extend_from_slice(b" is not callable");
            Refusal::throws(ERROR, m, line)
        };
        match v {
            Value::Object(o) => {
                if let Some(c) = self.blocks.closure(o) {
                    return Ok(match c.target {
                        Target::Code(page, func) => Found {
                            callee: Callee::Closure(page, func, o),
                            name: b"",
                            base: Some(v),
                        },
                        Target::Function(page, func) => {
                            let this = match c.this_at().and_then(|n| self.blocks.closure_slot(o, n))
                            {
                                Some(Slot::Val(Value::Object(t))) => Some(t),
                                _ => None,
                            };
                            match (this, func.class_at) {
                                (Some(t), _) => Found {
                                    callee: Callee::Method(page, func),
                                    name: b"",
                                    base: Some(Value::Object(t)),
                                },
                                (None, Some(k)) => Found {
                                    callee: Callee::Static {
                                        page,
                                        func,
                                        this: None,
                                        called: c.called.unwrap_or(&page.classes[k as usize]),
                                    },
                                    name: b"",
                                    base: None,
                                },
                                (None, None) => Found {
                                    callee: Callee::Own(page, func),
                                    name: &func.key,
                                    base: None,
                                },
                            }
                        }
                        Target::Builtin(name) => Found {
                            callee: self.find(name, name, line)?,
                            name,
                            base: None,
                        },
                    });
                }
                let class = self.blocks.class_of(o);
                if class.method(b"__invoke").is_none() {
                    if via != Via::Value {
                        return Err(not_a_callback(via, b"no array or string given"));
                    }
                    let mut m = b"Object of type ".to_vec();
                    m.extend_from_slice(&class.name);
                    m.extend_from_slice(b" is not callable");
                    return Err(Refusal::throws(ERROR, m, line));
                }
                let callee = self.instance_method(class, b"__invoke", Str::Page(b"__invoke"), line)?;
                Ok(Found {
                    callee,
                    name: b"",
                    base: Some(v),
                })
            }
            Value::Str(s) => {
                let written = self.blocks.bytes(s);
                let bytes = written.strip_prefix(b"\\").unwrap_or(written);
                if let Some(at) = bytes.windows(2).position(|w| w == b"::") {
                    let (class, method) = (&bytes[..at], &bytes[at + 2..]);
                    return self.static_callable(class, method, via, line);
                }
                let key = bytes.to_ascii_lowercase();
                if let Some((&k, _)) = self.functions.get_key_value(&key[..]) {
                    return Ok(Found {
                        callee: self.find(k, bytes, line)?,
                        name: k,
                        base: None,
                    });
                }
                if self.plugin_function(&key).is_some() {
                    return Err(Refusal::at("a plugin's function called through a value", line));
                }
                match builtins::php_name(&key) {
                    Some(k) => Ok(Found {
                        callee: self.find(k, bytes, line)?,
                        name: k,
                        base: None,
                    }),
                    None if via != Via::Value => {
                        let mut why = b"function \"".to_vec();
                        why.extend_from_slice(written);
                        why.extend_from_slice(b"\" not found or invalid function name");
                        Err(not_a_callback(via, &why))
                    }
                    None => {
                        let mut m = b"Call to undefined function ".to_vec();
                        m.extend_from_slice(written);
                        m.extend_from_slice(b"()");
                        Err(Refusal::throws(ERROR, m, line))
                    }
                }
            }
            Value::Array(a) => {
                let (first, second) = match (self.blocks.get(a, Key::Int(0)), self.blocks.get(a, Key::Int(1))) {
                    (Some(x), Some(y)) if self.blocks.len(a) == 2 => (x, y),
                    _ if via != Via::Value => {
                        return Err(not_a_callback(via, b"array callback must have exactly two members"));
                    }
                    _ => {
                        return Err(Refusal::throws(
                            ERROR,
                            "Array callback must have exactly two elements",
                            line,
                        ));
                    }
                };
                let Value::Str(m) = second else {
                    return Err(Refusal::at("an array callable whose method is not a string", line));
                };
                let method = self.blocks.bytes(m);
                match first {
                    Value::Object(o) => {
                        if self.blocks.closure(o).is_some() {
                            return Err(Refusal::at(
                                "an array callable of a closure's own method",
                                line,
                            ));
                        }
                        if method.windows(2).any(|w| w == b"::") {
                            return Err(Refusal::at(
                                "an array callable naming a class's method by C::m",
                                line,
                            ));
                        }
                        let class = self.blocks.class_of(o);
                        let key = method.to_ascii_lowercase();
                        let callee = self.instance_method(class, &key, m, line).map_err(|e| {
                            match (via, e.thrown.is_some()) {
                                (Via::Value, _) | (_, false) => e,
                                _ => {
                                    let mut why = b"class ".to_vec();
                                    why.extend_from_slice(&class.name);
                                    why.extend_from_slice(b" does not have a method \"");
                                    why.extend_from_slice(method);
                                    why.push(b'"');
                                    not_a_callback(via, &why)
                                }
                            }
                        })?;
                        Ok(Found {
                            callee,
                            name: b"",
                            base: Some(first),
                        })
                    }
                    Value::Str(c) => {
                        let class = self.blocks.bytes(c);
                        let class = class.strip_prefix(b"\\").unwrap_or(class);
                        self.static_callable(class, method, via, line)
                    }
                    _ if via != Via::Value => {
                        Err(not_a_callback(via, b"first array member is not a valid class name or object"))
                    }
                    _ => Err(Refusal::throws(
                        ERROR,
                        "First array member is not a valid class name or object",
                        line,
                    )),
                }
            }
            _ if via != Via::Value => Err(not_a_callback(via, b"no array or string given")),
            _ => Err(not_callable()),
        }
    }

    /// The method `method` of the class named `class`, as `'C::m'` or `['C', 'm']` name it.
    fn static_callable(
        &self,
        class: &[u8],
        method: &[u8],
        via: Via,
        line: u32,
    ) -> Result<Found, Refusal> {
        let lower = class.to_ascii_lowercase();
        if matches!(&lower[..], b"self" | b"parent" | b"static") {
            return Err(Refusal::at(
                "self, parent or static in a callable, which PHP deprecates",
                line,
            ));
        }
        let c = match self.class(&lower, class, line) {
            Ok(c) => c,
            Err(e) if e.thrown.is_some() && via != Via::Value => {
                let mut why = b"class \"".to_vec();
                why.extend_from_slice(class);
                why.extend_from_slice(b"\" not found");
                return Err(not_a_callback(via, &why));
            }
            Err(e) => return Err(e),
        };
        if std::ptr::eq(c, &*CLOSURE_CLASS) {
            return Err(Refusal::at("a callable naming Closure's own method", line));
        }
        let f = *self.frames.last().expect("a frame");
        let key = method.to_ascii_lowercase();
        let callee = self
            .static_method(&f, ClassSpec::Dynamic, c, &key, method, line)
            .map_err(|e| match (via, e.thrown.is_some()) {
                (Via::Value, _) | (_, false) => e,
                _ => {
                    let mut why = b"class ".to_vec();
                    why.extend_from_slice(&c.name);
                    why.extend_from_slice(b" does not have a method \"");
                    why.extend_from_slice(method);
                    why.push(b'"');
                    not_a_callback(via, &why)
                }
            })?;
        if let Callee::Static { this: Some(_), .. } = callee {
            return Err(Refusal::at(
                "a callable naming a method statically from inside its object",
                line,
            ));
        }
        Ok(Found {
            callee,
            name: b"",
            base: None,
        })
    }

    /// What callable `v` calls, found as `set_error_handler()` finds it, to be called later from
    /// anywhere: the function, the name it was found by, and the object left under the call's
    /// arguments; what PHP throws where it calls nothing.
    pub(super) fn resolve_kept(
        &self,
        v: Value,
        line: u32,
    ) -> Result<(Callee, &'static [u8], Option<Value>), Refusal> {
        let found = self.resolve(v, Via::ErrorHandler, line).map_err(|r| Refusal { line, ..r })?;
        if matches!(found.callee, Callee::Plugin(_) | Callee::PluginMethod | Callee::Added(..)) {
            return Err(Refusal::at("a plugin's function or method kept as a callable", line));
        }
        Ok((found.callee, found.name, found.base))
    }

    /// Readies a call of what a kept callable calls ([`Machine::resolve_kept`]): its object
    /// pushed, with one more holder, its arguments to be pushed next.
    pub(super) fn push_kept(&mut self, callee: Callee, name: &'static [u8], base: Option<Value>) {
        if let Some(b) = base {
            self.blocks.share(b);
            self.stack.push(b);
        }
        let mut p = Pending::of(callee, name);
        p.of_value = true;
        self.push_pending(p);
    }

    /// Pops a callable and finds what it calls, before the call's arguments run: what PHP throws
    /// where it calls nothing is thrown, inside the built-in where `call_user_func()` or
    /// `call_user_func_array()` was handed it.
    pub(super) fn find_value(&mut self, via: Via, line: u32) -> Result<(), Refusal> {
        let v = self.pop();
        match self.resolve(v, via, line) {
            Ok(found) => {
                if let Some(b) = found.base {
                    self.blocks.share(b);
                    self.stack.push(b);
                }
                self.blocks.release_temp(v);
                if matches!(found.callee, Callee::Plugin(_) | Callee::PluginMethod | Callee::Added(..)) {
                    return Err(Refusal::at("a plugin's function or method called through a value", line));
                }
                let mut p = Pending::of(found.callee, found.name);
                p.by_value = via == Via::CallUserFunc;
                p.of_value = true;
                self.push_pending(p);
                Ok(())
            }
            // PHP's compiler makes `call_user_func()` a call of its callable, with no frame of
            // its own.
            Err(r) if r.thrown.is_some() => {
                self.blocks.release_temp(v);
                Err(Refusal { line, ..r })
            }
            Err(r) => {
                self.blocks.release_temp(v);
                Err(r)
            }
        }
    }

    /// Where `call_user_func()` passes its arguments by value to `callee`, given `argc`: one
    /// taken by reference PHP warns on, and runs the call on a copy.
    pub(super) fn by_value_fits(
        &self,
        callee: Callee,
        argc: usize,
        line: u32,
    ) -> Result<(), Refusal> {
        let takes = match callee {
            Callee::Own(_, func)
            | Callee::Method(_, func)
            | Callee::Static { func, .. }
            | Callee::Closure(_, func, _) => (0..argc).any(|n| match func.by_ref.get(n) {
                Some(&r) if !(func.variadic && n + 1 >= func.params.len()) => r,
                _ => func.variadic && func.by_ref.last() == Some(&true),
            }),
            Callee::ByRef(..) => argc > 0,
            _ => false,
        };
        if takes {
            return Err(Refusal::at(
                "a parameter taken by reference given a value by call_user_func(), a warning PHP prints",
                line,
            ));
        }
        Ok(())
    }

    /// `call_user_func_array()`'s arguments: an array, each element passed as a spread passes it.
    pub(super) fn spread_args(&mut self, line: u32) -> Result<(), Refusal> {
        if !matches!(self.top(), Value::Array(_)) {
            return Err(Refusal::at(
                "call_user_func_array() given other than an array, an error PHP throws",
                line,
            ));
        }
        // `call_user_func_array()` says it without "during unpacking".
        self.spread(0, line).map_err(|mut r| {
            if let Some(t) = r.thrown.as_mut() {
                let at = t.message.len().saturating_sub(b" during unpacking".len());
                if t.message.ends_with(b" during unpacking") {
                    t.message.truncate(at);
                }
            }
            r
        })
    }

    /// A first-class callable: the closure of what the innermost call found, made in place of
    /// what it left on the stack, the object a method is found on becoming its `$this`. Of a
    /// closure, the closure itself.
    pub(super) fn make_fcc(&mut self, line: u32) -> Result<(), Refusal> {
        let p = self.pending.pop().expect("a found call");
        let class_of = |page: &'static Page, func: &'static Function| {
            func.class_at.map(|i| &page.classes[i as usize])
        };
        let (target, this, scope, called) = match p.callee {
            Callee::Closure(..) => return Ok(()),
            Callee::Own(page, func) => (Target::Function(page, func), None, None, None),
            Callee::Method(page, func) => {
                let Value::Object(o) = self.pop() else {
                    unreachable!("a method's object")
                };
                let called = Some(self.blocks.class_of(o));
                let this = if func.is_static {
                    self.blocks.release_temp(Value::Object(o));
                    None
                } else {
                    Some(o)
                };
                (Target::Function(page, func), this, class_of(page, func), called)
            }
            Callee::Static {
                page,
                func,
                this,
                called,
            } => {
                if let Some(t) = this {
                    self.blocks.share(Value::Object(t));
                }
                (Target::Function(page, func), this, class_of(page, func), Some(called))
            }
            Callee::Builtin(_)
            | Callee::Classes(_)
            | Callee::ByRef(..)
            | Callee::Waits
            | Callee::Constant(_)
            | Callee::Define
            | Callee::FunctionExists
            | Callee::Extensions(_)
            | Callee::Iterate(_)
            | Callee::IsCallable
                if !p.name.is_empty() =>
            {
                (Target::Builtin(p.name), None, None, None)
            }
            Callee::Hooked { .. } => {
                return Err(Refusal::at(
                    "a first-class callable of a method __call or __callStatic answers",
                    line,
                ));
            }
            Callee::Plugin(_) | Callee::PluginMethod | Callee::Added(..) => {
                return Err(Refusal::at(
                    "a first-class callable of a plugin's function or method",
                    line,
                ));
            }
            _ => {
                return Err(Refusal::at(
                    "a first-class callable of a function whp calls with the frame calling it",
                    line,
                ));
            }
        };
        let c = Closure {
            target,
            block: None,
            scope,
            called,
            captures: 0,
            statics: 0,
            this: this.is_some(),
        };
        let slots = this.map(|t| Some(Slot::Val(Value::Object(t)))).into_iter().collect();
        let home = self.blocks.current_block();
        let o = self.blocks.new_closure(c, slots, home);
        self.stack.push(Value::Object(o));
        Ok(())
    }

    /// A copy of closure `o`: bound as `rebound` gives (its `$this`, its class and the class
    /// `static` names), or as it is. What it took is shared with the copy, a reference's cell
    /// and all, and its statics are copied as they stand.
    pub(super) fn closure_copy(
        &mut self,
        o: ObjRef,
        rebound: Option<(Option<ObjRef>, Option<&'static Class>, Option<&'static Class>)>,
        line: u32,
    ) -> Result<ObjRef, Refusal> {
        let c = *self.blocks.closure(o).expect("a closure");
        let old_this = match c.this_at().and_then(|n| self.blocks.closure_slot(o, n)) {
            Some(Slot::Val(Value::Object(t))) => Some(t),
            _ => None,
        };
        let (this, scope, called) = rebound.unwrap_or((old_this, c.scope, c.called));
        let home = self.blocks.current_block();
        let Target::Code(..) = c.target else {
            if rebound.is_some() {
                return Err(Refusal::at("rebinding a first-class callable, which PHP warns on", line));
            }
            if let Some(t) = this {
                self.blocks.share(Value::Object(t));
            }
            let slots = this.map(|t| Some(Slot::Val(Value::Object(t)))).into_iter().collect();
            return Ok(self.blocks.new_closure(c, slots, home));
        };
        self.calls += 1;
        let made = self.calls;
        let d = self.blocks.closure_block(made);
        let mut slots: Vec<Option<Slot>> = Vec::new();
        for i in 0..c.captures {
            slots.push(match self.blocks.closure_slot(o, i) {
                Some(Slot::Val(v)) => {
                    self.blocks.share(v);
                    Some(Slot::Val(self.blocks.settle(v, d)))
                }
                Some(Slot::Ref(cell)) => {
                    self.blocks.share_cell(cell);
                    Some(Slot::Ref(cell))
                }
                None => None,
            });
        }
        for i in c.captures..c.captures + c.statics {
            slots.push(match self.blocks.closure_slot(o, i) {
                Some(Slot::Ref(cell)) => {
                    let v = self.blocks.cell_value(cell);
                    self.blocks.share(v);
                    Some(Slot::Ref(self.blocks.new_cell_in(v, d)))
                }
                _ => None,
            });
        }
        if let Some(t) = this {
            self.blocks.share(Value::Object(t));
            let v = self.blocks.settle(Value::Object(t), d);
            slots.push(Some(Slot::Val(v)));
        }
        let copy = Closure {
            block: Some((d, made as u32)),
            scope,
            called,
            this: this.is_some(),
            ..c
        };
        Ok(self.blocks.new_closure(copy, slots, home))
    }

    /// `Closure`'s method of lowercased `key` on the object on top of the stack, where it is a
    /// closure: `bindTo()`, `call()` or `__invoke()`, the last a call of the closure itself.
    pub(super) fn closure_method(&self, key: &[u8]) -> Option<Callee> {
        let Value::Object(o) = self.top() else {
            return None;
        };
        let c = self.blocks.closure(o)?;
        Some(match key {
            b"bindto" => Callee::ClosureOwn(Own::BindTo),
            b"call" => Callee::ClosureOwn(Own::Call),
            b"__invoke" => match c.target {
                Target::Code(page, func) => Callee::Closure(page, func, o),
                _ => return None,
            },
            _ => return None,
        })
    }

    /// `Closure::bind()` or `Closure::fromCallable()`, by lowercased `key`.
    pub(super) fn closure_static_method(&self, key: &[u8]) -> Option<Callee> {
        Some(match key {
            b"bind" => Callee::ClosureOwn(Own::Bind),
            b"fromcallable" => Callee::ClosureOwn(Own::FromCallable),
            _ => return None,
        })
    }

    /// The scope a closure is bound to by `bind()`'s or `bindTo()`'s `$newScope`: kept where it
    /// is `'static'` or not given, else the class it names or the object's. A class of PHP's own
    /// PHP warns on.
    fn new_scope(
        &self,
        given: Option<Value>,
        kept: Option<&'static Class>,
        line: u32,
    ) -> Result<Option<&'static Class>, Refusal> {
        let class = match given {
            None => return Ok(kept),
            Some(Value::Str(s)) if self.blocks.bytes(s) == b"static" => return Ok(kept),
            Some(Value::Str(s)) => {
                let bytes = self.blocks.bytes(s);
                let bytes = bytes.strip_prefix(b"\\").unwrap_or(bytes);
                self.class(&bytes.to_ascii_lowercase(), bytes, line)?
            }
            Some(Value::Object(o)) => self.blocks.class_of(o),
            Some(Value::Null) => return Ok(None),
            Some(_) => {
                return Err(Refusal::at("a closure bound to a scope named by neither a string nor an object", line));
            }
        };
        if !self.classes.contains_key(&class.key[..]) {
            return Err(Refusal::at(BIND_WARNS, line));
        }
        Ok(Some(class))
    }

    /// A closure bound anew: `$newThis` an object or null, `$newScope` as [`Self::new_scope`]
    /// reads it. A static closure given an object, and a closure's `$this` taken away, PHP warns
    /// on.
    fn rebind(
        &mut self,
        o: ObjRef,
        new_this: Value,
        new_scope: Option<Value>,
        line: u32,
    ) -> Result<ObjRef, Refusal> {
        let c = *self.blocks.closure(o).expect("a closure");
        let this = match new_this {
            Value::Object(t) => Some(t),
            Value::Null => None,
            _ => return Err(Refusal::at("a closure bound to a $this that is not an object", line)),
        };
        let is_static = match c.target {
            Target::Code(_, func) => func.closure.as_ref().is_some_and(|d| d.is_static),
            _ => true,
        };
        if (this.is_some() && is_static) || (this.is_none() && c.this) {
            return Err(Refusal::at(BIND_WARNS, line));
        }
        let scope = self.new_scope(new_scope, c.scope, line)?;
        let called = match this {
            Some(t) => Some(self.blocks.class_of(t)),
            None => scope,
        };
        self.closure_copy(o, Some((this, scope, called)), line)
    }

    /// One of `Closure`'s own methods, its arguments on the stack from `at`, the closure under
    /// them for `bindTo()` and `call()`, which it lets go unless `keep`.
    pub(super) fn closure_own(
        &mut self,
        own: Own,
        at: usize,
        keep: bool,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let args: Vec<Value> = self.stack[at..].to_vec();
        let name = match own {
            Own::Bind => "Closure::bind",
            Own::BindTo => "Closure::bindTo",
            Own::Call => "Closure::call",
            Own::FromCallable => "Closure::fromCallable",
        };
        let arity = |lo: usize, hi: usize| -> Result<(), Refusal> {
            if args.len() < lo || args.len() > hi {
                return Err(Refusal::at(
                    format!("{name}() given {} arguments, an error PHP throws", args.len()),
                    line,
                ));
            }
            Ok(())
        };
        match own {
            Own::Bind | Own::BindTo => {
                let (closure, rest) = match own {
                    Own::Bind => {
                        arity(2, 3)?;
                        match args[0] {
                            Value::Object(o) if self.blocks.closure(o).is_some() => (o, &args[1..]),
                            _ => {
                                return Err(Refusal::at(
                                    "Closure::bind() given something other than a closure, an error PHP throws",
                                    line,
                                ));
                            }
                        }
                    }
                    _ => {
                        arity(1, 2)?;
                        let Value::Object(o) = self.stack[at - 1] else {
                            unreachable!("a closure")
                        };
                        (o, &args[..])
                    }
                };
                let made = self.rebind(closure, rest[0], rest.get(1).copied(), line)?;
                self.stack.truncate(at);
                for a in args {
                    self.blocks.release_temp(a);
                }
                if own == Own::BindTo && !keep {
                    let base = self.pop();
                    self.blocks.release_temp(base);
                }
                self.stack.push(Value::Object(made));
                Ok(None)
            }
            Own::Call => {
                if args.is_empty() {
                    return Err(Refusal::at("Closure::call() given no object, an error PHP throws", line));
                }
                let Value::Object(o) = self.stack[at - 1] else {
                    unreachable!("a closure")
                };
                let Value::Object(t) = args[0] else {
                    return Err(Refusal::at("Closure::call() given something other than an object, an error PHP throws", line));
                };
                let scope = Some(self.blocks.class_of(t));
                if !self.classes.contains_key(&self.blocks.class_of(t).key[..]) {
                    return Err(Refusal::at(BIND_WARNS, line));
                }
                let c = *self.blocks.closure(o).expect("a closure");
                let Target::Code(page, func) = c.target else {
                    return Err(Refusal::at("Closure::call() of a first-class callable", line));
                };
                if func.closure.as_ref().is_some_and(|d| d.is_static) {
                    return Err(Refusal::at(BIND_WARNS, line));
                }
                // A copy bound to the object is called in its place, with the arguments after it.
                let bound = self.closure_copy(o, Some((Some(t), scope, scope)), line)?;
                let given = self.stack.remove(at);
                self.blocks.release_temp(given);
                let old = std::mem::replace(&mut self.stack[at - 1], Value::Object(bound));
                self.blocks.release_temp(old);
                let argc = self.stack.len() - at;
                self.call_found(
                    Callee::Closure(page, func, bound),
                    b"",
                    (at, argc),
                    Vec::new(),
                    None,
                    (false, keep),
                    line,
                )
            }
            Own::FromCallable => {
                arity(1, 1)?;
                let v = args[0];
                if let Value::Object(o) = v
                    && self.blocks.closure(o).is_some()
                {
                    self.stack.truncate(at);
                    self.stack.push(v);
                    return Ok(None);
                }
                let found = self.resolve(v, Via::Value, line)?;
                self.stack.truncate(at);
                if let Some(b) = found.base {
                    self.blocks.share(b);
                    self.stack.push(b);
                }
                self.blocks.release_temp(v);
                self.push_pending(Pending::of(found.callee, found.name));
                self.make_fcc(line)?;
                Ok(None)
            }
        }
    }

    /// `func_get_args()` in the innermost frame: the arguments its call was given, those its
    /// function names as its parameters now hold them, then those past them.
    pub(super) fn func_get_args(&mut self, argc: usize, line: u32) -> Result<(), Refusal> {
        if argc != 0 {
            return Err(Refusal::at(
                format!("func_get_args() with {argc} arguments, an error PHP throws"),
                line,
            ));
        }
        let f = *self.frames.last().expect("a frame");
        match (f.kind, f.func) {
            (FrameKind::Function, Some((func, n))) => {
                let d = self.blocks.current_block();
                let a = self.blocks.new_array(d);
                let fixed = func.params.len() - usize::from(func.variadic);
                for &p in &func.params[..(n as usize).min(fixed)] {
                    let v = self
                        .blocks
                        .var(f.scope, &f.page.names[p as usize])
                        .unwrap_or(Value::Null);
                    self.blocks.share(v);
                    self.blocks.push(a, v, line)?;
                }
                if func.variadic {
                    let name = &f.page.names[func.params[fixed] as usize];
                    if let Some(Value::Array(r)) = self.blocks.var(f.scope, name) {
                        for (k, v) in self.blocks.entries(r) {
                            if let Key::Str(_) = k {
                                return Err(Refusal::at(
                                    "func_get_args() of a call given arguments by a name no parameter has",
                                    line,
                                ));
                            }
                            self.blocks.share(v);
                            self.blocks.push(a, v, line)?;
                        }
                    }
                }
                let depth = self.frames.len();
                let extras: Vec<Value> = self
                    .extra_args
                    .iter()
                    .rev()
                    .find(|&&(n, _)| n == depth)
                    .map(|(_, given)| given.clone())
                    .unwrap_or_default();
                for v in extras {
                    self.blocks.share(v);
                    self.blocks.push(a, v, line)?;
                }
                self.stack.push(Value::Array(a));
                Ok(())
            }
            (FrameKind::Main, _) => Err(Refusal::throws(
                ERROR,
                "func_get_args() cannot be called from the global scope",
                line,
            )),
            _ => Err(Refusal::at("func_get_args() outside a function's own code", line)),
        }
    }

    /// What `var_dump` and `print_r` show of each closure `args` hold, at any depth, made before
    /// they run: a closure's name, file and line, what it took and its statics, its `$this`, and
    /// its parameters; a first-class callable's function, `$this` and parameters. Of an object
    /// whose class answers for its members, what the class shows.
    pub(super) fn show_closures(&mut self, args: &[Value], line: u32) -> Result<(), Refusal> {
        let mut arrays = HashSet::new();
        let mut objects = HashSet::new();
        let mut left: Vec<Value> = args.to_vec();
        while let Some(v) = left.pop() {
            match v {
                Value::Array(a) if arrays.insert(a) => {
                    left.extend(self.blocks.entries(a).into_iter().map(|(_, v)| v));
                }
                Value::Object(o) if objects.insert(o) => {
                    if self.blocks.closure(o).is_some() {
                        let shown = self.closure_shown(o, line)?;
                        self.blocks.show_closure(o, shown);
                        left.extend(self.blocks.entries(shown).into_iter().map(|(_, v)| v));
                    } else if self.blocks.generator(o).is_some() {
                        let shown = self.generator_shown(o, line)?;
                        self.blocks.show_closure(o, shown);
                    } else if self.answering(v).is_some() {
                        let shown = self.answer_shown(o, line)?;
                        self.blocks.show_closure(o, shown);
                    } else {
                        let props = self.blocks.object_props(o);
                        left.extend(props.into_iter().map(|(_, s)| self.blocks.deref(s)));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// What `var_dump` and `print_r` show of closure `o`, as an array in the running call's
    /// block.
    fn closure_shown(&mut self, o: ObjRef, line: u32) -> Result<ArrayRef, Refusal> {
        let c = *self.blocks.closure(o).expect("a closure");
        let d = self.blocks.current_block();
        let a = self.blocks.new_array(d);
        let key = |k: &'static [u8]| Key::Str(Str::Page(k));
        let func = match c.target {
            Target::Code(page, func) => {
                self.blocks.set(a, key(b"name"), Value::Str(Str::Page(&func.name)), line)?;
                self.blocks.set(a, key(b"file"), Value::Str(Str::Page(&page.path)), line)?;
                self.blocks.set(a, key(b"line"), Value::Int(func.line as i64), line)?;
                let def = func.closure.as_ref().expect("a closure's code");
                if !def.captures.is_empty() || !def.statics.is_empty() {
                    let s = self.blocks.new_array(d);
                    let names = def
                        .captures
                        .iter()
                        .map(|&(n, _)| n)
                        .chain(def.statics.iter().map(|&(_, n, _)| n));
                    for (i, n) in names.enumerate() {
                        let k = key(&page.names[n as usize]);
                        let statik = i >= def.captures.len();
                        match self.blocks.closure_slot(o, i as u32) {
                            Some(Slot::Ref(cell)) if !statik && self.blocks.holders(cell) > 1 => {
                                self.blocks.share_cell(cell);
                                self.blocks.bind(At::Elem(s, k), cell, line)?;
                            }
                            Some(slot) => {
                                let v = self.blocks.deref(slot);
                                self.blocks.share(v);
                                self.blocks.set(s, k, v, line)?;
                            }
                            None if statik => self.blocks.set(s, k, Value::Null, line)?,
                            None => {}
                        }
                    }
                    if self.blocks.len(s) > 0 {
                        self.blocks.set(a, key(b"static"), Value::Array(s), line)?;
                    } else {
                        self.blocks.release_temp(Value::Array(s));
                    }
                }
                Some((page, func))
            }
            Target::Function(page, func) => {
                let shown = self.blocks.adopt(d, func.shown().into_bytes());
                self.blocks.set(a, key(b"function"), Value::Str(shown), line)?;
                Some((page, func))
            }
            Target::Builtin(name) => {
                self.blocks.set(a, key(b"function"), Value::Str(Str::Page(name)), line)?;
                None
            }
        };
        if let Some(Slot::Val(t)) = c.this_at().and_then(|n| self.blocks.closure_slot(o, n)) {
            self.blocks.share(t);
            self.blocks.set(a, key(b"this"), t, line)?;
        }
        let mut params: Vec<(Vec<u8>, bool)> = Vec::new();
        match (func, c.target) {
            (Some((page, func)), _) => {
                for (n, &p) in func.params.iter().enumerate() {
                    let mut text = Vec::new();
                    if func.by_ref.get(n) == Some(&true) {
                        text.push(b'&');
                    }
                    text.push(b'$');
                    text.extend_from_slice(&page.names[p as usize]);
                    let variadic = func.variadic && n + 1 == func.params.len();
                    params.push((text, n < func.required && !variadic));
                }
            }
            (None, Target::Builtin(name)) => {
                let Some((list, variadic)) = builtins::params(name) else {
                    return Err(Refusal::at(
                        "printing a first-class callable of a built-in whose parameters whp does not name",
                        line,
                    ));
                };
                if builtins::find_by_ref(name).is_some() || builtins::by_reference(name) {
                    return Err(Refusal::at(
                        "printing a first-class callable of a built-in that takes a variable by reference",
                        line,
                    ));
                }
                let last = list.len().wrapping_sub(1);
                for (n, (p, required)) in list.into_iter().enumerate() {
                    let text = [b"$", p.as_bytes()].concat();
                    params.push((text, required && !(variadic && n == last)));
                }
            }
            (None, _) => {}
        }
        if !params.is_empty() {
            let list = self.blocks.new_array(d);
            for (text, required) in params {
                let k = Key::Str(self.blocks.adopt(d, text));
                let v: &'static [u8] = if required { b"<required>" } else { b"<optional>" };
                self.blocks.set(list, k, Value::Str(Str::Page(v)), line)?;
            }
            self.blocks.set(a, key(b"parameter"), Value::Array(list), line)?;
        }
        Ok(a)
    }

    /// Why `v` is no callable the running code may call, as PHP's own code gives the reason for a
    /// callback: none where it is one.
    pub(super) fn callable_reason(&self, v: Value) -> Result<Option<String>, Refusal> {
        const SAID: &[u8] = b"call_user_func(): Argument #1 ($callback) must be a valid callback, ";
        match self.resolve(v, Via::CallUserFunc, 0) {
            Ok(_) => Ok(None),
            Err(r) => match r.thrown.as_deref() {
                Some(t) if t.message.starts_with(SAID) => {
                    Ok(Some(String::from_utf8_lossy(&t.message[SAID.len()..]).into_owned()))
                }
                _ => Err(r),
            },
        }
    }

    /// `is_callable($value)`: whether a call of the value would find what it calls.
    pub(super) fn is_callable(&self, args: &[Value], line: u32) -> Result<Value, Refusal> {
        let [v] = args else {
            return Err(Refusal::at(
                format!("is_callable() with {} arguments", args.len()),
                line,
            ));
        };
        if let Some(b) = self.own_callable(*v) {
            return Ok(Value::Bool(b));
        }
        Ok(Value::Bool(match self.resolve(*v, Via::Value, line) {
            Ok(_) => true,
            Err(r) if r.thrown.is_some() => false,
            Err(r) => return Err(r),
        }))
    }

    /// Whether `v` names a method of `Closure` or of `Generator` the running code may call, as
    /// `is_callable()` answers: `[$object, 'm']`, `['Closure', 'm']` or `'Closure::m'`; none where
    /// it names no such class's method.
    fn own_callable(&self, v: Value) -> Option<bool> {
        let b = &self.blocks;
        let is = |m: &[u8], list: &[&[u8]]| list.iter().any(|x| x.eq_ignore_ascii_case(m));
        const STATIC: [&[u8]; 3] = [b"bind", b"fromCallable", b"getCurrent"];
        let on_class = |class: &[u8], m: &[u8]| -> Option<bool> {
            let class = class.strip_prefix(b"\\").unwrap_or(class);
            if class.eq_ignore_ascii_case(b"closure") {
                return Some(is(m, &STATIC));
            }
            if class.eq_ignore_ascii_case(b"generator") {
                return Some(false);
            }
            None
        };
        match v {
            Value::Array(a) if b.len(a) == 2 => {
                let (Some(first), Some(Value::Str(m))) = (b.get(a, Key::Int(0)), b.get(a, Key::Int(1)))
                else {
                    return None;
                };
                let m = b.bytes(m);
                match first {
                    Value::Object(o) if b.closure(o).is_some() => Some(
                        is(m, &crate::builtins::CLOSURE_METHODS) || m.eq_ignore_ascii_case(b"__invoke"),
                    ),
                    Value::Object(o) if b.generator(o).is_some() => {
                        Some(is(m, &super::GENERATOR_METHODS))
                    }
                    Value::Str(c) => on_class(b.bytes(c), m),
                    _ => None,
                }
            }
            Value::Str(s) => {
                let s = b.bytes(s);
                let at = s.windows(2).position(|w| w == b"::")?;
                on_class(&s[..at], &s[at + 2..])
            }
            _ => None,
        }
    }
}
