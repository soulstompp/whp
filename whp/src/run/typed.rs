// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! Properties that keep to their declaration as they are written: a typed one takes a value of
//! its type, converted as a call outside strict types converts an argument; a `readonly` one is
//! written once, from code that may set it; one declared `private(set)` or `protected(set)` is
//! written only from code that reaches that far.

use super::*;
use crate::compile::{PropType, TypeOf};
use crate::family;
use crate::parse::Visibility;

/// What a value a property's type does not take meets.
pub(super) const NOT_ITS_TYPE: &str = "a value a typed property does not take, an error PHP throws";

/// What reading a typed property not yet written meets.
pub(super) const NOT_INITIALIZED: &str =
    "a typed property read before it is written, an error PHP throws";

/// What a second write to a `readonly` property meets.
const READONLY_WRITTEN: &str = "a write to a readonly property already written, an error PHP throws";

/// What a write from code that may not set a property meets.
const OUT_OF_SET_REACH: &str =
    "a write to a property from outside who may set it, an error PHP throws";

/// What a write into an array a `readonly` property holds meets.
const READONLY_INSIDE: &str =
    "a write inside a readonly property's value, an error PHP throws";

/// What a reference meets to a typed static property, a property typed with a class, or one
/// declared `private(set)` or `protected(set)`.
pub(super) const GUARDED_REF: &str =
    "a reference to a static typed, class-typed or asymmetric property";

/// What a reference to a `readonly` property meets.
const READONLY_REF: &str = "a reference to a readonly property, which PHP throws for or takes";

/// How a write reaches a property.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reach {
    /// The property is given a value: by `=`, a compound assignment, `++` or `--`.
    Assign,
    /// The value it holds is written into: an element of its array, a byte of its string.
    Through,
    /// It is unset.
    Unset,
}

/// What a property's declaration asks of a write: its type, whether it is `readonly`, who may set
/// it, the classes it belongs to, and whether it holds a value now.
pub(super) struct Guard {
    pub ty: Option<&'static PropType>,
    pub readonly: bool,
    pub set_vis: Option<Visibility>,
    pub owner: &'static [u8],
    pub root: &'static [u8],
    pub set: bool,
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// What the declaration of the property at `at` asks of a write, where it asks anything: a
    /// declared property of an object, or a class's static property.
    pub(super) fn guard(&self, at: At) -> Option<Guard> {
        match at {
            At::Declared(o, i) => {
                let class = self.blocks.class_of(o);
                let info = &class.info[i as usize];
                if info.ty.is_none() && !info.readonly && info.set_vis.is_none() {
                    return None;
                }
                Some(Guard {
                    ty: info.ty.as_ref(),
                    readonly: info.readonly,
                    set_vis: info.set_vis,
                    owner: &info.owner,
                    root: &info.root,
                    set: self.blocks.slot(at).is_some(),
                })
            }
            At::Elem(a, Key::Str(name)) if !self.static_owner.is_empty() => {
                let class = *self.static_owner.get(&a)?;
                let bytes = self.blocks.bytes(name);
                let s = class.statics.iter().find(|s| *s.name == *bytes)?;
                s.ty.as_ref()?;
                Some(Guard {
                    ty: s.ty.as_ref(),
                    readonly: false,
                    set_vis: s.set_vis,
                    owner: &class.key,
                    root: &class.key,
                    set: self.blocks.slot(at).is_some(),
                })
            }
            _ => None,
        }
    }

    /// Whether a reference may be taken to the property at `at`: one typed with a scalar type, an
    /// array, `object` or `mixed` keeps its type through the reference; a `readonly` one, a typed
    /// static one, one typed with a class, and one `private(set)` or `protected(set)` are refused.
    pub(super) fn check_ref(&self, at: At, line: u32) -> Result<(), Refusal> {
        let Some(g) = self.guard(at) else {
            return Ok(());
        };
        if g.readonly {
            return Err(Refusal::at(READONLY_REF, line));
        }
        let class_typed = g.ty.is_some_and(|t| matches!(t.of, TypeOf::Class(_)));
        if !matches!(at, At::Declared(..)) || g.set_vis.is_some() || class_typed {
            return Err(Refusal::at(GUARDED_REF, line));
        }
        Ok(())
    }

    /// Whether the running code may set a property its guard `g` names.
    fn may_set(&self, g: &Guard) -> bool {
        let Some(vis) = g.set_vis else {
            return true;
        };
        let find = |k: &[u8]| self.declared_class(k);
        family::reaches(&find, self.scope_class(), vis, g.owner, g.root)
    }

    /// Checks a write of kind `how` to the property at `at` against its declaration.
    pub(super) fn check_write(&self, at: At, how: Reach, line: u32) -> Result<(), Refusal> {
        let Some(g) = self.guard(at) else {
            return Ok(());
        };
        if !self.may_set(&g) {
            return Err(Refusal::at(OUT_OF_SET_REACH, line));
        }
        if g.readonly {
            match how {
                // A copy `clone` is making may set each of its readonly properties once more.
                Reach::Assign if g.set && self.reopens(at) => {}
                Reach::Assign | Reach::Unset if g.set => {
                    return Err(Refusal::at(READONLY_WRITTEN, line));
                }
                Reach::Through => return Err(Refusal::at(READONLY_INSIDE, line)),
                _ => {}
            }
        }
        Ok(())
    }

    /// `v`, with the caller's holder of it, as the property at `at` takes it from the running
    /// code: converted to its type, where it has one. Gives back the value to write, with that
    /// holder.
    pub(super) fn fit_at(&mut self, at: At, v: Value, line: u32) -> Result<Value, Refusal> {
        self.check_write(at, Reach::Assign, line)?;
        if self.guard(at).is_some_and(|g| g.readonly && g.set) {
            self.reopen(at);
        }
        let v = match self.guard(at).and_then(|g| g.ty) {
            Some(ty) => {
                let home = self.blocks.value_home(at);
                // Only a scalar is converted, and a scalar holds nothing to let go of.
                self.fit(ty, v, home, line)?
            }
            None => v,
        };
        // Through a reference a typed property holds, the value is converted as it takes it.
        self.blocks.fit_for(at, v, line)
    }

    /// Whether a typed property's slot at `at`, unset or null, may be made an array by a write
    /// into it.
    pub(super) fn takes_array(&self, at: At) -> bool {
        self.guard(at)
            .and_then(|g| g.ty)
            .is_none_or(|t| matches!(t.of, TypeOf::Array | TypeOf::Mixed))
    }

    /// `v` as a property of type `t` takes it, a string made in block `home`: a value of the
    /// type as it is, and a scalar converted as PHP converts an argument outside strict types.
    /// What PHP throws for, deprecates or warns about is refused.
    pub(super) fn fit(
        &mut self,
        t: &PropType,
        v: Value,
        home: usize,
        line: u32,
    ) -> Result<Value, Refusal> {
        let classes = &self.classes;
        let find = |key: &[u8]| -> Option<&'static Class> {
            match classes.get(key) {
                Some(&(c, _, _)) => Some(c),
                None if key == b"stdclass" => Some(&STD_CLASS),
                None => crate::throwables::class(key),
            }
        };
        let is_a = |b: &Blocks, o: ObjRef, k: &[u8]| family::is_a(&find, b.class_of(o), k);
        fit_value(&mut self.blocks, t, v, home, line, &is_a)
    }
}

/// `v` as a property of type `t` takes it, a string made in block `home`: a value of the type
/// as it is, and a scalar converted as PHP converts an argument outside strict types. `is_a`
/// says whether an object is of the class a lowercased name names. What PHP throws for,
/// deprecates or warns about is refused.
pub(crate) fn fit_value(
    b: &mut Blocks,
    t: &PropType,
    v: Value,
    home: usize,
    line: u32,
    is_a: &dyn Fn(&Blocks, ObjRef, &[u8]) -> bool,
) -> Result<Value, Refusal> {
    let wrong = || Refusal::at(NOT_ITS_TYPE, line);
    let nan = || Refusal::at("NAN written to a typed property, a warning PHP prints", line);
    Ok(match (v, &t.of) {
        (Value::Null, _) if t.nullable => v,
        (_, TypeOf::Mixed) => v,
        (Value::Null, _) => return Err(wrong()),
        (Value::Int(_), TypeOf::Int)
        | (Value::Float(_), TypeOf::Float)
        | (Value::Str(_), TypeOf::Str)
        | (Value::Bool(_), TypeOf::Bool)
        | (Value::Array(_), TypeOf::Array)
        | (Value::Object(_), TypeOf::Object) => v,
        (Value::Object(o), TypeOf::Class(k)) => match is_a(b, o, k) {
            true => v,
            false => return Err(wrong()),
        },
        (Value::Bool(x), TypeOf::Int) => Value::Int(x as i64),
        (Value::Float(x), TypeOf::Int) => whole(x, false, line)?,
        (Value::Str(s), TypeOf::Int) => match numeric(b.bytes(s)) {
            Numeric::Int(i) => Value::Int(i),
            Numeric::Float(x) => whole(x, true, line)?,
            _ => return Err(wrong()),
        },
        (Value::Int(i), TypeOf::Float) => Value::Float(i as f64),
        (Value::Bool(x), TypeOf::Float) => Value::Float(x as i64 as f64),
        (Value::Str(s), TypeOf::Float) => match numeric(b.bytes(s)) {
            Numeric::Int(i) => Value::Float(i as f64),
            Numeric::Float(x) => Value::Float(x),
            _ => return Err(wrong()),
        },
        (Value::Float(x), TypeOf::Str) if x.is_nan() => return Err(nan()),
        (Value::Int(_) | Value::Float(_) | Value::Bool(_), TypeOf::Str) => {
            match text_piece(b, v, line)? {
                Piece::Str(s) => Value::Str(s),
                Piece::Text(t) => Value::Str(b.adopt(home, t.bytes().to_vec())),
            }
        }
        (Value::Float(x), TypeOf::Bool) if x.is_nan() => return Err(nan()),
        (Value::Int(_) | Value::Float(_) | Value::Str(_), TypeOf::Bool) => {
            Value::Bool(truthy(b, v, line)?)
        }
        (Value::Object(_), TypeOf::Str) => {
            return Err(Refusal::at(
                "an object written to a string property, which PHP converts or throws for",
                line,
            ));
        }
        _ => return Err(wrong()),
    })
}

/// A float, or a numeric string read as one, as a typed place takes it for an int: a whole one
/// in the int range as that int. One with a fraction PHP deprecates; one past the range, NAN and
/// the infinities PHP throws for.
pub(super) fn whole(x: f64, from_string: bool, line: u32) -> Result<Value, Refusal> {
    const LIMIT: f64 = 9_223_372_036_854_775_808.0;
    if !x.is_finite() || x >= LIMIT || x < -LIMIT {
        return Err(Refusal::at(
            "a float past the int range taken as an int, an error PHP throws",
            line,
        ));
    }
    if x.fract() != 0.0 {
        return Err(Refusal::at(
            match from_string {
                true => "a numeric string with a fraction taken as an int, a deprecation PHP prints",
                false => "a float with a fraction taken as an int, a deprecation PHP prints",
            },
            line,
        ));
    }
    Ok(Value::Int(x as i64))
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// `v` as a class constant of type `t` takes it: a value of its type, an int for a float
    /// constant becoming the float. Anything else PHP throws for.
    pub(super) fn fit_const(&self, t: &PropType, v: Value, line: u32) -> Result<Value, Refusal> {
        let fits = match (v, &t.of) {
            (Value::Null, _) => t.nullable || t.of == TypeOf::Mixed,
            (_, TypeOf::Mixed) => true,
            (Value::Int(i), TypeOf::Float) => return Ok(Value::Float(i as f64)),
            (Value::Int(_), TypeOf::Int)
            | (Value::Float(_), TypeOf::Float)
            | (Value::Str(_), TypeOf::Str)
            | (Value::Bool(_), TypeOf::Bool)
            | (Value::Array(_), TypeOf::Array)
            | (Value::Object(_), TypeOf::Object) => true,
            (Value::Object(o), TypeOf::Class(k)) => {
                let find = |key: &[u8]| self.declared_class(key);
                family::is_a(&find, self.blocks.class_of(o), k)
            }
            _ => false,
        };
        match fits {
            true => Ok(v),
            false => Err(Refusal::at(
                "a value a typed class constant does not take, an error PHP throws",
                line,
            )),
        }
    }
}
