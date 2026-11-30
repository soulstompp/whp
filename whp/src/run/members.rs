// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The members of classes in families, as the machine reaches them: the class `self`, `parent`
//! and `static` name, properties and methods found from the class whose code runs, static
//! properties, and class constants computed at their first use.

use super::*;
use crate::compile::{CExpr, ClassSpec, MethodEntry, MethodRef};
use crate::family::{self, Method, Prop};
use crate::parse::{ClassKind, Visibility};

/// How many constants may wait on one another's values at once for whp to compute them.
const CONST_CHAIN: usize = 64;

/// What PHP throws reaching a property, a static property or a constant, `what`, that the running
/// code may not reach, named `named` (`C::$p`, `C::X`).
fn hidden(what: &[u8], private: bool, named: &[u8], line: u32) -> Refusal {
    let mut m = b"Cannot access ".to_vec();
    m.extend_from_slice(vis_word(private));
    m.push(b' ');
    m.extend_from_slice(what);
    m.push(b' ');
    m.extend_from_slice(named);
    Refusal::throws(ERROR, m, line)
}

/// A member's visibility, as PHP's messages name it.
fn vis_word(private: bool) -> &'static [u8] {
    match private {
        true => b"private",
        false => b"protected",
    }
}

/// A member of class `class` by name, as PHP's messages write it: `sep` is `::` or `::$`.
pub(super) fn member(class: &[u8], sep: &[u8], name: &[u8]) -> Vec<u8> {
    let mut m = class.to_vec();
    m.extend_from_slice(sep);
    m.extend_from_slice(name);
    m
}

/// A member as a warning, a notice or a deprecation writes it, each name up to its first NUL
/// byte.
pub(super) fn shown_member(class: &[u8], sep: &[u8], name: &[u8]) -> Vec<u8> {
    member(c_text(class), sep, c_text(name))
}

/// A name as a warning, a notice or a deprecation writes it: up to its first NUL byte.
pub(super) fn c_text(b: &[u8]) -> &[u8] {
    b.split(|&c| c == 0).next().unwrap_or(b)
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// The class a lowercased name names, where the request declared it or it is `stdClass`.
    pub(super) fn declared_class(&self, key: &[u8]) -> Option<&'static Class> {
        match self.classes.get(key) {
            Some(&(c, _, _)) => Some(c),
            None if key == b"stdclass" => Some(&STD_CLASS),
            None => crate::throwables::class(key),
        }
    }

    /// The class whose method the running frame runs: none while a callable is found as the
    /// twin's code finds it.
    pub(super) fn scope_class(&self) -> Option<&'static Class> {
        if self.unscoped {
            return None;
        }
        self.frames.last().and_then(|f| f.class)
    }

    /// The class a spec names in frame `f`: by name, `self`, `parent`, `static`, or by `named`,
    /// a string or an object.
    pub(super) fn spec_class(
        &mut self,
        f: &Frame,
        spec: ClassSpec,
        named: Option<Value>,
        line: u32,
    ) -> Result<&'static Class, Refusal> {
        let outside = || Refusal::at("self, parent or static outside a class", line);
        match spec {
            ClassSpec::Named(n, spelled) => self.class(
                &f.page.names[n as usize],
                &f.page.names[spelled as usize],
                line,
            ),
            ClassSpec::Own => f.class.ok_or_else(outside),
            ClassSpec::Called => f.called.ok_or_else(outside),
            ClassSpec::Parent => {
                let c = f.class.ok_or_else(outside)?;
                let find = |k: &[u8]| self.declared_class(k);
                family::parent_of(&find, c).ok_or_else(|| Refusal::at(REJECTED, line))
            }
            ClassSpec::Dynamic => match named.expect("a class named by a value") {
                Value::Str(s) => {
                    let bytes = self.blocks.bytes(s);
                    let spelled = bytes.strip_prefix(b"\\").unwrap_or(bytes).to_vec();
                    self.class(&spelled.to_ascii_lowercase(), &spelled, line)
                }
                Value::Object(o) => Ok(self.blocks.class_of(o)),
                _ => Err(Refusal::throws(ERROR, NOT_A_CLASS_NAME, line)),
            },
        }
    }

    /// The method a class's table names, and the page that declares it.
    pub(super) fn func_at(
        &self,
        class: &'static Class,
        at: MethodRef,
    ) -> (&'static Page, &'static Function) {
        if let Some(found) = Self::prelude_func(at) {
            return found;
        }
        // One a class of a page compiled for the request's host inherits from a plugin's class.
        if at.class != crate::compile::OWN_CLASS
            && let Some(k) = at.class.checked_sub(crate::compile::HOST_CLASS)
            && let Some(page) = self.plugins.and_then(|h| h.page())
        {
            return (page, &page.classes[k as usize].methods[at.method as usize]);
        }
        let page = self.page_of(class);
        (
            page,
            &page.classes[at.class as usize].methods[at.method as usize],
        )
    }

    /// The slot of property `name` of object `o` as the running code reaches it: one its class
    /// declares, or one made on the object. Where `quiet`, one the code may not reach is none, as
    /// `isset` finds it; otherwise PHP throws for it. A static property's name reaches one made
    /// on the object, with PHP's notice unless `quiet`; on a class with `__get` or `__set` it is
    /// refused.
    pub(super) fn prop_place(
        &self,
        o: ObjRef,
        name: Str,
        quiet: bool,
        line: u32,
    ) -> Result<Option<At>, Refusal> {
        let class = self.blocks.class_of(o);
        // Its class answers for its members where PHP's engine asks it; nothing reaches a slot.
        if class.kin.answers {
            return Err(super::answers::through(&class.name, line));
        }
        let find = |k: &[u8]| self.declared_class(k);
        match family::find_prop(&find, self.scope_class(), class, self.blocks.bytes(name)) {
            Prop::Declared(i) => Ok(Some(At::Declared(o, i as u32))),
            Prop::Made => Ok(Some(At::Prop(o, name))),
            Prop::Hidden(_) if quiet => Ok(None),
            Prop::Hidden(private) => Err(hidden(
                b"property",
                private,
                &member(&class.name, b"::$", self.blocks.bytes(name)),
                line,
            )),
            Prop::Static
                if [&b"__get"[..], b"__set", b"__isset", b"__unset"]
                    .iter()
                    .any(|k| class.method(k).is_some()) =>
            {
                Err(Refusal::at(
                    "a static property reached as an object's on a class with __get, __set, __isset or __unset",
                    line,
                ))
            }
            Prop::Static => {
                let bytes = self.blocks.bytes(name);
                let (decl, i) = family::static_of(&find, class, bytes).expect("a static property");
                let vis = decl.statics[i].vis;
                let mut root = decl;
                while let Some(p) = family::parent_of(&find, root)
                    && let Some((up, j)) = family::static_of(&find, p, bytes)
                    && up.statics[j].vis != Visibility::Private
                {
                    root = up;
                }
                // The running code's class's own private one is reached on an object of it.
                let own = self.scope_class().is_some_and(|s| {
                    family::is_a(&find, class, &s.key)
                        && family::static_of(&find, s, bytes).is_some_and(|(d, j)| {
                            std::ptr::eq(d, s) && d.statics[j].vis == Visibility::Private
                        })
                });
                if !own && !family::reaches(&find, self.scope_class(), vis, &decl.key, &root.key) {
                    // A parent's private one is none of the object's: the name is any other's.
                    if vis == Visibility::Private && decl.key != class.key {
                        return Ok(Some(At::Prop(o, name)));
                    }
                    return match quiet {
                        true => Ok(None),
                        false => Err(hidden(
                            b"property",
                            vis == Visibility::Private,
                            &member(&class.name, b"::$", bytes),
                            line,
                        )),
                    };
                }
                if !quiet {
                    let mut m = b"Accessing static property ".to_vec();
                    m.extend_from_slice(&shown_member(
                        &class.name,
                        b"::$",
                        self.blocks.bytes(name),
                    ));
                    m.extend_from_slice(b" as non static");
                    self.blocks.note(errors::E_NOTICE, m, line);
                }
                Ok(Some(At::Prop(o, name)))
            }
        }
    }

    /// Whether the declared property at place `pos` of object `o`'s class is the one its name
    /// finds from the running code, as a walk over the object and `get_object_vars` see it.
    pub(super) fn reaches_prop(&self, o: ObjRef, pos: usize) -> bool {
        let class = self.blocks.class_of(o);
        let find = |k: &[u8]| self.declared_class(k);
        family::find_prop(&find, self.scope_class(), class, &class.props[pos])
            == Prop::Declared(pos)
    }

    /// Where the running code is, as PHP's messages name it: `global scope`, or `scope C`.
    pub(super) fn scope_words(&self) -> Vec<u8> {
        match self.scope_class() {
            Some(c) => member(b"scope ", b"", &c.name),
            None => b"global scope".to_vec(),
        }
    }

    /// What PHP throws calling method `m`, which the running code may not reach, by the name
    /// `spelled`.
    pub(super) fn hidden_method(&self, m: &MethodEntry, spelled: &[u8], line: u32) -> Refusal {
        self.hidden_call(m, Some(spelled), line)
    }

    /// What PHP throws for a call the running code may not reach: of method `m` by the name
    /// `spelled`, or by `new` of the constructor `m`, by its own name, where there is none.
    fn hidden_call(&self, m: &MethodEntry, spelled: Option<&[u8]>, line: u32) -> Refusal {
        let owner = self.declared_class(&m.owner).map_or(&m.owner, |c| &c.name);
        let private = m.vis == Visibility::Private;
        let mut s = b"Call to ".to_vec();
        s.extend_from_slice(vis_word(private));
        let name = match spelled {
            None => &m.name[..],
            Some(spelled) => {
                s.extend_from_slice(b" method");
                spelled
            }
        };
        s.push(b' ');
        s.extend_from_slice(&member(owner, b"::", name));
        s.extend_from_slice(b"() from ");
        s.extend_from_slice(&self.scope_words());
        Refusal::throws(ERROR, s, line)
    }

    /// Method `m` by its declaring class's name and its own, as PHP's messages write it: `C::m`.
    fn declared_name(&self, m: &MethodEntry) -> Vec<u8> {
        let owner = self.declared_class(&m.owner).map_or(&m.owner, |c| &c.name);
        member(owner, b"::", &m.name)
    }

    /// What PHP throws calling a method `class` does not have, by the name `spelled`.
    pub(super) fn undefined_method(&self, class: &Class, spelled: &[u8], line: u32) -> Refusal {
        let mut s = b"Call to undefined method ".to_vec();
        s.extend_from_slice(&member(&class.name, b"::", spelled));
        s.extend_from_slice(b"()");
        Refusal::throws(ERROR, s, line)
    }

    /// The method lowercased `key` names on an object of `class`, called through `->` by the
    /// name `spelled`.
    pub(super) fn instance_method(
        &self,
        class: &'static Class,
        key: &[u8],
        spelled: Str,
        line: u32,
    ) -> Result<Callee, Refusal> {
        let find = |k: &[u8]| self.declared_class(k);
        match family::find_method(&find, self.scope_class(), class, key) {
            Method::Found(m) => {
                let (page, f) = self.func_at(class, m.at);
                Ok(Callee::Method(page, f))
            }
            Method::Hidden(m) => Err(self.hidden_method(m, self.blocks.bytes(spelled), line)),
            Method::Missing => Err(self.undefined_method(class, self.blocks.bytes(spelled), line)),
        }
    }

    /// The constructor `new` of `class` calls from the running code, or none.
    pub(super) fn constructor(&self, class: &'static Class, line: u32) -> Result<Callee, Refusal> {
        if class.ctor.is_none() {
            return Ok(Callee::NoCtor);
        }
        let find = |k: &[u8]| self.declared_class(k);
        match family::find_method(&find, self.scope_class(), class, b"__construct") {
            Method::Hidden(m) => Err(self.hidden_call(m, None, line)),
            _ => self.instance_method(class, b"__construct", Str::Page(b"__construct"), line),
        }
    }

    /// The method lowercased `key` names on `class`, called through `::` in frame `f` as `spec`
    /// names the class. A static one is called with no object, `self` and `parent` passing on
    /// the class called; any other with the frame's `$this` where it is an object of `class`,
    /// and PHP throws where it is not.
    pub(super) fn static_method(
        &self,
        f: &Frame,
        spec: ClassSpec,
        class: &'static Class,
        key: &[u8],
        spelled: &[u8],
        line: u32,
    ) -> Result<Callee, Refusal> {
        if class.kin.kind == ClassKind::Trait {
            return Err(Refusal::at(self.trait_call_refused(f, spec, class), line));
        }
        if let Some(call) = super::enums::EnumCall::of(class, key) {
            return Ok(Callee::Enum(call, class));
        }
        let find = |k: &[u8]| self.declared_class(k);
        let m = match family::find_static_method(&find, f.class, class, key) {
            Method::Found(m) if m.is_abstract => {
                let mut s = b"Cannot call abstract method ".to_vec();
                s.extend_from_slice(&self.declared_name(m));
                s.extend_from_slice(b"()");
                return Err(Refusal::throws(ERROR, s, line));
            }
            Method::Found(m) => m,
            Method::Hidden(m) if *m.key == *b"__construct" => {
                let this = match self.blocks.var(f.scope, b"this") {
                    Some(Value::Object(o)) if f.class.is_some() => Some(o),
                    _ => None,
                };
                // A constructor called by `::` out of reach: a private one with an object
                // running, which PHP refuses as private; with none, or a protected one, it is
                // called statically unless the object running is of its class.
                return Err(match this {
                    Some(_) if m.vis == Visibility::Private => {
                        let mut s = b"Cannot call private ".to_vec();
                        s.extend_from_slice(&self.declared_name(m));
                        s.extend_from_slice(b"()");
                        Refusal::throws(ERROR, s, line)
                    }
                    Some(o) if family::is_a(&find, self.blocks.class_of(o), &class.key) => {
                        self.hidden_method(m, spelled, line)
                    }
                    _ => {
                        let mut s = b"Non-static method ".to_vec();
                        s.extend_from_slice(&self.declared_name(m));
                        s.extend_from_slice(b"() cannot be called statically");
                        Refusal::throws(ERROR, s, line)
                    }
                });
            }
            Method::Hidden(m) => return Err(self.hidden_method(m, spelled, line)),
            Method::Missing => return Err(self.undefined_method(class, spelled, line)),
        };
        let (page, func) = self.func_at(class, m.at);
        if m.is_static {
            let called = match (spec, f.called) {
                (ClassSpec::Own | ClassSpec::Parent, Some(c)) => c,
                _ => class,
            };
            return Ok(Callee::Static {
                page,
                func,
                this: None,
                called,
            });
        }
        let this = match self.blocks.var(f.scope, b"this") {
            Some(Value::Object(o)) if f.class.is_some() => Some(o),
            _ => None,
        };
        match this {
            Some(o) if family::is_a(&find, self.blocks.class_of(o), &class.key) => {
                Ok(Callee::Static {
                    page,
                    func,
                    this: Some(o),
                    called: self.blocks.class_of(o),
                })
            }
            _ => {
                let mut s = b"Non-static method ".to_vec();
                s.extend_from_slice(&self.declared_name(m));
                s.extend_from_slice(b"() cannot be called statically");
                Err(Refusal::throws(ERROR, s, line))
            }
        }
    }

    /// The slot of static property `name` of `class`, or of the class of its line that declares
    /// it, as the code of `scope` reaches it; its class's static properties made at their first
    /// use. Where `quiet`, one not declared or out of reach is none.
    pub(super) fn static_place(
        &mut self,
        class: &'static Class,
        name: &[u8],
        quiet: bool,
        line: u32,
    ) -> Result<Option<At>, Refusal> {
        if class.kin.kind == ClassKind::Trait {
            return Err(Refusal::at(
                "a static property reached on its trait, a deprecation PHP prints",
                line,
            ));
        }
        let scope = self.scope_class();
        let find = |k: &[u8]| self.declared_class(k);
        let Some((decl, i)) = family::static_of(&find, class, name) else {
            return match quiet {
                true => Ok(None),
                false => {
                    let mut s = b"Access to undeclared static property ".to_vec();
                    s.extend_from_slice(&member(&class.name, b"::$", name));
                    Err(Refusal::throws(ERROR, s, line))
                }
            };
        };
        let s = &decl.statics[i];
        let mut root = decl;
        while let Some(p) = family::parent_of(&find, root)
            && let Some((up, j)) = family::static_of(&find, p, name)
            && up.statics[j].vis != Visibility::Private
        {
            root = up;
        }
        if !family::reaches(&find, scope, s.vis, &decl.key, &root.key) {
            return match quiet {
                true => Ok(None),
                false => Err(hidden(
                    b"property",
                    s.vis == Visibility::Private,
                    &member(&class.name, b"::$", name),
                    line,
                )),
            };
        }
        let arr = self.statics_of(decl, line)?;
        Ok(Some(At::Elem(arr, Key::Str(Str::Page(&s.name)))))
    }

    /// What PHP computes as the first object of `class` is made: each class of its line from the
    /// topmost down, the one above it done first, its own constants, then those of the
    /// interfaces it implements, then its static properties. An enum's cases, and a plugin's
    /// constant marked deprecated, are left to their first use.
    pub(super) fn class_ready(&mut self, class: &'static Class, line: u32) -> Result<(), Refusal> {
        let find = |k: &[u8]| self.declared_class(k);
        let mut line_of = Vec::new();
        let mut at = Some(class);
        while let Some(k) = at {
            let interfaces: Vec<&'static Class> = k
                .kin
                .interfaces
                .iter()
                .filter_map(|(key, _)| find(key))
                .collect();
            line_of.push((k, interfaces));
            at = family::parent_of(&find, k);
        }
        for (k, interfaces) in line_of.into_iter().rev() {
            for i in std::iter::once(k).chain(interfaces) {
                for c in &i.consts {
                    if matches!(c.value, CExpr::Case(_)) || c.deprecated.is_some() {
                        continue;
                    }
                    let v = self.class_const(i, &c.name, Some(i), line)?;
                    self.blocks.release_temp(v);
                }
            }
            if !k.statics.is_empty() {
                self.statics_of(k, line)?;
            }
        }
        Ok(())
    }

    /// The array of `class`'s own static properties, made at its first use, each at its default,
    /// in the request's block; the machine holds it for the request.
    fn statics_of(&mut self, class: &'static Class, line: u32) -> Result<ArrayRef, Refusal> {
        let id = std::ptr::from_ref(class) as usize;
        if let Some(&a) = self.static_props.get(&id) {
            return Ok(a);
        }
        let mut values = Vec::with_capacity(class.statics.len());
        for s in &class.statics {
            // A typed one declared without a default is not set until written.
            let Some(default) = &s.default else {
                values.push(None);
                continue;
            };
            let v = self.eval(default, class, line).and_then(|v| match &s.ty {
                Some(t) => self.fit(t, v, Home::REQUEST, true, line),
                None => Ok(v),
            });
            let v = match v {
                Ok(v) => v,
                Err(e) => {
                    for v in values.into_iter().flatten() {
                        self.blocks.release(v);
                    }
                    return Err(e);
                }
            };
            values.push(Some(self.blocks.settle(v, Home::REQUEST)));
        }
        let a = self.blocks.new_array(Home::REQUEST);
        for (s, v) in class.statics.iter().zip(values) {
            if let Some(v) = v {
                self.blocks.set(a, Key::Str(Str::Page(&s.name)), v, line)?;
            }
        }
        self.static_props.insert(id, a);
        if class.statics.iter().any(|s| s.ty.is_some()) {
            self.static_owner.insert(a, class);
        }
        Ok(a)
    }

    /// Class constant `name` of `class`, or of the class of its line that declares it, read from
    /// the code of `scope`: computed at its first use and kept for the request. One holder of it
    /// is given.
    pub(super) fn class_const(
        &mut self,
        class: &'static Class,
        name: &[u8],
        scope: Option<&'static Class>,
        line: u32,
    ) -> Result<Value, Refusal> {
        if class.kin.kind == ClassKind::Trait {
            let mut s = b"Cannot access trait constant ".to_vec();
            s.extend_from_slice(&member(&class.name, b"::", name));
            s.extend_from_slice(b" directly");
            return Err(Refusal::throws(ERROR, s, line));
        }
        let find = |k: &[u8]| self.declared_class(k);
        let Some((decl, i)) = family::const_of(&find, class, name) else {
            let mut s = b"Undefined constant ".to_vec();
            s.extend_from_slice(&member(&class.name, b"::", name));
            return Err(Refusal::throws(ERROR, s, line));
        };
        let k = &decl.consts[i];
        if !family::reaches(&find, scope, k.vis, &decl.key, &decl.key) {
            return Err(hidden(
                b"constant",
                k.vis == Visibility::Private,
                &member(&class.name, b"::", name),
                line,
            ));
        }
        if let Some(said) = &k.deprecated {
            return Err(Refusal::at(crate::plugin::deprecation(said), line));
        }
        let id = (std::ptr::from_ref(decl) as usize, i as u32);
        if let Some(&v) = self.consts.get(&id) {
            self.blocks.share(v);
            return Ok(v);
        }
        if let CExpr::Case(c) = k.value {
            return self.enum_case(decl, c, line);
        }
        if self.const_busy.contains(&id) {
            return Err(Refusal::at(
                "a class constant whose value needs itself, an error PHP throws",
                line,
            ));
        }
        if self.const_busy.len() >= CONST_CHAIN {
            return Err(Refusal::at(
                "class constants that need one another more deeply than whp computes",
                line,
            ));
        }
        self.const_busy.push(id);
        let v = self.eval(&k.value, decl, k.line);
        self.const_busy.pop();
        let v = match (v, &k.ty) {
            (Ok(v), Some(t)) => {
                let named = member(&decl.name, b"::", &k.name);
                let fitted = self.fit_const(&named, t, v, line);
                if fitted.is_err() {
                    self.blocks.release_temp(v);
                }
                fitted
            }
            (v, _) => v,
        };
        let v = self.blocks.settle(v?, Home::REQUEST);
        self.consts.insert(id, v);
        self.blocks.share(v);
        Ok(v)
    }

    /// A constant expression of class `home`, computed in the running block. What PHP throws in
    /// one it reports at the expression's own line, which whp does not keep, so it is refused.
    pub(super) fn eval(
        &mut self,
        x: &'static CExpr,
        home: &'static Class,
        line: u32,
    ) -> Result<Value, Refusal> {
        self.eval_in(x, home, line).map_err(Refusal::unthrown)
    }

    /// [`Machine::eval`]'s steps. It nests no deeper than the compiler lets it.
    fn eval_in(
        &mut self,
        x: &'static CExpr,
        home: &'static Class,
        line: u32,
    ) -> Result<Value, Refusal> {
        Ok(match x {
            CExpr::Lit(l) => lit(l),
            CExpr::Array(items) => {
                let d = self.blocks.current_block();
                let a = self.blocks.new_array(d);
                for (k, v) in items {
                    let key = match k {
                        Some(k) => {
                            let kv = self.eval(k, home, line)?;
                            let key = to_key(&self.blocks, kv, line);
                            self.blocks.release_temp(kv);
                            Some(key?)
                        }
                        None => None,
                    };
                    let v = self.eval(v, home, line)?;
                    match key {
                        Some(key) => self.blocks.set(a, key, v, line)?,
                        None => {
                            self.blocks.push(a, v, line)?;
                        }
                    }
                }
                let held = match items.is_empty() {
                    true => Held::Empty,
                    false => {
                        let id = (std::ptr::from_ref(x) as usize, u32::MAX, 0);
                        if self.any_cached() {
                            self.blocks.opcache_literal(id);
                        }
                        Held::Literal(id)
                    }
                };
                self.blocks.mark_array(a, held);
                Value::Array(a)
            }
            CExpr::Unary(op, a) => {
                let a = self.eval(a, home, line)?;
                let r = self.unary(*op, a, line);
                self.blocks.release_temp(a);
                r?
            }
            CExpr::Bin(op @ (BinOp::And | BinOp::Or), a, b) => {
                let a = self.eval(a, home, line)?;
                let t = truthy(&self.blocks, a, line);
                self.blocks.release_temp(a);
                let t = t?;
                if t == (*op == BinOp::Or) {
                    return Ok(Value::Bool(t));
                }
                let b = self.eval(b, home, line)?;
                let t = truthy(&self.blocks, b, line);
                self.blocks.release_temp(b);
                Value::Bool(t?)
            }
            CExpr::Bin(op, a, b) => {
                let a = self.eval(a, home, line)?;
                let b = match self.eval(b, home, line) {
                    Ok(b) => b,
                    Err(e) => {
                        self.blocks.release_temp(a);
                        return Err(e);
                    }
                };
                let r = self.binary(*op, a, b, line);
                self.blocks.release_temp(a);
                self.blocks.release_temp(b);
                r?
            }
            CExpr::Ternary(c, then, otherwise) => {
                let c = self.eval(c, home, line)?;
                let t = truthy(&self.blocks, c, line);
                match (t?, then) {
                    (true, Some(then)) => {
                        self.blocks.release_temp(c);
                        self.eval(then, home, line)?
                    }
                    (true, None) => c,
                    (false, _) => {
                        self.blocks.release_temp(c);
                        self.eval(otherwise, home, line)?
                    }
                }
            }
            CExpr::Coalesce(a, b) => {
                let a = self.eval(a, home, line)?;
                if !matches!(a, Value::Null) {
                    return Ok(a);
                }
                self.eval(b, home, line)?
            }
            CExpr::Dim(a, k) => {
                let a = self.eval(a, home, line)?;
                let k = match self.eval(k, home, line) {
                    Ok(k) => k,
                    Err(e) => {
                        self.blocks.release_temp(a);
                        return Err(e);
                    }
                };
                // Where a constant expression's warning falls whp has not read.
                let missing = match a {
                    Value::Array(arr) => crate::value::to_key(&self.blocks, k, line)
                        .is_ok_and(|key| self.blocks.get(arr, key).is_none()),
                    _ => false,
                };
                let v = match missing {
                    true => Err(Refusal::at(
                        "reading an array key that is not set in a constant expression",
                        line,
                    )),
                    false => self.element(a, k, Read::Loud, line),
                };
                if let Ok(v) = v {
                    self.blocks.share(v);
                }
                self.blocks.release_temp(a);
                self.blocks.release_temp(k);
                v?
            }
            CExpr::Const {
                class,
                parent,
                name,
                line,
            } => {
                let mut c = self.class(class, class, *line)?;
                if *parent {
                    let find = |k: &[u8]| self.declared_class(k);
                    c = family::parent_of(&find, c).ok_or_else(|| Refusal::at(REJECTED, *line))?;
                }
                self.class_const(c, name, Some(home), *line)?
            }
            CExpr::Case(i) => self.enum_case(home, *i, line)?,
            CExpr::Global(c, line) => {
                self.read_constant(None, &c.key, c.global.as_deref(), &c.spelled, *line)?
            }
            CExpr::Prop {
                base,
                name,
                nullsafe,
                line,
            } => {
                let b = self.eval(base, home, *line)?;
                if *nullsafe && matches!(b, Value::Null) {
                    return Ok(Value::Null);
                }
                let v = self.property(b, Value::Str(Str::Page(name)), Read::Loud, *line);
                if let Ok(v) = v {
                    self.blocks.share(v);
                }
                self.blocks.release_temp(b);
                v?
            }
        })
    }

    /// `constant($name)`, or `defined($name)` where `defined`: of a class's constant named
    /// `C::NAME`, or of any other by its full name.
    pub(super) fn constant_named(
        &mut self,
        args: &[Value],
        defined: bool,
        line: u32,
    ) -> Result<Value, Refusal> {
        let what = if defined { "defined" } else { "constant" };
        let [Value::Str(s)] = args[..] else {
            return Err(Refusal::at(
                format!("{what}() given other than one string"),
                line,
            ));
        };
        let bytes = self.blocks.bytes(s).to_vec();
        let Some(at) = bytes.windows(2).position(|w| w == b"::") else {
            return self.constant_by_name(&bytes, defined, line);
        };
        let (class, name) = (&bytes[..at], &bytes[at + 2..]);
        let key = class
            .strip_prefix(b"\\")
            .unwrap_or(class)
            .to_ascii_lowercase();
        let scope = self.scope_class();
        // `self::`, `static::` and `parent::` name the running code's classes.
        let word = class.to_ascii_lowercase();
        if matches!(&word[..], b"self" | b"static" | b"parent") {
            let f = *self.frames.last().expect("a frame");
            let find = |k: &[u8]| self.declared_class(k);
            let c = match &word[..] {
                b"self" => f.class,
                b"static" => f.called,
                _ => f.class.and_then(|c| family::parent_of(&find, c)),
            };
            let Some(c) = c else {
                let word = String::from_utf8_lossy(&word);
                let m = match f.class {
                    None => format!("Cannot access \"{word}\" when no class scope is active"),
                    Some(_) => {
                        format!("Cannot access \"{word}\" when current class scope has no parent")
                    }
                };
                return Err(Refusal::throws(ERROR, m, line));
            };
            let found = family::const_of(&find, c, name).is_some_and(|(decl, i)| {
                let k = &decl.consts[i];
                family::reaches(&find, scope, k.vis, &decl.key, &decl.key)
            });
            return match (defined, found) {
                (true, _) => Ok(Value::Bool(found)),
                (false, true) => self.class_const(c, name, scope, line),
                (false, false) => Err(Refusal::at(
                    "constant() of self::, static:: or parent:: naming a constant the class does not give",
                    line,
                )),
            };
        }
        if defined {
            let find = |k: &[u8]| self.declared_class(k);
            let Some(c) = find(&key) else {
                return Ok(Value::Bool(false));
            };
            let found = family::const_of(&find, c, name).is_some_and(|(decl, i)| {
                let k = &decl.consts[i];
                family::reaches(&find, scope, k.vis, &decl.key, &decl.key)
            });
            return Ok(Value::Bool(found));
        }
        let c = self.class(&key, class.strip_prefix(b"\\").unwrap_or(class), line)?;
        self.class_const(c, name, scope, line)
    }
}
