// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! Enums: each case one object for the request, made at its first use and kept by the enum's
//! table of constants; a backed enum's cases all made together at the first use of any, once
//! their values are found to be of the enum's type and each its own. `cases()`, `from()` and
//! `tryFrom()`, the methods PHP gives every enum, are the machine's own.

use super::*;
use crate::compile::{Backing, EnumCase};

/// What a backed enum meets at its first use where a case's value is not of its backing type.
const CASE_TYPE: &str = "an enum case whose value is not of its enum's type, an error PHP throws";

/// What a backed enum meets at its first use where two cases share a value.
const DUPLICATE: &str = "an enum whose cases share a value, an error PHP throws";

/// One of the methods PHP gives every enum, or every backed one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EnumCall {
    Cases,
    From,
    TryFrom,
}

impl EnumCall {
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
        let o = Value::Object(self.blocks.new_object(class, props, 0));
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
            self.blocks.release_temp(v);
            return Err(Refusal::at(CASE_TYPE, line));
        }
        let v = self.blocks.settle(v, 0);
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
            if values
                .iter()
                .any(|&w| identical(&self.blocks, v, w, line).unwrap_or(false))
            {
                return Err(Refusal::at(DUPLICATE, line));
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
        let shown = match call {
            EnumCall::Cases => "cases",
            EnumCall::From => "from",
            EnumCall::TryFrom => "tryFrom",
        };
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
            let a = self.blocks.new_array(self.blocks.depth());
            for v in made {
                self.blocks.share(v);
                self.blocks.push(a, v, line)?;
            }
            return Ok(Value::Array(a));
        }
        let backing = class.kin.backing.expect("a backed enum");
        let wrong = || {
            Refusal::at(
                format!("{name}::{shown}() given a value its enum's type does not take, an error PHP throws"),
                line,
            )
        };
        // The argument is taken as an `int|string` parameter takes it, then as the enum's type.
        let key = match (backing, args[0]) {
            (Backing::Int, Value::Int(i)) => Value::Int(i),
            (Backing::Int, Value::Bool(b)) => Value::Int(b as i64),
            (Backing::Int, Value::Float(x)) => super::typed::whole(x, false, line)?,
            (Backing::Int, Value::Str(s)) => match numeric(self.blocks.bytes(s)) {
                Numeric::Int(i) => Value::Int(i),
                Numeric::Float(x) => super::typed::whole(x, true, line)?,
                _ => return Err(wrong()),
            },
            (Backing::Str, Value::Str(s)) => Value::Str(s),
            (Backing::Str, Value::Int(i)) => {
                Value::Str(self.blocks.adopt(self.blocks.depth(), i.to_string().into_bytes()))
            }
            (_, Value::Null) => {
                return Err(Refusal::at(
                    format!("{name}::{shown}() given null, a deprecation PHP prints"),
                    line,
                ));
            }
            _ => return Err(wrong()),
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
            _ => Err(Refusal::at(
                format!("{name}::from() given a value no case has, an error PHP throws"),
                line,
            )),
        }
    }
}
