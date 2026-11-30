// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `clone`: a shallow copy of an object, its own id taken as `new` takes one, its properties
//! sharing what the original's hold; then its class's `__clone` run on the copy, and PHP 8.5's
//! `clone($o, [...])` setting the properties it names after that, as the code calling `clone()`
//! sets them. While a copy is being made, each of its `readonly` properties may be set once more
//! by `__clone`, and once more by the properties `clone()` sets.

use super::magic::Hook;
use super::*;
use crate::family::{self, Method};

/// What `clone($o, $props)` meets where a key of `$props` is an int.
const INT_NAMED: &str = "clone() given a property named by an int key";

/// What a throwable meets made inside a call `clone()` given properties makes, of the copy's
/// `__clone` or of a `__set`, whose trace PHP shows with that call internal under a frame of
/// `clone()`, which whp does not give.
pub(super) const CLONE_WITH_TRACE: &str =
    "a throwable made inside clone() given properties, whose trace whp does not give";

/// What PHP throws where `clone()` is given, as argument `n` named `param`, `v`, not of type
/// `ty`.
fn not_of_type(b: &Blocks, n: u32, param: &[u8], ty: &[u8], v: Value, line: u32) -> Refusal {
    let mut m = format!("clone(): Argument #{n} ($").into_bytes();
    m.extend_from_slice(param);
    m.extend_from_slice(b") must be of type ");
    m.extend_from_slice(ty);
    m.extend_from_slice(b", ");
    m.extend_from_slice(&type_shown(b, v));
    m.extend_from_slice(b" given");
    Refusal::throws(TYPE_ERROR, m, line)
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// `clone`: pops the properties to set where `with`, and the value under them, and pushes
    /// the copy once its `__clone` has run and those properties are set.
    pub(super) fn clone_op(&mut self, with: bool, line: u32) -> Result<(), Refusal> {
        let props = with.then(|| self.pop());
        let v = self.pop();
        // A closure's copy takes what it took and its statics as they stand.
        if let Value::Object(o) = v
            && self.blocks.closure(o).is_some()
        {
            if let Some(p) = props {
                self.blocks.release_temp(p);
                self.blocks.release_temp(v);
                return Err(Refusal::at(
                    "clone() of a closure given properties to set",
                    line,
                ));
            }
            let copy = self.closure_copy(o, None, line)?;
            self.blocks.release_temp(v);
            self.stack.push(Value::Object(copy));
            return Ok(());
        }
        let thrown = match (v, props) {
            // An enum's case, a throwable, and an object of a plugin's class, whose Rust state
            // PHP cannot copy but where the class is one of the base's that clones.
            (Value::Object(o), _)
                if self.blocks.class_of(o).kin.kind == ClassKind::Enum
                    || crate::throwables::is_throwable(self.blocks.class_of(o))
                    || (self.plugin_class(self.blocks.class_of(o))
                        && !self.plugin_clones(self.blocks.class_of(o)))
                    || self.blocks.generator(o).is_some() =>
            {
                let mut m = b"Trying to clone an uncloneable object of class ".to_vec();
                m.extend_from_slice(&self.blocks.class_of(o).name);
                Some(Refusal::throws(ERROR, m, line))
            }
            (Value::Object(_), None | Some(Value::Array(_))) => None,
            (Value::Object(_), Some(p)) => Some(not_of_type(
                &self.blocks,
                2,
                b"withProperties",
                b"array",
                p,
                line,
            )),
            _ => Some(not_of_type(&self.blocks, 1, b"object", b"object", v, line)),
        };
        if let Some(r) = thrown {
            self.blocks.release_temp(v);
            if let Some(p) = props {
                self.blocks.release_temp(p);
            }
            return Err(r);
        }
        let Value::Object(o) = v else {
            unreachable!("an object")
        };
        let class = self.blocks.class_of(o);
        let hook = class.method(b"__clone").is_some();
        if hook {
            let find = |k: &[u8]| self.declared_class(k);
            if let Method::Hidden(m) =
                family::find_method(&find, self.scope_class(), class, b"__clone")
            {
                let r = self.hidden_method(m, &m.name, line);
                self.blocks.release_temp(v);
                if let Some(p) = props {
                    self.blocks.release_temp(p);
                }
                return Err(r);
            }
        }
        // The state of an object of a class of the base's that clones is copied with it, or
        // what the class throws there is thrown.
        let state = match self.plugin_copy(o, line) {
            Ok(s) => s,
            Err(r) => {
                self.blocks.release_temp(v);
                if let Some(p) = props {
                    self.blocks.release_temp(p);
                }
                return Err(r);
            }
        };
        let d = self.blocks.current_block();
        let copy = self.blocks.clone_object(o, d);
        if let Some(s) = state {
            self.blocks.set_state(copy, s);
        }
        // Given properties, `clone()` is a call, which holds its arguments while it runs: the
        // original stays under the copy until the copy is done.
        match props {
            Some(p) => {
                self.stack.push(v);
                self.stack.push(Value::Object(copy));
                self.stack.push(p);
            }
            None => {
                self.blocks.release_temp(v);
                self.stack.push(Value::Object(copy));
            }
        }
        self.cloning.push((copy, Vec::new()));
        if hook {
            self.dup(Value::Object(copy));
            self.after_clone(with, None, line);
            return self.call_own(b"__clone", 0, false, line);
        }
        self.cloned(with, line)
    }

    /// The copy's `__clone` has run, or it has none: the properties `clone()` sets are set, where
    /// `with`, and the copy is done. Each `readonly` property may be set once more by them, as
    /// it might once by `__clone`.
    pub(super) fn cloned(&mut self, with: bool, line: u32) -> Result<(), Refusal> {
        match with {
            true => {
                if let Some((_, done)) = self.cloning.last_mut() {
                    done.clear();
                }
                self.clone_with(0, line)
            }
            false => {
                self.cloning.pop();
                Ok(())
            }
        }
    }

    /// Sets the properties of the array on top of the stack, from place `pos`, on the copy under
    /// it, each as the code calling `clone()` sets it: through `__set` where PHP calls it, which
    /// the rest wait on. The original lies under the copy, and goes once the copy is done; what
    /// PHP throws setting a property it throws inside `clone()`, which a trace shows.
    pub(super) fn clone_with(&mut self, mut pos: usize, line: u32) -> Result<(), Refusal> {
        loop {
            let n = self.stack.len();
            let (Value::Object(o), Value::Array(a)) = (self.stack[n - 2], self.stack[n - 1]) else {
                unreachable!("a copy and the properties clone() sets")
            };
            let (entry, len) = self.blocks.at(a, pos);
            if pos >= len {
                let p = self.pop();
                self.blocks.release_temp(p);
                let original = self.stack.remove(n - 3);
                self.blocks.release_temp(original);
                self.cloning.pop();
                return Ok(());
            }
            pos += 1;
            let Some((k, v)) = entry else {
                continue;
            };
            let Key::Str(name) = k else {
                return Err(Refusal::at(INT_NAMED, line));
            };
            // An element that is a reference held elsewhere too PHP throws for, in its turn.
            if let Some(Slot::Ref(c)) = self.blocks.slot(At::Elem(a, k))
                && self.blocks.holders(c) > 1
            {
                let r = Refusal::throws(
                    ERROR,
                    "Cannot assign by reference when cloning with updated properties",
                    line,
                );
                let given = [self.stack[n - 3], self.stack[n - 1]];
                return self.throw_named(r, Some((None, b"clone", &given)), line);
            }
            if self.hooked(o, name, Hook::Set) {
                self.dup(Value::Object(o));
                self.stack.push(Value::Str(name));
                self.dup(v);
                self.after_clone(true, Some(pos), line);
                return self.call_hook(Hook::Set, 2, false, line);
            }
            match self.clone_set(o, name, v, line) {
                Ok(()) => {}
                Err(r) if r.thrown.is_some() => {
                    let given = [self.stack[n - 3], self.stack[n - 1]];
                    return self.throw_named(r, Some((None, b"clone", &given)), line);
                }
                Err(r) => return Err(r),
            }
        }
    }

    /// Property `name` of copy `o` set to `v` as the code calling `clone()` sets it.
    fn clone_set(&mut self, o: ObjRef, name: Str, v: Value, line: u32) -> Result<(), Refusal> {
        let name = self.prop_name(Value::Str(name), line)?;
        let at = self
            .prop_place(o, name, false, line)?
            .expect("a property reached");
        self.blocks.share(v);
        let v = match self.fit_at(at, v, line) {
            Ok(v) => v,
            Err(r) => {
                // A value the property does not take is let go of again.
                self.blocks.release_temp(v);
                return Err(r);
            }
        };
        self.blocks.write(at, v, line)
    }

    /// Where the property at `at` is a `readonly` one of a copy being made, set already and not
    /// yet set again: whether it may be.
    pub(super) fn reopens(&self, at: At) -> bool {
        let At::Declared(o, i) = at else {
            return false;
        };
        self.cloning
            .iter()
            .rev()
            .find(|(c, _)| *c == o)
            .is_some_and(|(_, done)| !done.contains(&i))
    }

    /// A `readonly` property of a copy being made, about to be unset: not to be set again while
    /// the copy is made, once it is set anew.
    pub(super) fn reopen_unset(&mut self, at: At) {
        let At::Declared(o, i) = at else {
            return;
        };
        if let Some((_, done)) = self.cloning.iter_mut().rev().find(|(c, _)| *c == o) {
            done.push(i);
        }
    }

    /// A `readonly` property of a copy being made, about to be set again: its value let go, and
    /// the property not to be set again while the copy is made.
    pub(super) fn reopen(&mut self, at: At) {
        let At::Declared(o, i) = at else {
            return;
        };
        if let Some((_, done)) = self.cloning.iter_mut().rev().find(|(c, _)| *c == o) {
            done.push(i);
        }
        if let Some(old) = self.blocks.reopen(o, i) {
            self.blocks.release_slot_held(old);
        }
    }
}
