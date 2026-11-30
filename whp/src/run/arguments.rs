// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What PHP does with a call's arguments: a built-in's, too few or too many, each taken into its
//! parameter's type in the mode of the calling code or thrown for; a function given fewer than it
//! requires; and an expression passed where a parameter takes a variable by reference.

use super::*;
use crate::builtins::Bound;
use crate::types::{Decided, Declared};

/// What a built-in's call the machine makes for an instruction refuses where the error handler
/// takes the deprecation of a null it is passed: PHP calls the handler before the built-in runs.
const NULL_MADE: &str = "null passed to a built-in's scalar parameter by a call the machine makes \
                         for an instruction, with the error handler taking its deprecation";

/// What a built-in's call refuses where the error handler, called with the deprecation of a null
/// it is passed, changed what the call takes by reference into what it no longer takes.
const NULL_CHANGED: &str = "an error handler, called with the deprecation of a null a built-in is \
                            passed, changing what the built-in takes by reference";

/// A built-in's call whose deprecations of the nulls it is passed are raised before it runs, one
/// at a time where the error handler takes them: the frames there were at its call, where its
/// arguments lie on the stack and how many, how many have been raised, its name, whether PHP's
/// trace shows the call as a frame of its own, and its line.
pub(super) struct Nulled {
    depth: usize,
    at: usize,
    argc: usize,
    raised: usize,
    key: &'static [u8],
    framed: bool,
    line: u32,
}

/// The built-in call an error handler was called for, as [`Machine::nulled_call_at`] gives it.
pub(super) type NulledCall<'a> = (Option<(&'static [u8], &'a [Value])>, u32);

/// Whether a function found is one of PHP's built-ins.
fn builtin(callee: Callee) -> bool {
    matches!(
        callee,
        Callee::Builtin(_)
            | Callee::Classes(_)
            | Callee::ByRef(..)
            | Callee::CalledClass
            | Callee::Constant(_)
            | Callee::Define
            | Callee::FunctionExists
            | Callee::Extensions(_)
            | Callee::Settings(_)
            | Callee::Errors(_)
            | Callee::Iterate(_)
            | Callee::Collect
            | Callee::Waits
    )
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// The arguments of a built-in's call on the stack from `at`, each variable it takes by
    /// reference in `cells` as it stands.
    fn shown_args(&self, at: usize, cells: &[(u32, CellRef)]) -> Vec<Value> {
        let mut shown: Vec<Value> = self.stack[at..].to_vec();
        for &(n, c) in cells {
            if let Some(v) = shown.get_mut(n as usize) {
                *v = self.blocks.cell_value(c);
            }
        }
        shown
    }

    /// Before the call of the built-in `key` the innermost running call found, its `argc`
    /// arguments on the stack: the deprecations PHP raises taking the nulls it is passed are
    /// raised in their order, every one where `all`, else those before its first object, whose
    /// `__toString` PHP calls in its turn. Where the error handler takes one, the instruction
    /// waits on the handler and runs again once it has returned. Gives back whether it waits.
    pub(super) fn nulls_due(
        &mut self,
        key: &'static [u8],
        argc: usize,
        all: bool,
        line: u32,
    ) -> Result<bool, Refusal> {
        let Some(p) = self.pending.last() else {
            return Ok(false);
        };
        // A reference `call_user_func()` passes by value is warned about first, by the call; one
        // `call_user_func()` makes from inside its own call deprecates its nulls inside it.
        if !builtin(p.callee)
            || (p.by_value && matches!(p.callee, Callee::ByRef(..)))
            || p.user_call
        {
            return Ok(false);
        }
        let at = self.stack.len() - argc;
        let depth = self.frames.len();
        let raised = match self.nulled.last() {
            Some(n) if n.depth == depth && n.at == at => Some(n.raised),
            _ => None,
        };
        let strict = self.frames.last().is_some_and(|f| f.page.strict);
        let nulls = self.stack[at..].iter().any(|v| matches!(v, Value::Null));
        if raised.is_none() && (strict || !nulls) {
            return Ok(false);
        }
        let framed = p.of_value
            || p.sent.as_ref().is_some_and(|s| s.settled.is_some())
            || builtins::framed(key, argc);
        let cells = p.cells.clone();
        let mut shown = self.shown_args(at, &cells);
        // Before an object's `__toString` is called, the arguments ahead of it are read as if it
        // had given a string.
        if !all {
            for v in &mut shown {
                if matches!(v, Value::Object(_)) {
                    *v = Value::Str(Str::Page(b""));
                }
            }
        }
        let other = |b: &Blocks, t: &Declared, v: Value| self.other(b, t, v);
        let said = match builtins::bind(&self.blocks, key, &shown, strict, &other, line) {
            Some(Bound::Taken { said, .. } | Bound::ThrowsAfter { said, .. })
                if said.len() >= raised.unwrap_or(0) =>
            {
                said
            }
            _ if all && raised.is_some() => return Err(Refusal::at(NULL_CHANGED, line)),
            _ => return Ok(false),
        };
        let raised = raised.unwrap_or(0);
        if said.len() == raised {
            return Ok(false);
        }
        // A variable taken by reference is checked, never converted.
        if said
            .iter()
            .any(|&(n, _)| cells.iter().any(|&(i, _)| i as usize == n))
        {
            return Err(Refusal::at(builtins::NULL_SCALAR, line));
        }
        let before = match all {
            true => argc,
            false => (0..argc)
                .find(|&n| matches!(self.stack[at + n], Value::Object(_)))
                .unwrap_or(argc),
        };
        if raised == 0 {
            self.nulled.push(Nulled {
                depth,
                at,
                argc,
                raised,
                key,
                framed,
                line,
            });
        }
        // What is raised goes out before the instruction runs again; one the handler takes
        // calls it first.
        let mut any = false;
        for (n, text) in said.into_iter().skip(raised) {
            if n >= before {
                break;
            }
            let waits = self.handles(errors::E_DEPRECATED);
            self.nulled.last_mut().expect("a call's nulls").raised += 1;
            self.raise_error(errors::E_DEPRECATED, &text, line)?;
            any = true;
            if waits {
                break;
            }
        }
        if any {
            self.frame().pc -= 1;
        }
        Ok(any)
    }

    /// How many of the deprecations of the nulls the built-in's call with its arguments from
    /// `at` is passed [`Machine::nulls_due`] raised, its record let go as the call is made.
    pub(super) fn nulls_raised(&mut self, at: usize) -> usize {
        let depth = self.frames.len();
        match self.nulled.last() {
            Some(n) if n.depth == depth && n.at == at => {
                self.nulled.pop().expect("a call's nulls").raised
            }
            _ => 0,
        }
    }

    /// The built-in call the error handler's frame at place `i` was called for, by the
    /// deprecation of a null it is passed: its name, its arguments and its line where PHP's trace
    /// shows it as a frame of its own, the line alone where it does not.
    pub(super) fn nulled_call_at(&self, i: usize) -> Option<NulledCall<'_>> {
        let n = self.nulled.iter().rev().find(|n| n.depth == i)?;
        if !self.handler_running() {
            return None;
        }
        let call = n.framed.then(|| (n.key, &self.stack[n.at..n.at + n.argc]));
        Some((call, n.line))
    }

    /// What PHP throws before the built-in `key` runs, its arguments on the stack from `at` and
    /// the variables it takes by reference in `cells`, thrown there: inside its call where PHP's
    /// trace shows it; the first `raised` deprecations of the nulls it is passed raised before.
    /// Gives back whether it threw, its arguments and cells then let go.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn misfit_thrown(
        &mut self,
        key: &'static [u8],
        callee: Callee,
        at: usize,
        cells: &[(u32, CellRef)],
        laid: bool,
        raised: usize,
        line: u32,
    ) -> Result<bool, Refusal> {
        if !builtin(callee) {
            return Ok(false);
        }
        // The `mhash*` functions, deprecated whole, PHP deprecates before it takes their
        // arguments: each refuses its call by name.
        if key.starts_with(b"mhash") {
            return Ok(false);
        }
        // A variable taken by reference shows as it stands.
        let shown = self.shown_args(at, cells);
        // A call one of PHP's built-ins makes, calling back, takes its arguments as code outside
        // strict mode passes them.
        let strict = !self.entering.by_builtin && self.frames.last().is_some_and(|f| f.page.strict);
        let other = |b: &Blocks, t: &Declared, v: Value| self.other(b, t, v);
        let bound = builtins::bind(&self.blocks, key, &shown, strict, &other, line);
        let r = match bound {
            // `get_class()` outside a class.
            Some(Bound::Taken { .. })
                if key == b"get_class"
                    && shown.is_empty()
                    && self.frames.last().is_some_and(|f| f.class.is_none()) =>
            {
                Refusal::throws(
                    ERROR,
                    "get_class() without arguments must be called from within a class",
                    line,
                )
            }
            Some(Bound::Throws(_, r)) => r,
            Some(Bound::Speaks(r)) => return Err(r),
            // What PHP deprecates taking the others is raised first, as with a call it makes.
            Some(Bound::ThrowsAfter { thrown, said, .. }) => {
                if said
                    .iter()
                    .any(|&(n, _)| cells.iter().any(|&(i, _)| i as usize == n))
                {
                    return Err(Refusal::at(builtins::NULL_SCALAR, line));
                }
                if said.len() > raised && self.handles(errors::E_DEPRECATED) {
                    return Err(Refusal::at(NULL_MADE, line));
                }
                for (_, text) in said.into_iter().skip(raised) {
                    self.raise_error(errors::E_DEPRECATED, &text, line)?;
                }
                thrown
            }
            Some(Bound::Taken {
                converted, said, ..
            }) => {
                // What PHP deprecates taking the arguments is raised first, in their order.
                if said
                    .iter()
                    .any(|&(n, _)| cells.iter().any(|&(i, _)| i as usize == n))
                {
                    return Err(Refusal::at(builtins::NULL_SCALAR, line));
                }
                // PHP calls the error handler before the built-in runs, which an instruction
                // waits for and the machine's own calls do not.
                if said.len() > raised && self.handles(errors::E_DEPRECATED) {
                    return Err(Refusal::at(NULL_MADE, line));
                }
                for (_, text) in said.into_iter().skip(raised) {
                    self.raise_error(errors::E_DEPRECATED, &text, line)?;
                }
                // Each argument converted goes to the built-in as its parameter takes it; one
                // taken by reference is checked, never converted.
                let home = self.blocks.current_block();
                for (n, d) in converted {
                    if cells.iter().any(|&(i, _)| i as usize == n) {
                        continue;
                    }
                    let new = match d {
                        Decided::Takes(v) => v,
                        Decided::Text(t) => Value::Str(self.blocks.adopt(home, t.bytes().to_vec())),
                        _ => continue,
                    };
                    // PHP converts an argument into a string where it lies, which its trace then
                    // shows; one into any other type stays as it was given, kept for the trace
                    // until the call is made.
                    let old = std::mem::replace(&mut self.stack[at + n], new);
                    match new {
                        Value::Str(_) => self.blocks.release_temp(old),
                        _ => self.given.push((n, old)),
                    }
                }
                return Ok(false);
            }
            None => return Ok(false),
        };
        // A call given a spread or a named argument is always a call of its own in the trace.
        let framed = laid || self.framed_builtin(key, shown.len());
        let inside = framed.then_some((None, key, &shown[..]));
        self.throw_named(r, inside, line)?;
        for &(_, c) in cells {
            self.blocks.release_cell_temp(c);
        }
        for v in self.stack.split_off(at) {
            self.blocks.release_temp(v);
        }
        Ok(true)
    }

    /// Whether PHP throws for the arguments of the built-in `key` the innermost running call
    /// found, `argc` on the stack, before it reads the one at position `n`: so before it would
    /// call that one's `__toString`.
    pub(super) fn misfit_before(&self, key: &[u8], argc: usize, n: usize) -> bool {
        let at = self.stack.len() - argc;
        builtins::misfit(&self.blocks, key, &self.stack[at..], 0).is_some_and(|(k, _)| k <= n)
    }

    /// What PHP throws for a call of `func` given `argc` arguments, fewer than it requires, from
    /// the innermost frame's page on `line`; from one of PHP's built-ins, it names no place.
    pub(super) fn too_few(&self, func: &Function, argc: usize, line: u32) -> Refusal {
        let from = self.frames.last().map_or(&b""[..], |f| &f.page.path[..]);
        let how = if func.required == func.params.len() - usize::from(func.variadic) {
            "exactly"
        } else {
            "at least"
        };
        let passed = match self.entering.by_builtin {
            true => format!("{argc} passed"),
            false => format!(
                "{argc} passed in {} on line {line}",
                String::from_utf8_lossy(from)
            ),
        };
        let m = format!(
            "Too few arguments to function {}(), {passed} and {how} {} expected",
            func.shown(),
            func.required
        );
        Refusal::throws(b"ArgumentCountError", m, line)
    }

    /// What PHP's error says of an expression passed at position `n` where the function the
    /// innermost running call found takes a variable by reference.
    pub(super) fn not_by_reference(&self, n: u32) -> Option<Vec<u8>> {
        let n = self.at_of(n)?;
        let (shown, param) = match self.pending.last()?.callee {
            Callee::Own(page, func)
            | Callee::Method(page, func)
            | Callee::Static { page, func, .. }
            | Callee::Closure(page, func, _) => {
                let fixed = func.params.len() - usize::from(func.variadic);
                if func.variadic && n as usize >= fixed {
                    let shown = func.shown();
                    return Some(
                        format!(
                            "{shown}(): Argument #{} could not be passed by reference",
                            n + 1
                        )
                        .into_bytes(),
                    );
                }
                let &p = func.params.get(n as usize)?;
                (
                    func.shown(),
                    String::from_utf8_lossy(&page.names[p as usize]).into_owned(),
                )
            }
            Callee::ByRef(_, key) => (
                String::from_utf8_lossy(key).into_owned(),
                builtins::param_name(key, n as usize)?.to_string(),
            ),
            _ => return None,
        };
        Some(
            format!(
                "{shown}(): Argument #{} (${param}) could not be passed by reference",
                n + 1
            )
            .into_bytes(),
        )
    }
}
