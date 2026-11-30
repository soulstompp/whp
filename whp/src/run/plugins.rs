// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A plugin's calls, as the machine runs them: a function a page calls, and a method of a
//! plugin's class, which the page whp wrote for the class hands to its Rust method. Each reads
//! its arguments by PHP's parameter rules in the mode of the code that called it, writes to the
//! page, throws where the call was made, refuses by name, naming its extension, and gives back
//! plain data the machine copies in, or a wait the request hands its host.

use super::throwing;
use super::*;
use crate::compile::const_key;
use crate::plugin::{self, Answer, Data, Host, Stop, Target, Throw};

/// A value a plugin declares, as the request holds it.
pub(super) fn scalar_value(v: plugin::Scalar) -> Value {
    match v {
        plugin::Scalar::Null => Value::Null,
        plugin::Scalar::Bool(b) => Value::Bool(b),
        plugin::Scalar::Int(i) => Value::Int(i),
        plugin::Scalar::Float(x) => Value::Float(x),
        plugin::Scalar::Str(s) => Value::Str(Str::Page(s.as_bytes())),
        // An extension's own constant is never an array: its host stops at its start.
        plugin::Scalar::EmptyArray => Value::Null,
    }
}

/// A plugin's call waiting on the future it gave back: what it was, its arguments, kept for the
/// trace of what its answer may throw, where it was made, and the object of a method another
/// extension adds, held until the call's answer; and the call's own object, which a constructor
/// that waits gives the state its answer holds.
pub(super) struct Waiting {
    target: Target,
    name: &'static [u8],
    args: Vec<Value>,
    line: u32,
    at: (u32, &'static [u8]),
    held: Option<Value>,
    this: Option<ObjRef>,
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

    /// Whether `clone` copies objects of `class`, a class of the base's that clones.
    pub(super) fn plugin_clones(&self, class: &'static Class) -> bool {
        self.plugins
            .is_some_and(|h| h.class_at(class).is_some_and(|i| h.clones(i)))
    }

    /// The state of a copy `clone` makes of object `o`, where its class is one of the base's
    /// that clones and it holds state; what the class throws there, thrown at `line`.
    pub(super) fn plugin_copy(
        &mut self,
        o: ObjRef,
        line: u32,
    ) -> Result<Option<Box<dyn std::any::Any + Send>>, Refusal> {
        let class = self.blocks.class_of(o);
        let Some(host) = self.plugins else {
            return Ok(None);
        };
        let Some(i) = host.class_at(class).filter(|&i| host.clones(i)) else {
            return Ok(None);
        };
        let Some(state) = self.blocks.take_state(o) else {
            return Ok(None);
        };
        let copy = host.copy(i, &*state);
        self.blocks.set_state(o, state);
        match copy {
            Ok(s) => Ok(Some(s)),
            Err(Stop::Throw(t)) => {
                match crate::throwables::class(t.class.to_ascii_lowercase().as_bytes()) {
                    Some(c) => Err(Refusal::throws(&c.name, t.message, line)),
                    None => Err(Refusal::at(
                        "a clone throwing a class whp does not have",
                        line,
                    )),
                }
            }
            Err(Stop::Refused(r)) => Err(Refusal { line, ..r }),
        }
    }

    /// Whether a page's class, whose parent the lowercased `parent` names, may be declared with
    /// a plugin's class as its parent: where the parent is one and the page was compiled for the
    /// request's host. Where it is a plugin's class and the page was not, the refusal.
    pub(super) fn plugin_parent(
        &self,
        page: &Page,
        parent: &[u8],
        line: u32,
    ) -> Option<Result<(), Refusal>> {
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

    /// The class an object a plugin gives back is made of, by its lowercased name: a plugin's
    /// class whose state is of type `state`, or a class the request declared whose nearest
    /// plugin's class up its line is one.
    fn object_class(&self, key: &str, state: std::any::TypeId) -> Option<&'static Class> {
        let host = self.plugins?;
        if let Some(c) = host.class_named(key.as_bytes()) {
            return (plugin::state_type(c) == state).then(|| host.compiled(c));
        }
        let class = self.declared_class(key.as_bytes())?;
        let nearest = self.line_of(class).find_map(|c| host.class_at(c))?;
        (host.state_at(nearest) == state).then_some(class)
    }

    /// The class the innermost frame was called on, as `static` names it there: its name, and
    /// the classes it is, itself first.
    fn called_class(&self) -> plugin::Called {
        let Some(c) = self.frames.last().and_then(|f| f.called.or(f.class)) else {
            return plugin::Called {
                name: String::new(),
                line: Vec::new(),
            };
        };
        plugin::Called {
            name: String::from_utf8_lossy(&c.name).into_owned(),
            line: self
                .line_of(c)
                .map(|k| String::from_utf8_lossy(&k.key).into_owned())
                .collect(),
        }
    }

    /// Class `class` and each of its parents up, in order.
    fn line_of(&self, class: &'static Class) -> impl Iterator<Item = &'static Class> + '_ {
        let find = |k: &[u8]| self.declared_class(k);
        let mut at = Some(class);
        let mut left = self.classes.len() + 1;
        std::iter::from_fn(move || {
            let c = at.filter(|_| left > 0)?;
            left -= 1;
            at = crate::family::parent_of(&find, c);
            Some(c)
        })
    }

    /// The method another extension adds to a plugin's class that a `->` call by the name
    /// `spelled` finds on the object on top of the stack, where its class has no method of that
    /// name: refused by name where PHP deprecates it.
    pub(super) fn added_method(&self, spelled: Str, line: u32) -> Option<Result<Callee, Refusal>> {
        let host = self.plugins?;
        let Value::Object(o) = self.top() else {
            return None;
        };
        let class = self.blocks.class_of(o);
        let key = self.blocks.bytes(spelled).to_ascii_lowercase();
        let find = |k: &[u8]| self.declared_class(k);
        if !matches!(
            crate::family::find_method(&find, self.scope_class(), class, &key),
            crate::family::Method::Missing
        ) {
            return None;
        }
        let (target, said) = host.added_method(self.line_of(class), &key)?;
        let Target::Added { addition, method } = target else {
            return None;
        };
        Some(match said {
            Some(said) => Err(Refusal::at(plugin::deprecation(&said), line)),
            None => Ok(Callee::Added(addition, method)),
        })
    }

    /// A call of method `method` of addition `addition` on the object under its arguments, on
    /// the stack from `at`, its object kept on the stack where `keep`.
    pub(super) fn added_call(
        &mut self,
        (addition, method): (u32, u32),
        at: usize,
        keep: bool,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let strict = self.frames.last().is_some_and(|f| f.page.strict);
        let args = self.stack.split_off(at);
        let Value::Object(o) = self.stack[at - 1] else {
            unreachable!("a method's object")
        };
        let held = (!keep).then(|| self.stack.remove(at - 1));
        let ran = self.plugin_run(
            Target::Added { addition, method },
            Some(o),
            args,
            strict,
            line,
        );
        match (&ran, held) {
            (Ok(Some(_)), Some(v)) => match self.later.as_mut() {
                Some(w) => w.held = Some(v),
                None => self.blocks.release_temp(v),
            },
            (_, Some(v)) => self.blocks.release_temp(v),
            _ => {}
        }
        ran
    }

    /// The host's classes and constants, made the request's before its page runs, as PHP's own
    /// are.
    pub(super) fn plugins_begin(&mut self) {
        let Some(host) = self.plugins else {
            return;
        };
        for (class, page) in host.classes() {
            self.classes.insert(&class.key, (class, 0, page));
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
            return Err(Refusal::at(
                "a plugin's method called with no object of its class",
                at_line,
            )
            .in_file(file));
        };
        let mut args = self.stack.split_off(at);
        // A method taking a parameter by reference names every parameter in the page whp wrote,
        // and hands on as many as its caller gave.
        let host = self.plugins.expect("a host with plugins");
        let (_, _, params) = host.about(target);
        if params.iter().any(|p| p.by_ref)
            && let Some((_, given)) = f.func
            && (given as usize) < args.len()
        {
            for v in args.split_off(given as usize) {
                self.blocks.release_temp(v);
            }
        }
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
        // The base's calls are PHP's own, named by themselves alone.
        let base = host.is_base_extension(ext);
        let ext = if base { "" } else { host.extension_name(ext) };
        let at = self.plugin_at(line);
        let name: &'static [u8] = match target {
            Target::Function(n) => host.function_name(n),
            _ => b"",
        };
        if let Some(said) = host.deprecated(target) {
            self.release_args(args);
            let r = Refusal::at(plugin::deprecation(&said), at.0);
            return Err(placed(r, ext, &shown, at));
        }
        let bound = {
            let other = self.others();
            plugin::bind(&self.blocks, &shown, params, &args, strict, &other, at.0)
        };
        let mut bound = match bound {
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
        // The state of each object of a plugin's class passed in is lent to the call.
        for g in bound.given_mut() {
            if this != Some(g.obj) {
                g.state = self.blocks.take_state(g.obj);
            }
        }
        // The base's calls may ask what PHP's own code reads of an argument beside its value.
        if base {
            self.base_args.clone_from(&args);
        }
        let mut printed = std::mem::take(&mut self.printed);
        printed.clear();
        self.reaching = matches!(target, Target::Method { .. }).then_some(params);
        let reached_before = self.reaching_this;
        let walking = std::mem::take(&mut self.walk_internal);
        self.walking = walking;
        self.reaching_this = match target {
            Target::Method { .. } | Target::Added { .. } | Target::Destruct { .. } => this,
            _ => None,
        };
        let ran = match target {
            Target::Function(n) => host.run_function(n, &bound, &mut printed, Some(self)),
            Target::Static { class, method } => {
                let called = self.called_class();
                host.run_static((class, method), &bound, &called, &mut printed, Some(self))
            }
            Target::Added { addition, method } => {
                let o = this.expect("an added method's object");
                match self.blocks.take_state(o) {
                    Some(mut state) => {
                        let r = host.run_added(
                            (addition, method),
                            &mut *state,
                            &bound,
                            &mut printed,
                            Some(self),
                        );
                        self.blocks.set_state(o, state);
                        r
                    }
                    None => {
                        let object = String::from_utf8_lossy(&self.blocks.class_of(o).name);
                        let class = host.added_class(addition);
                        Err(host.uninitialized(class, &object))
                    }
                }
            }
            Target::Construct { class } => {
                let o = this.expect("a constructor's object");
                if self.blocks.has_state(o) {
                    self.reaching = None;
                    self.reaching_this = reached_before;
                    self.printed = printed;
                    self.give_back(&mut bound);
                    self.release_args(args);
                    let r = Refusal::at("a plugin's constructor called again on its object", 0);
                    return Err(placed(r, ext, &shown, at));
                }
                host.construct(class, &bound, &mut printed, Some(self))
            }
            Target::Method { class, method } => {
                let o = this.expect("a method's object");
                match self.blocks.take_state(o).or_else(|| host.unmade(class)) {
                    Some(mut state) => {
                        let r = host.run_method(
                            (class, method),
                            &mut *state,
                            &bound,
                            &mut printed,
                            Some(self),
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
                        let r = host.destruct(class, &mut *state, &mut printed, Some(self));
                        self.blocks.set_state(o, state);
                        r.map(|()| Answer::Data(Data::Null))
                    }
                    None => Ok(Answer::Data(Data::Null)),
                }
            }
        };
        self.reaching = None;
        self.reaching_this = reached_before;
        self.walking = false;
        self.printed = printed;
        self.base_args.clear();
        self.give_back(&mut bound);
        let objects = bound.objects();
        drop(bound);
        // A base's draw from a page's engine waits on the engine's `generate()`; what it
        // answered meanwhile is set aside.
        if let Some((engine, pending)) = self.base_generate.take() {
            drop(ran);
            self.let_handed_go();
            let waiting = Generating {
                target,
                this,
                args,
                strict,
                line,
                engine,
                pending,
                depth: self.frames.len(),
            };
            return self.generate_for(waiting).map(|()| None);
        }
        match ran {
            Ok(Answer::Data(d)) => {
                let v = match target {
                    Target::Construct { .. } => {
                        // The object it was given it may hold in a property.
                        let given = std::mem::replace(&mut self.answer_objects, objects.to_vec());
                        let made = self.constructed(target, this, d, line);
                        self.answer_objects = given;
                        made.map(|()| Value::Null)
                    }
                    _ => {
                        self.answer_this = holder_of(host, target, this);
                        let v = self.answer_value(d, &objects, line);
                        self.answer_this = None;
                        v
                    }
                };
                self.let_handed_go();
                self.release_args(args);
                let v = v.map_err(|r| placed(Refusal { line: 0, ..r }, ext, &shown, at))?;
                self.stack.push(v);
                self.start_making(line)?;
                Ok(None)
            }
            Ok(Answer::Later(later)) => {
                self.let_handed_go();
                self.waiting_at = Some((at.1, at.0));
                self.later = Some(Waiting {
                    target,
                    name,
                    args,
                    line,
                    at,
                    held: None,
                    this,
                });
                Ok(Some(Wait::Later(later.named(shown))))
            }
            Err(Stop::Throw(t)) => {
                self.let_handed_go();
                self.answer_this = holder_of(host, target, this);
                let thrown = self.plugin_raise(t, target, name, &args, line);
                self.answer_this = None;
                self.release_args(args);
                thrown.map_err(|r| placed(r, ext, &shown, at))?;
                Ok(None)
            }
            Err(Stop::Refused(r)) => {
                self.let_handed_go();
                self.release_args(args);
                Err(placed(r, ext, &shown, at))
            }
        }
    }

    /// The objects a plugin's call made for its answer let go of, once the answer holds those it
    /// gave back.
    fn let_handed_go(&mut self) {
        self.reachable.clear();
        for o in std::mem::take(&mut self.handed) {
            self.blocks.release_temp(Value::Object(o));
        }
    }

    /// The states lent to a call given back to their objects.
    fn give_back(&mut self, bound: &mut plugin::Args) {
        for g in bound.given_mut() {
            if let Some(s) = g.state.take() {
                self.blocks.set_state(g.obj, s);
            }
        }
    }

    /// The object a plugin's constructor made the state of, `this`, given the state of the object
    /// of its class it answered with.
    fn constructed(
        &mut self,
        target: Target,
        this: Option<ObjRef>,
        d: Data,
        line: u32,
    ) -> Result<(), Refusal> {
        let o = this.expect("a constructor's object");
        let Target::Construct { class } = target else {
            unreachable!("a constructor")
        };
        let Data::Object(made) = d else {
            return Err(Refusal::at(
                "a plugin's constructor that answered no object of its class",
                line,
            ));
        };
        let (_, type_id, state, props) = plugin::object_parts(made);
        let host = self.plugins.expect("a host with plugins");
        if host.state_at(class) != type_id {
            return Err(Refusal::at(
                "a plugin's constructor that answered an object of another class",
                line,
            ));
        }
        self.blocks.set_state(o, state);
        self.plugin_props(o, props, line)
    }

    /// What a plugin's call answered, made in the running call's block, where every object it
    /// gives back of those passed in, `objects`, is one of them.
    fn answer_value(&mut self, d: Data, objects: &[ObjRef], line: u32) -> Result<Value, Refusal> {
        let given = std::mem::replace(&mut self.answer_objects, objects.to_vec());
        let v = self.data_value(d, line);
        self.answer_objects = given;
        if v.is_err() {
            for m in std::mem::take(&mut self.making) {
                self.release_making(m);
            }
            for c in std::mem::take(&mut self.calling) {
                self.release_calling(c);
            }
        }
        v
    }

    /// The plugin's call the request waited on, resumed with its future's answer: its value
    /// pushed, or its throwable thrown where the call was made.
    pub(super) fn plugin_resumed(&mut self) -> Result<(), Refusal> {
        let Some(w) = self.later.take() else {
            return Ok(());
        };
        self.waiting_at = None;
        if let Some(v) = w.held {
            self.blocks.release_temp(v);
        }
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
                let v = match w.target {
                    Target::Construct { .. } => self
                        .constructed(w.target, w.this, d, w.line)
                        .map(|()| Value::Null),
                    _ => {
                        let mut objects = Vec::new();
                        objects_in(&self.blocks, &w.args, &mut objects);
                        self.answer_this = holder_of(host, w.target, w.this);
                        let v = self.answer_value(d, &objects, w.line);
                        self.answer_this = None;
                        v
                    }
                };
                self.release_args(w.args);
                let v = v.map_err(|r| placed(Refusal { line: 0, ..r }, ext, &shown, w.at))?;
                self.stack.push(v);
                self.start_making(w.line)
            }
            Err(Stop::Throw(t)) => {
                self.answer_this = holder_of(host, w.target, w.this);
                let thrown = self.plugin_raise(t, w.target, w.name, &w.args, w.line);
                self.answer_this = None;
                self.release_args(w.args);
                thrown.map_err(|r| placed(r, ext, &shown, w.at))
            }
            Err(Stop::Refused(r)) => {
                self.release_args(w.args);
                Err(placed(r, ext, &shown, w.at))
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
        let inside = self.plugin_inside(target, name, args);
        self.throw_named(r, inside, line)
    }

    /// The call a throwable from plugin call `target` is made inside, the trace's first entry:
    /// a function's, or a method another extension adds, called on its object. A method of a
    /// plugin's class has a frame of its own, which the trace shows.
    pub(super) fn plugin_inside<'a>(
        &self,
        target: Target,
        name: &'static [u8],
        args: &'a [Value],
    ) -> Option<throwing::Inside<'a>> {
        match target {
            Target::Function(_) => Some((None, name, args)),
            Target::Added { addition, method } => {
                let host = self.plugins.expect("a host with plugins");
                let (class, method) = host.added_names(addition, method);
                Some((Some((class.as_bytes(), b"->")), method.as_bytes(), args))
            }
            _ => None,
        }
    }

    /// What a plugin's call throws, thrown where the call was made, as [`Machine::plugin_throw`]
    /// throws: an object of its class, one of PHP's throwables whp has or a plugin's throwable
    /// class, with its message, its code and its properties as the plugin gave them.
    fn plugin_raise(
        &mut self,
        mut t: Throw,
        target: Target,
        name: &'static [u8],
        args: &[Value],
        line: u32,
    ) -> Result<(), Refusal> {
        // What the throwing method's object is to keep is made first.
        if let Some(object) = t.holding.take() {
            let Some(owner) = self.answer_this else {
                return Err(Refusal::at(
                    "an object kept past its call by a call that is no method of an object",
                    line,
                ));
            };
            let made = self.data_value(Data::Object(*object), line)?;
            self.hold_on(owner, made);
        }
        // A previous throwable is made first, as PHP's own code throws it before the one over it.
        let previous = match t.previous.take() {
            Some(p) => Some(self.plugin_made(*p, target, name, args, line)?),
            None => None,
        };
        let o = match (self.plugin_made(t, target, name, args, line), previous) {
            (Ok(o), Some(p)) => {
                let set = self.blocks.write(
                    At::Declared(o, crate::throwables::PREVIOUS),
                    Value::Object(p),
                    line,
                );
                if let Err(r) = set {
                    self.blocks.release(Value::Object(o));
                    return Err(r);
                }
                o
            }
            (Ok(o), None) => o,
            (Err(r), p) => {
                if let Some(p) = p {
                    self.blocks.release(Value::Object(p));
                }
                return Err(r);
            }
        };
        self.raise(o);
        Ok(())
    }

    /// The throwable a plugin's call throws, made where the call was made and not yet thrown.
    fn plugin_made(
        &mut self,
        t: Throw,
        target: Target,
        name: &'static [u8],
        args: &[Value],
        line: u32,
    ) -> Result<ObjRef, Refusal> {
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
        let inside = self.plugin_inside(target, name, args);
        let beside = match t.beside {
            true => Some(self.instantiate(&crate::compile::STD_CLASS, line)?),
            false => None,
        };
        let o = self.instantiate(class, line);
        if let Some(b) = beside {
            self.blocks.release(Value::Object(b));
        }
        let o = o?;
        match self.plugin_thrown(o, t, inside, line) {
            Ok(()) => Ok(o),
            Err(r) => {
                self.blocks.release(Value::Object(o));
                Err(r)
            }
        }
    }

    /// The throwable `(class, message)` a plugin's class names, thrown on `line` where the page
    /// is, in no call: `new` of a class whose objects PHP makes only by its own code
    /// ([`plugin::Class::NEW_THROWS`]).
    pub(super) fn raise_named(
        &mut self,
        (named, message): (&str, &str),
        line: u32,
    ) -> Result<(), Refusal> {
        let key = named.trim_start_matches('\\').to_ascii_lowercase();
        let host = self.plugins.expect("a host with plugins");
        let class = match crate::throwables::class(key.as_bytes()) {
            Some(c) => c,
            None => match host.class_named(key.as_bytes()).map(|c| host.compiled(c)) {
                Some(c) if crate::throwables::is_throwable(c) => c,
                _ => {
                    return Err(Refusal::at(
                        format!("a throwable of the class {named}, which whp does not have"),
                        line,
                    ));
                }
            },
        };
        let o = self.instantiate(class, line)?;
        match self.plugin_thrown(o, Throw::new(named, message), None, line) {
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
        let d = self.blocks.current_block();
        let message = self.blocks.adopt(d, t.message);
        self.blocks.write(
            At::Declared(o, crate::throwables::MESSAGE),
            Value::Str(message),
            line,
        )?;
        if t.code != 0 {
            self.blocks.write(
                At::Declared(o, crate::throwables::CODE),
                Value::Int(t.code),
                line,
            )?;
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
                Some(t) => match self.fit(t, v, self.blocks.current_block(), true, line) {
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
    pub(super) fn data_value(&mut self, d: Data, line: u32) -> Result<Value, Refusal> {
        let home = self.blocks.current_block();
        Ok(match d {
            Data::Null => Value::Null,
            Data::Bool(b) => Value::Bool(b),
            Data::Int(i) => Value::Int(i),
            Data::Float(x) => Value::Float(x),
            Data::Bytes(b) => Value::Str(self.blocks.adopt(home, b)),
            Data::List(items) => {
                let a = self.blocks.new_array(home);
                for item in items {
                    // A call's value takes its place once the answer is pushed.
                    if let Data::Applied(call) = item {
                        let placed = self.blocks.push(a, Value::Null, line);
                        let made = placed.and_then(|key| self.applied_at(a, key, *call, line));
                        if let Err(r) = made {
                            self.blocks.release_temp(Value::Array(a));
                            return Err(r);
                        }
                        continue;
                    }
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
                    let set = key.and_then(|key| match item {
                        Data::Applied(call) => {
                            self.blocks.set(a, key, Value::Null, line)?;
                            self.applied_at(a, key, *call, line)
                        }
                        item => {
                            let v = self.data_value(item, line)?;
                            self.blocks.set(a, key, v, line)
                        }
                    });
                    if let Err(r) = set {
                        self.blocks.release_temp(Value::Array(a));
                        return Err(r);
                    }
                }
                Value::Array(a)
            }
            Data::Object(mut o) => {
                let construct = plugin::object_construct(&mut o);
                let keeps = plugin::object_keeps(&mut o);
                let (name, type_id, mut state, props) = plugin::object_parts(o);
                if keeps.is_some_and(|k| !self.blocks.is_live(k)) {
                    return Err(Refusal::at(
                        "an object made to keep a method's object that has gone",
                        line,
                    ));
                }
                let key = name.trim_start_matches('\\').to_ascii_lowercase();
                let class = self.object_class(&key, type_id).ok_or_else(|| {
                    Refusal::at(
                        format!(
                            "an object of the class {name}, which is no plugin's class holding \
                             that state, nor a class extending one"
                        ),
                        line,
                    )
                })?;
                if class.kin.is_abstract || class.kin.kind != crate::parse::ClassKind::Class {
                    return Err(Refusal::at(
                        format!("an object of {name}, a class PHP cannot make an object of"),
                        line,
                    ));
                }
                let o = self.instantiate(class, line)?;
                // What it keeps it holds from its making; it learns its own name.
                if let Some(owner) = keeps {
                    self.blocks.share(Value::Object(owner));
                    self.keep_on(o, Slot::Val(Value::Object(owner)));
                    let host = self.plugins.expect("a host with plugins");
                    if let Some(ci) = host.class_at(class) {
                        host.made(ci, &mut *state, plugin::watch_of(o));
                    }
                }
                self.blocks.set_state(o, state);
                if let Err(r) = self.plugin_props(o, props, line) {
                    self.blocks.release_temp(Value::Object(o));
                    return Err(r);
                }
                if let Some(given) = construct {
                    // A page's class's own constructor runs once the answer is pushed; a
                    // plugin's never runs again.
                    let host = self.plugins.expect("a host with plugins");
                    let own = class
                        .method(b"__construct")
                        .and_then(|m| self.declared_class(&m.owner))
                        .is_some_and(|c| host.class_at(c).is_none());
                    let mut args = Vec::with_capacity(given.len());
                    for d in given {
                        match self.data_value(d, line) {
                            Ok(v) => args.push(v),
                            Err(r) => {
                                for v in args {
                                    self.blocks.release_temp(v);
                                }
                                self.blocks.release_temp(Value::Object(o));
                                return Err(r);
                            }
                        }
                    }
                    match own {
                        true => self.make_later(o, args, Vec::new()),
                        false => {
                            for v in args {
                                self.blocks.release_temp(v);
                            }
                        }
                    }
                }
                Value::Object(o)
            }
            Data::Held(held) => {
                let (object, then) = *held;
                let Some(owner) = self.answer_this else {
                    return Err(Refusal::at(
                        "an object kept past its call by a call that is no method of an object",
                        line,
                    ));
                };
                let made = self.data_value(Data::Object(object), line)?;
                self.hold_on(owner, made);
                self.data_value(then, line)?
            }
            Data::Given(g) => {
                if !self.answer_objects.contains(&g.obj)
                    && !self.handed.contains(&g.obj)
                    && !self.reachable.contains(&g.obj)
                {
                    return Err(Refusal::at(
                        "an object given back by a plugin's call it was not passed to",
                        line,
                    ));
                }
                let v = Value::Object(g.obj);
                self.blocks.share(v);
                v
            }
            Data::Instance(inst) => self.instance_value(inst, line)?,
            Data::Applied(_) => {
                return Err(Refusal::at(
                    "a call of a callable given back outside the list or map of an answer",
                    line,
                ));
            }
        })
    }

    /// A call of a callable an answer holds in array `a` at `key`, kept to be made once the
    /// answer is pushed: the callable and the arguments made values.
    fn applied_at(
        &mut self,
        a: ArrayRef,
        key: Key,
        call: plugin::Applied,
        line: u32,
    ) -> Result<(), Refusal> {
        let callable = self.data_value(call.callable, line)?;
        let mut args = Vec::with_capacity(call.args.len());
        for d in call.args {
            match self.data_value(d, line) {
                Ok(v) => args.push(v),
                Err(r) => {
                    for v in args {
                        self.blocks.release_temp(v);
                    }
                    self.blocks.release_temp(callable);
                    return Err(r);
                }
            }
        }
        self.calling.push(Calling {
            array: a,
            key,
            callable,
            args,
        });
        Ok(())
    }

    /// Lets go of what a call an answer holds still holds: its callable and its arguments.
    fn release_calling(&mut self, c: Calling) {
        self.blocks.release_temp(c.callable);
        for v in c.args {
            self.blocks.release_temp(v);
        }
    }

    /// What a plugin's call waiting on its future holds until its answer: its arguments, and the
    /// object of a method another extension adds.
    #[cfg(feature = "count")]
    pub(super) fn waiting_held(&self) -> Vec<Value> {
        let Some(w) = &self.later else {
            return Vec::new();
        };
        w.args.iter().copied().chain(w.held).collect()
    }

    /// What the calls of answers still to be made hold: each callable and its arguments.
    #[cfg(feature = "count")]
    pub(super) fn calling_held(&self) -> Vec<Value> {
        let mut out = Vec::new();
        for c in self.calling.iter().chain(self.applying.iter().flatten()) {
            out.push(c.callable);
            out.extend(c.args.iter().copied());
        }
        out
    }

    /// The calls of callables the answer just pushed holds, made in the order it holds them.
    fn start_applied(&mut self, line: u32) -> Result<(), Refusal> {
        let mut list = std::mem::take(&mut self.calling);
        list.reverse();
        self.applying.push(list);
        self.next_applied(line)
    }

    /// The next call of a callable an answer holds: made as a call of a value is, what follows
    /// it left to be done once it has returned.
    pub(super) fn next_applied(&mut self, line: u32) -> Result<(), Refusal> {
        let Some(c) = self.applying.last_mut().and_then(Vec::pop) else {
            self.applying.pop();
            return Ok(());
        };
        let Calling {
            array,
            key,
            callable,
            args,
        } = c;
        self.stack.push(callable);
        if let Err(r) = self.find_value(crate::compile::Via::Value, line) {
            for v in args {
                self.blocks.release_temp(v);
            }
            self.give_up_applied();
            return Err(r);
        }
        let argc = args.len();
        self.stack.extend(args);
        let frames = self.frames.len();
        self.after_applied(array, key, line);
        let name = self.found_name();
        if self.call(name, argc, false, false, line)?.is_some() {
            return Err(Refusal::at(
                "a callable a plugin's answer calls that waits",
                line,
            ));
        }
        if self.frames.len() > frames {
            self.frame().inner = Inner::Keep;
        }
        Ok(())
    }

    /// A call of a callable an answer holds has returned, its value on top: it takes its place
    /// in the answer's array `a` at `key`, and the next is made.
    pub(super) fn applied_step(&mut self, a: ArrayRef, key: Key, line: u32) -> Result<(), Refusal> {
        let v = self.pop();
        self.blocks.set(a, key, v, line)?;
        self.next_applied(line)
    }

    /// Gives up the calls of the answer whose call a throw left.
    pub(super) fn give_up_applied(&mut self) {
        for c in self.applying.pop().unwrap_or_default() {
            self.release_calling(c);
        }
    }

    /// The `generate()` of the page's engine the base's call `waiting` draws from, called as a
    /// callable `[$engine, 'generate']` is; the draw goes on once it has returned.
    fn generate_for(&mut self, waiting: Generating) -> Result<(), Refusal> {
        let line = waiting.line;
        let engine = waiting.engine;
        self.generating.push(waiting);
        let home = self.blocks.current_block();
        let a = self.blocks.new_array(home);
        self.blocks.share(Value::Object(engine));
        let made = self
            .blocks
            .push(a, Value::Object(engine), line)
            .and_then(|_| {
                self.blocks
                    .push(a, Value::Str(Str::Page(b"generate")), line)
            });
        if let Err(r) = made {
            self.blocks.release_temp(Value::Array(a));
            self.give_up_generating();
            return Err(r);
        }
        self.stack.push(Value::Array(a));
        if let Err(r) = self.find_value(crate::compile::Via::Value, line) {
            self.give_up_generating();
            return Err(r);
        }
        let frames = self.frames.len();
        self.after_generated(line);
        let name = self.found_name();
        if self.call(name, 0, false, false, line)?.is_some() {
            return Err(Refusal::at(
                "a page's Random\\Engine whose generate() waits",
                line,
            ));
        }
        if self.frames.len() > frames {
            self.frame().inner = Inner::Keep;
        }
        Ok(())
    }

    /// The `generate()` a base's draw made has returned, its value on top: the draw goes on with
    /// that string where it stood, and waits on the next `generate()`, or, once it is done, the
    /// base's call runs again from its start and is given what it drew.
    pub(super) fn generated_step(&mut self, line: u32) -> Result<(), Refusal> {
        let v = self.pop();
        let mut waiting = self
            .generating
            .pop()
            .expect("a base's call waiting on generate()");
        let given = match v {
            Value::Str(s) => Some(self.blocks.bytes(s).to_vec()),
            _ => None,
        };
        self.blocks.release_temp(v);
        let Some(given) = given else {
            self.release_args(waiting.args);
            return Err(Refusal::at(
                "a page's Random\\Engine whose generate() gave no string",
                line,
            ));
        };
        waiting.pending.give(&given);
        let Some(done) = waiting.pending.step() else {
            return self.generate_for(waiting);
        };
        let Generating {
            target,
            this,
            args,
            strict,
            line: at,
            ..
        } = waiting;
        self.base_drawn = Some(done);
        let ran = self.plugin_run(target, this, args, strict, at);
        self.base_drawn = None;
        match ran? {
            None => Ok(()),
            Some(_) => Err(Refusal::at(
                "a base's call over a page's engine that waits",
                at,
            )),
        }
    }

    /// Gives up the base's call whose engine's `generate()` a throw left.
    pub(super) fn give_up_generating(&mut self) {
        if let Some(g) = self.generating.pop() {
            self.release_args(g.args);
        }
    }

    /// Whether the frame at place `i` is the `generate()` a base's draw made: PHP's trace shows
    /// it made by no line, inside the base's call.
    pub(super) fn generated_at(&self, i: usize) -> bool {
        self.generating.iter().any(|g| g.depth == i)
    }

    /// What the base's calls waiting on their engines' `generate()` hold: their arguments.
    #[cfg(feature = "count")]
    pub(super) fn generating_held(&self) -> Vec<Value> {
        self.generating
            .iter()
            .flat_map(|g| g.args.iter().copied())
            .collect()
    }

    /// Why `value`, an argument of a plugin's call, is no callable the running code may call, in
    /// PHP's words; none where it is one.
    fn callable_why(&mut self, value: &Data) -> Result<Option<String>, Refusal> {
        let home = self.blocks.current_block();
        let one = |m: &mut Self, d: &Data| -> Value {
            match d {
                Data::Bytes(b) => Value::Str(m.blocks.adopt(home, b.clone())),
                Data::Given(g) => {
                    m.blocks.share(Value::Object(g.obj));
                    Value::Object(g.obj)
                }
                _ => Value::Null,
            }
        };
        let pair: Option<Vec<&Data>> = match value {
            Data::List(items) if items.len() == 2 => Some(items.iter().collect()),
            Data::Map(m) if m.len() == 2 => {
                let at = |n: i64| {
                    m.iter()
                        .find(|(k, _)| *k == plugin::Key::Int(n))
                        .map(|(_, d)| d)
                };
                at(0).zip(at(1)).map(|(a, b)| vec![a, b])
            }
            _ => None,
        };
        let v = match value {
            Data::Bytes(_) | Data::Given(_) => one(self, value),
            _ if pair.is_some() => {
                let a = self.blocks.new_array(home);
                for item in pair.unwrap_or_default() {
                    let v = one(self, item);
                    self.blocks.push(a, v, 0)?;
                }
                Value::Array(a)
            }
            Data::List(_) | Data::Map(_) => {
                return Ok(Some("array callback must have exactly two members".into()));
            }
            _ => return Ok(Some("no array or string given".into())),
        };
        let why = self.callable_reason(v, 0);
        self.blocks.release_temp(v);
        why
    }

    /// A new object of a class not a plugin's, as a plugin's answer makes it: its properties
    /// given their values, and its constructor left to run once the answer is pushed.
    fn instance_value(&mut self, inst: plugin::Instance, line: u32) -> Result<Value, Refusal> {
        if let Some(o) = inst.onto {
            return self.onto_value(o, inst.props, line);
        }
        let home = self.blocks.current_block();
        let key = inst.class.to_ascii_lowercase();
        let host = self.plugins.expect("a host with plugins");
        let class = match self.declared_class(key.as_bytes()) {
            Some(c) if host.class_at(c).is_none() && !self.plugin_class(c) => c,
            _ => {
                return Err(Refusal::at(
                    format!(
                        "an object of the class {}, which is neither stdClass nor a class the \
                         request declares that is no plugin's",
                        inst.class
                    ),
                    line,
                ));
            }
        };
        if class.kin.is_abstract || class.kin.kind != crate::parse::ClassKind::Class {
            return Err(Refusal::at(
                format!(
                    "an object of {}, a class PHP cannot make an object of",
                    inst.class
                ),
                line,
            ));
        }
        let o = self.instantiate(class, line)?;
        let mut props = Vec::with_capacity(inst.props.len());
        let mut args = Vec::new();
        for (k, d) in inst.props {
            let name = match k {
                plugin::Key::Int(i) => i.to_string().into_bytes(),
                plugin::Key::Bytes(b) => b,
            };
            let s = self.blocks.adopt(home, name);
            match self.data_value(d, line) {
                Ok(v) => props.push((s, v)),
                Err(r) => {
                    for (_, v) in props {
                        self.blocks.release_temp(v);
                    }
                    self.blocks.release_temp(Value::Object(o));
                    return Err(r);
                }
            }
        }
        let constructs = inst.construct.is_some() && class.method(b"__construct").is_some();
        for d in inst.construct.unwrap_or_default() {
            match self.data_value(d, line) {
                Ok(v) => args.push(v),
                Err(r) => {
                    for v in args.into_iter().chain(props.into_iter().map(|(_, v)| v)) {
                        self.blocks.release_temp(v);
                    }
                    self.blocks.release_temp(Value::Object(o));
                    return Err(r);
                }
            }
        }
        if !constructs {
            for v in args {
                self.blocks.release_temp(v);
            }
            if let Err(r) = self.made_props(o, props, line) {
                self.blocks.release_temp(Value::Object(o));
                return Err(r);
            }
            return Ok(Value::Object(o));
        }
        let late = match inst.late {
            true => props,
            false => {
                if let Err(r) = self.made_props(o, props, line) {
                    for v in args {
                        self.blocks.release_temp(v);
                    }
                    self.blocks.release_temp(Value::Object(o));
                    return Err(r);
                }
                Vec::new()
            }
        };
        self.make_later(o, args, late);
        Ok(Value::Object(o))
    }
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Object `o`, one the call reaches, given back itself, its properties given the values
    /// `props` as code outside its class assigns them.
    fn onto_value(
        &mut self,
        o: ObjRef,
        props: Vec<(plugin::Key, Data)>,
        line: u32,
    ) -> Result<Value, Refusal> {
        let reached = self.answer_objects.contains(&o)
            || self.handed.contains(&o)
            || self.reachable.contains(&o);
        if !reached || !self.blocks.is_live(o) {
            return Err(Refusal::at(
                "an object given back by a plugin's call it was not passed to",
                line,
            ));
        }
        let class = self.blocks.class_of(o);
        if self.plugin_class(class) {
            return Err(Refusal::at(
                "properties given to an object of a plugin's class from outside it, which PHP deprecates making",
                line,
            ));
        }
        if class.method(b"__set").is_some() {
            return Err(Refusal::at(
                "properties given to an object whose class has __set, which PHP calls for one it has not",
                line,
            ));
        }
        let home = self.blocks.current_block();
        for (k, d) in props {
            let key = match k {
                plugin::Key::Int(i) => i.to_string().into_bytes(),
                plugin::Key::Bytes(b) => b,
            };
            let at = match class.declared(&key) {
                Some(i) => {
                    let info = &class.info[i];
                    if info.vis != crate::parse::Visibility::Public {
                        return Err(Refusal::at(
                            format!(
                                "a property ${} out of reach of the code that writes it, an Error PHP throws",
                                String::from_utf8_lossy(&key)
                            ),
                            line,
                        ));
                    }
                    if info.readonly || info.set_vis.is_some() {
                        return Err(Refusal::at(
                            format!(
                                "a property ${} the code that writes it may not set, an Error PHP throws",
                                String::from_utf8_lossy(&key)
                            ),
                            line,
                        ));
                    }
                    At::Declared(o, i as u32)
                }
                None if *class.key == *b"stdclass" => {
                    let s = self.blocks.adopt(home, key.clone());
                    At::Prop(o, s)
                }
                None => return Err(Refusal::at(DYNAMIC, line)),
            };
            let v = self.data_value(d, line)?;
            let v = match (&at, at_info(class, &at)) {
                (At::Declared(..), Some(t)) => match self.fit(t, v, home, false, line) {
                    Ok(v) => v,
                    Err(r) => {
                        self.blocks.release_temp(v);
                        return Err(match r.what == typed::NOT_ITS_TYPE {
                            true => Refusal::at(
                                format!(
                                    "a value of another type for its property ${}, a TypeError PHP throws",
                                    String::from_utf8_lossy(&key)
                                ),
                                line,
                            ),
                            false => r,
                        });
                    }
                },
                _ => v,
            };
            self.blocks.write(at, v, line)?;
        }
        let v = Value::Object(o);
        self.blocks.share(v);
        Ok(v)
    }

    /// Value `v`, an object a plugin's answer made, kept by `owner`'s object, whose class is
    /// handed the place it keeps it at.
    fn hold_on(&mut self, (owner, class): (ObjRef, u32), v: Value) {
        let k = self.keep_on(owner, Slot::Val(v));
        let host = self.plugins.expect("a host with plugins");
        if let Some(mut state) = self.blocks.take_state(owner) {
            host.holds(class, &mut *state, k);
            self.blocks.set_state(owner, state);
        }
    }
}

/// The object a plugin's call `target` runs on, with the class whose method it is, which keeps
/// what its answer makes for it to keep: a method's, or a method another extension adds.
fn holder_of(host: &Host, target: Target, this: Option<ObjRef>) -> Option<(ObjRef, u32)> {
    match target {
        Target::Method { class, .. } => this.map(|o| (o, class)),
        Target::Added { addition, .. } => this.map(|o| (o, host.added_class(addition))),
        _ => None,
    }
}

/// A refusal met in a plugin's call, named by the call and its extension (none for the base's,
/// whose calls are PHP's own), placed where the call was made.
fn placed(r: Refusal, ext: &str, shown: &str, (line, file): (u32, &'static [u8])) -> Refusal {
    let line = if r.line == 0 { line } else { r.line };
    let what = match ext.is_empty() {
        true => format!("{}, in {shown}()", r.what),
        false => format!("{}, in {shown}() of the extension {ext}", r.what),
    };
    Refusal {
        what,
        line,
        ..r.unthrown()
    }
    .in_file(file)
}

/// An object a plugin's answer made of a class not a plugin's, whose constructor is to run: the
/// object, which it holds until then, as an answer may let go of an object it made before its
/// constructor has run (a key given twice), the arguments its constructor is given, and the
/// properties given their values after it has run.
pub(super) struct Making {
    o: ObjRef,
    args: Vec<Value>,
    late: Vec<(Str, Value)>,
}

/// A call of a callable a plugin's answer holds, to be made once the answer is pushed: the
/// array of the answer and the key its value takes, the callable and its arguments, which it
/// holds until then.
pub(super) struct Calling {
    array: ArrayRef,
    key: Key,
    callable: Value,
    args: Vec<Value>,
}

/// A base's call waiting on the `generate()` of the page's engine it draws from: what it runs
/// again with once its draw is done, its arguments held until then, the engine, and the draw
/// under way.
pub(super) struct Generating {
    target: Target,
    this: Option<ObjRef>,
    args: Vec<Value>,
    strict: bool,
    line: u32,
    engine: ObjRef,
    pending: crate::random::Pending,
    /// The place of the frame of the `generate()` it waits on, once it is made.
    depth: usize,
}

/// What an object a plugin gives back of a class not a plugin's meets where its class would make
/// a property PHP deprecates making.
const DYNAMIC: &str = "a property made on an object a plugin gives back, which PHP deprecates";

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Lets go of what an object waiting on its constructor holds, and of the object.
    fn release_making(&mut self, m: Making) {
        for v in m.args {
            self.blocks.release_temp(v);
        }
        for (_, v) in m.late {
            self.blocks.release_temp(v);
        }
        self.blocks.release_temp(Value::Object(m.o));
    }

    /// What the objects of answers whose constructors are to run hold: each object, its
    /// constructor's arguments not yet passed, and its properties given their values after it.
    #[cfg(feature = "count")]
    pub(super) fn making_held(&self) -> Vec<Value> {
        let all = self
            .making
            .iter()
            .chain(self.constructing.iter().flatten())
            .chain(self.made_late.iter());
        let mut out = Vec::new();
        for m in all {
            out.push(Value::Object(m.o));
            out.extend(m.args.iter().copied());
            out.extend(m.late.iter().map(|(_, v)| *v));
        }
        out
    }

    /// An object of an answer's whose constructor is to run, held until it has.
    fn make_later(&mut self, o: ObjRef, args: Vec<Value>, late: Vec<(Str, Value)>) {
        self.blocks.share(Value::Object(o));
        self.making.push(Making { o, args, late });
    }

    /// Gives up the drive on top, and what a constructor of an object a plugin made it waited on
    /// was to do after it, or the error handler it waited on.
    pub(super) fn give_up_drive(&mut self) {
        let Some(d) = self.drives.pop() else {
            return;
        };
        if d.handled() {
            self.handler_threw();
        }
        if d.made() {
            if let Some(m) = self.made_late.pop() {
                self.release_making(m);
            }
            for m in self.constructing.pop().unwrap_or_default() {
                self.release_making(m);
            }
        }
        if d.applied() {
            self.give_up_applied();
        }
        if d.generated() {
            self.give_up_generating();
        }
        if d.backing() {
            self.give_up_back();
        }
        if d.excepted() {
            self.exception_handler_returned();
        }
        if let Some(o) = d.native() {
            self.give_up_native(o);
        }
    }

    /// The constructors of the objects a plugin's answer made, run in the order made, once the
    /// answer is pushed.
    fn start_making(&mut self, line: u32) -> Result<(), Refusal> {
        if !self.calling.is_empty() {
            if !self.making.is_empty() {
                for m in std::mem::take(&mut self.making) {
                    self.release_making(m);
                }
                for c in std::mem::take(&mut self.calling) {
                    self.release_calling(c);
                }
                return Err(Refusal::at(
                    "a plugin's answer holding both objects to construct and calls to make",
                    line,
                ));
            }
            return self.start_applied(line);
        }
        if self.making.is_empty() {
            return Ok(());
        }
        let mut list = std::mem::take(&mut self.making);
        list.reverse();
        self.constructing.push(list);
        self.next_making(line)
    }

    /// The next constructor of an object a plugin's answer made: called on its object with its
    /// arguments, what follows it left to be done once it has returned.
    fn next_making(&mut self, line: u32) -> Result<(), Refusal> {
        let Some(m) = self.constructing.last_mut().and_then(Vec::pop) else {
            self.constructing.pop();
            return Ok(());
        };
        let o = m.o;
        let class = self.blocks.class_of(o);
        let Some(entry) = class.method(b"__construct") else {
            self.release_making(m);
            return Err(Refusal::at("a constructor of a class that has none", line));
        };
        let (page, func) = self.func_at(class, entry.at);
        self.dup(Value::Object(o));
        let at = self.stack.len();
        let args = m.args;
        self.stack.extend(args);
        self.made_late.push(Making {
            o,
            args: Vec::new(),
            late: m.late,
        });
        self.after_made(line);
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
        frame.inner = Inner::Drop;
        frame.base -= 1;
        let base = self.stack.remove(at - 1);
        self.blocks.release_temp(base);
        Ok(())
    }

    /// A constructor of an object a plugin's answer made has returned: its late properties
    /// given their values, and the next constructor called.
    pub(super) fn made_step(&mut self, line: u32) -> Result<(), Refusal> {
        let m = self.made_late.pop().expect("an object made");
        let made = self.made_props(m.o, m.late, line);
        self.blocks.release_temp(Value::Object(m.o));
        made?;
        self.next_making(line)
    }

    /// Object `o`, of a class not a plugin's, given the values of the properties `props`, each
    /// one its class declares, of any visibility, or one made on a `stdClass`, as PHP's own code
    /// sets them.
    fn made_props(
        &mut self,
        o: ObjRef,
        props: Vec<(Str, Value)>,
        line: u32,
    ) -> Result<(), Refusal> {
        let class = self.blocks.class_of(o);
        let mut props = props.into_iter();
        while let Some((name, v)) = props.next() {
            let key = self.blocks.bytes(name).to_vec();
            let at = match class.declared(&key) {
                Some(i) => At::Declared(o, i as u32),
                None if *class.key == *b"stdclass" => At::Prop(o, name),
                None => {
                    self.blocks.release_temp(v);
                    for (_, v) in props {
                        self.blocks.release_temp(v);
                    }
                    return Err(Refusal::at(DYNAMIC, line));
                }
            };
            let v = match (&at, at_info(class, &at)) {
                (At::Declared(..), Some(t)) => {
                    match self.fit(t, v, self.blocks.current_block(), false, line) {
                        Ok(v) => v,
                        Err(r) => {
                            self.blocks.release_temp(v);
                            for (_, v) in props {
                                self.blocks.release_temp(v);
                            }
                            return Err(match r.what == typed::NOT_ITS_TYPE {
                                true => Refusal::at(
                                    format!(
                                        "a value of another type for its property ${}",
                                        String::from_utf8_lossy(&key)
                                    ),
                                    line,
                                ),
                                false => r,
                            });
                        }
                    }
                }
                _ => v,
            };
            self.blocks.write(at, v, line)?;
        }
        Ok(())
    }
}

/// The type of the declared property at `at`, where it has one.
fn at_info(class: &'static Class, at: &At) -> Option<&'static crate::compile::PropType> {
    match at {
        At::Declared(_, i) => class.info[*i as usize].ty.as_ref(),
        _ => None,
    }
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Whether `v` is an object of a plugin's class that iterates, a walk over which is the
    /// `InternalIterator` it gives.
    pub(super) fn plugin_iterates(&self, v: Value) -> bool {
        let (Some(host), Value::Object(o)) = (self.plugins, v) else {
            return false;
        };
        host.class_at(self.blocks.class_of(o))
            .is_some_and(|i| host.iterates(i))
    }
}

/// What a plugin meets reading, writing or letting go of a place its object does not keep.
const NOT_KEPT: &str = "a plugin's object reading a place it does not keep";

impl<S: Store + ?Sized> Machine<'_, S> {
    /// The object whose plugin method runs, which keeps what it is given: where `k` is given,
    /// the object it names must be that one, and the place it names one it has not let go since.
    fn kept_owner(&self, k: Option<plugin::Kept>) -> Result<ObjRef, Refusal> {
        let Some(o) = self.reaching_this else {
            return Err(Refusal::at(
                "a plugin's call keeping a value with no object of its own",
                0,
            ));
        };
        match k {
            Some(k) if k.object != o.index || k.generation != o.generation => Err(Refusal::at(
                "a plugin's object reaching what another object keeps",
                0,
            )),
            Some(k) if !self.blocks.kept_live(o, k.at, k.kept) => Err(Refusal::at(LET_GO, 0)),
            _ => Ok(o),
        }
    }

    /// What object `o` keeps of `s`, by its name.
    fn keep_on(&mut self, o: ObjRef, s: Slot) -> plugin::Kept {
        let (at, kept) = self.blocks.keep(o, s);
        plugin::Kept {
            object: o.index,
            generation: o.generation,
            at,
            kept,
        }
    }
}

/// What a plugin meets reaching what its object kept and has let go.
const LET_GO: &str = "a reference a plugin's object has let go";

/// Every object `values` hold, at any depth.
fn objects_in(b: &Blocks, values: &[Value], out: &mut Vec<ObjRef>) {
    for &v in values {
        match v {
            Value::Object(o) => out.push(o),
            Value::Array(a) => {
                let items: Vec<Value> = b.entries(a).into_iter().map(|(_, v)| v).collect();
                objects_in(b, &items, out);
            }
            _ => {}
        }
    }
}

impl<S: Store + ?Sized> plugin::Reach for Machine<'_, S> {
    fn callable(&mut self, value: &Data) -> Result<Option<String>, Refusal> {
        self.callable_why(value)
    }

    fn static_get(&mut self, class: &str, name: &str) -> Result<Data, Refusal> {
        let key = class.trim_start_matches('\\').to_ascii_lowercase();
        let Some(c) = self.declared_class(key.as_bytes()) else {
            return Err(Refusal::at(
                format!("a static property of {class}, a class not declared"),
                0,
            ));
        };
        let at = self.static_place(c, name.as_bytes(), false, 0)?;
        let v = at.and_then(|at| self.value_at(at)).unwrap_or(Value::Null);
        Ok(plugin::data_of(&self.blocks, v))
    }

    fn static_set(&mut self, class: &str, name: &str, value: Data) -> Result<(), Refusal> {
        let key = class.trim_start_matches('\\').to_ascii_lowercase();
        let Some(c) = self.declared_class(key.as_bytes()) else {
            return Err(Refusal::at(
                format!("a static property of {class}, a class not declared"),
                0,
            ));
        };
        let Some(at) = self.static_place(c, name.as_bytes(), false, 0)? else {
            return Err(Refusal::at(
                format!("the static property {class}::${name}, not reached"),
                0,
            ));
        };
        let v = self.data_value(value, 0)?;
        let v = match self.fit_at(at, v, 0) {
            Ok(v) => v,
            Err(r) => {
                self.blocks.release_temp(v);
                return Err(r);
            }
        };
        self.blocks.write(at, v, 0)
    }

    fn write_back(&mut self, n: usize, value: Data) -> Result<(), Refusal> {
        let Some(p) = self.reaching.and_then(|ps| ps.get(n)).filter(|p| p.by_ref) else {
            return Err(Refusal::at(
                "a plugin's write back to a parameter not taken by reference",
                0,
            ));
        };
        let scope = self.frames.last().expect("a method's frame").scope;
        let v = self.data_value(value, 0)?;
        self.blocks.write(At::Var(scope, p.name.as_bytes()), v, 0)
    }

    fn keep_ref(&mut self, n: usize) -> Result<plugin::Kept, Refusal> {
        let Some(p) = self.reaching.and_then(|ps| ps.get(n)).filter(|p| p.by_ref) else {
            return Err(Refusal::at(
                "a plugin's object keeping a parameter not taken by reference",
                0,
            ));
        };
        let o = self.kept_owner(None)?;
        let scope = self.frames.last().expect("a method's frame").scope;
        let c = self.blocks.cell_at(At::Var(scope, p.name.as_bytes()), 0)?;
        Ok(self.keep_on(o, Slot::Ref(c)))
    }

    fn kept_get(&mut self, k: plugin::Kept) -> Result<Data, Refusal> {
        let o = self.kept_owner(Some(k))?;
        let Some(s) = self.blocks.kept(o, k.at) else {
            return Err(Refusal::at(NOT_KEPT, 0));
        };
        let v = self.blocks.deref(s);
        let mut found = Vec::new();
        objects_in(&self.blocks, &[v], &mut found);
        self.reachable.extend(found);
        Ok(plugin::data_of(&self.blocks, v))
    }

    fn kept_set(&mut self, k: plugin::Kept, value: Data) -> Result<(), Refusal> {
        let o = self.kept_owner(Some(k))?;
        if self.blocks.kept(o, k.at).is_none() {
            return Err(Refusal::at(NOT_KEPT, 0));
        }
        let v = self.data_value(value, 0)?;
        self.blocks.write_kept(o, k.at, v, 0)
    }

    fn kept_drop(&mut self, k: plugin::Kept) -> Result<(), Refusal> {
        let o = self.kept_owner(Some(k))?;
        // PHP runs a destructor at the release that makes it due, before the call goes on; whp
        // runs one only once the call is done.
        if self
            .blocks
            .kept(o, k.at)
            .is_some_and(|s| self.blocks.would_destruct(s))
        {
            return Err(Refusal::at(
                "a plugin's call letting go of the last holder of an object whose destructor PHP runs at once, in the call",
                0,
            ));
        }
        match self.blocks.unkeep(o, k.at) {
            Some(s) => {
                self.blocks.release_slot_held(s);
                Ok(())
            }
            None => Err(Refusal::at(NOT_KEPT, 0)),
        }
    }

    fn iterator(&mut self, first: Option<Data>) -> Result<Data, Refusal> {
        let over = self.kept_owner(None)?;
        let host: &'static Host = self.plugins.expect("a host with plugins");
        let key = plugin::INTERNAL.to_ascii_lowercase();
        let Some(class) = host.class_named(key.as_bytes()).map(|c| host.compiled(c)) else {
            return Err(Refusal::at(
                "an InternalIterator from a host with no class that iterates",
                0,
            ));
        };
        // A walk's iterator is the object PHP makes for the walk, made before the value it stands
        // on. Asked for by the page, it is made after that value and holds the walk's object,
        // made before it, which goes after what it holds and before the iterator.
        let walking = std::mem::take(&mut self.walking);
        let valid = first.is_some();
        let (it, current, inner) = match walking {
            true => {
                let it = self.instantiate(class, 0)?;
                let current = match first.map(|d| self.data_value(d, 0)).transpose() {
                    Ok(v) => v.unwrap_or(Value::Null),
                    Err(r) => {
                        self.blocks.release_temp(Value::Object(it));
                        return Err(r);
                    }
                };
                self.walk_iterator = Some(it);
                (it, current, None)
            }
            false => {
                let d = self.blocks.current_block();
                let inner = self
                    .blocks
                    .new_object(&crate::compile::STD_CLASS, Vec::new(), d);
                let made = first.map(|d| self.data_value(d, 0)).transpose();
                let current = match made {
                    Ok(v) => v.unwrap_or(Value::Null),
                    Err(r) => {
                        self.blocks.release_temp(Value::Object(inner));
                        return Err(r);
                    }
                };
                let it = match self.instantiate(class, 0) {
                    Ok(it) => it,
                    Err(r) => {
                        self.blocks.release_temp(current);
                        self.blocks.release_temp(Value::Object(inner));
                        return Err(r);
                    }
                };
                (it, current, Some(inner))
            }
        };
        self.blocks.share(Value::Object(over));
        let held = self.keep_on(it, Slot::Val(Value::Object(over)));
        let at = self.keep_on(it, Slot::Val(current));
        if let Some(inner) = inner {
            self.blocks.keep(it, Slot::Val(Value::Object(inner)));
        }
        let state = plugin::Internal {
            key: 0,
            valid,
            moved: false,
            over: held,
            current: at,
        };
        self.blocks.set_state(it, Box::new(state));
        self.handed.push(it);
        Ok(plugin::data_of(&self.blocks, Value::Object(it)))
    }

    fn step_kept(&mut self, k: plugin::Kept) -> Result<Option<Data>, Stop> {
        let o = self.kept_owner(Some(k))?;
        let Some(Slot::Val(Value::Object(over))) = self.blocks.kept(o, k.at) else {
            return Err(Refusal::at(NOT_KEPT, 0).into());
        };
        let host: &'static Host = self.plugins.expect("a host with plugins");
        let class = self.blocks.class_of(over);
        let Some(ci) = self
            .line_of(class)
            .find_map(|c| host.class_at(c).filter(|&i| host.iterates(i)))
        else {
            return Err(Refusal::at(
                "an InternalIterator over an object of no class that iterates",
                0,
            )
            .into());
        };
        let Some(mut state) = self.blocks.take_state(over) else {
            let object = String::from_utf8_lossy(&class.name).into_owned();
            return Err(host.uninitialized(ci, &object));
        };
        let (before, params) = (self.reaching_this.replace(over), self.reaching.take());
        let mut out = Vec::new();
        let r = host.step(ci, &mut *state, &mut out, Some(self));
        self.reaching_this = before;
        self.reaching = params;
        self.blocks.set_state(over, state);
        if !out.is_empty() {
            return Err(Refusal::at("a plugin's step that writes to the page", 0).into());
        }
        r
    }

    fn class(&mut self, name: &str) -> Option<plugin::PageClass> {
        let key = name.trim_start_matches('\\').to_ascii_lowercase();
        let c = self.declared_class(key.as_bytes())?;
        let mut line = Vec::new();
        let mut at = Some(c);
        while let Some(k) = at {
            if line.len() > self.classes.len() {
                break;
            }
            line.push(String::from_utf8_lossy(&k.name).into_owned());
            at = k.parent.as_ref().and_then(|p| self.declared_class(&p.key));
        }
        let ctor = c.method(b"__construct");
        Some(plugin::PageClass {
            name: String::from_utf8_lossy(&c.name).into_owned(),
            constructor: ctor.is_some(),
            instantiable: !c.kin.is_abstract && c.kin.kind == crate::parse::ClassKind::Class,
            is_abstract: c.kin.is_abstract && c.kin.kind == crate::parse::ClassKind::Class,
            is_interface: c.kin.kind == crate::parse::ClassKind::Interface,
            line,
            public_constructor: ctor.is_some_and(|m| m.vis == crate::parse::Visibility::Public),
        })
    }

    fn base_property(&mut self, o: Option<ObjRef>, name: &str) -> Result<Data, Refusal> {
        let Some(o) = o.or(self.reaching_this) else {
            return Err(Refusal::at(
                "a property read by the base's call with no object",
                0,
            ));
        };
        let found =
            self.blocks.object_props(o).into_iter().find(
                |(k, _)| matches!(k, Key::Str(s) if self.blocks.bytes(*s) == name.as_bytes()),
            );
        let Some((_, s)) = found else {
            return Err(Refusal::at(
                format!("the property ${name}, which the object does not hold"),
                0,
            ));
        };
        let v = self.blocks.deref(s);
        let mut found = Vec::new();
        objects_in(&self.blocks, &[v], &mut found);
        self.reachable.extend(found);
        Ok(plugin::data_of(&self.blocks, v))
    }

    fn base_lend(&mut self, o: ObjRef) -> Option<Box<dyn std::any::Any + Send>> {
        self.blocks.take_state(o)
    }

    fn base_return(&mut self, o: ObjRef, state: Box<dyn std::any::Any + Send>) {
        self.blocks.set_state(o, state);
    }

    fn base_removed(&mut self, n: usize) -> bool {
        match self.base_args.get(n) {
            Some(&Value::Array(a)) => self.blocks.removed(a),
            _ => false,
        }
    }

    fn base_places(&mut self, n: usize) -> Option<Vec<bool>> {
        match self.base_args.get(n) {
            Some(&Value::Array(a)) => self.blocks.places(a),
            _ => None,
        }
    }

    fn base_drawn(&mut self) -> Option<Result<crate::random::Drawn, crate::random::Failure>> {
        self.base_drawn.take()
    }

    fn base_generate(&mut self, o: ObjRef, pending: crate::random::Pending) {
        self.base_generate = Some((o, pending));
    }

    fn running(&self) -> Option<ObjRef> {
        self.reaching_this
    }

    fn watched(&mut self, w: plugin::Watch) -> Option<Data> {
        let o = ObjRef {
            index: w.index,
            generation: w.generation,
        };
        if !self.blocks.is_live(o) {
            return None;
        }
        self.reachable.push(o);
        Some(plugin::data_of(&self.blocks, Value::Object(o)))
    }

    fn keep_given(&mut self, o: ObjRef) -> Result<plugin::Kept, Refusal> {
        let owner = self.kept_owner(None)?;
        if !self.blocks.is_live(o) {
            return Err(Refusal::at(
                "a plugin's object keeping an object that has gone",
                0,
            ));
        }
        let v = Value::Object(o);
        self.blocks.share(v);
        Ok(self.keep_on(owner, Slot::Val(v)))
    }
}
