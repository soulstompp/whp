// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `json_encode` of a value that holds `JsonSerializable` objects: each object's
//! `jsonSerialize()` called at PHP's moment, as the encoding reaches it, before the built-in runs
//! with what each gave. The call is a frame like any other; the instruction runs again once it
//! has returned, and the encoding is walked anew until it needs no more calls.

use std::collections::HashMap;

use super::*;
use crate::json::Tree;

/// A `json_encode` whose `jsonSerialize()` calls are being made: the number of frames there were
/// at its call, where its arguments start on the stack and how many there are, the number of the
/// part whose call is under way, what each call made gave, by its part's number, with the
/// machine's holder of it, and the trees the last walk made before that call.
pub(super) struct Jsonning {
    pub(super) depth: usize,
    pub(super) at: usize,
    pub(super) argc: usize,
    next: usize,
    pub(super) given: Vec<(usize, Value)>,
    trail: Vec<Tree>,
}

/// What a `jsonSerialize()` that changes what its `json_encode` walked before the call meets:
/// PHP had already encoded that part as it stood.
const CHANGED: &str = "a jsonSerialize() that changes what its json_encode() had already encoded";

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Before a call of `json_encode`, its `argc` arguments on the stack: where the encoding
    /// reaches a `JsonSerializable` object whose `jsonSerialize()` it has not called, that is
    /// called, the instruction to run again once it has returned. Once it needs no more, what the
    /// calls gave is handed to the blocks for the built-in to encode. Gives back whether it made
    /// a call.
    pub(super) fn json_due(&mut self, key: &[u8], argc: usize, line: u32) -> Result<bool, Refusal> {
        if key != b"json_encode"
            || !matches!(
                self.pending.last(),
                Some(Pending {
                    callee: Callee::Builtin(_),
                    ..
                })
            )
        {
            return Ok(false);
        }
        // PHP throws for the arguments before it encodes anything.
        if self.misfit_before(key, argc, usize::MAX) {
            return Ok(false);
        }
        let at = self.stack.len() - argc;
        let depth = self.frames.len();
        let mine = self.jsoned.last().is_some_and(|j| j.depth == depth);
        let given: HashMap<usize, Value> = match mine {
            true => self
                .jsoned
                .last()
                .expect("a json_encode")
                .given
                .iter()
                .copied()
                .collect(),
            false => HashMap::new(),
        };
        let found = builtins::json_next(&self.blocks, &self.stack[at..], &given, line);
        // What the calls made changed of what was walked before them: PHP had encoded it already.
        // A walk that meets no part after calls were made met a value they changed.
        if mine && found.is_none() {
            return Err(Refusal::at(CHANGED, line));
        }
        if let (true, Some((_, trail))) = (mine, &found) {
            let before = &self.jsoned.last().expect("a json_encode").trail;
            if trail.len() < before.len() || trail[..before.len()] != before[..] {
                return Err(Refusal::at(CHANGED, line));
            }
        }
        match found {
            None | Some((None, _)) => {
                if mine {
                    let j = self.jsoned.pop().expect("a json_encode");
                    self.blocks.set_json_given(j.given);
                }
                Ok(false)
            }
            Some((Some((id, o)), trail)) => {
                match mine {
                    true => {
                        let j = self.jsoned.last_mut().expect("a json_encode");
                        j.next = id;
                        j.trail = trail;
                    }
                    false => self.jsoned.push(Jsonning {
                        depth,
                        at,
                        argc,
                        next: id,
                        given: Vec::new(),
                        trail,
                    }),
                }
                self.frame().pc -= 1;
                self.dup(Value::Object(o));
                self.after_json(line);
                self.call_own(b"jsonserialize", 0, true, line)?;
                Ok(true)
            }
        }
    }

    /// What `jsonSerialize()` returned, `r`, for the part of the `json_encode` about to run whose
    /// call was under way.
    pub(super) fn json_serialized(&mut self, r: Value) {
        let j = self.jsoned.last_mut().expect("a json_encode");
        j.given.push((j.next, r));
    }

    /// Lets go of what the `jsonSerialize()` calls gave once their `json_encode` has run.
    pub(super) fn drop_json_given(&mut self) {
        for (_, v) in self.blocks.take_json_given() {
            self.blocks.release_temp(v);
        }
    }

    /// The `json_encode` whose `jsonSerialize()` call is the frame at place `i`, its arguments:
    /// PHP's trace shows that call made by no line, inside the `json_encode`.
    pub(super) fn json_call_at(&self, i: usize) -> Option<&[Value]> {
        let j = self.jsoned.iter().find(|j| j.depth == i)?;
        Some(&self.stack[j.at..j.at + j.argc])
    }
}
