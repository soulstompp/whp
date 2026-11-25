// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! The members of classes in families, as the machine reaches them: the class `self`, `parent`
//! and `static` name, properties and methods found from the class whose code runs, static
//! properties, and class constants computed at their first use.

use super::*;
use crate::compile::{CExpr, ClassSpec, MethodRef};
use crate::family::{self, Method, Prop};
use crate::parse::{ClassKind, Visibility};

/// How many constants may wait on one another's values at once for whp to compute them.
const CONST_CHAIN: usize = 64;

/// What reaching a member the running code may not reach meets.
fn hidden(what: &str, private: bool) -> String {
    format!(
        "{what} {} from outside its reach, an error PHP throws",
        match private {
            true => "private",
            false => "protected",
        }
    )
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

    /// The class whose method the running frame runs.
    pub(super) fn scope_class(&self) -> Option<&'static Class> {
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
            ClassSpec::Named(n) => self.class(&f.page.names[n as usize], line),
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
                    let key = bytes
                        .strip_prefix(b"\\")
                        .unwrap_or(bytes)
                        .to_ascii_lowercase();
                    self.class(&key, line)
                }
                Value::Object(o) => Ok(self.blocks.class_of(o)),
                _ => Err(Refusal::at(NOT_A_CLASS_NAME, line)),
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
        let page = self.page_of(class);
        (
            page,
            &page.classes[at.class as usize].methods[at.method as usize],
        )
    }

    /// The slot of property `name` of object `o` as the running code reaches it: one its class
    /// declares, or one made on the object. Where `quiet`, one the code may not reach is none, as
    /// `isset` finds it; otherwise PHP throws for it.
    pub(super) fn prop_place(
        &self,
        o: ObjRef,
        name: Str,
        quiet: bool,
        line: u32,
    ) -> Result<Option<At>, Refusal> {
        let class = self.blocks.class_of(o);
        let find = |k: &[u8]| self.declared_class(k);
        match family::find_prop(&find, self.scope_class(), class, self.blocks.bytes(name)) {
            Prop::Declared(i) => Ok(Some(At::Declared(o, i as u32))),
            Prop::Made => Ok(Some(At::Prop(o, name))),
            Prop::Hidden(_) | Prop::Static if quiet => Ok(None),
            Prop::Hidden(private) => Err(Refusal::at(hidden("a property", private), line)),
            Prop::Static => Err(Refusal::at(
                "a static property reached as an object's, a notice PHP prints",
                line,
            )),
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

    /// The method lowercased `key` names on an object of `class`, called through `->`.
    pub(super) fn instance_method(
        &self,
        class: &'static Class,
        key: &[u8],
        line: u32,
    ) -> Result<Callee, Refusal> {
        let find = |k: &[u8]| self.declared_class(k);
        match family::find_method(&find, self.scope_class(), class, key) {
            Method::Found(m) => {
                let (page, f) = self.func_at(class, m.at);
                Ok(Callee::Method(page, f))
            }
            Method::Hidden(private) => Err(Refusal::at(hidden("a method", private), line)),
            Method::Missing => Err(Refusal::at(
                "a call to a method its class does not have, an error PHP throws",
                line,
            )),
        }
    }

    /// The constructor `new` of `class` calls from the running code, or none.
    pub(super) fn constructor(
        &self,
        class: &'static Class,
        line: u32,
    ) -> Result<Callee, Refusal> {
        if class.ctor.is_none() {
            return Ok(Callee::NoCtor);
        }
        self.instance_method(class, b"__construct", line)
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
        line: u32,
    ) -> Result<Callee, Refusal> {
        if class.kin.kind == ClassKind::Trait {
            return Err(Refusal::at(
                "a static method called on its trait, a deprecation PHP prints",
                line,
            ));
        }
        if let Some(call) = super::enums::EnumCall::of(class, key) {
            return Ok(Callee::Enum(call, class));
        }
        let find = |k: &[u8]| self.declared_class(k);
        let m = match family::find_method(&find, f.class, class, key) {
            Method::Found(m) if m.is_abstract => {
                return Err(Refusal::at(
                    "an abstract method called, an error PHP throws",
                    line,
                ));
            }
            Method::Found(m) => m,
            Method::Hidden(private) => {
                return Err(Refusal::at(hidden("a method", private), line));
            }
            Method::Missing => {
                return Err(Refusal::at(
                    "a call to a static method its class does not have, an error PHP throws",
                    line,
                ));
            }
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
            _ => Err(Refusal::at(
                "a method that is not static called statically, an error PHP throws",
                line,
            )),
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
                false => Err(Refusal::at(
                    "a static property its class does not declare, an error PHP throws",
                    line,
                )),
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
                false => Err(Refusal::at(
                    hidden("a static property", s.vis == Visibility::Private),
                    line,
                )),
            };
        }
        let arr = self.statics_of(decl, line)?;
        Ok(Some(At::Elem(arr, Key::Str(Str::Page(&s.name)))))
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
                Some(t) => self.fit(t, v, 0, line),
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
            values.push(Some(self.blocks.settle(v, 0)));
        }
        let a = self.blocks.new_array(0);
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
            return Err(Refusal::at(
                "a trait's constant read on the trait, an error PHP throws",
                line,
            ));
        }
        let find = |k: &[u8]| self.declared_class(k);
        let Some((decl, i)) = family::const_of(&find, class, name) else {
            return Err(Refusal::at(
                "a class constant that is not declared, an error PHP throws",
                line,
            ));
        };
        let k = &decl.consts[i];
        if !family::reaches(&find, scope, k.vis, &decl.key, &decl.key) {
            return Err(Refusal::at(
                hidden("a class constant", k.vis == Visibility::Private),
                line,
            ));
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
            (Ok(v), Some(t)) => self.fit_const(t, v, line),
            (v, _) => v,
        };
        let v = self.blocks.settle(v?, 0);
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
                let d = self.blocks.depth();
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
                    false => Held::Literal((std::ptr::from_ref(x) as usize, u32::MAX, 0)),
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
                let v = self.element(a, k, Read::Loud, line);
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
                let mut c = self.class(class, *line)?;
                if *parent {
                    let find = |k: &[u8]| self.declared_class(k);
                    c = family::parent_of(&find, c).ok_or_else(|| Refusal::at(REJECTED, *line))?;
                }
                self.class_const(c, name, Some(home), *line)?
            }
            CExpr::Case(i) => self.enum_case(home, *i, line)?,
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

    /// `constant($name)`, or `defined($name)` where `defined`, for a class's constant named
    /// `C::NAME`. Any other constant's name is refused, as whp keeps no table of them.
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
            return Err(Refusal::at(
                format!("{what}() of a constant that is not a class's"),
                line,
            ));
        };
        let (class, name) = (&bytes[..at], &bytes[at + 2..]);
        let key = class
            .strip_prefix(b"\\")
            .unwrap_or(class)
            .to_ascii_lowercase();
        let scope = self.scope_class();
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
        let c = self.class(&key, line)?;
        self.class_const(c, name, scope, line)
    }
}
