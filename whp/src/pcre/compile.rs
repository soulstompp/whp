// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The tree compiled to a program for the backtracking machine, with what the machine reads
//! before it starts: how far the pattern looks behind, where a match may start, and a byte every
//! match holds.

use super::class::Set;
use super::parse::{Cond, How, Kind, Look, Newline, Node, Parsed, Ref, Verb};
use super::unicode;
use super::{Stop, not_compiled};

/// PCRE's limit on a compiled pattern, in its own units.
const SIZE_LIMIT: u64 = 65535;
/// The longest variable-length branch a lookbehind may have.
const LOOKBEHIND_VARIABLE: u32 = 255;
/// The longest fixed-length lookbehind.
const LOOKBEHIND_FIXED: u32 = 65535;

/// How a literal character compares, caseless.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fold {
    /// Exactly.
    No,
    /// An ASCII letter: itself, its other case, and under UTF without `r` the character from 128
    /// up in its caseless set (the Kelvin sign for k, the long s for s).
    Ascii { other: u8, high: Option<u32> },
    /// A character from 128 up, under UTF or UCP: the members of its caseless set, under `r`
    /// only those on its side of 128.
    High { restrict: bool },
}

/// A single-character matcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum One {
    Char(u32, Fold),
    Any,
    AnyNl,
    CodeUnit,
    Set(u32),
}

/// What a lookaround's end does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LookKind {
    Pos,
    Neg,
    /// A condition's assertion: on to `ok` (the yes branch) or `alt` (the no branch).
    CondPos,
    CondNeg,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Inst {
    One(One),
    Lit(Box<[u8]>),
    Bsr,
    Grapheme,
    Look(Look),
    Rep {
        one: One,
        min: u32,
        max: u32,
        how: How,
    },
    Split {
        first: usize,
        second: usize,
        scope: Option<u32>,
        looped: bool,
    },
    Jmp(usize),
    Open(u32),
    Close(u32),
    LoopStart(u32),
    /// Whether what was matched since the position in the register is a script run.
    ScriptRun(u32),
    LoopEnd {
        reg: u32,
        back: usize,
        exit: usize,
    },
    ThenScope(u32),
    AtomicStart(u32),
    AtomicEnd(u32),
    LookStart {
        id: u32,
        kind: LookKind,
        atomic: bool,
        ok: usize,
        alt: usize,
    },
    LbStart {
        min: u32,
        max: u32,
    },
    LbEnd(u32),
    LookEnd(u32),
    Backref {
        groups: Box<[u32]>,
        fold: bool,
    },
    Call {
        group: u32,
        target: usize,
    },
    Ret(u32),
    CondGroup {
        groups: Box<[u32]>,
        no: usize,
    },
    CondRec {
        groups: Option<Box<[u32]>>,
        no: usize,
    },
    Keep,
    Accept {
        closes: Box<[u32]>,
    },
    Commit,
    Prune,
    Skip,
    SkipTo(u32),
    Then(Option<u32>),
    Mark {
        name: u32,
        findable: bool,
    },
    Fail,
    Match,
}

/// Where a match may start, read before the machine runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum First {
    /// Anywhere.
    Any,
    /// Only at a byte of the set.
    Bytes([u64; 4]),
}

pub(super) struct Program {
    pub insts: Vec<Inst>,
    pub sets: Vec<Set>,
    pub groups: u32,
    pub names: Vec<(Vec<u8>, Vec<u32>)>,
    pub marks: Vec<Vec<u8>>,
    pub regs: u32,
    pub utf: bool,
    pub php_utf: bool,
    pub ucp: bool,
    pub newline: Newline,
    pub bsr_anycrlf: bool,
    pub anchored: bool,
    /// The pattern can match only at the subject's start, or only at the offset.
    pub at_subject_start: bool,
    pub at_offset: bool,
    pub max_lookbehind: u32,
    pub first: First,
    pub required: Option<[u8; 2]>,
    pub notempty: bool,
    pub notempty_atstart: bool,
    /// After a start fails at a CRLF, the next start is past it.
    pub crlf_skip: bool,
}

struct Emitter<'a> {
    p: &'a Parsed,
    insts: Vec<Inst>,
    sets: Vec<Set>,
    marks: Vec<Vec<u8>>,
    regs: u32,
    ids: u32,
    group_pc: Vec<Option<usize>>,
    called: Vec<bool>,
    calls: Vec<(usize, u32)>,
    /// The innermost alternation a `(*THEN)` here backs into.
    scope: Option<u32>,
    /// The capture groups open here, out to the nearest lookaround.
    open: Vec<u32>,
    no_auto_possess: bool,
    /// The pc a jump lands on: a literal emitted here starts a new instruction.
    fence: usize,
}

pub(super) fn compile(p: Parsed) -> Result<Program, Stop> {
    let size = 7 + size_of(&p.node, &p);
    if size > SIZE_LIMIT {
        return Err(Stop::Refused(
            "a regex whose compiled size may pass PCRE's limit".into(),
        ));
    }
    let mut called = vec![false; p.groups as usize + 1];
    mark_called(&p.node, &p, &mut called);
    let mut max_lookbehind = 0;
    check_lookbehinds(&p.node, &p, &mut max_lookbehind)?;
    check_keep(&p.node, false)?;
    let mut e = Emitter {
        p: &p,
        insts: Vec::new(),
        sets: Vec::new(),
        marks: Vec::new(),
        regs: 0,
        ids: 0,
        group_pc: vec![None; p.groups as usize + 1],
        called,
        calls: Vec::new(),
        scope: None,
        open: Vec::new(),
        no_auto_possess: p.no_auto_possess,
        fence: 0,
    };
    e.group_pc[0] = Some(0);
    e.node(&p.node)?;
    if e.called[0] {
        e.insts.push(Inst::Ret(0));
    }
    e.insts.push(Inst::Match);
    for &(at, group) in &e.calls {
        let target = e.group_pc[group as usize]
            .ok_or_else(|| not_compiled("a call to a group that does not exist"))?;
        if let Inst::Call { target: t, .. } = &mut e.insts[at] {
            *t = target;
        }
    }
    let has_commit = contains(&p.node, &|n| matches!(n, Node::Verb(Verb::Commit, _)));
    let has_accept = contains(&p.node, &|n| matches!(n, Node::Verb(Verb::Accept, _)));
    let first = if p.no_start_opt {
        First::Any
    } else if has_commit {
        match first_unit(&p.node, &p)? {
            Unit::Char(bits) => First::Bytes(bits),
            Unit::None | Unit::Empty => First::Any,
        }
    } else {
        match first_set(&p.node, &p) {
            Some(bits) => First::Bytes(bits),
            None => First::Any,
        }
    };
    let required = if has_accept {
        None
    } else {
        required_byte(&p.node, &p)
    };
    let at_subject_start = starts_with(&p.node, &|l| l == Look::SubjectStart);
    let at_offset = starts_with(&p.node, &|l| l == Look::MatchStart);
    let explicit_crlf = contains(&p.node, &|n| match n {
        Node::Char { c, .. } => *c == 10 || *c == 13,
        Node::Set(s) => s.crlf,
        _ => false,
    });
    let crlf_skip =
        matches!(p.newline, Newline::CrLf | Newline::Any | Newline::AnyCrLf) && !explicit_crlf;
    Ok(Program {
        insts: e.insts,
        sets: e.sets,
        groups: p.groups,
        names: p.names.clone(),
        marks: e.marks,
        regs: e.regs,
        utf: p.utf,
        php_utf: p.php_utf,
        ucp: p.ucp,
        newline: p.newline,
        bsr_anycrlf: p.bsr_anycrlf,
        anchored: p.anchored,
        at_subject_start,
        at_offset,
        max_lookbehind,
        first,
        required,
        notempty: p.notempty,
        notempty_atstart: p.notempty_atstart,
        crlf_skip,
    })
}

/// The group numbers a reference names: every group of the name, in order.
fn resolve(r: &Ref, p: &Parsed) -> Vec<u32> {
    match r {
        Ref::Num(n) => vec![*n],
        Ref::Name(name) => p
            .names
            .iter()
            .find(|(m, _)| m == name)
            .map(|(_, ns)| ns.clone())
            .unwrap_or_default(),
    }
}

fn contains(n: &Node, f: &dyn Fn(&Node) -> bool) -> bool {
    if f(n) {
        return true;
    }
    match n {
        Node::Seq(v) | Node::Alt(v) => v.iter().any(|x| contains(x, f)),
        Node::Group(b, _) => contains(b, f),
        Node::Repeat { node, .. } => contains(node, f),
        Node::Cond { cond, yes, no } => {
            matches!(cond, Cond::Assert(a) if contains(a, f))
                || contains(yes, f)
                || no.as_ref().is_some_and(|x| contains(x, f))
        }
        _ => false,
    }
}

fn mark_called(n: &Node, p: &Parsed, called: &mut Vec<bool>) {
    if let Node::Call(r) = n
        && let Some(&g) = resolve(r, p).first()
    {
        called[g as usize] = true;
    }
    match n {
        Node::Seq(v) | Node::Alt(v) => v.iter().for_each(|x| mark_called(x, p, called)),
        Node::Group(b, _) => mark_called(b, p, called),
        Node::Repeat { node, .. } => mark_called(node, p, called),
        Node::Cond { cond, yes, no } => {
            if let Cond::Assert(a) = cond {
                mark_called(a, p, called);
            }
            mark_called(yes, p, called);
            if let Some(no) = no {
                mark_called(no, p, called);
            }
        }
        _ => {}
    }
}

/// `\K` is refused inside a lookaround.
fn check_keep(n: &Node, in_look: bool) -> Result<(), Stop> {
    match n {
        Node::Keep if in_look => Err(not_compiled("\\K in a lookaround")),
        Node::Seq(v) | Node::Alt(v) => v.iter().try_for_each(|x| check_keep(x, in_look)),
        Node::Group(b, k) => check_keep(b, in_look || matches!(k, Kind::Look { .. })),
        Node::Repeat { node, .. } => check_keep(node, in_look),
        Node::Cond { cond, yes, no } => {
            if let Cond::Assert(a) = cond {
                check_keep(a, true)?;
            }
            check_keep(yes, in_look)?;
            if let Some(no) = no {
                check_keep(no, in_look)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The node's compiled size in PCRE's units, counted at least as large as PCRE's own.
fn size_of(n: &Node, p: &Parsed) -> u64 {
    let char_size = |c: u32| -> u64 {
        if p.utf {
            1 + char::from_u32(c).map_or(4, |ch| ch.len_utf8()) as u64
        } else {
            2
        }
    };
    match n {
        Node::Empty => 0,
        Node::Char { c, .. } => char_size(*c),
        Node::Any { .. }
        | Node::CodeUnit
        | Node::Bsr
        | Node::Grapheme
        | Node::Assert(_)
        | Node::Keep => 2,
        Node::Set(s) => {
            if s.written == 0 {
                33
            } else {
                41 + 8 * u64::from(s.written)
            }
        }
        Node::Seq(v) => v.iter().map(|x| size_of(x, p)).sum(),
        Node::Alt(v) => v.iter().map(|x| size_of(x, p)).sum::<u64>() + 3 * v.len() as u64,
        Node::Group(b, k) => size_of(b, p) + if matches!(k, Kind::Capture(_)) { 8 } else { 6 },
        Node::Repeat { node, min, max, .. } => {
            let one = size_of(node, p);
            if single(node) {
                match (min, max) {
                    (0, None) | (1, None) | (0, Some(1)) => one,
                    _ => 2 * one + 4,
                }
            } else {
                let min = u64::from(*min);
                match max {
                    None => (min + 1) * one + 2,
                    Some(m) => min * one + (u64::from(*m) - min) * (one + 7),
                }
            }
        }
        Node::Backref { .. } => 5,
        Node::Call(_) => 6,
        Node::Cond { cond, yes, no } => {
            let c = match cond {
                Cond::Assert(a) => size_of(a, p),
                _ => 5,
            };
            10 + c + size_of(yes, p) + no.as_ref().map_or(0, |x| size_of(x, p) + 3)
        }
        Node::Verb(_, name) => 3 + name.as_ref().map_or(0, |x| x.len() as u64 + 2),
    }
}

/// A node one character wide that repeats in place.
fn single(n: &Node) -> bool {
    matches!(
        n,
        Node::Char { .. } | Node::Any { .. } | Node::CodeUnit | Node::Set(_)
    )
}

/// The shortest and longest a node matches, in characters; None for the longest where it has
/// no bound. `seen` guards calls.
fn length(n: &Node, p: &Parsed, seen: &mut Vec<u32>) -> Result<(u32, Option<u32>), Stop> {
    Ok(match n {
        Node::Empty | Node::Assert(_) | Node::Keep | Node::Verb(..) => (0, Some(0)),
        Node::Char { .. } | Node::Any { .. } | Node::CodeUnit | Node::Set(_) => (1, Some(1)),
        Node::Bsr => (1, Some(2)),
        Node::Grapheme => (1, None),
        Node::Seq(v) => {
            let mut lo = 0u32;
            let mut hi = Some(0u32);
            for x in v {
                let (a, b) = length(x, p, seen)?;
                lo = lo.saturating_add(a);
                hi = match (hi, b) {
                    (Some(h), Some(b)) => Some(h.saturating_add(b)),
                    _ => None,
                };
            }
            (lo, hi)
        }
        Node::Alt(v) => {
            let mut lo = u32::MAX;
            let mut hi = Some(0u32);
            for x in v {
                let (a, b) = length(x, p, seen)?;
                lo = lo.min(a);
                hi = match (hi, b) {
                    (Some(h), Some(b)) => Some(h.max(b)),
                    _ => None,
                };
            }
            (lo, hi)
        }
        Node::Group(_, Kind::Look { .. }) => (0, Some(0)),
        Node::Group(b, _) => length(b, p, seen)?,
        Node::Repeat { node, min, max, .. } => {
            let (a, b) = length(node, p, seen)?;
            let lo = a.saturating_mul(*min);
            let hi = match (b, max) {
                (Some(0), _) => Some(0),
                (Some(b), Some(m)) => Some(b.saturating_mul(*m)),
                _ => None,
            };
            (lo, hi)
        }
        Node::Backref { r, .. } => {
            let mut fixed = None;
            for g in resolve(r, p) {
                let body = group_body(&p.node, g)
                    .ok_or_else(|| not_compiled("a reference to a group that does not exist"))?;
                if seen.contains(&g) {
                    return Err(not_compiled(
                        "a lookbehind assertion that is not fixed length",
                    ));
                }
                seen.push(g);
                let (a, b) = length(body, p, seen)?;
                seen.pop();
                if b != Some(a) || fixed.is_some_and(|f| f != a) {
                    return Err(not_compiled(
                        "a lookbehind assertion that is not fixed length",
                    ));
                }
                fixed = Some(a);
            }
            let f = fixed.unwrap_or(0);
            (f, Some(f))
        }
        Node::Call(r) => {
            let g = resolve(r, p).first().copied().unwrap_or(0);
            if seen.contains(&g) {
                return Err(not_compiled("a recursion in a lookbehind assertion"));
            }
            let body = if g == 0 {
                &p.node
            } else {
                group_body(&p.node, g)
                    .ok_or_else(|| not_compiled("a call to a group that does not exist"))?
            };
            seen.push(g);
            let r = length(body, p, seen)?;
            seen.pop();
            r
        }
        Node::Cond { yes, no, cond } => {
            let (a, b) = length(yes, p, seen)?;
            let (c, d) = match no {
                Some(no) => length(no, p, seen)?,
                None => (0, Some(0)),
            };
            if *cond == Cond::Define {
                (0, Some(0))
            } else {
                (
                    a.min(c),
                    match (b, d) {
                        (Some(b), Some(d)) => Some(b.max(d)),
                        _ => None,
                    },
                )
            }
        }
    })
}

/// The body of capture group `g`.
fn group_body(n: &Node, g: u32) -> Option<&Node> {
    match n {
        Node::Group(b, Kind::Capture(k)) if *k == g => Some(b),
        Node::Group(b, _) => group_body(b, g),
        Node::Seq(v) | Node::Alt(v) => v.iter().find_map(|x| group_body(x, g)),
        Node::Repeat { node, .. } => group_body(node, g),
        Node::Cond { cond, yes, no } => {
            let a = match cond {
                Cond::Assert(a) => group_body(a, g),
                _ => None,
            };
            a.or_else(|| group_body(yes, g))
                .or_else(|| no.as_ref().and_then(|x| group_body(x, g)))
        }
        _ => None,
    }
}

/// Each lookbehind's length is bounded; the longest is how far a match looks behind its start.
fn check_lookbehinds(n: &Node, p: &Parsed, most: &mut u32) -> Result<(), Stop> {
    match n {
        Node::Group(b, Kind::Look { behind: true, .. }) => {
            let (_, hi) = lookbehind_length(b, p)?;
            *most = (*most).max(hi);
            check_lookbehinds(b, p, most)
        }
        Node::Seq(v) | Node::Alt(v) => v.iter().try_for_each(|x| check_lookbehinds(x, p, most)),
        Node::Group(b, _) => check_lookbehinds(b, p, most),
        Node::Repeat { node, .. } => check_lookbehinds(node, p, most),
        Node::Cond { cond, yes, no } => {
            if let Cond::Assert(a) = cond {
                check_lookbehinds(a, p, most)?;
            }
            check_lookbehinds(yes, p, most)?;
            if let Some(no) = no {
                check_lookbehinds(no, p, most)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// A lookbehind's shortest and longest length, each of its branches bounded.
fn lookbehind_length(body: &Node, p: &Parsed) -> Result<(u32, u32), Stop> {
    let branches: Vec<&Node> = match body {
        Node::Alt(v) => v.iter().collect(),
        b => vec![b],
    };
    let mut lo = u32::MAX;
    let mut hi = 0;
    for b in branches {
        let (a, m) = length(b, p, &mut Vec::new())?;
        let Some(m) = m else {
            return Err(not_compiled(
                "a lookbehind assertion whose length is not limited",
            ));
        };
        if a != m && m > LOOKBEHIND_VARIABLE {
            return Err(not_compiled(
                "a branch too long in a variable-length lookbehind",
            ));
        }
        if m > LOOKBEHIND_FIXED {
            return Err(not_compiled("a lookbehind assertion that is too long"));
        }
        lo = lo.min(a);
        hi = hi.max(m);
    }
    Ok((lo, hi))
}

/// Whether every way through the node begins with the assertion `want`.
fn starts_with(n: &Node, want: &dyn Fn(Look) -> bool) -> bool {
    match n {
        Node::Assert(l) => want(*l),
        Node::Seq(v) => v.first().is_some_and(|x| starts_with(x, want)),
        Node::Alt(v) => v.iter().all(|x| starts_with(x, want)),
        Node::Group(b, Kind::Plain | Kind::Capture(_) | Kind::Atomic) => starts_with(b, want),
        _ => false,
    }
}

/// The bytes a match can begin with; None where it can begin with any, or be empty.
fn first_set(n: &Node, p: &Parsed) -> Option<[u64; 4]> {
    match first_of(n, p) {
        (Some(bits), false) => Some(bits),
        _ => None,
    }
}

fn add_bits(a: &mut [u64; 4], b: &[u64; 4]) {
    for i in 0..4 {
        a[i] |= b[i];
    }
}

fn byte_bit(bits: &mut [u64; 4], b: u8) {
    bits[(b >> 6) as usize] |= 1 << (b & 63);
}

/// The member from 128 up that an ASCII letter matches caseless besides its other case, where
/// the pattern reads Unicode's caseless sets and `r` does not keep them apart.
fn high_partner(c: u32, p: &Parsed, restrict: bool) -> Option<u32> {
    if !(p.utf || p.ucp) || restrict {
        return None;
    }
    let limit = if p.utf { 0x110000 } else { 256 };
    unicode::caseless_others(c, restrict, limit).find(|&d| d >= 128)
}

fn lead(c: u32, utf: bool) -> u8 {
    if !utf {
        return c as u8;
    }
    let mut buf = [0u8; 4];
    char::from_u32(c).map_or(0, |ch| ch.encode_utf8(&mut buf).as_bytes()[0])
}

/// The bytes a node's match can begin with (None: any), and whether it can match empty.
fn first_of(n: &Node, p: &Parsed) -> (Option<[u64; 4]>, bool) {
    let none = [0u64; 4];
    match n {
        Node::Empty | Node::Assert(_) | Node::Keep | Node::Group(_, Kind::Look { .. }) => {
            (Some(none), true)
        }
        Node::Verb(v, _) => match v {
            Verb::Accept => (None, true),
            Verb::Fail => (Some(none), false),
            _ => (Some(none), true),
        },
        Node::Char { c, fold, restrict } => {
            let mut bits = none;
            if *fold {
                if *c >= 128 {
                    return (None, false);
                }
                let b = *c as u8;
                byte_bit(&mut bits, b.to_ascii_lowercase());
                byte_bit(&mut bits, b.to_ascii_uppercase());
                if let Some(h) = high_partner(*c, p, *restrict) {
                    byte_bit(&mut bits, lead(h, p.utf));
                }
            } else {
                byte_bit(&mut bits, lead(*c, p.utf));
            }
            (Some(bits), false)
        }
        Node::Set(s) => (s.first_bytes(p.utf), false),
        Node::Any { .. } | Node::CodeUnit | Node::Bsr | Node::Grapheme => (None, false),
        Node::Seq(v) => {
            let mut bits = none;
            for x in v {
                let (b, empty) = first_of(x, p);
                let Some(b) = b else { return (None, false) };
                add_bits(&mut bits, &b);
                if !empty {
                    return (Some(bits), false);
                }
            }
            (Some(bits), true)
        }
        Node::Alt(v) => {
            let mut bits = none;
            let mut any_empty = false;
            for x in v {
                let (b, empty) = first_of(x, p);
                let Some(b) = b else { return (None, false) };
                add_bits(&mut bits, &b);
                any_empty |= empty;
            }
            (Some(bits), any_empty)
        }
        Node::Group(b, _) => first_of(b, p),
        Node::Repeat { node, min, .. } => {
            let (b, empty) = first_of(node, p);
            (b, empty || *min == 0)
        }
        Node::Backref { .. } | Node::Call(_) | Node::Cond { .. } => (None, false),
    }
}

/// PCRE's first code unit, as it starts a match where a pattern holds `(*COMMIT)`.
enum Unit {
    /// The match begins with one character (or its caseless pair): its lead bytes.
    Char([u64; 4]),
    /// Nothing fixes the first character.
    None,
    /// The node matches nothing yet (zero width): look further.
    Empty,
}

/// The refusal where a `(*COMMIT)` meets a start whose rule is not read off the oracle.
fn commit_unread() -> Stop {
    Stop::Refused("a (*COMMIT) where PCRE's start-of-match rule for the pattern is not read".into())
}

fn first_unit(n: &Node, p: &Parsed) -> Result<Unit, Stop> {
    Ok(match n {
        Node::Empty | Node::Keep => Unit::Empty,
        Node::Verb(Verb::Commit | Verb::Mark, _) => Unit::Empty,
        Node::Verb(Verb::Accept, _) => Unit::None,
        Node::Verb(..) => return Err(commit_unread()),
        Node::Assert(Look::Word { negated: false, .. }) => Unit::Empty,
        Node::Assert(Look::SubjectStart | Look::MatchStart | Look::LineStart) => Unit::None,
        Node::Assert(_) => return Err(commit_unread()),
        Node::Group(
            _,
            Kind::Look {
                behind: false,
                negated: false,
                atomic: true,
            },
        ) => Unit::Empty,
        Node::Group(_, Kind::Look { .. }) => return Err(commit_unread()),
        Node::Char { c, fold, restrict } => {
            let mut bits = [0u64; 4];
            if *fold {
                if *c >= 128 {
                    return Err(commit_unread());
                }
                let b = *c as u8;
                byte_bit(&mut bits, b.to_ascii_lowercase());
                byte_bit(&mut bits, b.to_ascii_uppercase());
                if high_partner(*c, p, *restrict).is_some() {
                    return Err(commit_unread());
                }
            } else {
                byte_bit(&mut bits, lead(*c, p.utf));
            }
            Unit::Char(bits)
        }
        Node::Set(s) => {
            // A class of one character is that character.
            match s.first_bytes(p.utf) {
                Some(bits)
                    if bits.iter().map(|w| w.count_ones()).sum::<u32>() == 1 && one_member(s) =>
                {
                    Unit::Char(bits)
                }
                _ => Unit::None,
            }
        }
        Node::Any { .. }
        | Node::Bsr
        | Node::Grapheme
        | Node::CodeUnit
        | Node::Backref { .. }
        | Node::Call(_)
        | Node::Cond { .. } => Unit::None,
        Node::Seq(v) => {
            for x in v {
                match first_unit(x, p)? {
                    Unit::Empty => continue,
                    u => return Ok(u),
                }
            }
            Unit::Empty
        }
        Node::Alt(v) => {
            let mut have: Option<[u64; 4]> = None;
            for x in v {
                match first_unit(x, p)? {
                    Unit::Char(b) => {
                        if have.is_some_and(|h| h != b) {
                            return Ok(Unit::None);
                        }
                        have = Some(b);
                    }
                    _ => return Ok(Unit::None),
                }
            }
            have.map_or(Unit::None, Unit::Char)
        }
        Node::Group(b, _) => first_unit(b, p)?,
        Node::Repeat { node, min, .. } => {
            if *min == 0 {
                Unit::None
            } else {
                match first_unit(node, p)? {
                    Unit::Empty => return Err(commit_unread()),
                    u => u,
                }
            }
        }
    })
}

/// Whether a set holds exactly one character.
fn one_member(s: &Set) -> bool {
    if s.negated {
        return false;
    }
    let low: u32 = s.bits.iter().map(|w| w.count_ones()).sum();
    let high: u32 = s.ranges.iter().map(|&(a, b)| b - a + 1).sum();
    low + high == 1
}

/// A byte every match holds at or after its start, with its other case where caseless.
fn required_byte(n: &Node, p: &Parsed) -> Option<[u8; 2]> {
    let mut last = None;
    mandatory(n, p, &mut last);
    last
}

fn mandatory(n: &Node, p: &Parsed, last: &mut Option<[u8; 2]>) {
    match n {
        Node::Char { c, fold, restrict } => {
            if *fold {
                if *c < 128 && high_partner(*c, p, *restrict).is_none() {
                    let b = *c as u8;
                    *last = Some([b.to_ascii_lowercase(), b.to_ascii_uppercase()]);
                }
            } else {
                let b = lead(*c, p.utf);
                *last = Some([b, b]);
            }
        }
        Node::Seq(v) => v.iter().for_each(|x| mandatory(x, p, last)),
        Node::Group(b, Kind::Plain | Kind::Capture(_) | Kind::Atomic) => mandatory(b, p, last),
        Node::Repeat { node, min, .. } if *min > 0 => mandatory(node, p, last),
        _ => {}
    }
}

/// The set a single-character item can match, by byte, for telling items apart; None where it
/// is not known byte by byte.
fn one_bytes(n: &Node, p: &Parsed) -> Option<[u64; 4]> {
    match n {
        Node::Char { c, fold, .. } => {
            let mut bits = [0u64; 4];
            if *c >= 128 && p.utf {
                return None;
            }
            if *fold {
                if *c >= 128 || p.utf || p.ucp {
                    return None;
                }
                byte_bit(&mut bits, (*c as u8).to_ascii_lowercase());
                byte_bit(&mut bits, (*c as u8).to_ascii_uppercase());
            } else {
                byte_bit(&mut bits, *c as u8);
            }
            Some(bits)
        }
        Node::Set(s) => {
            if s.negated || (p.utf && !s.ranges.is_empty()) {
                return None;
            }
            Some(s.bits)
        }
        _ => None,
    }
}

impl<'a> Emitter<'a> {
    fn pc(&self) -> usize {
        self.insts.len()
    }

    fn id(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }

    fn set(&mut self, s: &Set) -> u32 {
        self.sets.push(s.clone());
        (self.sets.len() - 1) as u32
    }

    fn mark(&mut self, name: &[u8]) -> u32 {
        if let Some(i) = self.marks.iter().position(|m| m == name) {
            return i as u32;
        }
        self.marks.push(name.to_vec());
        (self.marks.len() - 1) as u32
    }

    fn one(&mut self, n: &Node) -> Option<One> {
        Some(match n {
            Node::Char { c, fold, restrict } => One::Char(*c, self.fold(*c, *fold, *restrict)),
            Node::Any { dotall: true } => One::Any,
            Node::Any { dotall: false } => One::AnyNl,
            Node::CodeUnit => One::CodeUnit,
            Node::Set(s) => One::Set(self.set(s)),
            _ => return None,
        })
    }

    fn fold(&self, c: u32, fold: bool, restrict: bool) -> Fold {
        if !fold {
            return Fold::No;
        }
        if c < 128 {
            Fold::Ascii {
                other: c as u8 ^ 0x20,
                high: high_partner(c, self.p, restrict),
            }
        } else {
            Fold::High { restrict }
        }
    }

    fn push_lit(&mut self, c: u32) {
        let mut buf = [0u8; 4];
        let bytes: &[u8] = if self.p.utf {
            char::from_u32(c).map_or(&[][..], |ch| ch.encode_utf8(&mut buf).as_bytes())
        } else {
            buf[0] = c as u8;
            &buf[..1]
        };
        let fenced = self.insts.len() <= self.fence;
        if !fenced && let Some(Inst::Lit(prev)) = self.insts.last_mut() {
            let mut v = prev.to_vec();
            v.extend_from_slice(bytes);
            *prev = v.into_boxed_slice();
        } else {
            self.insts
                .push(Inst::Lit(bytes.to_vec().into_boxed_slice()));
        }
    }

    fn node(&mut self, n: &Node) -> Result<(), Stop> {
        match n {
            Node::Empty => {}
            Node::Char { c, fold, restrict } => {
                if *fold {
                    let one = One::Char(*c, self.fold(*c, true, *restrict));
                    self.insts.push(Inst::One(one));
                } else {
                    self.push_lit(*c);
                }
            }
            Node::Any { .. } | Node::CodeUnit | Node::Set(_) => {
                let one = self.one(n).unwrap();
                self.insts.push(Inst::One(one));
            }
            Node::Bsr => self.insts.push(Inst::Bsr),
            Node::Grapheme => self.insts.push(Inst::Grapheme),
            Node::Assert(l) => self.insts.push(Inst::Look(*l)),
            Node::Keep => self.insts.push(Inst::Keep),
            Node::Seq(v) => {
                for (i, x) in v.iter().enumerate() {
                    if let Node::Repeat {
                        node,
                        min,
                        max,
                        how: How::Greedy | How::Lazy,
                    } = x
                        && !self.no_auto_possess
                        && single(node)
                        && let Some(mine) = one_bytes(node, self.p)
                        && let Some(next) = v.get(i + 1)
                        && let Some(theirs) = next_bytes(next, self.p)
                        && (0..4).all(|k| mine[k] & theirs[k] == 0)
                    {
                        let one = self.one(node).unwrap();
                        self.insts.push(Inst::Rep {
                            one,
                            min: *min,
                            max: max.unwrap_or(u32::MAX),
                            how: How::Possessive,
                        });
                        continue;
                    }
                    self.node(x)?;
                }
            }
            Node::Alt(v) => self.alternation(v)?,
            Node::Group(b, kind) => self.group(b, *kind)?,
            Node::Repeat {
                node,
                min,
                max,
                how,
            } => self.repeat(node, *min, *max, *how)?,
            Node::Backref { r, fold } => {
                let groups = resolve(r, self.p).into_boxed_slice();
                self.insts.push(Inst::Backref {
                    groups,
                    fold: *fold,
                });
            }
            Node::Call(r) => {
                let g = resolve(r, self.p).first().copied().unwrap_or(0);
                let at = self.pc();
                self.insts.push(Inst::Call {
                    group: g,
                    target: 0,
                });
                self.calls.push((at, g));
            }
            Node::Cond { cond, yes, no } => self.conditional(cond, yes, no.as_deref())?,
            Node::Verb(v, name) => {
                if let Some(name) = name
                    && *v != Verb::Mark
                {
                    let m = self.mark(name);
                    self.insts.push(Inst::Mark {
                        name: m,
                        findable: false,
                    });
                }
                match v {
                    Verb::Accept => {
                        let closes = self
                            .open
                            .iter()
                            .rev()
                            .copied()
                            .collect::<Vec<_>>()
                            .into_boxed_slice();
                        self.insts.push(Inst::Accept { closes });
                    }
                    Verb::Fail => self.insts.push(Inst::Fail),
                    Verb::Commit => self.insts.push(Inst::Commit),
                    Verb::Prune => self.insts.push(Inst::Prune),
                    Verb::Skip => self.insts.push(Inst::Skip),
                    Verb::SkipTo(name) => {
                        let m = self.mark(name);
                        self.insts.push(Inst::SkipTo(m));
                    }
                    Verb::Then => self.insts.push(Inst::Then(self.scope)),
                    Verb::Mark => {
                        let m = self.mark(name.as_deref().unwrap_or_default());
                        self.insts.push(Inst::Mark {
                            name: m,
                            findable: true,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    fn alternation(&mut self, v: &[Node]) -> Result<(), Stop> {
        let scope = if v.iter().any(then_here) {
            Some(self.id())
        } else {
            None
        };
        if let Some(s) = scope {
            self.insts.push(Inst::ThenScope(s));
        }
        let outer = self.scope;
        let mut ends = Vec::new();
        for (i, alt) in v.iter().enumerate() {
            if scope.is_some() {
                self.scope = scope;
            }
            if i + 1 < v.len() {
                let split = self.pc();
                self.insts.push(Inst::Split {
                    first: split + 1,
                    second: 0,
                    scope,
                    looped: false,
                });
                self.node(alt)?;
                ends.push(self.pc());
                self.insts.push(Inst::Jmp(0));
                let next = self.pc();
                if let Inst::Split { second, .. } = &mut self.insts[split] {
                    *second = next;
                }
            } else {
                self.node(alt)?;
            }
        }
        self.scope = outer;
        let end = self.pc();
        for at in ends {
            self.insts[at] = Inst::Jmp(end);
        }
        self.fence = end;
        Ok(())
    }

    fn group(&mut self, b: &Node, kind: Kind) -> Result<(), Stop> {
        match kind {
            Kind::Plain => self.node(b),
            Kind::Capture(k) => {
                if self.group_pc[k as usize].is_none() {
                    self.group_pc[k as usize] = Some(self.pc());
                }
                self.insts.push(Inst::Open(k));
                self.open.push(k);
                self.node(b)?;
                self.open.pop();
                self.insts.push(Inst::Close(k));
                if self.called[k as usize] {
                    self.insts.push(Inst::Ret(k));
                }
                Ok(())
            }
            Kind::Atomic => {
                let id = self.id();
                self.insts.push(Inst::AtomicStart(id));
                self.node(b)?;
                self.insts.push(Inst::AtomicEnd(id));
                Ok(())
            }
            Kind::ScriptRun { atomic } => {
                // The start kept in a register, the body (atomic, for `(*asr:`), then the check.
                let r = self.regs;
                self.regs += 1;
                self.insts.push(Inst::LoopStart(r));
                if atomic {
                    self.group(b, Kind::Atomic)?;
                } else {
                    self.node(b)?;
                }
                self.insts.push(Inst::ScriptRun(r));
                Ok(())
            }
            Kind::Look {
                behind,
                negated,
                atomic,
            } => {
                let kind = if negated {
                    LookKind::Neg
                } else {
                    LookKind::Pos
                };
                let start = self.look(b, behind, kind, atomic || negated)?;
                let after = self.pc();
                if let Inst::LookStart { ok, alt, .. } = &mut self.insts[start] {
                    *ok = after;
                    *alt = after;
                }
                Ok(())
            }
        }
    }

    /// A lookaround's code; the pc of its start, whose targets the caller fills.
    fn look(
        &mut self,
        b: &Node,
        behind: bool,
        kind: LookKind,
        atomic: bool,
    ) -> Result<usize, Stop> {
        let id = self.id();
        let start = self.pc();
        self.insts.push(Inst::LookStart {
            id,
            kind,
            atomic,
            ok: 0,
            alt: 0,
        });
        let outer_scope = self.scope.take();
        let outer_open = std::mem::take(&mut self.open);
        if behind {
            let (min, max) = lookbehind_length(b, self.p)?;
            self.insts.push(Inst::LbStart { min, max });
            self.node(b)?;
            self.insts.push(Inst::LbEnd(id));
        } else {
            self.node(b)?;
        }
        self.insts.push(Inst::LookEnd(id));
        self.scope = outer_scope;
        self.open = outer_open;
        Ok(start)
    }

    fn conditional(&mut self, cond: &Cond, yes: &Node, no: Option<&Node>) -> Result<(), Stop> {
        let branches = |e: &mut Self, at: usize| -> Result<(), Stop> {
            e.node(yes)?;
            let jmp = e.pc();
            e.insts.push(Inst::Jmp(0));
            let no_pc = e.pc();
            if let Some(no) = no {
                e.node(no)?;
            }
            let end = e.pc();
            e.insts[jmp] = Inst::Jmp(end);
            e.fence = end;
            let yes_pc = at_after_look(at, &e.insts);
            match &mut e.insts[at] {
                Inst::CondGroup { no, .. } | Inst::CondRec { no, .. } => *no = no_pc,
                Inst::LookStart { ok, alt, kind, .. } => {
                    if *kind == LookKind::CondPos {
                        *ok = yes_pc;
                        *alt = no_pc;
                    } else {
                        *ok = no_pc;
                        *alt = yes_pc;
                    }
                }
                _ => {}
            }
            Ok(())
        };
        match cond {
            Cond::Group(r) => {
                let at = self.pc();
                let groups = resolve(r, self.p).into_boxed_slice();
                self.insts.push(Inst::CondGroup { groups, no: 0 });
                branches(self, at)
            }
            Cond::Recursion(r) => {
                let at = self.pc();
                let groups = r.as_ref().map(|r| resolve(r, self.p).into_boxed_slice());
                self.insts.push(Inst::CondRec { groups, no: 0 });
                branches(self, at)
            }
            Cond::Define => {
                let jmp = self.pc();
                self.insts.push(Inst::Jmp(0));
                self.node(yes)?;
                let end = self.pc();
                self.insts[jmp] = Inst::Jmp(end);
                self.fence = end;
                Ok(())
            }
            Cond::Version(true) => self.node(yes),
            Cond::Version(false) => match no {
                Some(no) => self.node(no),
                None => Ok(()),
            },
            Cond::Assert(a) => {
                let Node::Group(
                    body,
                    Kind::Look {
                        behind, negated, ..
                    },
                ) = &**a
                else {
                    return Err(not_compiled("an assertion expected after (?("));
                };
                let kind = if *negated {
                    LookKind::CondNeg
                } else {
                    LookKind::CondPos
                };
                let at = self.look(body, *behind, kind, true)?;
                branches(self, at)
            }
        }
    }

    fn repeat(&mut self, node: &Node, min: u32, max: Option<u32>, how: How) -> Result<(), Stop> {
        if single(node) {
            let one = self.one(node).unwrap();
            self.insts.push(Inst::Rep {
                one,
                min,
                max: max.unwrap_or(u32::MAX),
                how,
            });
            return Ok(());
        }
        if how == How::Possessive {
            let id = self.id();
            self.insts.push(Inst::AtomicStart(id));
            self.repeat(node, min, max, How::Greedy)?;
            self.insts.push(Inst::AtomicEnd(id));
            return Ok(());
        }
        let greedy = how == How::Greedy;
        for _ in 0..min {
            self.node(node)?;
        }
        match max {
            None => {
                let empty = first_of(node, self.p).1
                    || matches!(
                        node,
                        Node::Backref { .. } | Node::Call(_) | Node::Cond { .. }
                    );
                let top = self.pc();
                self.insts.push(Inst::Split {
                    first: 0,
                    second: 0,
                    scope: None,
                    looped: true,
                });
                let body = self.pc();
                let reg = if empty {
                    let r = self.regs;
                    self.regs += 1;
                    self.insts.push(Inst::LoopStart(r));
                    Some(r)
                } else {
                    None
                };
                self.node(node)?;
                let end_at = self.pc();
                match reg {
                    Some(r) => self.insts.push(Inst::LoopEnd {
                        reg: r,
                        back: top,
                        exit: 0,
                    }),
                    None => self.insts.push(Inst::Jmp(top)),
                }
                let exit = self.pc();
                if let Inst::LoopEnd { exit: x, .. } = &mut self.insts[end_at] {
                    *x = exit;
                }
                self.insts[top] = if greedy {
                    Inst::Split {
                        first: body,
                        second: exit,
                        scope: None,
                        looped: true,
                    }
                } else {
                    Inst::Split {
                        first: exit,
                        second: body,
                        scope: None,
                        looped: true,
                    }
                };
            }
            Some(m) => {
                let mut splits = Vec::new();
                for _ in min..m {
                    splits.push(self.pc());
                    self.insts.push(Inst::Split {
                        first: 0,
                        second: 0,
                        scope: None,
                        looped: false,
                    });
                    self.node(node)?;
                }
                let exit = self.pc();
                for at in splits {
                    self.insts[at] = if greedy {
                        Inst::Split {
                            first: at + 1,
                            second: exit,
                            scope: None,
                            looped: false,
                        }
                    } else {
                        Inst::Split {
                            first: exit,
                            second: at + 1,
                            scope: None,
                            looped: false,
                        }
                    };
                }
            }
        }
        self.fence = self.pc();
        Ok(())
    }
}

/// The pc after a lookaround that starts at `at`.
fn at_after_look(at: usize, insts: &[Inst]) -> usize {
    let Inst::LookStart { id, .. } = insts[at] else {
        return at + 1;
    };
    let mut i = at + 1;
    while i < insts.len() {
        if insts[i] == Inst::LookEnd(id) {
            return i + 1;
        }
        i += 1;
    }
    insts.len()
}

/// The bytes the next item in a sequence begins with, where it is a single character that must
/// match.
fn next_bytes(n: &Node, p: &Parsed) -> Option<[u64; 4]> {
    match n {
        Node::Repeat { node, min, .. } if *min > 0 && single(node) => one_bytes(node, p),
        n if single(n) => one_bytes(n, p),
        _ => None,
    }
}

/// Whether a `(*THEN)` in this alternative backs into the alternation holding it: one not inside
/// a nested alternation or a lookaround.
fn then_here(n: &Node) -> bool {
    match n {
        Node::Verb(Verb::Then, _) => true,
        Node::Seq(v) => v.iter().any(then_here),
        Node::Alt(_) => false,
        Node::Group(_, Kind::Look { .. }) => false,
        Node::Group(b, _) => then_here(b),
        Node::Repeat { node, .. } => then_here(node),
        Node::Cond { yes, no, .. } => then_here(yes) || no.as_ref().is_some_and(|x| then_here(x)),
        _ => false,
    }
}
