// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What PHP says as it compiles a page: the warnings and deprecations it prints before the page's
//! first byte, or at the include, each time it compiles the page. The reader and the compiler
//! note each where they meet it, and the page keeps them in the order PHP prints them.

use std::cell::RefCell;

/// The level of a warning PHP raises as it compiles.
pub(crate) const E_COMPILE_WARNING: i64 = 128;

/// The level of a deprecation, as it compiles or as it runs.
pub(crate) const E_DEPRECATED: i64 = 8192;

/// A message PHP prints as it compiles a page: its level, its text and its line.
#[derive(Debug, Clone)]
pub(crate) struct Said {
    pub(crate) level: i64,
    pub(crate) text: Box<[u8]>,
    pub(crate) line: u32,
}

/// When PHP meets what it says: as it reads the page's tokens, before it compiles anything, or as
/// it compiles the page's code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum When {
    Reading,
    Compiling,
}

/// A message noted, and where in the page's source what raised it stands.
#[derive(Debug)]
pub(crate) struct Noted {
    when: When,
    at: usize,
    said: Said,
}

thread_local! {
    /// What the page being read or compiled on this thread has said so far.
    static NOTED: RefCell<Vec<Noted>> = const { RefCell::new(Vec::new()) };
    /// The errors that stop the page being read on this thread, met as the reader read it.
    static STOPS: RefCell<Vec<Stop>> = const { RefCell::new(Vec::new()) };
}

/// An error that stops a page as PHP reads or compiles it: how PHP prints it, its text and its
/// line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stop {
    pub(crate) how: crate::Compiled,
    pub(crate) text: Vec<u8>,
    pub(crate) line: u32,
}

/// Notes an error that stops the page, met as the reader reads it; one met again as it reads a
/// construct over is noted once.
pub(crate) fn stop(how: crate::Compiled, text: Vec<u8>, line: u32) {
    STOPS.with(|s| {
        let mut s = s.borrow_mut();
        let stop = Stop { how, text, line };
        if !s.contains(&stop) {
            s.push(stop);
        }
    });
}

/// Takes the errors noted on this thread, forgetting them.
pub(crate) fn take_stops() -> Vec<Stop> {
    STOPS.with(|s| std::mem::take(&mut *s.borrow_mut()))
}

/// Where `s`, a part of the page's source, stands in it: what PHP says of what it begins with is
/// said in that order.
pub(crate) fn place(s: &[u8]) -> usize {
    s.as_ptr().addr()
}

/// Notes what PHP says `when`, of what stands at `at` (a [`place`]), on `line`. What the reader
/// meets again as it reads a construct over is noted once; so is what the compiler meets again at
/// a place, where it knows the place (`at` not 0).
pub(crate) fn note(when: When, at: usize, level: i64, text: Vec<u8>, line: u32) {
    NOTED.with(|n| {
        let mut n = n.borrow_mut();
        let again = at != 0
            && n.iter()
                .any(|x| x.when == when && x.at == at && *x.said.text == *text);
        if !again {
            let text = text.into_boxed_slice();
            n.push(Noted {
                when,
                at,
                said: Said { level, text, line },
            });
        }
    });
}

/// Forgets what was noted on this thread: a new page begins.
pub(crate) fn clear() {
    NOTED.with(|n| n.borrow_mut().clear());
}

/// Takes what was noted on this thread.
pub(crate) fn take() -> Vec<Noted> {
    NOTED.with(|n| std::mem::take(&mut *n.borrow_mut()))
}

/// What was noted, in the order PHP prints it: what it says as it reads the page first, by where
/// each stands; then what it says as it compiles, by line, and on one line by where each stands.
pub(crate) fn ordered(mut noted: Vec<Noted>) -> Vec<Said> {
    noted.sort_by_key(|n| match n.when {
        When::Reading => (n.when, 0, n.at),
        When::Compiling => (n.when, n.said.line, n.at),
    });
    noted.into_iter().map(|n| n.said).collect()
}
