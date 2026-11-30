// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Classes in families: a class's parents, who may reach a member, and which property or method a
//! name finds from the class whose code runs. The machine and the built-ins find classes the same
//! way, by a lowercased name, through the request's declared classes.

use crate::compile::{Class, MethodEntry, STD_CLASS};
use crate::parse::Visibility;

/// How classes are found: the class a lowercased name names, where the request has declared it
/// or it is `stdClass`.
pub type Classes<'a> = &'a dyn Fn(&[u8]) -> Option<&'static Class>;

/// The class `c` extends, as the request declared it.
pub fn parent_of(find: Classes<'_>, c: &Class) -> Option<&'static Class> {
    let p = c.parent.as_ref()?;
    if *p.key == *b"stdclass" {
        return Some(&STD_CLASS);
    }
    find(&p.key)
}

/// Whether `c` is the class lowercased `key` names, extends it at any distance, or implements
/// the interface it names.
pub fn is_a(find: Classes<'_>, c: &'static Class, key: &[u8]) -> bool {
    if c.kin.interfaces.iter().any(|(k, _)| **k == *key) {
        return true;
    }
    let mut at = Some(c);
    while let Some(k) = at {
        if *k.key == *key {
            return true;
        }
        at = parent_of(find, k);
    }
    false
}

/// Whether code running in `scope` may reach a member of visibility `vis` that the class
/// lowercased `owner` declares, its line of declarations beginning at `root`: a public one from
/// anywhere, a private one only from its class, a protected one from a class of its line.
pub fn reaches(
    find: Classes<'_>,
    scope: Option<&'static Class>,
    vis: Visibility,
    owner: &[u8],
    root: &[u8],
) -> bool {
    match (vis, scope) {
        (Visibility::Public, _) => true,
        (_, None) => false,
        (Visibility::Private, Some(s)) => *s.key == *owner,
        (Visibility::Protected, Some(s)) => {
            is_a(find, s, root) || find(root).is_some_and(|r| is_a(find, r, &s.key))
        }
    }
}

/// What a property's name finds on an object of class `c` from code running in `scope`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    /// A declared property, by its place among the class's.
    Declared(usize),
    /// None the class declares: one made on the object, if any.
    Made,
    /// One the class declares that the running code may not reach, private where true.
    Hidden(bool),
    /// None the class declares, but a static property of that name.
    Static,
}

/// The property `name` finds on an object of class `c` from code running in `scope`: the scope's
/// own private one where the object is of the scope's class, else the one the class sees.
pub fn find_prop(
    find: Classes<'_>,
    scope: Option<&'static Class>,
    c: &'static Class,
    name: &[u8],
) -> Prop {
    if let Some(s) = scope
        && is_a(find, c, &s.key)
        && let Some(i) = (0..c.props.len()).find(|&i| {
            *c.props[i] == *name && c.info[i].vis == Visibility::Private && c.info[i].owner == s.key
        })
    {
        return Prop::Declared(i);
    }
    match c.declared(name) {
        Some(i) => {
            let info = &c.info[i];
            match reaches(find, scope, info.vis, &info.owner, &info.root) {
                true => Prop::Declared(i),
                false => Prop::Hidden(info.vis == Visibility::Private),
            }
        }
        None if static_of(find, c, name).is_some() => Prop::Static,
        None => Prop::Made,
    }
}

/// The class of `c`'s line, `c` first, that declares the static property `name`, with the
/// property's place among its own.
pub fn static_of(
    find: Classes<'_>,
    c: &'static Class,
    name: &[u8],
) -> Option<(&'static Class, usize)> {
    let mut at = Some(c);
    while let Some(k) = at {
        if let Some(i) = k.statics.iter().position(|s| *s.name == *name) {
            return Some((k, i));
        }
        at = parent_of(find, k);
    }
    None
}

/// The class of `c`'s line, `c` first, or else the interface of `c`'s, that declares the
/// constant `name`, with the constant's place among its own. A private constant of a parent is
/// not inherited.
pub fn const_of(
    find: Classes<'_>,
    c: &'static Class,
    name: &[u8],
) -> Option<(&'static Class, usize)> {
    let mut at = Some(c);
    while let Some(k) = at {
        if let Some(i) = k.consts.iter().position(|s| *s.name == *name) {
            let inherited = !std::ptr::eq(k, c);
            if inherited && k.consts[i].vis == Visibility::Private {
                return None;
            }
            return Some((k, i));
        }
        at = parent_of(find, k);
    }
    c.kin.interfaces.iter().find_map(|(key, _)| {
        let k = find(key)?;
        let i = k.consts.iter().position(|s| *s.name == *name)?;
        Some((k, i))
    })
}

/// What a method's lowercased name finds on class `c` from code running in `scope`.
pub enum Method<'c> {
    Found(&'c MethodEntry),
    /// One the class has that the running code may not reach.
    Hidden(&'c MethodEntry),
    Missing,
}

/// The method `key` finds on class `c` from code running in `scope`: the scope's own private one
/// where `c` is of the scope's class, else the one in the class's table.
pub fn find_method(
    find: Classes<'_>,
    scope: Option<&'static Class>,
    c: &'static Class,
    key: &[u8],
) -> Method<'static> {
    if let Some(s) = scope
        && is_a(find, c, &s.key)
        && let Some(m) = s
            .table
            .iter()
            .find(|m| *m.key == *key && m.vis == Visibility::Private && m.owner == s.key)
    {
        return Method::Found(m);
    }
    match c.method(key) {
        Some(m) if reaches(find, scope, m.vis, &m.owner, &m.root) => Method::Found(m),
        Some(m) => Method::Hidden(m),
        None => Method::Missing,
    }
}

/// The method `key` finds on class `c` through `::` from code running in `scope`: the one in the
/// class's table, else the scope's own private one where `c` is of the scope's class.
pub fn find_static_method(
    find: Classes<'_>,
    scope: Option<&'static Class>,
    c: &'static Class,
    key: &[u8],
) -> Method<'static> {
    match c.method(key) {
        Some(m) if reaches(find, scope, m.vis, &m.owner, &m.root) => Method::Found(m),
        Some(m) => Method::Hidden(m),
        None => find_method(find, scope, c, key),
    }
}
