// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The constants that are not a class's: those a page declares, by `const` or `define()`, each
//! kept for the request by its key (its namespace part lowercased, its last part as written),
//! and PHP's own, as the request's host gives them. An unqualified name in a namespace reads the
//! namespace's constant, or else the global one; `true`, `false` and `null` are any case.

use super::*;
use crate::builtins::PhpValue;
use crate::compile::{CONST_FELL_BACK, CONST_OBJECT, const_key};

/// What PHP throws for a constant no one declared, by its full name as written: up to a NUL
/// byte, where PHP's message ends.
fn undefined(spelled: &[u8], line: u32) -> Refusal {
    let mut m = b"Undefined constant \"".to_vec();
    m.extend_from_slice(spelled.split(|&c| c == 0).next().unwrap_or_default());
    m.push(b'"');
    Refusal::throws(ERROR, m, line)
}

/// The constant each page that halts has of its own, and no page may declare.
const HALT_OFFSET: &[u8] = b"__COMPILER_HALT_OFFSET__";

/// The value of one of PHP's constants.
fn php_value(v: &'static PhpValue) -> Value {
    match v {
        PhpValue::Int(n) => Value::Int(*n),
        PhpValue::Float(x) => Value::Float(*x),
        PhpValue::Str(s) => Value::Str(Str::Page(s)),
        PhpValue::Bool(b) => Value::Bool(*b),
        PhpValue::Null | PhpValue::Resource => Value::Null,
    }
}

/// `true`, `false` or `null`, in any case.
fn literal(name: &[u8]) -> Option<Value> {
    match name.to_ascii_lowercase().as_slice() {
        b"true" => Some(Value::Bool(true)),
        b"false" => Some(Value::Bool(false)),
        b"null" => Some(Value::Null),
        _ => None,
    }
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// What reading the constant of key `key` meets where a plugin declares it deprecated: PHP's
    /// notice, refused by name.
    fn plugin_deprecated(&self, key: &[u8], line: u32) -> Result<(), Refusal> {
        match self.plugins.and_then(|h| h.deprecated_constant(key)) {
            Some(said) => Err(Refusal::at(crate::plugin::deprecation(said), line)),
            None => Ok(()),
        }
    }

    /// Whether the request is served, where PHP's server gives its own constants.
    fn served_constants(&self) -> bool {
        matches!(self.host, Host::Served(_))
    }

    /// The global constant `name`: the page's own, or PHP's, `true`, `false` and `null` in any
    /// case. One holder of it is given. None where no one has it.
    fn global_constant(&mut self, name: &[u8], line: u32) -> Option<Result<Value, Refusal>> {
        if let Some(&v) = self.constants.get(name) {
            self.blocks.share(v);
            return Some(Ok(v));
        }
        if let Some(v) = literal(name) {
            return Some(Ok(v));
        }
        Some(
            match builtins::php_constant(name, self.served_constants())? {
                // A constant PHP deprecates raises its deprecation each time it is read.
                Ok(v) => match builtins::php_deprecation(name) {
                    Some(said) => self
                        .raise_error(super::errors::E_DEPRECATED, said.as_bytes(), line)
                        .map(|()| php_value(v)),
                    None => Ok(php_value(v)),
                },
                Err(why) => Err(Refusal::at(why, line)),
            },
        )
    }

    /// The constant `key` names, read in `page` (none where a class's constant expression reads
    /// it): the page's own by its key, or, for a global name, PHP's; where `global` names the
    /// global constant of an unqualified name in a namespace, that one where the namespace has
    /// none, the fall-back kept for the request. One holder of it is given. A name no one has
    /// PHP throws for, as `spelled`.
    pub(super) fn read_constant(
        &mut self,
        page: Option<&Page>,
        key: &'static [u8],
        global: Option<&'static [u8]>,
        spelled: &[u8],
        line: u32,
    ) -> Result<Value, Refusal> {
        if let Some(&v) = self.constants.get(key) {
            self.plugin_deprecated(key, line)?;
            if global.is_some()
                && let Some(page) = page
            {
                self.shared_const_lookup(page, key, line)?;
            }
            self.blocks.share(v);
            return Ok(v);
        }
        match global {
            Some(g) => {
                if let Some(v) = self.global_constant(g, line) {
                    self.const_fell_back.insert(key);
                    return v;
                }
            }
            None if !key.contains(&b'\\') => {
                if let Some(v) = self.global_constant(key, line) {
                    return v;
                }
            }
            None => {}
        }
        Err(undefined(spelled, line))
    }

    /// Declares the constant `key` with `v`, one holder of which it takes. Where a constant by
    /// that key stands already, the page's or PHP's own, PHP warns and keeps it, and this gives
    /// back false. Refused where a read of its name in its namespace fell back to the global one,
    /// and where its value is or holds an object or a reference.
    pub(super) fn declare_constant(
        &mut self,
        key: &[u8],
        v: Value,
        line: u32,
    ) -> Result<bool, Refusal> {
        if self.const_fell_back.contains(key) {
            return Err(Refusal::at(CONST_FELL_BACK, line));
        }
        let mut stands = self.constants.contains_key(key);
        if !stands && !key.contains(&b'\\') {
            stands = key == HALT_OFFSET
                || literal(key).is_some()
                || builtins::php_defines(key, self.served_constants())
                    .map_err(|why| Refusal::at(why, line))?;
        }
        if stands {
            let text = [
                &b"Constant "[..],
                key,
                b" already defined, this will be an error in PHP 9",
            ]
            .concat();
            self.raise_error(errors::E_WARNING, &text, line)?;
            self.blocks.release_temp(v);
            return Ok(false);
        }
        if !self.plain_constant(v) {
            return Err(Refusal::at(CONST_OBJECT, line));
        }
        let v = self.blocks.settle(v, Home::REQUEST);
        self.constants.insert(key.into(), v);
        Ok(true)
    }

    /// Whether `v` holds no object and no reference, at any depth.
    fn plain_constant(&self, v: Value) -> bool {
        let mut todo = vec![v];
        while let Some(v) = todo.pop() {
            match v {
                Value::Object(_) => return false,
                Value::Array(r) => {
                    for (_, s) in self.blocks.slots(r) {
                        match s {
                            Slot::Val(v) => todo.push(v),
                            Slot::Ref(_) => return false,
                        }
                    }
                }
                _ => {}
            }
        }
        true
    }

    /// `define($name, $value)`, its name a full name as given, a leading `\` and all.
    pub(super) fn define(&mut self, args: &[Value], line: u32) -> Result<Value, Refusal> {
        let (s, v) = match args {
            [Value::Str(s), v] => (*s, *v),
            [Value::Str(s), v, Value::Bool(false)] => (*s, *v),
            [Value::Str(_), _, _] => {
                return Err(Refusal::at(
                    "define() asked for a constant of any case, which PHP warns about",
                    line,
                ));
            }
            _ => {
                return Err(Refusal::at(
                    "define() given a name other than a string",
                    line,
                ));
            }
        };
        let name = self.blocks.bytes(s).to_vec();
        if name.windows(2).any(|w| w == b"::") {
            return Err(Refusal::throws(
                b"ValueError",
                "define(): Argument #1 ($constant_name) cannot be a class constant",
                line,
            ));
        }
        self.blocks.share(v);
        let declared = self.declare_constant(&const_key(&name), v, line)?;
        Ok(Value::Bool(declared))
    }

    /// `constant($name)`, or `defined($name)` where `defined`, of a constant that is not a
    /// class's: its name a full name, one leading `\` dropped.
    pub(super) fn constant_by_name(
        &mut self,
        bytes: &[u8],
        defined: bool,
        line: u32,
    ) -> Result<Value, Refusal> {
        let name = bytes.strip_prefix(b"\\").unwrap_or(bytes);
        let key = const_key(name);
        // The offset of the data after the calling page's `__halt_compiler();`, where it halts.
        // What `defined()` says of it there hangs on how and where its name is written.
        if name == HALT_OFFSET {
            let halt = self.frames.last().and_then(|f| f.page.halt);
            match (defined, halt) {
                (true, Some(_)) => {
                    return Err(Refusal::at(
                        "defined() asking after __COMPILER_HALT_OFFSET__ in a page that halts",
                        line,
                    ));
                }
                (true, None) => return Ok(Value::Bool(false)),
                (false, Some(offset)) => return Ok(Value::Int(offset)),
                (false, None) => {}
            }
        }
        if let Some(&v) = self.constants.get(&key[..]) {
            if defined {
                return Ok(Value::Bool(true));
            }
            self.plugin_deprecated(&key, line)?;
            self.blocks.share(v);
            return Ok(v);
        }
        if !name.contains(&b'\\') {
            if defined {
                if literal(name).is_some() {
                    return Ok(Value::Bool(true));
                }
                // A constant of an extension whp lacks is none, by whp's own truth.
                if builtins::php_lacks(name) {
                    return Ok(Value::Bool(false));
                }
                return match builtins::php_defines(name, self.served_constants()) {
                    Ok(b) => Ok(Value::Bool(b)),
                    Err(why) => Err(Refusal::at(why, line)),
                };
            }
            if let Some(v) = self.global_constant(name, line) {
                return v;
            }
        }
        if defined {
            return Ok(Value::Bool(false));
        }
        Err(undefined(name, line))
    }
}
