// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Enums: each case one object for the request, made at its first use and kept by the enum's
//! table of constants; a backed enum's cases all made together at the first use of any, once
//! their values are found to be of the enum's type and each its own. `cases()`, `from()` and
//! `tryFrom()`, the methods PHP gives every enum, are the machine's own.

use super::*;
use crate::compile::{Backing, EnumCase};

/// A backing type as PHP's messages name it.
fn backing_word(b: Backing) -> &'static [u8] {
    match b {
        Backing::Int => b"int",
        Backing::Str => b"string",
    }
}

/// One of the methods PHP gives every enum, or every backed one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EnumCall {
    Cases,
    From,
    TryFrom,
}

impl EnumCall {
    /// Its name, as PHP writes it.
    pub(super) fn name(self) -> &'static [u8] {
        match self {
            EnumCall::Cases => b"cases",
            EnumCall::From => b"from",
            EnumCall::TryFrom => b"tryFrom",
        }
    }

    /// The method lowercased `key` names on `class`, where it is one PHP gives it.
    pub(super) fn of(class: &Class, key: &[u8]) -> Option<EnumCall> {
        if class.kin.kind != ClassKind::Enum {
            return None;
        }
        match key {
            b"cases" => Some(EnumCall::Cases),
            b"from" if class.kin.backing.is_some() => Some(EnumCall::From),
            b"tryfrom" if class.kin.backing.is_some() => Some(EnumCall::TryFrom),
            _ => None,
        }
    }
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Case `i` of enum `class`, made at its first use and kept for the request; one holder of it
    /// is given.
    pub(super) fn enum_case(
        &mut self,
        class: &'static Class,
        i: u32,
        line: u32,
    ) -> Result<Value, Refusal> {
        let place = std::ptr::from_ref(class) as usize;
        if class.kin.backing.is_some() && !self.enums_made.contains(&place) {
            self.make_backed(class, line)?;
        }
        let v = self.made_case(class, &class.cases[i as usize], line)?;
        self.blocks.share(v);
        Ok(v)
    }

    /// The object of `case` of enum `class`, made now where it is not yet, the enum's table of
    /// constants holding it; a backed case's value read first where it is not yet.
    fn made_case(
        &mut self,
        class: &'static Class,
        case: &'static EnumCase,
        line: u32,
    ) -> Result<Value, Refusal> {
        let id = (std::ptr::from_ref(class) as usize, case.konst);
        if let Some(&v) = self.consts.get(&id) {
            return Ok(v);
        }
        let mut props = vec![Some(Slot::Val(Value::Str(Str::Page(&case.name))))];
        if class.kin.backing.is_some() {
            let value = self.case_value(class, case, line)?;
            props.push(Some(Slot::Val(value)));
        }
        let o = Value::Object(self.blocks.new_object(class, props, Home::REQUEST));
        self.consts.insert(id, o);
        Ok(o)
    }

    /// The value of `case` of backed enum `class`, read at its first use and kept: one of the
    /// enum's backing type.
    fn case_value(
        &mut self,
        class: &'static Class,
        case: &'static EnumCase,
        line: u32,
    ) -> Result<Value, Refusal> {
        let id = (std::ptr::from_ref(class) as usize, case.konst);
        if let Some(&v) = self.enum_values.get(&id) {
            return Ok(v);
        }
        let backing = class.kin.backing.expect("a backed enum");
        let x = case.value.as_ref().expect("a backed case's value");
        if self.const_busy.contains(&id) {
            return Err(Refusal::at(
                "an enum case whose value needs itself, an error PHP throws",
                line,
            ));
        }
        self.const_busy.push(id);
        let v = self.eval(x, class, line);
        self.const_busy.pop();
        let v = v?;
        let fits = matches!(
            (backing, v),
            (Backing::Int, Value::Int(_)) | (Backing::Str, Value::Str(_))
        );
        if !fits {
            let mut m = b"Enum case type ".to_vec();
            m.extend_from_slice(type_name(v).as_bytes());
            m.extend_from_slice(b" does not match enum backing type ");
            m.extend_from_slice(backing_word(backing));
            self.blocks.release_temp(v);
            return Err(Refusal::throws(TYPE_ERROR, m, line));
        }
        let v = self.blocks.settle(v, Home::REQUEST);
        self.enum_values.insert(id, v);
        Ok(v)
    }

    /// Every case of backed enum `class`, made in the order it declares them once their values
    /// are read and found each its own, as PHP makes them at the first use of a case's
    /// constant, `from()` or `tryFrom()`.
    fn make_backed(&mut self, class: &'static Class, line: u32) -> Result<(), Refusal> {
        let mut values: Vec<Value> = Vec::with_capacity(class.cases.len());
        for case in &class.cases {
            let v = self.case_value(class, case, line)?;
            if let Some(j) = values
                .iter()
                .position(|&w| identical(&self.blocks, v, w, line).unwrap_or(false))
            {
                let mut m = b"Duplicate value in enum ".to_vec();
                m.extend_from_slice(&class.name);
                m.extend_from_slice(b" for cases ");
                m.extend_from_slice(&class.cases[j].name);
                m.extend_from_slice(b" and ");
                m.extend_from_slice(&case.name);
                return Err(Refusal::throws(ERROR, m, line));
            }
            values.push(v);
        }
        self.enums_made.insert(std::ptr::from_ref(class) as usize);
        for case in &class.cases {
            self.made_case(class, case, line)?;
        }
        Ok(())
    }

    /// `cases()`, `from()` or `tryFrom()` of enum `class`, its arguments on the stack from `at`:
    /// its answer pushed.
    pub(super) fn enum_call(
        &mut self,
        call: EnumCall,
        class: &'static Class,
        at: usize,
        line: u32,
    ) -> Result<(), Refusal> {
        let args: Vec<Value> = self.stack.split_off(at);
        let r = self.enum_answer(call, class, &args, line);
        // What PHP throws in the call it throws inside it, the call the trace's first entry.
        let r = match r {
            Err(r) if r.thrown.is_some() => {
                let inside = (
                    Some((&class.name[..], b"::".as_slice())),
                    call.name(),
                    &args[..],
                );
                let thrown = self.throw_named(r, Some(inside), line);
                for a in args {
                    self.blocks.release_temp(a);
                }
                return thrown;
            }
            r => r,
        };
        for a in args {
            self.blocks.release_temp(a);
        }
        self.stack.push(r?);
        Ok(())
    }

    fn enum_answer(
        &mut self,
        call: EnumCall,
        class: &'static Class,
        args: &[Value],
        line: u32,
    ) -> Result<Value, Refusal> {
        let name = String::from_utf8_lossy(&class.name).into_owned();
        let shown = String::from_utf8_lossy(call.name());
        let want = usize::from(call != EnumCall::Cases);
        if args.len() != want {
            return Err(Refusal::at(
                format!(
                    "{name}::{shown}() with {} arguments, an error PHP throws",
                    args.len()
                ),
                line,
            ));
        }
        // `cases()` makes each case not yet made, in order, without asking whether their values
        // are each their own.
        if call == EnumCall::Cases {
            let mut made = Vec::with_capacity(class.cases.len());
            for case in &class.cases {
                made.push(self.made_case(class, case, line)?);
            }
            let a = self.blocks.new_array(self.blocks.current_block());
            for v in made {
                self.blocks.share(v);
                self.blocks.push(a, v, line)?;
            }
            return Ok(Value::Array(a));
        }
        let backing = class.kin.backing.expect("a backed enum");
        let wrong = |b: &Blocks, v: Value| {
            let ty = match backing {
                Backing::Int => "int",
                Backing::Str => "string|int",
            };
            let mut m = format!("{name}::{shown}(): Argument #1 ($value) must be of type {ty}, ")
                .into_bytes();
            m.extend_from_slice(&type_shown(b, v));
            m.extend_from_slice(b" given");
            Refusal::throws(TYPE_ERROR, m, line)
        };
        // The argument is taken as an `int|string` parameter takes it, then as the enum's type.
        let key = match (backing, args[0]) {
            (Backing::Int, Value::Int(i)) => Value::Int(i),
            (Backing::Int, Value::Bool(b)) => Value::Int(b as i64),
            (Backing::Int, Value::Float(x)) => super::typed::whole(x, false, line)?,
            (Backing::Int, Value::Str(s)) => match numeric(self.blocks.bytes(s)) {
                Numeric::Int(i) => Value::Int(i),
                Numeric::Float(x) => super::typed::whole(x, true, line)?,
                _ => return Err(wrong(&self.blocks, args[0])),
            },
            (Backing::Str, Value::Str(s)) => Value::Str(s),
            (Backing::Str, Value::Int(i)) => Value::Str(
                self.blocks
                    .adopt(self.blocks.current_block(), i.to_string().into_bytes()),
            ),
            (_, Value::Null) => {
                return Err(Refusal::at(
                    format!("{name}::{shown}() given null, a deprecation PHP prints"),
                    line,
                ));
            }
            (Backing::Str, Value::Bool(_) | Value::Float(_)) => {
                return Err(Refusal::at(
                    format!("{name}::{shown}() given a scalar a string enum converts as PHP does"),
                    line,
                ));
            }
            (_, v) => return Err(wrong(&self.blocks, v)),
        };
        let place = std::ptr::from_ref(class) as usize;
        if !self.enums_made.contains(&place) {
            self.make_backed(class, line)?;
        }
        for case in &class.cases {
            let value = self.enum_values[&(place, case.konst)];
            if identical(&self.blocks, key, value, line)? {
                let v = self.made_case(class, case, line)?;
                self.blocks.share(v);
                return Ok(v);
            }
        }
        match call {
            EnumCall::TryFrom => Ok(Value::Null),
            _ => {
                let mut m = match key {
                    Value::Int(i) => i.to_string().into_bytes(),
                    _ => {
                        let mut q = b"\"".to_vec();
                        q.extend_from_slice(self.blocks.bytes(match key {
                            Value::Str(s) => s,
                            _ => unreachable!("an int or a string"),
                        }));
                        q.push(b'"');
                        q
                    }
                };
                m.extend_from_slice(b" is not a valid backing value for enum ");
                m.extend_from_slice(&class.name);
                Err(Refusal::throws(b"ValueError", m, line))
            }
        }
    }
}
