// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The members of an object whose class answers for them itself, as PHP's own classes that read
//! their members their own way do (PDO's `PDORow`, [`plugin::Class::ANSWERS`]): `$o->name` and
//! `$o[key]` read, `isset`, `empty` and `??` on them, a list destructured from one, and
//! `property_exists`, each asked of the class where PHP's engine asks its own; a write, an append
//! or an unset of a member throws what the class says; a reference to a member, or a write
//! through one, is refused by name, where PHP gives a copy or notices.

use super::*;
use crate::plugin::{self, Change, Data, Has, Member, Stop};

/// Where a write lands on an object whose class answers for its members.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Spot {
    Property,
    Offset,
    Append,
}

/// How an offset of an object whose class answers for its members is read: as an expression,
/// `??`, a list or a step of `isset` or `empty` reads it; as the last element `isset` asks after;
/// as the last `empty` asks after.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Offset {
    Read,
    Isset,
    Empty,
}

/// What a member of an object of class `class`, which answers for its members, meets reached
/// where whp does not ask the class: a reference to it, or a write through it.
pub(super) fn through(class: &[u8], line: u32) -> Refusal {
    Refusal::at(
        format!(
            "a member of a {} reached as a place, by a reference to it or a write through it, \
             which PHP answers with a copy or a notice",
            String::from_utf8_lossy(class)
        ),
        line,
    )
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// The object `v` is, where its class answers for its members.
    pub(super) fn answering(&self, v: Value) -> Option<ObjRef> {
        match v {
            Value::Object(o) if self.blocks.class_of(o).kin.answers => Some(o),
            _ => None,
        }
    }

    /// What `f` gives of the class of object `o` and the state `o` holds, lent to it.
    fn asked<R>(
        &mut self,
        o: ObjRef,
        line: u32,
        f: impl FnOnce(&plugin::Host, u32, &(dyn std::any::Any + Send)) -> Result<R, Stop>,
    ) -> Result<R, Refusal> {
        let host: &'static plugin::Host = self.plugins.expect("a host with plugins");
        let class = self.blocks.class_of(o);
        let Some(ci) = host.class_at(class) else {
            return Err(Refusal::at(
                "an object answering for its members of no plugin's class",
                line,
            ));
        };
        let Some(state) = self.blocks.take_state(o) else {
            return Err(Refusal::at(
                format!(
                    "a {} holding no state, whose members PHP reads its own way",
                    String::from_utf8_lossy(&class.name)
                ),
                line,
            ));
        };
        let r = f(host, ci, &*state);
        self.blocks.set_state(o, state);
        r.map_err(|s| stopped(s, line))
    }

    /// The name of a property of an object whose class answers for its members, as `$o->name`
    /// gives it.
    fn member_name(&mut self, name: Value, line: u32) -> Result<Vec<u8>, Refusal> {
        match self.prop_name(name, line) {
            Ok(s) => Ok(self.blocks.bytes(s).to_vec()),
            Err(r) if r.thrown.is_some() => Err(Refusal::at(
                "a property name starting with NUL, of an object whose class answers for its \
                 members, which PHP reads as any other",
                line,
            )),
            Err(r) => Err(r),
        }
    }

    /// The key of an offset of object `o`, whose class answers for its members, as `$o[key]`
    /// gives it.
    fn member_key(&self, o: ObjRef, key: Value, line: u32) -> Result<Data, Refusal> {
        let name = || String::from_utf8_lossy(&self.blocks.class_of(o).name).into_owned();
        match key {
            Value::Null => Ok(Data::Null),
            Value::Bool(b) => Ok(Data::Bool(b)),
            Value::Int(i) => Ok(Data::Int(i)),
            Value::Float(x) => Ok(Data::Float(x)),
            Value::Str(s) => Ok(Data::Bytes(self.blocks.bytes(s).to_vec())),
            Value::Array(_) => Err(Refusal::at(
                format!(
                    "an array as an offset of a {}, a warning PHP prints",
                    name()
                ),
                line,
            )),
            Value::Object(_) => Err(Refusal::at(
                format!(
                    "an object as an offset of a {}, which PHP takes as its string or throws for",
                    name()
                ),
                line,
            )),
        }
    }

    /// `o->name`, read as `asking` reads it, where `o`'s class answers for its members: its value;
    /// as the last property `isset` asks after, true or null; as the last `empty` asks after,
    /// whether it is full.
    pub(super) fn answer_prop(
        &mut self,
        o: ObjRef,
        name: Value,
        asking: Asking,
        line: u32,
    ) -> Result<Value, Refusal> {
        let name = self.member_name(name, line)?;
        let at = Member::Property(&name);
        match asking {
            Asking::Isset => {
                let set = self.asked(o, line, |h, c, s| h.has(c, s, at, Has::Set))?;
                Ok(if set { Value::Bool(true) } else { Value::Null })
            }
            Asking::Empty => {
                let filled = self.asked(o, line, |h, c, s| h.has(c, s, at, Has::Filled))?;
                Ok(Value::Bool(filled))
            }
            Asking::Loud | Asking::Quiet => {
                let d = self.asked(o, line, |h, c, s| h.answer(c, s, at))?;
                self.data_value(d, line)
            }
        }
    }

    /// `o[key]`, read as `how` reads it, where `o`'s class answers for its members: its value;
    /// as the last element `isset` asks after, true or null; as the last `empty` asks after,
    /// whether it is full.
    pub(super) fn answer_dim(
        &mut self,
        o: ObjRef,
        key: Value,
        how: Offset,
        line: u32,
    ) -> Result<Value, Refusal> {
        let k = self.member_key(o, key, line)?;
        let at = Member::Offset(&k);
        match how {
            Offset::Isset => {
                let set = self.asked(o, line, |h, c, s| h.has(c, s, at, Has::Set))?;
                Ok(if set { Value::Bool(true) } else { Value::Null })
            }
            Offset::Empty => {
                let filled = self.asked(o, line, |h, c, s| h.has(c, s, at, Has::Filled))?;
                Ok(Value::Bool(filled))
            }
            Offset::Read => {
                let d = self.asked(o, line, |h, c, s| h.answer(c, s, at))?;
                self.data_value(d, line)
            }
        }
    }

    /// Whether `property_exists` finds property `name` of object `o`, whose class answers for
    /// its members and does not declare it.
    pub(super) fn answer_exists(
        &mut self,
        o: ObjRef,
        name: &[u8],
        line: u32,
    ) -> Result<bool, Refusal> {
        let at = Member::Property(name);
        self.asked(o, line, |h, c, s| h.has(c, s, at, Has::Exists))
    }

    /// What `var_dump` and `print_r` show of object `o`, whose class answers for its members, as
    /// an array in the running call's block: each member by its key, a string kept as a string.
    pub(super) fn answer_shown(&mut self, o: ObjRef, line: u32) -> Result<ArrayRef, Refusal> {
        let shown = self.asked(o, line, |h, c, s| h.shown(c, s))?;
        let d = self.blocks.current_block();
        let a = self.blocks.new_array(d);
        for (k, item) in shown {
            let key = match k {
                plugin::Key::Int(i) => Key::Int(i),
                plugin::Key::Bytes(b) => Key::Str(self.blocks.adopt(d, b)),
            };
            let set = self
                .data_value(item, line)
                .and_then(|v| self.blocks.set(a, key, v, line));
            if let Err(r) = set {
                self.blocks.release_temp(Value::Array(a));
                return Err(r);
            }
        }
        Ok(a)
    }

    /// What PHP throws for change `what` to a member of object `o`, whose class answers for its
    /// members.
    pub(super) fn answer_changed(&self, o: ObjRef, what: Change, line: u32) -> Refusal {
        let host: &'static plugin::Host = self.plugins.expect("a host with plugins");
        match host.class_at(self.blocks.class_of(o)) {
            Some(ci) => stopped(host.changed(ci, what), line),
            None => Refusal::at(
                "an object answering for its members of no plugin's class",
                line,
            ),
        }
    }

    /// The object whose class answers for its members, and where on it, that the place
    /// `root[rest…]` writes a member of, `[]` appending where `append`. A place that reaches
    /// through a member of such an object is refused by name.
    pub(super) fn answer_target(
        &mut self,
        root: At,
        rest: &[Value],
        props: u32,
        append: bool,
        line: u32,
    ) -> Result<Option<(ObjRef, Spot)>, Refusal> {
        let answers = self.plugins.is_some_and(|h| h.answers_any());
        if !answers || (rest.is_empty() && !append) {
            return Ok(None);
        }
        let Some(mut v) = self.value_at(root) else {
            return Ok(None);
        };
        let upto = if append { rest.len() } else { rest.len() - 1 };
        for (n, &k) in rest[..upto].iter().enumerate() {
            if let Some(o) = self.answering(v) {
                return Err(through(&self.blocks.class_of(o).name, line));
            }
            v = match (prop_bit(props, n), v) {
                (1, Value::Object(_)) => self.property(v, k, Read::Quiet, line)?,
                (0, Value::Array(_)) => self.element(v, k, Read::Quiet, line)?,
                _ => return Ok(None),
            };
        }
        let Some(o) = self.answering(v) else {
            return Ok(None);
        };
        let spot = match append {
            true => Spot::Append,
            false if prop_bit(props, rest.len() - 1) == 1 => Spot::Property,
            false => Spot::Offset,
        };
        Ok(Some((o, spot)))
    }
}

/// A stop met asking a class that answers for its members, as the machine meets it on `line`:
/// a throwable of PHP's own thrown there, or a refusal.
fn stopped(s: Stop, line: u32) -> Refusal {
    match s {
        Stop::Refused(r) => Refusal {
            line: if r.line == 0 { line } else { r.line },
            ..r
        },
        Stop::Throw(t) => {
            let key = t.class.trim_start_matches('\\').to_ascii_lowercase();
            match crate::throwables::class(key.as_bytes()) {
                Some(c) => Refusal::throws(&c.name[..], t.message, line),
                None => Refusal::at(
                    format!(
                        "a throwable of the class {}, thrown by a class that answers for its members",
                        t.class
                    ),
                    line,
                ),
            }
        }
    }
}
