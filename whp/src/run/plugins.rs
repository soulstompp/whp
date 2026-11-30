// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! A plugin's calls, as the machine runs them: a function a page calls, and a method of a
//! plugin's class, which the page whp wrote for the class hands to its Rust method. Each reads
//! its arguments by PHP's parameter rules in the mode of the code that called it, writes to the
//! page, throws where the call was made, refuses by name, naming its extension, and gives back
//! plain data the machine copies in, or a wait the request hands its host.

use super::*;
use crate::compile::const_key;
use crate::plugin::{self, Answer, Data, Host, Stop, Target, Throw};
use super::throwing;

/// A value a plugin declares, as the request holds it.
pub(super) fn scalar_value(v: plugin::Scalar) -> Value {
    match v {
        plugin::Scalar::Null => Value::Null,
        plugin::Scalar::Bool(b) => Value::Bool(b),
        plugin::Scalar::Int(i) => Value::Int(i),
        plugin::Scalar::Float(x) => Value::Float(x),
        plugin::Scalar::Str(s) => Value::Str(Str::Page(s.as_bytes())),
    }
}

/// A plugin's call waiting on the future it gave back: what it was, its arguments, kept for the
/// trace of what its answer may throw, and where it was made.
pub(super) struct Waiting {
    target: Target,
    name: &'static [u8],
    args: Vec<Value>,
    line: u32,
    at: (u32, &'static [u8]),
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// The host's function the lowercased full name `key` names, by its place.
    pub(super) fn plugin_function(&self, key: &[u8]) -> Option<u32> {
        self.plugins?.function(key)
    }

    /// Whether the innermost frame runs a method of a plugin's class, in the page whp wrote for
    /// it.
    pub(super) fn in_plugin_page(&self) -> bool {
        match (self.plugins, self.frames.last()) {
            (Some(h), Some(f)) => h.owns_page(f.page),
            _ => false,
        }
    }

    /// Whether frame `i` runs in a page whp wrote for a plugin's class.
    pub(super) fn plugin_frame(&self, i: usize) -> bool {
        self.plugins
            .is_some_and(|h| h.owns_page(self.frames[i].page))
    }

    /// Whether `class` is a plugin's, or extends one.
    pub(super) fn plugin_class(&self, class: &'static Class) -> bool {
        let Some(host) = self.plugins else {
            return false;
        };
        let mut at = Some(class);
        for _ in 0..=self.classes.len() {
            let Some(c) = at else {
                return false;
            };
            if host.class_at(c).is_some() {
                return true;
            }
            at = c.parent.as_ref().and_then(|p| self.declared_class(&p.key));
        }
        false
    }

    /// Whether a page's class, whose parent the lowercased `parent` names, may be declared with
    /// a plugin's class as its parent: where the parent is one and the page was compiled for the
    /// request's host. Where it is a plugin's class and the page was not, the refusal.
    pub(super) fn plugin_parent(&self, page: &Page, parent: &[u8], line: u32) -> Option<Result<(), Refusal>> {
        let host = self.plugins?;
        host.class_named(parent)?;
        let compiled_for = page
            .host
            .is_some_and(|h| host.page().is_some_and(|p| std::ptr::eq(h.0, p)));
        Some(match compiled_for {
            true => Ok(()),
            false => Err(Refusal::at(
                "a class extending a plugin's class, on a page not compiled for its host",
                line,
            )),
        })
    }

    /// The method of a plugin's class the innermost frame runs, in the page whp wrote for the
    /// class, as its target.
    pub(super) fn plugin_method_target(&self) -> Option<Target> {
        let host = self.plugins?;
        let f = self.frames.last()?;
        let (func, _) = f.func?;
        let class = host.class_at(f.class?)?;
        host.method(class, &func.key, func.is_static)
    }

    /// The host's classes and constants, made the request's before its page runs, as PHP's own
    /// are.
    pub(super) fn plugins_begin(&mut self) {
        let Some(host) = self.plugins else {
            return;
        };
        if let Some(page) = host.page() {
            for class in host.classes() {
                self.classes.insert(&class.key, (class, 0, page));
            }
        }
        for k in host.constants() {
            let v = scalar_value(k.value);
            let key = const_key(k.name.trim_start_matches('\\').as_bytes());
            self.constants.insert(key.into(), v);
        }
    }

    /// The line and the page a plugin's call reports at: the innermost frame's, or, inside a
    /// method of a plugin's class, its caller's, as PHP reports what a built-in meets.
    fn plugin_at(&self, line: u32) -> (u32, &'static [u8]) {
        let Some(top) = self.frames.len().checked_sub(1) else {
            return (line, b"");
        };
        match (0..=top).rev().find(|&i| !self.plugin_frame(i)) {
            Some(i) if i == top => (line, &self.frames[i].page.path),
            Some(i) => {
                let f = &self.frames[i];
                (f.code.lines[f.pc.saturating_sub(1)], &f.page.path)
            }
            None => (line, b""),
        }
    }

    /// The page and line a throwable made in frame `top` names: a frame of a method of a plugin's
    /// class makes it where its caller is, as a built-in method does.
    pub(super) fn thrown_at(&self, top: usize, line: u32) -> (&'static Page, u32) {
        let mut i = top;
        while i > 0 && self.plugin_frame(i) {
            i -= 1;
        }
        let f = &self.frames[i];
        match i == top {
            true => (f.page, line),
            false => (f.page, f.code.lines[f.pc.saturating_sub(1)]),
        }
    }

    /// A call of the host's function `n`, its arguments on the stack from `at`.
    pub(super) fn plugin_call(
        &mut self,
        n: u32,
        at: usize,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let strict = self.frames.last().is_some_and(|f| f.page.strict);
        let args = self.stack.split_off(at);
        self.plugin_run(Target::Function(n), None, args, strict, line)
    }

    /// A call the page whp wrote for a plugin's class makes, in one of its methods: the class's
    /// Rust method of the same name runs on the object's state, with the method's arguments, on
    /// the stack from `at`, read in the mode of the code that called the method.
    pub(super) fn plugin_method_call(
        &mut self,
        at: usize,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let f = *self.frames.last().expect("a method's frame");
        let target = self.plugin_method_target();
        let this = match self.blocks.var(f.scope, b"this") {
            Some(Value::Object(o)) => Some(o),
            _ => None,
        };
        let fits = match target {
            Some(Target::Static { .. }) => this.is_none(),
            Some(_) => this.is_some(),
            None => false,
        };
        let (Some(target), true) = (target, fits) else {
            let (at_line, file) = self.plugin_at(line);
            for v in self.stack.split_off(at) {
                self.blocks.release_temp(v);
            }
            return Err(Refusal::at("a plugin's method called with no object of its class", at_line)
                .in_file(file));
        };
        let args = self.stack.split_off(at);
        self.plugin_run(target, this, args, f.strict_call, line)
    }

    /// Runs `target` with `args`, on `this` where it is a method, its arguments read from code
    /// in strict mode where `strict`.
    fn plugin_run(
        &mut self,
        target: Target,
        this: Option<ObjRef>,
        args: Vec<Value>,
        strict: bool,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let host: &'static Host = self.plugins.expect("a host with plugins");
        let (ext, shown, params) = host.about(target);
        let ext = host.extension_name(ext);
        let at = self.plugin_at(line);
        let name: &'static [u8] = match target {
            Target::Function(n) => host.function_name(n),
            _ => b"",
        };
        let bound = match plugin::bind(&self.blocks, &shown, params, &args, strict, at.0) {
            Ok(b) => b,
            Err(r) if r.thrown.is_some() => {
                self.plugin_throw(r, target, name, &args, line)?;
                self.release_args(args);
                return Ok(None);
            }
            Err(r) => {
                self.release_args(args);
                return Err(placed(r, ext, &shown, at));
            }
        };
        self.printed.clear();
        let ran = match target {
            Target::Function(n) => host.run_function(n, &bound, &mut self.printed),
            Target::Static { class, method } => {
                host.run_static((class, method), &bound, &mut self.printed)
            }
            Target::Construct { class } => {
                let o = this.expect("a constructor's object");
                if self.blocks.has_state(o) {
                    self.release_args(args);
                    let r = Refusal::at("a plugin's constructor called again on its object", 0);
                    return Err(placed(r, ext, &shown, at));
                }
                host.construct(class, &bound, &mut self.printed).map(|state| {
                    self.blocks.set_state(o, state);
                    Answer::Data(Data::Null)
                })
            }
            Target::Method { class, method } => {
                let o = this.expect("a method's object");
                match self.blocks.take_state(o) {
                    Some(mut state) => {
                        let r = host.run_method(
                            (class, method),
                            &mut *state,
                            &bound,
                            &mut self.printed,
                        );
                        self.blocks.set_state(o, state);
                        r
                    }
                    None => {
                        let object = String::from_utf8_lossy(&self.blocks.class_of(o).name);
                        Err(host.uninitialized(class, &object))
                    }
                }
            }
            Target::Destruct { class } => {
                let o = this.expect("a destructor's object");
                match self.blocks.take_state(o) {
                    Some(mut state) => {
                        let r = host.destruct(class, &mut *state, &mut self.printed);
                        self.blocks.set_state(o, state);
                        r.map(|()| Answer::Data(Data::Null))
                    }
                    None => Ok(Answer::Data(Data::Null)),
                }
            }
        };
        match ran {
            Ok(Answer::Data(d)) => {
                let v = self.data_value(d, line);
                self.release_args(args);
                let v = v.map_err(|r| placed(r, ext, &shown, at))?;
                self.stack.push(v);
                Ok(None)
            }
            Ok(Answer::Later(later)) => {
                self.waiting_at = Some((at.1, at.0));
                self.later = Some(Waiting {
                    target,
                    name,
                    args,
                    line,
                    at,
                });
                Ok(Some(Wait::Later(later.named(shown))))
            }
            Err(Stop::Throw(t)) => {
                let thrown = self.plugin_raise(t, target, name, &args, line);
                self.release_args(args);
                thrown.map_err(|r| placed(r, ext, &shown, at))?;
                Ok(None)
            }
            Err(Stop::Refused(r)) => {
                self.release_args(args);
                Err(placed(r, ext, &shown, at))
            }
        }
    }

    /// The plugin's call the request waited on, resumed with its future's answer: its value
    /// pushed, or its throwable thrown where the call was made.
    pub(super) fn plugin_resumed(&mut self) -> Result<(), Refusal> {
        let Some(w) = self.later.take() else {
            return Ok(());
        };
        self.waiting_at = None;
        let host: &'static Host = self.plugins.expect("a host with plugins");
        let (ext, shown, _) = host.about(w.target);
        let ext = host.extension_name(ext);
        let Some(answer) = self.answer.take() else {
            self.release_args(w.args);
            let r = Refusal::at("a plugin's wait resumed without its answer", 0);
            return Err(placed(r, ext, &shown, w.at));
        };
        match answer {
            Ok(d) => {
                let v = self.data_value(d, w.line);
                self.release_args(w.args);
                let v = v.map_err(|r| placed(r, ext, &shown, w.at))?;
                self.stack.push(v);
                Ok(())
            }
            Err(t) => {
                let thrown = self.plugin_raise(t, w.target, w.name, &w.args, w.line);
                self.release_args(w.args);
                thrown.map_err(|r| placed(r, ext, &shown, w.at))
            }
        }
    }

    /// What PHP throws in a plugin's call, thrown there: inside the call of a function, which the
    /// trace shows first, or in the method's own frame.
    fn plugin_throw(
        &mut self,
        r: Refusal,
        target: Target,
        name: &'static [u8],
        args: &[Value],
        line: u32,
    ) -> Result<(), Refusal> {
        let inside = matches!(target, Target::Function(_)).then_some((None, name, args));
        self.throw_named(r, inside, line)
    }

    /// What a plugin's call throws, thrown where the call was made, as [`Machine::plugin_throw`]
    /// throws: an object of its class, one of PHP's throwables whp has or a plugin's throwable
    /// class, with its message, its code and its properties as the plugin gave them.
    fn plugin_raise(
        &mut self,
        t: Throw,
        target: Target,
        name: &'static [u8],
        args: &[Value],
        line: u32,
    ) -> Result<(), Refusal> {
        let key = t.class.trim_start_matches('\\').to_ascii_lowercase();
        let host = self.plugins.expect("a host with plugins");
        let class = match crate::throwables::class(key.as_bytes()) {
            Some(c) => c,
            None => match host.class_named(key.as_bytes()).map(|c| host.compiled(c)) {
                Some(c) if crate::throwables::is_throwable(c) => c,
                _ => {
                    return Err(Refusal::at(
                        format!(
                            "a throwable of the class {}, which is neither one of PHP's that whp \
                             has nor a plugin's throwable class",
                            t.class
                        ),
                        line,
                    ));
                }
            },
        };
        let inside = matches!(target, Target::Function(_)).then_some((None, name, args));
        let o = self.instantiate(class, line)?;
        let made = self.plugin_thrown(o, t, inside, line);
        match made {
            Ok(()) => {
                self.raise(o);
                Ok(())
            }
            Err(r) => {
                self.blocks.release(Value::Object(o));
                Err(r)
            }
        }
    }

    /// Throwable `o` made as a plugin's call throws it: its file, line and trace where the call
    /// was made, then its message, its code and the properties the plugin gave it.
    fn plugin_thrown(
        &mut self,
        o: ObjRef,
        t: Throw,
        inside: Option<throwing::Inside<'_>>,
        line: u32,
    ) -> Result<(), Refusal> {
        self.made_throwable(o, inside, line)?;
        let d = self.blocks.depth();
        let message = self.blocks.adopt(d, t.message);
        self.blocks
            .write(At::Declared(o, crate::throwables::MESSAGE), Value::Str(message), line)?;
        if t.code != 0 {
            self.blocks
                .write(At::Declared(o, crate::throwables::CODE), Value::Int(t.code), line)?;
        }
        self.plugin_props(o, t.props, line)
    }

    /// Object `o`'s declared properties given the values a plugin gave them, each of its type.
    fn plugin_props(
        &mut self,
        o: ObjRef,
        props: Vec<(&'static str, Data)>,
        line: u32,
    ) -> Result<(), Refusal> {
        let class = self.blocks.class_of(o);
        for (name, d) in props {
            let Some(at) = class.declared(name.as_bytes()) else {
                return Err(Refusal::at(
                    format!(
                        "a value for ${name}, a property {} does not declare",
                        String::from_utf8_lossy(&class.name)
                    ),
                    line,
                ));
            };
            let v = self.data_value(d, line)?;
            let v = match &class.info[at].ty {
                Some(t) => match self.fit(t, v, self.blocks.depth(), true, line) {
                    Ok(v) => v,
                    Err(r) => {
                        self.blocks.release_temp(v);
                        return Err(match r.what == typed::NOT_ITS_TYPE {
                            true => Refusal::at(
                                format!("a value of another type for its property ${name}"),
                                line,
                            ),
                            false => r,
                        });
                    }
                },
                None => v,
            };
            self.blocks.write(At::Declared(o, at as u32), v, line)?;
        }
        Ok(())
    }

    fn release_args(&mut self, args: Vec<Value>) {
        for v in args {
            self.blocks.release_temp(v);
        }
    }

    /// What a plugin gave back, made in the running call's block: an array's elements in order,
    /// a string key PHP reads as an int made one, an object of a plugin's class holding its
    /// state, its properties given the values the plugin gave them.
    fn data_value(&mut self, d: Data, line: u32) -> Result<Value, Refusal> {
        let home = self.blocks.depth();
        Ok(match d {
            Data::Null => Value::Null,
            Data::Bool(b) => Value::Bool(b),
            Data::Int(i) => Value::Int(i),
            Data::Float(x) => Value::Float(x),
            Data::Bytes(b) => Value::Str(self.blocks.adopt(home, b)),
            Data::List(items) => {
                let a = self.blocks.new_array(home);
                for item in items {
                    let v = self.data_value(item, line);
                    let pushed = v.and_then(|v| self.blocks.push(a, v, line).map(|_| ()));
                    if let Err(r) = pushed {
                        self.blocks.release_temp(Value::Array(a));
                        return Err(r);
                    }
                }
                Value::Array(a)
            }
            Data::Map(entries) => {
                let a = self.blocks.new_array(home);
                for (k, item) in entries {
                    let key = match k {
                        plugin::Key::Int(i) => Ok(Key::Int(i)),
                        plugin::Key::Bytes(b) => {
                            let s = self.blocks.adopt(home, b);
                            to_key(&self.blocks, Value::Str(s), line)
                        }
                    };
                    let set = key.and_then(|key| {
                        let v = self.data_value(item, line)?;
                        self.blocks.set(a, key, v, line)
                    });
                    if let Err(r) = set {
                        self.blocks.release_temp(Value::Array(a));
                        return Err(r);
                    }
                }
                Value::Array(a)
            }
            Data::Object(o) => {
                let host = self.plugins.expect("a host with plugins");
                let (name, type_id, state, props) = plugin::object_parts(o);
                let key = name.trim_start_matches('\\').to_ascii_lowercase();
                let Some(c) = host
                    .class_named(key.as_bytes())
                    .filter(|c| plugin::state_type(c) == type_id)
                else {
                    return Err(Refusal::at(
                        format!("an object of the class {name}, which no plugin compiled in has"),
                        line,
                    ));
                };
                let o = self.instantiate(host.compiled(c), line)?;
                self.blocks.set_state(o, state);
                if let Err(r) = self.plugin_props(o, props, line) {
                    self.blocks.release_temp(Value::Object(o));
                    return Err(r);
                }
                Value::Object(o)
            }
        })
    }
}

/// A refusal met in a plugin's call, named by the call and its extension, placed where the call
/// was made.
fn placed(r: Refusal, ext: &str, shown: &str, (line, file): (u32, &'static [u8])) -> Refusal {
    let line = if r.line == 0 { line } else { r.line };
    Refusal {
        what: format!("{}, in {shown}() of the extension {ext}", r.what),
        line,
        ..r.unthrown()
    }
    .in_file(file)
}
