// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A page's names made full before it is compiled: each class it names, and each function or
//! constant a `use` reaches, read in the namespace and under the imports in force where the name
//! stands. A `use` applies from where it stands to the end of its namespace's block, in its own
//! file. The imports live only here: the page keeps the full names they gave.

use std::collections::HashMap;

use crate::parse::{Expr, Form, Import, Member, Stmt, StmtKind, TraitRule, UseKind};

/// Two imports of one name, or a declaration then an import of its name.
pub const USE_TAKEN: &str = "a use of a name already in use";
/// A class or a function declared under a name a `use` already imports, or a constant.
pub const USE_DECLARED: &str = "a declaration of a name a use already imports";
/// A class imported under one of the names PHP keeps from classes.
pub const USE_SPECIAL: &str = "a use naming a class by a name PHP reserves";
/// A `use` of a name with no namespace, in the global namespace, which PHP warns has no effect.
pub const USE_NONCOMPOUND: &str = "a use with a non-compound name in the global namespace";

/// The names a page writes where only one of PHP's own types can stand, not a class.
const TYPES: &[&[u8]] = &[
    b"int",
    b"float",
    b"bool",
    b"string",
    b"true",
    b"false",
    b"null",
    b"void",
    b"iterable",
    b"object",
    b"mixed",
    b"never",
    b"array",
    b"callable",
    b"self",
    b"parent",
    b"static",
];

/// A name the page writes, where it stands.
enum Slot<'a, 'n> {
    /// A class named where it is used: `new`, `::`, `instanceof`, `extends`, `catch`, ….
    Class(&'a mut &'n [u8]),
    /// A type's name: one of PHP's own types, or a class.
    Type(&'a mut &'n [u8]),
    /// A class declared, by its name, and the line of its keyword.
    Declared(&'a mut &'n [u8], u32),
    /// A function declared, by its name, and its line.
    Function(&'n [u8], u32),
    /// A function called by its name, written as its form.
    Call(&'a mut &'n [u8], &'a mut Form),
    /// A constant read by its name, written as its form.
    Const(&'a mut &'n [u8], &'a mut Form),
}

/// Each name `s` and the statements and expressions in it hold, always in the same order.
fn slots<'n>(s: &mut Stmt<'n>, f: &mut impl FnMut(Slot<'_, 'n>)) {
    use crate::tree::NodeMut;
    crate::tree::each_mut(std::slice::from_mut(s), &mut |node| match node {
        NodeMut::Stmt(s) => {
            let line = s.line;
            match &mut s.kind {
                StmtKind::Class(c) => {
                    f(Slot::Declared(&mut c.name, c.keyword));
                    for n in c.extends.iter_mut().chain(c.implements.iter_mut()) {
                        f(Slot::Class(n));
                    }
                    for a in &mut c.attributes {
                        f(Slot::Class(&mut a.name));
                    }
                    if let Some(t) = &mut c.backing {
                        f(Slot::Type(&mut t.name));
                    }
                    for m in &mut c.members {
                        match m {
                            Member::Property(p) => {
                                for a in &mut p.attributes {
                                    f(Slot::Class(&mut a.name));
                                }
                                if let Some(t) = &mut p.ty {
                                    for n in &mut t.names {
                                        f(Slot::Type(&mut n.text));
                                    }
                                }
                            }
                            Member::Const(k) => {
                                for a in &mut k.attributes {
                                    f(Slot::Class(&mut a.name));
                                }
                                if let Some(t) = &mut k.ty {
                                    f(Slot::Type(&mut t.name));
                                }
                            }
                            Member::Method(m) => {
                                for a in &mut m.attributes {
                                    f(Slot::Class(&mut a.name));
                                }
                                for p in &mut m.params {
                                    for a in &mut p.attributes {
                                        f(Slot::Class(&mut a.name));
                                    }
                                    if let Some(t) = &mut p.param.ty {
                                        for n in &mut t.names {
                                            f(Slot::Type(&mut n.text));
                                        }
                                    }
                                }
                                if let Some(t) = &mut m.returns {
                                    for n in &mut t.names {
                                        f(Slot::Type(&mut n.text));
                                    }
                                }
                            }
                            Member::Use(u) => {
                                for t in &mut u.traits {
                                    f(Slot::Class(t));
                                }
                                for r in &mut u.rules {
                                    match r {
                                        TraitRule::InsteadOf {
                                            trait_name,
                                            instead_of,
                                            ..
                                        } => {
                                            f(Slot::Class(trait_name));
                                            for t in instead_of {
                                                f(Slot::Class(t));
                                            }
                                        }
                                        TraitRule::Alias { trait_name, .. } => {
                                            if let Some(t) = trait_name {
                                                f(Slot::Class(t));
                                            }
                                        }
                                    }
                                }
                            }
                            Member::Case { .. } => {}
                        }
                    }
                }
                StmtKind::Try { catches, .. } => {
                    for c in catches {
                        for t in &mut c.types {
                            f(Slot::Class(t));
                        }
                    }
                }
                StmtKind::Function(func) => {
                    f(Slot::Function(func.name, line));
                    for p in &mut func.params {
                        if let Some(t) = &mut p.ty {
                            for n in &mut t.names {
                                f(Slot::Type(&mut n.text));
                            }
                        }
                    }
                    if let Some(t) = &mut func.returns {
                        for n in &mut t.names {
                            f(Slot::Type(&mut n.text));
                        }
                    }
                }
                _ => {}
            }
        }
        NodeMut::Expr(x) => {
            use crate::parse::ClassRef;
            match x {
                Expr::Call { name, form, .. } => f(Slot::Call(name, form)),
                Expr::ConstName { name, form, .. } => f(Slot::Const(name, form)),
                Expr::New { class, .. }
                | Expr::StaticProp { class, .. }
                | Expr::StaticCall { class, .. }
                | Expr::ClassConst { class, .. }
                | Expr::ClassName(class, _)
                | Expr::InstanceOf(_, class, _) => {
                    if let ClassRef::Named(n) = class {
                        f(Slot::Class(n));
                    }
                }
                _ => {}
            }
        }
    });
}

/// The full names a page's names are made: one for each name [`slots`] gives, in its order, none
/// where the name stays as written. Each function or constant given one is then fully
/// qualified.
pub struct Resolved {
    names: Vec<Option<Box<[u8]>>>,
    /// What PHP rejects in the page's imports, and its line: the first.
    pub error: Option<(&'static str, u32)>,
}

/// The namespace being read and the imports in force: those of its block so far.
#[derive(Default)]
struct Scope {
    /// The namespace as its block writes it, empty for the global one.
    ns: Vec<u8>,
    /// Each class import, by its name lowercased: the full name it imports, as written.
    classes: HashMap<Vec<u8>, Vec<u8>>,
    /// Each function import, alike.
    functions: HashMap<Vec<u8>, Vec<u8>>,
    /// Each constant import, by its name as written.
    consts: HashMap<Vec<u8>, Vec<u8>>,
    /// Each class the block declares so far, by its name lowercased: its full name lowercased.
    declared_classes: HashMap<Vec<u8>, Vec<u8>>,
    /// Each function, alike.
    declared_functions: HashMap<Vec<u8>, Vec<u8>>,
    error: Option<(&'static str, u32)>,
}

impl Scope {
    fn fail(&mut self, what: &'static str, line: u32) {
        if self.error.is_none_or(|(_, l)| line < l) {
            self.error = Some((what, line));
        }
    }

    /// `name` in the current namespace.
    fn full(&self, name: &[u8]) -> Vec<u8> {
        if self.ns.is_empty() {
            name.to_vec()
        } else {
            [&self.ns[..], b"\\", name].concat()
        }
    }

    /// The class `written` names: fully qualified, relative to the namespace, through the import
    /// of its first part, or in the namespace. `self`, `parent` and `static` stay.
    fn class(&self, written: &[u8]) -> Vec<u8> {
        if let Some(rest) = written.strip_prefix(b"\\") {
            return rest.to_vec();
        }
        if let Some(rest) = relative(written) {
            return self.full(rest);
        }
        if let Some(full) = self.prefixed(written) {
            return full;
        }
        if !written.contains(&b'\\') {
            if [&b"self"[..], b"parent", b"static"]
                .iter()
                .any(|s| written.eq_ignore_ascii_case(s))
            {
                return written.to_vec();
            }
            if let Some(t) = self.classes.get(&written.to_ascii_lowercase()) {
                return t.clone();
            }
        }
        self.full(written)
    }

    /// A qualified name whose first part a class import names: that import's name, then the rest.
    fn prefixed(&self, written: &[u8]) -> Option<Vec<u8>> {
        let p = written.iter().position(|&b| b == b'\\')?;
        let t = self.classes.get(&written[..p].to_ascii_lowercase())?;
        Some([&t[..], &written[p..]].concat())
    }

    /// What a name in `slot` is made, if anything else than it is.
    fn resolve(&mut self, slot: Slot<'_, '_>) -> Option<Box<[u8]>> {
        let changed = |name: &[u8], full: Vec<u8>| (full != name).then(|| full.into());
        match slot {
            Slot::Class(name) => changed(name, self.class(name)),
            Slot::Type(name) => {
                if TYPES.iter().any(|t| name.eq_ignore_ascii_case(t)) {
                    return None;
                }
                changed(name, self.class(name))
            }
            Slot::Declared(name, line) => {
                let full = self.full(name);
                let short = name.to_ascii_lowercase();
                let lower = full.to_ascii_lowercase();
                if self
                    .classes
                    .get(&short)
                    .is_some_and(|t| t.to_ascii_lowercase() != lower)
                {
                    self.fail(USE_DECLARED, line);
                }
                self.declared_classes.insert(short, lower);
                changed(name, full)
            }
            Slot::Function(name, line) => {
                let short = name.to_ascii_lowercase();
                let lower = self.full(name).to_ascii_lowercase();
                if self
                    .functions
                    .get(&short)
                    .is_some_and(|t| t.to_ascii_lowercase() != lower)
                {
                    self.fail(USE_DECLARED, line);
                }
                self.declared_functions.insert(short, lower);
                None
            }
            Slot::Call(name, form) => match form {
                Form::Unqualified => self
                    .functions
                    .get(&name.to_ascii_lowercase())
                    .map(|t| t.as_slice().into()),
                Form::Qualified => self.prefixed(name).map(Into::into),
                Form::Fully | Form::Relative => None,
            },
            Slot::Const(name, form) => match form {
                Form::Unqualified => self.consts.get(*name).map(|t| t.as_slice().into()),
                Form::Qualified => self.prefixed(name).map(Into::into),
                Form::Fully | Form::Relative => None,
            },
        }
    }

    /// Takes in one import, or fails as PHP rejects it.
    fn import(&mut self, m: &Import<'_>) {
        let alias = m.alias_or_last();
        let target = m.target();
        if self.ns.is_empty() && m.alias.is_none() && !target.contains(&b'\\') {
            self.fail(USE_NONCOMPOUND, m.line);
        }
        let lower = alias.to_ascii_lowercase();
        let target_lower = target.to_ascii_lowercase();
        let (imports, declared, key) = match m.kind {
            UseKind::Class => {
                if crate::compile::RESERVED.contains(&lower.as_slice()) {
                    self.fail(USE_SPECIAL, m.line);
                }
                (&mut self.classes, Some(&self.declared_classes), lower)
            }
            UseKind::Function => (&mut self.functions, Some(&self.declared_functions), lower),
            UseKind::Const => (&mut self.consts, None, alias.to_vec()),
        };
        let taken = imports.contains_key(&key)
            || declared.is_some_and(|d| d.get(&key).is_some_and(|f| *f != target_lower));
        imports.entry(key).or_insert(target);
        if taken {
            self.fail(USE_TAKEN, m.line);
        }
    }

    /// A `const` statement's constant: refused where a `use const` imports another of its name.
    fn declare_const(&mut self, name: &[u8], line: u32) {
        let full = self.full(name);
        if self
            .consts
            .get(name)
            .is_some_and(|t| crate::compile::const_key(t) != crate::compile::const_key(&full))
        {
            self.fail(USE_DECLARED, line);
        }
    }
}

/// `namespace\name`'s name, where `written` is one.
fn relative(written: &[u8]) -> Option<&[u8]> {
    const NS: &[u8] = b"namespace\\";
    (written.len() > NS.len() && written[..NS.len()].eq_ignore_ascii_case(NS))
        .then(|| &written[NS.len()..])
}

/// Reads the page's names in order, each in the namespace and under the imports in force where
/// it stands; nothing of the page is changed until [`write()`].
pub fn resolve(stmts: &mut [Stmt<'_>]) -> Resolved {
    let mut scope = Scope::default();
    let mut names = Vec::new();
    for s in stmts.iter_mut() {
        match &s.kind {
            StmtKind::Namespace { name, .. } => {
                scope = Scope {
                    ns: name.unwrap_or_default().to_vec(),
                    error: scope.error,
                    ..Scope::default()
                };
                continue;
            }
            StmtKind::NamespaceEnd => {
                scope = Scope {
                    error: scope.error,
                    ..Scope::default()
                };
                continue;
            }
            StmtKind::Use(imports) => {
                for m in imports {
                    scope.import(m);
                }
                continue;
            }
            StmtKind::Const(items) => {
                for (name, _, line) in items {
                    scope.declare_const(name, *line);
                }
            }
            _ => {}
        }
        slots(s, &mut |slot| names.push(scope.resolve(slot)));
    }
    Resolved {
        names,
        error: scope.error,
    }
}

/// Writes the full names `resolved` read off the same page into it.
pub fn write<'n>(stmts: &mut [Stmt<'n>], resolved: &'n Resolved) {
    let mut names = resolved.names.iter();
    for s in stmts.iter_mut() {
        if matches!(
            s.kind,
            StmtKind::Namespace { .. } | StmtKind::NamespaceEnd | StmtKind::Use(_)
        ) {
            continue;
        }
        slots(s, &mut |slot| {
            let Some(Some(full)) = names.next() else {
                return;
            };
            match slot {
                Slot::Class(name) | Slot::Type(name) | Slot::Declared(name, _) => *name = full,
                Slot::Call(name, form) | Slot::Const(name, form) => {
                    *name = full;
                    *form = Form::Fully;
                }
                Slot::Function(..) => {}
            }
        });
    }
}
