// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! What PHP throws for a call's arguments: a built-in given too few or too many, or one its
//! parameter does not take; a function given fewer than it requires; and an expression passed
//! where a parameter takes a variable by reference.

use super::*;

/// What a built-in's argument meets, under strict types, where its parameter takes it only
/// converted.
const STRICT_BUILTIN: &str = "a built-in's argument of another type under strict types";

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
            | Callee::Iterate(_)
            | Callee::Collect
            | Callee::Waits
    )
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// What PHP throws before the built-in `key` runs, its arguments on the stack from `at` and
    /// the variables it takes by reference in `cells`, thrown there: inside its call where PHP's
    /// trace shows it. Gives back whether it threw, its arguments and cells then let go.
    pub(super) fn misfit_thrown(
        &mut self,
        key: &'static [u8],
        callee: Callee,
        at: usize,
        cells: &[(u32, CellRef)],
        line: u32,
    ) -> Result<bool, Refusal> {
        if !builtin(callee) {
            return Ok(false);
        }
        // A variable taken by reference shows as it stands.
        let mut shown: Vec<Value> = self.stack[at..].to_vec();
        for &(n, c) in cells {
            if let Some(v) = shown.get_mut(n as usize) {
                *v = self.blocks.cell_value(c);
            }
        }
        // Under strict types a built-in's argument of another kind is PHP's TypeError, which whp
        // does not throw yet, where PHP throws nothing before it.
        let strict = self
            .frames
            .last()
            .is_some_and(|f| f.page.strict)
            .then(|| builtins::strict_misfit(&self.blocks, key, &shown))
            .flatten();
        let misfit = builtins::misfit(&self.blocks, key, &shown, line);
        if let Some(s) = strict
            && misfit.as_ref().is_none_or(|&(k, _)| k > s)
        {
            return Err(Refusal::at(STRICT_BUILTIN, line));
        }
        let r = match misfit {
            Some((_, r)) => r,
            // `get_class()` outside a class.
            None if key == b"get_class"
                && shown.is_empty()
                && self.frames.last().is_some_and(|f| f.class.is_none()) =>
            {
                Refusal::throws(
                    ERROR,
                    "get_class() without arguments must be called from within a class",
                    line,
                )
            }
            None => return Ok(false),
        };
        let inside = builtins::framed(key, shown.len()).then_some((None, key, &shown[..]));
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
    /// the innermost frame's page on `line`.
    pub(super) fn too_few(&self, func: &Function, argc: usize, line: u32) -> Refusal {
        let from = self.frames.last().map_or(&b""[..], |f| &f.page.path[..]);
        let how = if func.required == func.params.len() {
            "exactly"
        } else {
            "at least"
        };
        let m = format!(
            "Too few arguments to function {}(), {argc} passed in {} on line {line} and {how} {} expected",
            func.shown(),
            String::from_utf8_lossy(from),
            func.required
        );
        Refusal::throws(b"ArgumentCountError", m, line)
    }

    /// What PHP's error says of an expression passed at position `n` where the function the
    /// innermost running call found takes a variable by reference.
    pub(super) fn not_by_reference(&self, n: u32) -> Option<Vec<u8>> {
        let (shown, param) = match self.pending.last()?.callee {
            Callee::Own(page, func) | Callee::Method(page, func) | Callee::Static { page, func, .. } => {
                let &p = func.params.get(n as usize)?;
                (func.shown(), String::from_utf8_lossy(&page.names[p as usize]).into_owned())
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
