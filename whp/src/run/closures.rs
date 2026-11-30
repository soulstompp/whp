// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Closures and callables. A closure is made where its expression runs: it takes the variables it
//! takes into a block of its own (a reference's cell homed in the request's block), its `$this`
//! and its class from the code making it. A call of it is a call, holding the closure while it
//! runs, its variables starting as what the closure took. A value called, `$f()`, finds what it
//! calls before its arguments run: a function by its name, a method by `'C::m'` or an array, an
//! object's `__invoke`, or a closure. A first-class callable, `f(...)`, is a closure of what it
//! names.

use super::*;
use crate::block::{Closure, Target};
use crate::compile::{CLOSURE_CLASS, MethodEntry, Via};
use crate::family::{self, Method};
use crate::parse::Visibility;

/// What a call about to be entered runs besides its function.
#[derive(Clone, Copy, Default)]
pub(super) struct Entering {
    /// The closure, with the class its code runs in.
    pub closure: Option<(ObjRef, Option<&'static Class>)>,
    /// Whether the call is a call of a value, which a trace shows as a frame of its own.
    pub of_value: bool,
    /// Whether one of PHP's built-ins makes the call, calling a callable back: its arguments
    /// are taken as code outside strict mode passes them, and what PHP throws for too few names
    /// no file.
    pub by_builtin: bool,
    /// Whether a built-in's trace shows it as a frame of its own, where the call decides that.
    pub frame: Option<bool>,
    /// How many messages the conversions had met before a built-in took its arguments: those
    /// after it PHP meets inside the call.
    pub noted: Option<usize>,
    /// Whether `call_user_func()` given a spread or a named argument makes the call, from
    /// inside its own.
    pub user_call: bool,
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

/// What a callable naming its class `self`, `parent` or `static` meets, which PHP deprecates,
/// where whp does not print the deprecation or does not hold what PHP then does: anywhere but
/// as `call_user_func()`'s or `call_user_func_array()`'s callable, written with no `\` before
/// it, inside a class.
const SCOPED: &str = "self, parent or static in a callable, which PHP deprecates";

/// A callable naming a method its class answers for through `__call` or `__callStatic`.
const MAGIC: &str = "a callable naming a method __call or __callStatic answers";

/// Why PHP's callbacks cannot call method `m`, out of the running code's reach, named through
/// `class`: `cannot access private method C::m()`.
fn cannot_access(class: &Class, m: &MethodEntry) -> Vec<u8> {
    let mut why = b"cannot access ".to_vec();
    why.extend_from_slice(match m.vis {
        Visibility::Private => b"private",
        _ => b"protected",
    });
    why.extend_from_slice(b" method ");
    why.extend_from_slice(&super::members::member(&class.name, b"::", &m.name));
    why.extend_from_slice(b"()");
    why
}

/// What an array callable naming its method `C::m` meets where PHP deprecates it and calls the
/// method in a scope of its own: handed to a built-in, or asked after by `is_callable()`.
const BY_C_M: &str = "an array callable naming a class's method by C::m, which PHP deprecates";

/// What a call of `f`, one of PHP's functions that reads the frame calling it, meets where it is
/// called with no frame of the page's running, as a shutdown function: PHP throws there, from no
/// active file.
pub(super) fn unframed(f: &str, line: u32) -> Refusal {
    Refusal::at(
        format!(
            "{f}() called with no frame of the page's running, as a shutdown function, where PHP \
             throws an Error from no active file"
        ),
        line,
    )
}

/// What a callable resolves to: what it calls, the name it was found by (lowercased, for one of
/// PHP's functions), and the object a method is called on or the closure, left under the call's
/// arguments.
pub(super) struct Found {
    pub(super) callee: Callee,
    pub(super) name: &'static [u8],
    base: Option<Value>,
}

/// What PHP's `call_user_func()`, `call_user_func_array()` and `set_error_handler()` say of a
/// callable they cannot call.
/// The part of string `s` from byte `from` to its end, as a string of its own over the same bytes.
fn str_from(s: Str, from: usize) -> Str {
    match s {
        Str::Page(b) => Str::Page(&b[from..]),
        Str::Made(span) => Str::Made(crate::value::Span {
            at: span.at + from as u32,
            len: span.len - from as u32,
            ..span
        }),
    }
}

fn not_a_callback(via: Via, why: &[u8]) -> Refusal {
    let name: &[u8] = match via {
        Via::CallUserFuncArray => {
            b"call_user_func_array(): Argument #1 ($callback) must be a valid callback, "
        }
        Via::ErrorHandler => {
            b"set_error_handler(): Argument #1 ($callback) must be a valid callback or null, "
        }
        _ => b"call_user_func(): Argument #1 ($callback) must be a valid callback, ",
    };
    let mut m = name.to_vec();
    m.extend_from_slice(why);
    Refusal::throws(TYPE_ERROR, m, 0)
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Whether the trace shows the call of built-in `key` about to be made with `argc`
    /// arguments as a frame of its own: as the call decided, else as the built-in is.
    pub(super) fn framed_builtin(&self, key: &[u8], argc: usize) -> bool {
        self.entering
            .frame
            .unwrap_or_else(|| builtins::framed(key, argc))
    }

    /// Whether the call of `key` the innermost frame's instruction makes is a `sprintf()` PHP
    /// compiles as an instruction of its own, with no frame in its trace: true where it is, false
    /// where whp cannot tell; none where it is a call.
    pub(super) fn sprintf_inline(&self, key: &[u8]) -> Option<bool> {
        if key != b"sprintf" || self.entering.of_value {
            return None;
        }
        let f = self.frames.last()?;
        let pc = f.pc.checked_sub(1)? as u32;
        f.code
            .sprintfs
            .iter()
            .find(|&&(at, _)| at == pc)
            .map(|&(_, sure)| sure)
    }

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
    pub(super) fn resolve(&self, v: Value, via: Via, line: u32) -> Result<Found, Refusal> {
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
                            let this =
                                match c.this_at().and_then(|n| self.blocks.closure_slot(o, n)) {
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
                        Target::Whp(_) => Found {
                            callee: Callee::WhpApply(o),
                            name: b"",
                            base: Some(v),
                        },
                    });
                }
                let class = self.blocks.class_of(o);
                let Some(m) = class.method(b"__invoke") else {
                    if via != Via::Value {
                        return Err(not_a_callback(via, b"no array or string given"));
                    }
                    let mut m = b"Object of type ".to_vec();
                    m.extend_from_slice(&class.name);
                    m.extend_from_slice(b" is not callable");
                    return Err(Refusal::throws(ERROR, m, line));
                };
                // An object called is its `__invoke`'s call, whatever its visibility.
                let (page, func) = self.func_at(class, m.at);
                let callee = Callee::Method(page, func);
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
                    let named = str_from(s, written.len() - bytes.len() + at + 2);
                    return self.static_callable(class, (method, named), via, line);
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
                    return Err(Refusal::at(
                        "a plugin's function called through a value",
                        line,
                    ));
                }
                if let Some(k) = super::lazy::key(&key) {
                    return Ok(Found {
                        callee: self.find(k, bytes, line)?,
                        name: k,
                        base: None,
                    });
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
                let (first, second) = match (
                    self.blocks.get(a, Key::Int(0)),
                    self.blocks.get(a, Key::Int(1)),
                ) {
                    (Some(x), Some(y)) if self.blocks.len(a) == 2 => (x, y),
                    _ if via != Via::Value => {
                        return Err(not_a_callback(
                            via,
                            b"array callback must have exactly two members",
                        ));
                    }
                    _ => {
                        let m = if self.blocks.len(a) == 2 {
                            "Array callback has to contain indices 0 and 1"
                        } else {
                            "Array callback must have exactly two elements"
                        };
                        return Err(Refusal::throws(ERROR, m, line));
                    }
                };
                let Value::Str(m) = second else {
                    return Err(Refusal::at(
                        "an array callable whose method is not a string",
                        line,
                    ));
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
                            return Err(Refusal::at(BY_C_M, line));
                        }
                        let class = self.blocks.class_of(o);
                        let key = method.to_ascii_lowercase();
                        let find = |k: &[u8]| self.declared_class(k);
                        let found = family::find_method(&find, self.scope_class(), class, &key);
                        // A method the object has none of, or the code may not reach, its class's
                        // `__call` answers, given the name.
                        if !matches!(found, Method::Found(_))
                            && let Some(call) = class.method(b"__call")
                        {
                            if method.contains(&0) {
                                return Err(Refusal::at(MAGIC, line));
                            }
                            let (page, func) = self.func_at(class, call.at);
                            return Ok(Found {
                                callee: Callee::Hooked {
                                    page,
                                    func,
                                    name: m,
                                    this: Some(o),
                                    called: class,
                                    under: true,
                                },
                                name: b"",
                                base: Some(first),
                            });
                        }
                        if let (Method::Hidden(h), false) = (found, via == Via::Value) {
                            return Err(not_a_callback(via, &cannot_access(class, h)));
                        }
                        let callee =
                            self.instance_method(class, &key, m, line).map_err(|e| {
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
                    // Called by a value, PHP finds no such method; handed on, it calls the
                    // method `C::` names in a scope of its own.
                    Value::Str(_) if via != Via::Value && method.windows(2).any(|w| w == b"::") => {
                        Err(Refusal::at(BY_C_M, line))
                    }
                    Value::Str(c) => {
                        let class = self.blocks.bytes(c);
                        let class = class.strip_prefix(b"\\").unwrap_or(class);
                        self.static_callable(class, (method, m), via, line)
                    }
                    _ if via != Via::Value => Err(not_a_callback(
                        via,
                        b"first array member is not a valid class name or object",
                    )),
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
        (method, named): (&[u8], Str),
        via: Via,
        line: u32,
    ) -> Result<Found, Refusal> {
        let lower = class.to_ascii_lowercase();
        let Some(&f) = self.frames.last() else {
            return Err(Refusal::at(
                "a callable naming a class's method, found with no frame of the page's running",
                line,
            ));
        };
        let mut f = f;
        // Found as the twin's code finds it: in a function of its namespace.
        if self.unscoped {
            f.class = None;
            f.called = None;
        }
        // `self`, `parent` and `static` name the class as they would in the running code, the
        // class called carried on.
        let scoped = match &lower[..] {
            b"self" => Some((ClassSpec::Own, f.class)),
            b"parent" => {
                let find = |k: &[u8]| self.declared_class(k);
                let parent = f.class.and_then(|c| crate::family::parent_of(&find, c));
                Some((ClassSpec::Parent, parent))
            }
            b"static" => Some((ClassSpec::Called, f.called)),
            _ => None,
        };
        let (spec, c) = match scoped {
            Some((spec, Some(c))) => (spec, c),
            Some((_, None)) if via == Via::Value => return Err(Refusal::at(SCOPED, line)),
            Some((spec, None)) => {
                let word: &[u8] = match spec {
                    ClassSpec::Own => b"self",
                    ClassSpec::Parent => b"parent",
                    _ => b"static",
                };
                let when: &[u8] = match (spec, f.class) {
                    (ClassSpec::Parent, Some(_)) => b"current class scope has no parent",
                    _ => b"no class scope is active",
                };
                let why = [&b"cannot access \""[..], word, b"\" when ", when].concat();
                return Err(not_a_callback(via, &why));
            }
            None => match self.class(&lower, class, line) {
                Ok(c) => (ClassSpec::Dynamic, c),
                Err(e) if e.thrown.is_some() && via != Via::Value => {
                    let mut why = b"class \"".to_vec();
                    why.extend_from_slice(class);
                    why.extend_from_slice(b"\" not found");
                    return Err(not_a_callback(via, &why));
                }
                Err(e) => return Err(e),
            },
        };
        if std::ptr::eq(c, &*CLOSURE_CLASS) {
            return Err(Refusal::at("a callable naming Closure's own method", line));
        }
        let key = method.to_ascii_lowercase();
        if c.kin.kind != ClassKind::Trait {
            // A method the class has none of, or the code may not reach, `__call` or
            // `__callStatic` answers, given its name.
            if let Some(found) = self.missing_static(&f, spec, c, &key, named, line) {
                // A call of a value passes no object, so `__call` is a method not static.
                if let (Ok(Callee::Hooked { this: Some(_), .. }), Via::Value) = (&found, via) {
                    let mut s = b"Non-static method ".to_vec();
                    s.extend_from_slice(&super::members::member(
                        &c.name,
                        b"::",
                        self.blocks.bytes(named),
                    ));
                    s.extend_from_slice(b"() cannot be called statically");
                    return Err(Refusal::throws(ERROR, s, line));
                }
                return found.map(|callee| Found {
                    callee,
                    name: b"",
                    base: None,
                });
            }
            self.callable_method(&f, spec, c, &key, via, line)?;
        }
        let callee = self
            .static_method(&f, spec, c, &key, method, line)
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
        if let (Callee::Static { this: Some(_), .. }, Via::ErrorHandler) = (callee, via) {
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

    /// What PHP throws where the method lowercased `key` of class `c`, named through `::` in
    /// frame `f` as `spec` names the class, is no callable `via` may call. A callback calls a
    /// method that is not static on the frame's `$this` only where the frame's class is of the
    /// class named, or `static` names it, and a call of a value never does.
    fn callable_method(
        &self,
        f: &Frame,
        spec: ClassSpec,
        c: &'static Class,
        key: &[u8],
        via: Via,
        line: u32,
    ) -> Result<(), Refusal> {
        let find = |k: &[u8]| self.declared_class(k);
        let found = family::find_static_method(&find, f.class, c, key);
        let named = |m: &MethodEntry| super::members::member(&c.name, b"::", &m.name);
        if via == Via::Value {
            if let Method::Found(m) = found
                && !m.is_static
                && !m.is_abstract
            {
                let owner = self.declared_class(&m.owner).map_or(&m.owner, |o| &o.name);
                let mut s = b"Non-static method ".to_vec();
                s.extend_from_slice(&super::members::member(owner, b"::", &m.name));
                s.extend_from_slice(b"() cannot be called statically");
                return Err(Refusal::throws(ERROR, s, line));
            }
            return Ok(());
        }
        let this = match self.blocks.var(f.scope, b"this") {
            Some(Value::Object(o)) if f.class.is_some() => Some(o),
            _ => None,
        };
        let with_this = this.is_some_and(|o| match spec {
            ClassSpec::Called => family::is_a(&find, self.blocks.class_of(o), &c.key),
            _ => f.class.is_some_and(|s| family::is_a(&find, s, &c.key)),
        });
        let why = match found {
            Method::Found(m) | Method::Hidden(m) if m.is_abstract => {
                [&b"cannot call abstract method "[..], &named(m), b"()"].concat()
            }
            Method::Found(m) | Method::Hidden(m) if !m.is_static && !with_this => [
                &b"non-static method "[..],
                &named(m),
                b"() cannot be called statically",
            ]
            .concat(),
            Method::Hidden(m) => cannot_access(c, m),
            Method::Found(_) | Method::Missing => return Ok(()),
        };
        Err(not_a_callback(via, &why))
    }

    /// What callable `v` calls, found as `set_error_handler()` finds it, to be called later from
    /// anywhere: the function, the name it was found by, and the object left under the call's
    /// arguments; what PHP throws where it calls nothing.
    pub(super) fn resolve_kept(
        &self,
        v: Value,
        line: u32,
    ) -> Result<(Callee, &'static [u8], Option<Value>), Refusal> {
        let found = self
            .resolve(v, Via::ErrorHandler, line)
            .map_err(|r| Refusal { line, ..r })?;
        if matches!(
            found.callee,
            Callee::Plugin(_) | Callee::PluginMethod | Callee::Added(..)
        ) {
            return Err(Refusal::at(
                "a plugin's function or method kept as a callable",
                line,
            ));
        }
        Ok((found.callee, found.name, found.base))
    }

    /// What callable `v` calls, found as `register_shutdown_function()` finds it, in the scope
    /// that registers it, to be called once no frame is left: the function, the name it was
    /// found by, and the object left under the call's arguments.
    pub(super) fn resolve_registered(
        &self,
        v: Value,
        line: u32,
    ) -> Result<(Callee, &'static [u8], Option<Value>), Refusal> {
        let found = self
            .resolve(v, Via::CallUserFunc, line)
            .map_err(|r| Refusal { line, ..r })?;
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

    /// Whether callable `v` names its class `self`, `parent` or `static`, in any case, as
    /// `'parent::m'` or `['parent', 'm']` write it: with the word as PHP's deprecation prints it,
    /// where no `\` is written before it.
    fn scoped(&self, v: Value) -> Option<Option<&'static str>> {
        let written = match v {
            Value::Str(s) => {
                let b = self.blocks.bytes(s);
                &b[..b.windows(2).position(|w| w == b"::")?]
            }
            Value::Array(a) if self.blocks.len(a) == 2 => {
                match (
                    self.blocks.get(a, Key::Int(0)),
                    self.blocks.get(a, Key::Int(1)),
                ) {
                    (Some(Value::Str(c)), Some(Value::Str(_))) => self.blocks.bytes(c),
                    _ => return None,
                }
            }
            _ => return None,
        };
        let bare = written.strip_prefix(b"\\").unwrap_or(written);
        let word = match &bare.to_ascii_lowercase()[..] {
            b"self" => "self",
            b"parent" => "parent",
            b"static" => "static",
            _ => return None,
        };
        Some((bare.len() == written.len()).then_some(word))
    }

    /// Pops a callable and finds what it calls, before the call's arguments run: what PHP throws
    /// where it calls nothing is thrown, inside the built-in where `call_user_func()` or
    /// `call_user_func_array()` was handed it.
    pub(super) fn find_value(&mut self, via: Via, line: u32) -> Result<(), Refusal> {
        let v = self.pop();
        let scoped = match self.scoped(v) {
            Some(Some(word)) if via != Via::Value => Some(word),
            Some(_) => {
                self.blocks.release_temp(v);
                return Err(Refusal::at(SCOPED, line));
            }
            None => None,
        };
        let resolved = self.resolve(v, via, line);
        if let Some(word) = scoped
            && let Err(r) = self.scope_word_deprecated(word, &resolved, line)
        {
            self.blocks.release_temp(v);
            return Err(r);
        }
        match resolved {
            Ok(found) => {
                if let Some(b) = found.base {
                    self.blocks.share(b);
                    self.stack.push(b);
                }
                self.blocks.release_temp(v);
                if matches!(
                    found.callee,
                    Callee::Plugin(_) | Callee::PluginMethod | Callee::Added(..)
                ) {
                    return Err(Refusal::at(
                        "a plugin's function or method called through a value",
                        line,
                    ));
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

    /// Where `call_user_func()` passes its arguments by value to `callee`, given `argc`: PHP
    /// warns of each one a parameter takes by reference, in order, and runs the call on a copy.
    /// One a variadic parameter takes by reference, and one a built-in takes so, are refused.
    pub(super) fn by_value_fits(
        &mut self,
        callee: Callee,
        argc: usize,
        line: u32,
    ) -> Result<(), Refusal> {
        const REFUSED: &str = "a parameter taken by reference given a value by call_user_func(), a warning PHP prints";
        let (page, func) = match callee {
            Callee::Own(page, func)
            | Callee::Method(page, func)
            | Callee::Static { page, func, .. }
            | Callee::Closure(page, func, _) => (page, func),
            Callee::ByRef(..) if argc > 0 => return Err(Refusal::at(REFUSED, line)),
            _ => return Ok(()),
        };
        let fixed = func.params.len() - usize::from(func.variadic);
        if argc > fixed && func.variadic && func.by_ref.last() == Some(&true) {
            return Err(Refusal::at(REFUSED, line));
        }
        for n in 0..argc.min(fixed) {
            if func.by_ref.get(n) == Some(&true) {
                let text = format!(
                    "{}(): Argument #{} (${}) must be passed by reference, value given",
                    func.shown(),
                    n + 1,
                    String::from_utf8_lossy(&page.names[func.params[n] as usize])
                );
                self.raise_error(errors::E_WARNING, text.as_bytes(), line)?;
            }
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
            Callee::Closure(..) | Callee::WhpApply(_) => return Ok(()),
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
            | Callee::Back(_)
            | Callee::Handlers(_)
            | Callee::Whp(_)
            // Called through the closure, these throw as any call of a value of them does.
            | Callee::NumArgs
            | Callee::GetArgs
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
        let slots = this
            .map(|t| Some(Slot::Val(Value::Object(t))))
            .into_iter()
            .collect();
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
        rebound: Option<(
            Option<ObjRef>,
            Option<&'static Class>,
            Option<&'static Class>,
        )>,
        line: u32,
    ) -> Result<ObjRef, Refusal> {
        let c = *self.blocks.closure(o).expect("a closure");
        let old_this = match c.this_at().and_then(|n| self.blocks.closure_slot(o, n)) {
            Some(Slot::Val(Value::Object(t))) => Some(t),
            _ => None,
        };
        let (this, scope, called) = rebound.unwrap_or((old_this, c.scope, c.called));
        let home = self.blocks.current_block();
        if matches!(c.target, Target::Whp(_)) && rebound.is_some() {
            return Err(Refusal::at(super::lazy::BOUND, line));
        }
        if !matches!(c.target, Target::Code(..) | Target::Whp(_)) {
            if rebound.is_some() {
                return Err(Refusal::at(
                    "rebinding a first-class callable, which PHP warns on",
                    line,
                ));
            }
            if let Some(t) = this {
                self.blocks.share(Value::Object(t));
            }
            let slots = this
                .map(|t| Some(Slot::Val(Value::Object(t))))
                .into_iter()
                .collect();
            return Ok(self.blocks.new_closure(c, slots, home));
        }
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
                Target::Whp(_) => Callee::WhpApply(o),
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
    /// PHP warns on. A name no class has PHP warns on too, binding nothing: none is given back.
    fn new_scope(
        &mut self,
        given: Option<Value>,
        kept: Option<&'static Class>,
        line: u32,
    ) -> Result<Option<Option<&'static Class>>, Refusal> {
        let class = match given {
            None => return Ok(Some(kept)),
            Some(Value::Str(s)) if self.blocks.bytes(s) == b"static" => return Ok(Some(kept)),
            Some(Value::Str(s)) => {
                let written = self.blocks.bytes(s).to_vec();
                let bytes = written.strip_prefix(b"\\").unwrap_or(&written);
                match self.class(&bytes.to_ascii_lowercase(), bytes, line) {
                    Ok(c) => c,
                    Err(e) if e.thrown.is_some() => {
                        let text = [&b"Class \""[..], &written, b"\" not found"].concat();
                        self.raise_error(errors::E_WARNING, &text, line)?;
                        return Ok(None);
                    }
                    Err(e) => return Err(e),
                }
            }
            Some(Value::Object(o)) => self.blocks.class_of(o),
            Some(Value::Null) => return Ok(Some(None)),
            Some(_) => {
                return Err(Refusal::at(
                    "a closure bound to a scope named by neither a string nor an object",
                    line,
                ));
            }
        };
        Ok(Some(Some(class)))
    }

    /// A closure bound anew: `$newThis` an object or null, `$newScope` as [`Self::new_scope`]
    /// reads it. A static closure written as one given an object PHP warns on and binds nothing,
    /// so none is given back; another given one, and a closure's `$this` taken away, PHP warns on
    /// too, and are refused.
    fn rebind(
        &mut self,
        o: ObjRef,
        new_this: Value,
        new_scope: Option<Value>,
        line: u32,
    ) -> Result<Option<ObjRef>, Refusal> {
        let c = *self.blocks.closure(o).expect("a closure");
        if matches!(c.target, Target::Whp(_)) {
            return Err(Refusal::at(super::lazy::BOUND, line));
        }
        let this = match new_this {
            Value::Object(t) => Some(t),
            Value::Null => None,
            _ => {
                return Err(Refusal::at(
                    "a closure bound to a $this that is not an object",
                    line,
                ));
            }
        };
        // PHP scopes a closure bound to an object with a null scope to `Closure` itself.
        if this.is_some() && matches!(new_scope, Some(Value::Null)) {
            return Err(Refusal::at(
                "a closure bound to an object with a null scope, which PHP scopes to Closure",
                line,
            ));
        }
        // The scope is found first: a name no class has binds nothing.
        let Some(scope) = self.new_scope(new_scope, c.scope, line)? else {
            return Ok(None);
        };
        let written_static = match c.target {
            Target::Code(_, func) => func.closure.as_ref().is_some_and(|d| d.is_static),
            _ => false,
        };
        if this.is_some() && written_static {
            self.raise_error(
                errors::E_WARNING,
                b"Cannot bind an instance to a static closure, this will be an error in PHP 9",
                line,
            )?;
            return Ok(None);
        }
        let is_static = written_static || !matches!(c.target, Target::Code(..));
        if (this.is_some() && is_static) || (this.is_none() && c.this) {
            return Err(Refusal::at(BIND_WARNS, line));
        }
        // A scope given anew of a class of PHP's own PHP warns on.
        let named = match new_scope {
            Some(Value::Str(s)) => self.blocks.bytes(s) != b"static",
            Some(Value::Object(_)) => true,
            _ => false,
        };
        if named
            && let Some(class) = scope
            && !self.classes.contains_key(&class.key[..])
        {
            return Err(Refusal::at(BIND_WARNS, line));
        }
        let called = match this {
            Some(t) => Some(self.blocks.class_of(t)),
            None => scope,
        };
        self.closure_copy(o, Some((this, scope, called)), line)
            .map(Some)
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
                    format!(
                        "{name}() given {} arguments, an error PHP throws",
                        args.len()
                    ),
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
                self.stack.push(made.map_or(Value::Null, Value::Object));
                Ok(None)
            }
            Own::Call => {
                if args.is_empty() {
                    return Err(Refusal::at(
                        "Closure::call() given no object, an error PHP throws",
                        line,
                    ));
                }
                let Value::Object(o) = self.stack[at - 1] else {
                    unreachable!("a closure")
                };
                let Value::Object(t) = args[0] else {
                    return Err(Refusal::at(
                        "Closure::call() given something other than an object, an error PHP throws",
                        line,
                    ));
                };
                let scope = Some(self.blocks.class_of(t));
                if !self.classes.contains_key(&self.blocks.class_of(t).key[..]) {
                    return Err(Refusal::at(BIND_WARNS, line));
                }
                let c = *self.blocks.closure(o).expect("a closure");
                if matches!(c.target, Target::Whp(_)) {
                    return Err(Refusal::at(super::lazy::BOUND, line));
                }
                let Target::Code(page, func) = c.target else {
                    return Err(Refusal::at(
                        "Closure::call() of a first-class callable",
                        line,
                    ));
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
                if self.scoped(v).is_some() {
                    return Err(Refusal::at(SCOPED, line));
                }
                // What is no callback PHP throws for as `call_user_func()` would, in its own words.
                let found = self.resolve(v, Via::CallUserFunc, line).map_err(|mut e| {
                    const GIVEN: &[u8] =
                        b"call_user_func(): Argument #1 ($callback) must be a valid callback, ";
                    if let Some(t) = e.thrown.as_mut()
                        && let Some(why) = t.message.strip_prefix(GIVEN)
                    {
                        t.message =
                            [&b"Failed to create closure from callable: "[..], why].concat();
                        e.line = line;
                    }
                    e
                })?;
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

    /// What PHP throws for a call of `func_get_args()` or `func_num_args()`, `name`, given the
    /// `argc` arguments on the stack from `at`: given any, or called other than by its name
    /// (a value's call, a built-in's callback) from anywhere but the page's own top level, where
    /// what it says of that is said instead. Thrown inside the call, its arguments let go; gives
    /// back whether it threw.
    pub(super) fn args_misasked(
        &mut self,
        name: &'static [u8],
        (at, argc): (usize, usize),
        line: u32,
    ) -> Result<bool, Refusal> {
        let Some(f) = self.frames.last() else {
            return Ok(false);
        };
        let shown = String::from_utf8_lossy(name);
        let r = if argc != 0 {
            Refusal::throws(
                b"ArgumentCountError",
                format!("{shown}() expects exactly 0 arguments, {argc} given"),
                line,
            )
        } else if self.entering.by_builtin
            || (self.entering.of_value && !matches!(f.kind, FrameKind::Main))
        {
            Refusal::throws(ERROR, format!("Cannot call {shown}() dynamically"), line)
        } else {
            return Ok(false);
        };
        let args: Vec<Value> = self.stack[at..].to_vec();
        let thrown = self.throw_named(r, Some((None, name, &args)), line);
        for v in self.stack.split_off(at) {
            self.blocks.release_temp(v);
        }
        thrown.map(|()| true)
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
        let Some(&f) = self.frames.last() else {
            return Err(unframed("func_get_args", line));
        };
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
            (FrameKind::Main, _) => {
                let r = Refusal::throws(
                    ERROR,
                    "func_get_args() cannot be called from the global scope",
                    line,
                );
                self.throw_named(r, Some((None, b"func_get_args", &[])), line)
            }
            _ => Err(Refusal::at(
                "func_get_args() outside a function's own code",
                line,
            )),
        }
    }

    /// What an object of one of the base's classes with a `__debugInfo` shows in `var_dump` and
    /// `print_r`: what its `__debugInfo` gives, which reads only its own state, as an array in
    /// the running call's block. None for any other object.
    fn base_shown(&mut self, o: ObjRef, line: u32) -> Result<Option<ArrayRef>, Refusal> {
        let Some(host) = self.plugins else {
            return Ok(None);
        };
        let class = self.blocks.class_of(o);
        if !self.blocks.debugs(o) || !crate::plugin::is_base(class) {
            return Ok(None);
        }
        let Some(mut state) = self.blocks.take_state(o) else {
            return Ok(None);
        };
        let d = host.base_debug(class, &mut *state);
        self.blocks.set_state(o, state);
        let Some(d) = d else {
            return Ok(None);
        };
        match self.data_value(d, line)? {
            Value::Array(a) => Ok(Some(a)),
            v => {
                self.blocks.release_temp(v);
                Ok(None)
            }
        }
    }

    /// What `var_dump` and `print_r` show of each closure `args` hold, at any depth, made before
    /// they run: a closure's name, file and line, what it took and its statics, its `$this`, and
    /// its parameters; a first-class callable's function, `$this` and parameters. Of an object
    /// whose class answers for its members, what the class shows; and of each object of the
    /// base's classes with a `__debugInfo`, what it gives.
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
                    } else if let Some(shown) = self.base_shown(o, line)? {
                        self.blocks.show_closure(o, shown);
                        left.extend(self.blocks.entries(shown).into_iter().map(|(_, v)| v));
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
        if self.is_whp_value(Value::Object(o)) {
            return Err(Refusal::at(super::lazy::PRINTED, line));
        }
        let d = self.blocks.current_block();
        let a = self.blocks.new_array(d);
        let key = |k: &'static [u8]| Key::Str(Str::Page(k));
        let func = match c.target {
            Target::Whp(_) => unreachable!("refused above"),
            Target::Code(page, func) => {
                self.blocks
                    .set(a, key(b"name"), Value::Str(Str::Page(&func.name)), line)?;
                self.blocks
                    .set(a, key(b"file"), Value::Str(Str::Page(&page.path)), line)?;
                self.blocks
                    .set(a, key(b"line"), Value::Int(func.line as i64), line)?;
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
                self.blocks
                    .set(a, key(b"function"), Value::Str(shown), line)?;
                // The function's statics, as they stand: one not set yet as its initializer
                // written as a value gives it.
                let ops = &func.code.ops;
                let statics: Vec<(u32, u32, Option<&Op>)> = ops
                    .iter()
                    .enumerate()
                    .filter_map(|(at, op)| match *op {
                        Op::StaticBind {
                            var,
                            id,
                            top: false,
                            ..
                        } => {
                            let init = match (ops.get(at + 1), ops.get(at + 2)) {
                                (Some(l @ Op::Lit(_)), Some(Op::StaticInit { .. })) => Some(l),
                                _ => None,
                            };
                            Some((var, id, init))
                        }
                        _ => None,
                    })
                    .collect();
                if !statics.is_empty() {
                    let s = self.blocks.new_array(d);
                    for (var, id, init) in statics {
                        let v = match (self.static_cell(page, id, false), init) {
                            (Some(c), _) => self.blocks.cell_value(c),
                            (None, Some(&Op::Lit(l))) => lit(&page.lits[l as usize]),
                            (None, _) => {
                                return Err(Refusal::at(
                                    "a first-class callable printed before its function set a static its initializer computes",
                                    line,
                                ));
                            }
                        };
                        self.blocks.share(v);
                        self.blocks
                            .set(s, key(&page.names[var as usize]), v, line)?;
                    }
                    self.blocks.set(a, key(b"static"), Value::Array(s), line)?;
                }
                Some((page, func))
            }
            Target::Builtin(name) => {
                self.blocks
                    .set(a, key(b"function"), Value::Str(Str::Page(name)), line)?;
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
                let v: &'static [u8] = if required {
                    b"<required>"
                } else {
                    b"<optional>"
                };
                self.blocks.set(list, k, Value::Str(Str::Page(v)), line)?;
            }
            self.blocks
                .set(a, key(b"parameter"), Value::Array(list), line)?;
        }
        Ok(a)
    }

    /// Why `v` is no callable the running code may call, as PHP's own code gives the reason for a
    /// callback: none where it is one. What whp refuses it refuses on `line`.
    pub(super) fn callable_reason(&self, v: Value, line: u32) -> Result<Option<String>, Refusal> {
        const SAID: &[u8] = b"call_user_func(): Argument #1 ($callback) must be a valid callback, ";
        if self.scoped(v).is_some() {
            return Err(Refusal::at(SCOPED, line));
        }
        match self.resolve(v, Via::CallUserFunc, line) {
            Ok(_) => Ok(None),
            Err(r) => match r.thrown.as_deref() {
                Some(t) if t.message.starts_with(SAID) => Ok(Some(
                    String::from_utf8_lossy(&t.message[SAID.len()..]).into_owned(),
                )),
                _ => Err(r),
            },
        }
    }

    /// `is_callable($value)`: whether a call of the value would find what it calls.
    /// It answers as a callback finds what it calls, the word `self`, `parent` or `static`
    /// deprecated where it names a class.
    pub(super) fn is_callable(&mut self, args: &[Value], line: u32) -> Result<Value, Refusal> {
        let [v] = args else {
            return Err(Refusal::at(
                format!("is_callable() with {} arguments", args.len()),
                line,
            ));
        };
        if let Some(b) = self.own_callable(*v) {
            return Ok(Value::Bool(b));
        }
        let scoped = match self.scoped(*v) {
            Some(Some(word)) => Some(word),
            Some(None) => return Err(Refusal::at(SCOPED, line)),
            None => None,
        };
        if let Value::Array(a) = *v
            && let Some(Value::Str(m)) = self.blocks.get(a, Key::Int(1))
            && self.blocks.len(a) == 2
            && self.blocks.bytes(m).windows(2).any(|w| w == b"::")
        {
            return Err(Refusal::at(BY_C_M, line));
        }
        let resolved = self.resolve(*v, Via::CallUserFunc, line);
        if let Some(word) = scoped {
            self.scope_word_deprecated(word, &resolved, line)?;
        }
        Ok(Value::Bool(match resolved {
            Ok(_) => true,
            Err(r) if r.thrown.is_some() => false,
            Err(r) => return Err(r),
        }))
    }

    /// Where a callable names its class by the word `self`, `parent` or `static`, and the word
    /// names a class in the running code: PHP's deprecation of the word, before the callable is
    /// called or found wanting.
    fn scope_word_deprecated(
        &mut self,
        word: &str,
        resolved: &Result<Found, Refusal>,
        line: u32,
    ) -> Result<(), Refusal> {
        if matches!(resolved, Err(r) if r.thrown.is_none()) {
            return Ok(());
        }
        let f = *self.frames.last().expect("a frame");
        let names = match word {
            "self" => f.class.is_some(),
            "parent" => {
                let find = |k: &[u8]| self.declared_class(k);
                f.class.and_then(|c| family::parent_of(&find, c)).is_some()
            }
            _ => f.called.is_some(),
        };
        if !names {
            return Ok(());
        }
        // A handler that throws for it leaves PHP's callback found as nothing, its TypeError
        // chained over the throw.
        if self.handles(errors::E_DEPRECATED) {
            return Err(Refusal::at(
                "self, parent or static in a callable with the error handler taking its \
                 deprecation, past whose throw PHP's callback finds nothing",
                line,
            ));
        }
        let text = format!("Use of \"{word}\" in callables is deprecated");
        self.raise_error(errors::E_DEPRECATED, text.as_bytes(), line)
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
                let (Some(first), Some(Value::Str(m))) =
                    (b.get(a, Key::Int(0)), b.get(a, Key::Int(1)))
                else {
                    return None;
                };
                let m = b.bytes(m);
                match first {
                    Value::Object(o) if b.closure(o).is_some() => Some(
                        is(m, &crate::builtins::CLOSURE_METHODS)
                            || m.eq_ignore_ascii_case(b"__invoke"),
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
