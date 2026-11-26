// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! A user function's declared types as its calls meet them: each argument converted to its
//! parameter's type in the mode of the code that calls, a default as the call takes it, each
//! value returned in the mode of the function's own file, and what PHP throws where one does not
//! fit.

use super::*;
use crate::family;
use crate::types::{self, Declared, Fit, Other};

/// What an array a type takes as a callable meets, where it may name a method.
const ARRAY_CALLABLE: &str = "an array passed where a callable is declared";

/// What a string naming a method meets, where a callable is declared.
const METHOD_CALLABLE: &str = "a string naming a method passed where a callable is declared";

/// What a `return` written across lines meets where its value does not fit: PHP names a line of
/// it whp does not read.
const RETURN_LINES: &str = "a typed return written across lines whose value its type does not take";

impl<S: Store + ?Sized> Machine<'_, S> {
    /// `v` as type `t` takes it, from code in strict mode where `strict`, a string it makes made
    /// in block `home`.
    pub(super) fn take(&mut self, t: &Declared, v: Value, strict: bool, home: usize) -> Fit {
        let (classes, functions) = (&self.classes, &self.functions);
        let other = |b: &Blocks, t: &Declared, v: Value| other(classes, functions, b, t, v);
        types::convert(&mut self.blocks, t, v, strict, home, &other)
    }

    /// What the type table asks of the machine for type `t`, of a value its kinds alone do not
    /// decide.
    pub(super) fn other(&self, b: &Blocks, t: &Declared, v: Value) -> Other {
        other(&self.classes, &self.functions, b, t, v)
    }

    /// Converts the first `argc` arguments of the call of `func` just entered, bound in the
    /// block at `scope`, to their parameters' declared types, in strict mode where `strict`, in
    /// order: one taken by reference through its cell. Throws for the first a parameter does not
    /// take, as PHP does, naming the call made from `from` on its line. Gives back whether it
    /// threw.
    pub(super) fn typed_args(
        &mut self,
        page: &'static Page,
        func: &'static Function,
        (scope, argc): (usize, usize),
        strict: bool,
        from: (&'static [u8], u32),
    ) -> Result<bool, Refusal> {
        for n in 0..argc.min(func.types.len()) {
            if func.types[n].is_some() && !self.typed_param(page, func, scope, n, strict, from)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Converts parameter `n` of the call of `func` running in the block at `scope` to its
    /// declared type, in strict mode where `strict`. Gives back whether it took its value; where
    /// it does not, PHP's TypeError is thrown at the parameter, naming the call made from `from`.
    fn typed_param(
        &mut self,
        page: &'static Page,
        func: &'static Function,
        scope: usize,
        n: usize,
        strict: bool,
        (from, called): (&'static [u8], u32),
    ) -> Result<bool, Refusal> {
        let t = func.types[n].as_ref().expect("a typed parameter");
        let name: &'static [u8] = &page.names[func.params[n] as usize];
        let at = At::Var(scope, name);
        let line = func.lines[n];
        let v = self.blocks.var(scope, name).unwrap_or(Value::Null);
        let home = self.blocks.value_home(at);
        match self.take(t, v, strict, home) {
            Fit::Kept => Ok(true),
            Fit::Takes(new) => {
                self.blocks.write(at, new, line)?;
                Ok(true)
            }
            Fit::Refused => {
                let m = format!(
                    "{}(): Argument #{} (${}) must be of type {}, {} given, called in {} on line {called}",
                    func.shown(),
                    n + 1,
                    String::from_utf8_lossy(name),
                    String::from_utf8_lossy(&t.shown()),
                    String::from_utf8_lossy(&types::given(&self.blocks, v)),
                    String::from_utf8_lossy(from),
                );
                self.throw_named(Refusal::throws(TYPE_ERROR, m, line), None, line)?;
                Ok(false)
            }
            Fit::Unrun(what) => Err(Refusal::at(what, line).in_file(&page.path)),
        }
    }

    /// `CheckParam`: the running call's parameter `n`, given its default, converted to its type
    /// in the mode of the call.
    pub(super) fn check_param(&mut self, n: usize) -> Result<(), Refusal> {
        let f = *self.frames.last().expect("a running call");
        let Some((func, _)) = f.func else {
            return Ok(());
        };
        if func.types.get(n).is_none_or(|t| t.is_none()) {
            return Ok(());
        }
        let top = self.frames.len() - 1;
        let caller = (0..top)
            .rev()
            .map(|c| self.frames[c])
            .find(|c| !c.leaving && !(c.unwound && c.kind != FrameKind::Main));
        let from = caller.map_or((&b""[..], 0), |c| {
            (&c.page.path[..], c.code.lines[c.pc.saturating_sub(1)])
        });
        self.typed_param(f.page, func, f.scope, n, f.strict_call, from)?;
        Ok(())
    }

    /// `Returned`: the value on the stack, about to be returned by the running function,
    /// converted to its declared return type in the mode of the function's own file. Where it
    /// does not fit, PHP's TypeError is thrown at the `return`; where that is written across
    /// lines, whp refuses.
    pub(super) fn returned(&mut self, across: bool, line: u32) -> Result<(), Refusal> {
        let f = *self.frames.last().expect("a running call");
        let Some((func, _)) = f.func else {
            return Ok(());
        };
        let Some(t) = &func.ret else {
            return Ok(());
        };
        let v = self.top();
        match self.take(t, v, f.page.strict, f.scope) {
            Fit::Kept => Ok(()),
            Fit::Takes(new) => {
                let old = self.stack.pop().expect("a value returned");
                self.blocks.release_temp(old);
                self.stack.push(new);
                Ok(())
            }
            Fit::Refused if across => Err(Refusal::at(RETURN_LINES, line)),
            Fit::Refused => {
                let m = format!(
                    "{}(): Return value must be of type {}, {} returned",
                    func.shown(),
                    String::from_utf8_lossy(&t.shown()),
                    String::from_utf8_lossy(&types::given(&self.blocks, v)),
                );
                Err(Refusal::throws(TYPE_ERROR, m, line))
            }
            Fit::Unrun(what) => Err(Refusal::at(what, line)),
        }
    }

    /// `OffTheEnd`: what PHP throws where the running function runs off its end: one declared
    /// `never` must not, where `never`, and one of any other type but `void` returns none.
    pub(super) fn off_the_end(&mut self, never: bool, line: u32) -> Result<(), Refusal> {
        let f = *self.frames.last().expect("a running call");
        let Some((func, _)) = f.func else {
            return Ok(());
        };
        let m = match (never, &func.ret) {
            (true, _) => format!(
                "{}(): never-returning function must not implicitly return",
                func.shown()
            ),
            (false, Some(t)) => format!(
                "{}(): Return value must be of type {}, none returned",
                func.shown(),
                String::from_utf8_lossy(&t.shown())
            ),
            (false, None) => return Ok(()),
        };
        Err(Refusal::throws(TYPE_ERROR, m, line))
    }
}

/// What the type table asks of the machine whose classes and functions these are, for type `t`:
/// whether an object is of a class `t` names or a callable, and whether a string or an array names
/// a function `t` takes as a callable.
fn other(
    classes: &HashMap<&'static [u8], (&'static Class, u32, &'static Page)>,
    functions: &HashMap<&'static [u8], (&'static Page, &'static Function)>,
    b: &Blocks,
    t: &Declared,
    v: Value,
) -> Other {
    let find = |key: &[u8]| -> Option<&'static Class> {
        match classes.get(key) {
            Some(&(c, _, _)) => Some(c),
            None if key == b"stdclass" => Some(&STD_CLASS),
            None => crate::throwables::class(key),
        }
    };
    match v {
        Value::Object(o) => {
            let c = b.class_of(o);
            if t.classes.iter().any(|(_, k)| family::is_a(&find, c, k)) {
                return Other::Yes;
            }
            if t.has(types::CALLABLE) && c.table.iter().any(|m| &*m.key == b"__invoke") {
                return Other::Yes;
            }
            Other::No
        }
        Value::Str(s) => {
            let name = b.bytes(s);
            let name = name.strip_prefix(b"\\").unwrap_or(name);
            if name.windows(2).any(|w| w == b"::") {
                return Other::Unrun(METHOD_CALLABLE);
            }
            let key = name.to_ascii_lowercase();
            match functions.contains_key(&key[..]) || builtins::php_has(&key) {
                true => Other::Yes,
                false => Other::No,
            }
        }
        Value::Array(a) => {
            let items = b.entries(a);
            match items[..] {
                [(Key::Int(0), Value::Str(c)), (Key::Int(1), Value::Str(_))] => {
                    let class = b.bytes(c);
                    let class = class.strip_prefix(b"\\").unwrap_or(class);
                    match find(&class.to_ascii_lowercase()) {
                        None => Other::No,
                        Some(_) => Other::Unrun(ARRAY_CALLABLE),
                    }
                }
                [(Key::Int(0), Value::Object(_)), (Key::Int(1), Value::Str(_))] => {
                    Other::Unrun(ARRAY_CALLABLE)
                }
                _ => Other::No,
            }
        }
        _ => Other::No,
    }
}
