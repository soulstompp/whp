// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! A user function's declared types as its calls meet them: each argument converted to its
//! parameter's type in the mode of the code that calls, a default as the call takes it, each
//! value returned in the mode of the function's own file, and what PHP throws where one does not
//! fit.

use super::*;
use crate::family;
use crate::parse::Visibility;
use crate::types::{self, Decided, Declared, Fit, Other};

/// What a method a callable names meets, where the method's reach decides: checked from a
/// method, or one PHP reaches only through `__call` or `__callStatic`.
const METHOD_CALLABLE: &str = "a callable naming a method that only a class's scope could reach";

/// What a callable naming its method as `Class::method` meets, which PHP deprecates.
const NAMED_METHOD: &str = "a callable naming its method as Class::method (PHP deprecates)";

/// What the type table asks of the machine, borrowed apart from its blocks: its classes and
/// functions, and the running call's classes.
pub(super) struct Asker<'a> {
    classes: &'a HashMap<&'static [u8], (&'static Class, u32, &'static Page)>,
    functions: &'a HashMap<&'static [u8], (&'static Page, &'static Function)>,
    /// The class `static` names, and the class whose method runs.
    called: Option<&'static Class>,
    scope: Option<&'static Class>,
    /// The process's settings, whose `disable_functions` takes functions away.
    process: &'static crate::ini::Process,
}

/// What the type table asks of the machine whose classes, functions and frames these are, in its
/// innermost call, in a process with `process`'s settings.
pub(super) fn asker<'a>(
    classes: &'a HashMap<&'static [u8], (&'static Class, u32, &'static Page)>,
    functions: &'a HashMap<&'static [u8], (&'static Page, &'static Function)>,
    frames: &'a [Frame],
    process: &'static crate::ini::Process,
) -> Asker<'a> {
    let f = frames.last();
    Asker {
        classes,
        functions,
        called: f.and_then(|f| f.called),
        scope: f.and_then(|f| f.class),
        process,
    }
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// `v` as type `t` takes it, from code in strict mode where `strict`, a string it makes made
    /// in block `home`.
    pub(super) fn take(&mut self, t: &Declared, v: Value, strict: bool, home: Home) -> Fit {
        let process = self.process_settings();
        let ask = asker(&self.classes, &self.functions, &self.frames, process);
        let other = |b: &Blocks, t: &Declared, v: Value| ask.other(b, t, v);
        types::convert(&mut self.blocks, t, v, strict, home, &other)
    }

    /// What the type table asks of the machine for type `t`, of a value its kinds alone do not
    /// decide.
    pub(super) fn other(&self, b: &Blocks, t: &Declared, v: Value) -> Other {
        let process = self.process_settings();
        asker(&self.classes, &self.functions, &self.frames, process).other(b, t, v)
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
        (scope, argc): (Home, usize),
        strict: bool,
        from: (&'static [u8], u32),
        gaps: &[u32],
    ) -> Result<bool, Refusal> {
        let fixed = func.params.len() - usize::from(func.variadic);
        for n in 0..argc.min(fixed) {
            if func.types[n].is_some()
                && !gaps.contains(&(n as u32))
                && !self.typed_param(page, func, scope, n, strict, from)?
            {
                return Ok(true);
            }
        }
        if func.variadic && func.types[fixed].is_some() {
            return self.typed_variadic(page, func, (scope, argc), strict, from);
        }
        Ok(false)
    }

    /// Converts each argument the variadic parameter of the call of `func` running in the block
    /// at `scope` collected to its declared type, in strict mode where `strict`, in order. Where
    /// one does not fit, PHP's TypeError is thrown at the parameter, naming its position among
    /// the call's `argc` arguments by position, each passed by name as the one after them and
    /// after the parameters before the variadic, and the call made from `from`. Gives back whether it threw.
    fn typed_variadic(
        &mut self,
        page: &'static Page,
        func: &'static Function,
        (scope, argc): (Home, usize),
        strict: bool,
        (from, called): (&'static [u8], u32),
    ) -> Result<bool, Refusal> {
        let fixed = func.params.len() - 1;
        let t = func.types[fixed].as_ref().expect("a typed parameter");
        let name: &'static [u8] = &page.names[func.params[fixed] as usize];
        let line = func.lines[fixed];
        let Some(Value::Array(a)) = self.blocks.var(scope, name) else {
            unreachable!("a variadic parameter's array")
        };
        for (i, (k, v)) in self.blocks.entries(a).into_iter().enumerate() {
            let position = match k {
                Key::Int(_) => fixed + i + 1,
                Key::Str(_) => argc.max(fixed) + 1,
            };
            let at = At::Elem(a, k);
            let home = self.blocks.value_home(at);
            match self.take(t, v, strict, home) {
                Fit::Kept => {}
                Fit::Takes(new) => self.blocks.write(at, new, line)?,
                Fit::Refused => {
                    let m = format!(
                        "{}(): Argument #{} must be of type {}, {} given, called in {} on line {called}",
                        func.shown(),
                        position,
                        String::from_utf8_lossy(&t.shown()),
                        String::from_utf8_lossy(&types::given(&self.blocks, v)),
                        String::from_utf8_lossy(from),
                    );
                    self.throw_named(Refusal::throws(TYPE_ERROR, m, line), None, line)?;
                    return Ok(true);
                }
                Fit::Unrun(what) => return Err(Refusal::at(what, line).in_file(&page.path)),
            }
        }
        Ok(false)
    }

    /// Converts parameter `n` of the call of `func` running in block `scope` to its declared
    /// type, in strict mode where `strict`. Gives back whether it took its value; where it does
    /// not, PHP's TypeError is thrown at the parameter, naming the call made from `from`.
    fn typed_param(
        &mut self,
        page: &'static Page,
        func: &'static Function,
        scope: Home,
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

    /// Before a call of a user function or method, its `argc` arguments on the stack, from code
    /// outside strict mode: where a parameter takes the string of an object with `__toString`,
    /// that `__toString` called as [`Machine::own_text`] calls it, the parameters in order, none
    /// past one that does not take its argument. Gives back whether it was one.
    pub(super) fn own_text_typed(&mut self, argc: usize, line: u32) -> Result<bool, Refusal> {
        let func = match self.pending.last().map(|p| &p.callee) {
            Some(
                Callee::Own(_, f)
                | Callee::Method(_, f)
                | Callee::Static { func: f, .. }
                | Callee::Closure(_, f, _),
            ) => *f,
            _ => return Ok(false),
        };
        if self.strict_here() || func.types.iter().all(Option::is_none) {
            return Ok(false);
        }
        let (gaps, named) = self.laid_out();
        if named {
            return Ok(false);
        }
        let gaps = gaps.to_vec();
        let at = self.stack.len() - argc;
        let fixed = func.params.len() - usize::from(func.variadic);
        for n in 0..argc.min(fixed) {
            let Some(t) = &func.types[n] else {
                continue;
            };
            if gaps.contains(&(n as u32)) {
                continue;
            }
            if func.by_ref[n] {
                return Ok(false);
            }
            let v = self.stack[at + n];
            let other = |b: &Blocks, t: &Declared, v: Value| self.other(b, t, v);
            match types::decide(&self.blocks, t, v, false, &other) {
                Decided::Unrun(types::TO_STRING) => return self.own_text(argc - 1 - n, line),
                Decided::Kept | Decided::Takes(_) | Decided::Text(_) => {}
                Decided::Refused | Decided::Unrun(_) => return Ok(false),
            }
        }
        Ok(false)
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
            // An object with `__toString` a return's type takes as its string, outside strict
            // mode, gives its string in its place, the return checked again.
            Fit::Unrun(types::TO_STRING) if self.own_text(0, line)? => Ok(()),
            Fit::Refused if across => Err(Refusal::at(types::RETURN_LINES, line)),
            Fit::Refused => {
                let called = f.called.map_or(&b"static"[..], |c| &c.name[..]);
                let m = format!(
                    "{}(): Return value must be of type {}, {} returned",
                    func.shown(),
                    String::from_utf8_lossy(&t.shown_as(called)),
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
                String::from_utf8_lossy(&t.shown_as(f.called.map_or(&b"static"[..], |c| &c.name[..])))
            ),
            (false, None) => return Ok(()),
        };
        Err(Refusal::throws(TYPE_ERROR, m, line))
    }
}

impl Asker<'_> {
    /// The class lowercased `key` names: one declared so far, `stdClass`, or one of PHP's
    /// throwables.
    fn find(&self, key: &[u8]) -> Option<&'static Class> {
        match self.classes.get(key) {
            Some(&(c, _, _)) => Some(c),
            None if key == b"stdclass" => Some(&STD_CLASS),
            None => crate::throwables::class(key),
        }
    }

    /// What the type table asks for type `t`: whether an object is of a class `t` names, of each
    /// class of an intersection it names, of the class `static` names, or a callable; and whether
    /// a string or an array names a function or a method `t` takes as a callable.
    pub(super) fn other(&self, b: &Blocks, t: &Declared, v: Value) -> Other {
        let find = |key: &[u8]| self.find(key);
        match v {
            Value::Object(o) => {
                let c = b.class_of(o);
                let of = |k: &[u8]| family::is_a(&find, c, k);
                if t.classes.iter().any(|(_, k)| of(k))
                    || t.groups.iter().any(|(_, g)| g.iter().all(|(_, k)| of(k)))
                    || (t.has(types::STATIC) && self.called.is_some_and(|s| of(&s.key)))
                {
                    return Other::Yes;
                }
                if t.has(types::CALLABLE) && c.table.iter().any(|m| &*m.key == b"__invoke") {
                    return Other::Yes;
                }
                Other::No
            }
            Value::Str(s) => {
                let name = b.bytes(s);
                if let Some(at) = name.windows(2).position(|w| w == b"::") {
                    let (class, method) = (&name[..at], &name[at + 2..]);
                    if method.windows(2).any(|w| w == b"::") {
                        return Other::No;
                    }
                    return self.method_callable(class, None, method);
                }
                let name = name.strip_prefix(b"\\").unwrap_or(name);
                let key = name.to_ascii_lowercase();
                let builtin =
                    builtins::php_has(&key) && !self.process.disabled(&key);
                match self.functions.contains_key(&key[..]) || builtin {
                    true => Other::Yes,
                    false => Other::No,
                }
            }
            Value::Array(a) => {
                let items = b.entries(a);
                match items[..] {
                    [(Key::Int(0), Value::Str(c)), (Key::Int(1), Value::Str(m))] => {
                        self.method_callable(b.bytes(c), None, b.bytes(m))
                    }
                    [(Key::Int(0), Value::Object(o)), (Key::Int(1), Value::Str(m))] => {
                        self.method_callable(&[], Some(b.class_of(o)), b.bytes(m))
                    }
                    _ => Other::No,
                }
            }
            _ => Other::No,
        }
    }

    /// Whether the method named `method` of the class named `class`, or of an object's class
    /// `object`, is a callable from the scope of the function the type belongs to: a public one,
    /// static where named through the class; one `__call` or `__callStatic` takes in its place;
    /// none where the class is not known. What only a class's scope decides is refused by name.
    fn method_callable(
        &self,
        class: &[u8],
        object: Option<&'static Class>,
        method: &[u8],
    ) -> Other {
        if method.windows(2).any(|w| w == b"::") {
            return Other::Unrun(NAMED_METHOD);
        }
        let c = match object {
            Some(c) => c,
            None => {
                let name = class.strip_prefix(b"\\").unwrap_or(class);
                let key = name.to_ascii_lowercase();
                if matches!(&key[..], b"self" | b"parent" | b"static") {
                    return self.in_scope(Other::No);
                }
                match self.find(&key) {
                    Some(c) => c,
                    None => return Other::No,
                }
            }
        };
        let magic: &[u8] = match object {
            Some(_) => b"__call",
            None => b"__callstatic",
        };
        let has_magic = c.method(magic).is_some();
        let found = match c.method(&method.to_ascii_lowercase()) {
            Some(m) => m,
            None if has_magic => return Other::Yes,
            None => return Other::No,
        };
        if found.is_abstract {
            return Other::Unrun(METHOD_CALLABLE);
        }
        match (found.vis, object.is_some() || found.is_static) {
            (Visibility::Public, true) => Other::Yes,
            (Visibility::Public, false) if !has_magic => self.in_scope(Other::No),
            (Visibility::Public, false) => Other::Unrun(METHOD_CALLABLE),
            _ if has_magic => Other::Unrun(METHOD_CALLABLE),
            _ => self.in_scope(Other::No),
        }
    }

    /// `answer`, what a callable is from a function outside any class, where the type belongs to
    /// one; refused by name where it belongs to a method, whose class may reach further.
    fn in_scope(&self, answer: Other) -> Other {
        match self.scope {
            None => answer,
            Some(_) => Other::Unrun(METHOD_CALLABLE),
        }
    }
}
