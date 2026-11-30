// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The backtracking machine: one match from an offset, its choices and the trail of what each
//! step changed held on its own stacks, never on Rust's.

use super::compile::{First, Fold, Inst, LookKind, One, Program};
use super::parse::{How, Look, Newline};
use super::tables::{GRAPHEME_CARRY, GRAPHEME_EP, GRAPHEME_RI, GRAPHEME_ZWJ};
use super::{Options, Stop, past_budget, unicode};

/// The most steps (choices made and taken back) one start of a match may take.
const ATTEMPT_STEPS: u64 = 500_000;
/// The most entries the machine's stacks may hold at once.
const STACK_ENTRIES: usize = 16_384;
/// The deepest the current way through may go: each repeat of a group, each call and each
/// capture closed on it counts one.
const DEPTH: u32 = 4_096;
/// The most instructions one call may run, over every start.
const TOTAL_STEPS: u64 = 4_000_000_000;

const UNSET: usize = usize::MAX;

/// A match: each group's start and end in bytes, group 0 first, None where a group is unset;
/// and the last mark passed on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Captures {
    pub groups: Vec<Option<(usize, usize)>>,
    pub mark: Option<Vec<u8>>,
}

#[derive(Clone, Copy, Debug)]
enum Choice {
    Alt {
        pc: usize,
        scope: Option<u32>,
    },
    ThenScope(u32),
    RepBack {
        next: usize,
        min: u32,
        count: u32,
    },
    RepMore {
        rep: usize,
        count: u32,
    },
    LbNext {
        body: usize,
        k: u32,
        min: u32,
    },
    Atomic(u32),
    Look {
        at: usize,
        origin: usize,
        done: bool,
    },
    Call,
    /// A verb, with the barrier of the call it was passed in.
    Verb {
        v: V,
        call: Option<usize>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum V {
    Commit,
    Prune,
    Skip(usize),
    Then(Option<u32>),
}

#[derive(Clone, Copy, Debug)]
struct Entry {
    choice: Choice,
    pos: usize,
    trail: usize,
}

#[derive(Clone, Debug)]
struct Saved {
    slots: Vec<usize>,
    pending: Vec<usize>,
    regs: Vec<usize>,
}

#[derive(Clone, Debug)]
struct Frame {
    group: u32,
    ret: usize,
    saved: Saved,
    barrier: usize,
}

#[derive(Debug)]
enum Undo {
    Slot(usize, usize),
    Pending(usize, usize),
    Reg(usize, usize),
    Start(usize),
    Mark(Option<u32>),
    Marks(usize),
    FramePush,
    FramePop(Box<Frame>),
    Restore(Box<Saved>),
    LookDone(usize),
    Depth(u32),
}

/// How one start of a match ended.
enum End {
    Matched,
    NoMatch,
    Commit,
    Prune,
    SkipTo(usize),
}

/// What a failure leads to: on from the machine's state, or the end of this start.
enum Flow {
    Resume,
    End(End),
}

struct Vm<'a> {
    prog: &'a Program,
    s: &'a [u8],
    utf: bool,
    offset: usize,
    notempty_atstart: bool,
    pc: usize,
    pos: usize,
    start: usize,
    slots: Vec<usize>,
    pending: Vec<usize>,
    regs: Vec<usize>,
    frames: Vec<Frame>,
    mark: Option<u32>,
    marks: Vec<(u32, usize)>,
    stack: Vec<Entry>,
    trail: Vec<Undo>,
    steps: u64,
    total: u64,
    /// Whether a start has ended at a (*PRUNE).
    pruned: bool,
    depth: u32,
}

pub(super) fn find_at(
    prog: &Program,
    s: &[u8],
    offset: usize,
    opts: Options,
) -> Result<Option<super::Captures>, Stop> {
    if offset > s.len() {
        return Ok(None);
    }
    if let Some([a, b]) = prog.required
        && !s[offset..].iter().any(|&c| c == a || c == b)
    {
        return Ok(None);
    }
    let anchored = opts.anchored || prog.anchored || prog.at_offset;
    let n = prog.groups as usize + 1;
    let mut vm = Vm {
        prog,
        s,
        utf: prog.utf,
        offset,
        notempty_atstart: opts.notempty_atstart || prog.notempty_atstart,
        pc: 0,
        pos: offset,
        start: offset,
        slots: vec![UNSET; 2 * n],
        pending: vec![UNSET; n],
        regs: vec![UNSET; prog.regs as usize],
        frames: Vec::new(),
        mark: None,
        marks: Vec::new(),
        stack: Vec::new(),
        trail: Vec::new(),
        steps: 0,
        total: 0,
        pruned: false,
        depth: 0,
    };
    let mut at = offset;
    loop {
        if prog.at_subject_start && at > 0 {
            return Ok(None);
        }
        if !anchored && let First::Bytes(bits) = &prog.first {
            match s[at..]
                .iter()
                .position(|&b| bits[(b >> 6) as usize] & (1 << (b & 63)) != 0)
            {
                Some(k) => at += k,
                None => return Ok(None),
            }
        }
        let end = vm.attempt(at)?;
        if matches!(end, End::Prune) {
            vm.pruned = true;
        }
        let next = match end {
            End::Matched => return Ok(Some(vm.captures())),
            End::Commit => return Ok(None),
            End::NoMatch | End::Prune => {
                if prog.crlf_skip && s[at..].starts_with(b"\r\n") {
                    at + 2
                } else {
                    vm.next_char(at)
                }
            }
            End::SkipTo(p) => {
                if p > at {
                    p
                } else {
                    vm.next_char(at)
                }
            }
        };
        if anchored || next > s.len() {
            return Ok(None);
        }
        at = next;
    }
}

impl<'a> Vm<'a> {
    fn next_char(&self, at: usize) -> usize {
        if at >= self.s.len() {
            return at + 1;
        }
        let mut p = at + 1;
        if self.utf {
            while p < self.s.len() && self.s[p] & 0xC0 == 0x80 {
                p += 1;
            }
        }
        p
    }

    fn prev_char(&self, at: usize) -> usize {
        let mut p = at - 1;
        if self.utf {
            while p > 0 && self.s[p] & 0xC0 == 0x80 {
                p -= 1;
            }
        }
        p
    }

    /// The character at `p` (before the end) and its length.
    fn decode(&self, p: usize) -> (u32, usize) {
        let b = self.s[p];
        if !self.utf || b < 0x80 {
            return (b as u32, 1);
        }
        let len = match b {
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF7 => 4,
            _ => return (0xFFFD, 1),
        };
        let end = (p + len).min(self.s.len());
        match std::str::from_utf8(&self.s[p..end])
            .ok()
            .and_then(|t| t.chars().next())
        {
            Some(c) => (c as u32, len),
            None => (0xFFFD, 1),
        }
    }

    fn captures(&self) -> super::Captures {
        let n = self.prog.groups as usize + 1;
        let mut groups = Vec::with_capacity(n);
        groups.push(Some((self.start, self.pos)));
        for k in 1..n {
            let (a, b) = (self.slots[2 * k], self.slots[2 * k + 1]);
            groups.push(if a == UNSET { None } else { Some((a, b)) });
        }
        super::Captures {
            groups,
            mark: self.mark.map(|m| self.prog.marks[m as usize].clone()),
        }
    }

    fn attempt(&mut self, at: usize) -> Result<End, Stop> {
        self.slots.fill(UNSET);
        self.pending.fill(UNSET);
        self.regs.fill(UNSET);
        self.frames.clear();
        self.stack.clear();
        self.trail.clear();
        self.marks.clear();
        self.mark = None;
        self.start = at;
        self.pos = at;
        self.pc = 0;
        self.steps = 0;
        self.depth = 0;
        self.run()
    }

    fn log(&mut self, u: Undo) {
        if !self.stack.is_empty() {
            self.trail.push(u);
        }
    }

    fn push(&mut self, choice: Choice, pos: usize) -> Result<(), Stop> {
        if self.stack.len() + self.trail.len() >= STACK_ENTRIES {
            return Err(past_budget("stack"));
        }
        self.steps += 1;
        if self.steps > ATTEMPT_STEPS {
            return Err(past_budget("steps"));
        }
        self.stack.push(Entry {
            choice,
            pos,
            trail: self.trail.len(),
        });
        Ok(())
    }

    fn undo_to(&mut self, len: usize) {
        while self.trail.len() > len {
            match self.trail.pop().unwrap() {
                Undo::Slot(i, v) => self.slots[i] = v,
                Undo::Pending(i, v) => self.pending[i] = v,
                Undo::Reg(i, v) => self.regs[i] = v,
                Undo::Start(v) => self.start = v,
                Undo::Mark(v) => self.mark = v,
                Undo::Marks(n) => self.marks.truncate(n),
                Undo::FramePush => {
                    self.frames.pop();
                }
                Undo::FramePop(f) => self.frames.push(*f),
                Undo::Restore(saved) => {
                    let Saved {
                        slots,
                        pending,
                        regs,
                    } = *saved;
                    self.slots = slots;
                    self.pending = pending;
                    self.regs = regs;
                }
                Undo::Depth(d) => self.depth = d,
                Undo::LookDone(i) => {
                    if let Some(Entry {
                        choice: Choice::Look { done, .. },
                        ..
                    }) = self.stack.get_mut(i)
                    {
                        *done = false;
                    }
                }
            }
        }
    }

    /// Removes the stack from `i` up, keeping the trail.
    fn cut(&mut self, i: usize) {
        self.stack.truncate(i);
        if self.stack.is_empty() {
            self.trail.clear();
        }
    }

    fn deepen(&mut self) -> Result<(), Stop> {
        let old = self.depth;
        self.log(Undo::Depth(old));
        self.depth += 1;
        if self.depth > DEPTH {
            return Err(past_budget("depth"));
        }
        Ok(())
    }

    fn saved(&self) -> Saved {
        Saved {
            slots: self.slots.clone(),
            pending: self.pending.clone(),
            regs: self.regs.clone(),
        }
    }

    fn is_word(&self, c: u32, ucp: bool) -> Result<bool, Stop> {
        if ucp {
            return Ok(unicode::is_word(c));
        }
        if c >= 128 {
            return Ok(false);
        }
        Ok((c as u8).is_ascii_alphanumeric() || c == b'_' as u32)
    }

    /// The newline that starts at `p`, by its length.
    fn newline_at(&self, p: usize) -> Option<usize> {
        let s = &self.s[p..];
        let c = *s.first()?;
        match self.prog.newline {
            Newline::Lf => (c == b'\n').then_some(1),
            Newline::Cr => (c == b'\r').then_some(1),
            Newline::Nul => (c == 0).then_some(1),
            Newline::CrLf => s.starts_with(b"\r\n").then_some(2),
            Newline::AnyCrLf => {
                if s.starts_with(b"\r\n") {
                    Some(2)
                } else {
                    (c == b'\r' || c == b'\n').then_some(1)
                }
            }
            Newline::Any => {
                if s.starts_with(b"\r\n") {
                    Some(2)
                } else if matches!(c, 0x0A..=0x0D) {
                    Some(1)
                } else if self.utf {
                    if s.starts_with(b"\xc2\x85") {
                        Some(2)
                    } else if s.starts_with(b"\xe2\x80\xa8") || s.starts_with(b"\xe2\x80\xa9") {
                        Some(3)
                    } else {
                        None
                    }
                } else {
                    (c == 0x85).then_some(1)
                }
            }
        }
    }

    /// Whether a newline ends at `p`.
    fn newline_before(&self, p: usize) -> bool {
        if p == 0 {
            return false;
        }
        let s = &self.s[..p];
        let last = s[p - 1];
        match self.prog.newline {
            Newline::Lf => last == b'\n',
            Newline::Cr => last == b'\r',
            Newline::Nul => last == 0,
            Newline::CrLf => s.ends_with(b"\r\n"),
            Newline::AnyCrLf | Newline::Any => {
                if last == b'\n' {
                    return true;
                }
                if last == b'\r' {
                    // A CR followed by its LF is the first half of one newline.
                    return self.s.get(p) != Some(&b'\n');
                }
                if self.prog.newline == Newline::AnyCrLf {
                    return false;
                }
                if matches!(last, 0x0B | 0x0C) {
                    return true;
                }
                if self.utf {
                    s.ends_with(b"\xc2\x85")
                        || s.ends_with(b"\xe2\x80\xa8")
                        || s.ends_with(b"\xe2\x80\xa9")
                } else {
                    last == 0x85
                }
            }
        }
    }

    fn look(&self, l: Look) -> Result<bool, Stop> {
        let (p, n) = (self.pos, self.s.len());
        Ok(match l {
            Look::SubjectStart => p == 0,
            Look::LineStart => p == 0 || (p != n && self.newline_before(p)),
            Look::End => p == n || self.newline_at(p).is_some_and(|l| p + l == n),
            Look::SubjectEnd => p == n,
            Look::LineEnd => p == n || self.newline_at(p).is_some(),
            Look::MatchStart => p == self.offset,
            Look::Word { negated, ucp } => {
                let before = if p > 0 {
                    self.is_word(self.decode(self.prev_char(p)).0, ucp)?
                } else {
                    false
                };
                let after = if p < n {
                    self.is_word(self.decode(p).0, ucp)?
                } else {
                    false
                };
                (before != after) != negated
            }
        })
    }

    /// Whether `d` (the subject) matches `c` (the pattern) caseless.
    fn fold_eq(&self, c: u32, d: u32, restrict: bool) -> Result<bool, Stop> {
        if c == d {
            return Ok(true);
        }
        if c < 128 && d < 128 {
            return Ok((c as u8).is_ascii_alphabetic() && (c ^ 0x20) == d);
        }
        if !(self.utf || self.prog.ucp) {
            return Ok(false);
        }
        Ok(unicode::caseless_eq(c, d, restrict))
    }

    /// The length of what one single-character matcher takes at `p`, if it matches.
    fn one_at(&self, one: One, p: usize) -> Result<Option<usize>, Stop> {
        if p >= self.s.len() {
            return Ok(None);
        }
        Ok(match one {
            One::Char(c, fold) => {
                let (d, l) = self.decode(p);
                let hit = match fold {
                    Fold::No => d == c,
                    Fold::Ascii { other, high } => d == c || d == other as u32 || Some(d) == high,
                    Fold::High { restrict } => self.fold_eq(c, d, restrict)?,
                };
                hit.then_some(l)
            }
            One::Any => Some(self.decode(p).1),
            One::AnyNl => {
                if self.newline_at(p).is_some() {
                    None
                } else {
                    Some(self.decode(p).1)
                }
            }
            One::CodeUnit => Some(1),
            One::Set(i) => {
                let (d, l) = self.decode(p);
                self.prog.sets[i as usize].test(d, self.utf).then_some(l)
            }
        })
    }

    /// The end of the extended grapheme cluster that starts at `p`, as \X takes it.
    fn grapheme(&self, p: usize) -> Option<usize> {
        if p >= self.s.len() {
            return None;
        }
        let (c, l) = self.decode(p);
        let mut prev = unicode::grapheme_class(c);
        let mut at = p + l;
        // Whether the cluster so far ends with an extended pictographic and what may follow it
        // before a joiner, and whether it ends with a joiner just after those.
        let mut pictographic = prev == GRAPHEME_EP;
        let mut joined = false;
        // The regional indicators that end at `at`, counted back through the subject.
        let mut indicators = 0usize;
        if prev == GRAPHEME_RI {
            indicators = 1;
            let mut q = p;
            while q > 0 {
                let b = self.prev_char(q);
                if unicode::grapheme_class(self.decode(b).0) != GRAPHEME_RI {
                    break;
                }
                indicators += 1;
                q = b;
            }
        }
        while at < self.s.len() {
            let (d, m) = self.decode(at);
            let next = unicode::grapheme_class(d);
            let joins = if prev == GRAPHEME_RI && next == GRAPHEME_RI {
                indicators % 2 == 1
            } else if prev == GRAPHEME_ZWJ && next == GRAPHEME_EP {
                joined
            } else {
                unicode::grapheme_joins(prev, next)
            };
            if !joins {
                break;
            }
            joined = next == GRAPHEME_ZWJ && pictographic;
            pictographic =
                next == GRAPHEME_EP || (pictographic && GRAPHEME_CARRY & (1 << next) != 0);
            indicators = if next == GRAPHEME_RI {
                indicators + 1
            } else {
                0
            };
            prev = next;
            at += m;
        }
        Some(at)
    }

    fn bsr(&self, p: usize) -> Option<usize> {
        let s = &self.s[p..];
        let c = *s.first()?;
        if s.starts_with(b"\r\n") {
            return Some(2);
        }
        if c == b'\r' || c == b'\n' {
            return Some(1);
        }
        if self.prog.bsr_anycrlf {
            return None;
        }
        if c == 0x0B || c == 0x0C {
            return Some(1);
        }
        if self.utf {
            if s.starts_with(b"\xc2\x85") {
                return Some(2);
            }
            if s.starts_with(b"\xe2\x80\xa8") || s.starts_with(b"\xe2\x80\xa9") {
                return Some(3);
            }
            None
        } else {
            (c == 0x85).then_some(1)
        }
    }

    /// The length a backreference to `text` takes at `p`, if it matches: caseless, by the whole
    /// caseless sets, which `r` does not narrow here.
    fn backref(&self, a: usize, b: usize, fold: bool, p: usize) -> Result<Option<usize>, Stop> {
        let text = &self.s[a..b];
        if !fold {
            return Ok(self.s[p..].starts_with(text).then_some(text.len()));
        }
        let mut i = a;
        let mut j = p;
        while i < b {
            if j >= self.s.len() {
                return Ok(None);
            }
            let (c, l) = self.decode(i);
            let (d, m) = self.decode(j);
            if !self.fold_eq(c, d, false)? {
                return Ok(None);
            }
            i += l;
            j += m;
        }
        Ok(Some(j - p))
    }

    fn set_slot(&mut self, i: usize, v: usize) {
        let old = self.slots[i];
        self.log(Undo::Slot(i, old));
        self.slots[i] = v;
    }

    fn close(&mut self, k: usize) {
        let start = self.pending[k];
        self.set_slot(2 * k, start);
        self.set_slot(2 * k + 1, self.pos);
    }

    fn return_from_call(&mut self) {
        let frame = self.frames.pop().unwrap();
        let current = self.saved();
        self.slots.clone_from(&frame.saved.slots);
        self.pending.clone_from(&frame.saved.pending);
        self.regs.clone_from(&frame.saved.regs);
        self.pc = frame.ret;
        self.log(Undo::Restore(Box::new(current)));
        self.log(Undo::FramePop(Box::new(frame)));
    }

    /// The topmost lookaround barrier of `id` still open.
    fn barrier(&self, id: u32) -> usize {
        for i in (0..self.stack.len()).rev() {
            if let Choice::Look {
                at, done: false, ..
            } = self.stack[i].choice
                && let Inst::LookStart { id: j, .. } = self.prog.insts[at]
                && j == id
            {
                return i;
            }
        }
        unreachable!("a lookaround's end without its start")
    }

    /// A lookaround's body has matched: the barrier at `i` ends it.
    fn look_matched(&mut self, i: usize) -> Flow {
        let Choice::Look { at, origin, .. } = self.stack[i].choice else {
            unreachable!()
        };
        let Inst::LookStart {
            kind, atomic, ok, ..
        } = self.prog.insts[at]
        else {
            unreachable!()
        };
        match kind {
            LookKind::Pos => {
                if atomic {
                    self.cut(i);
                } else {
                    if let Choice::Look { done, .. } = &mut self.stack[i].choice {
                        *done = true;
                    }
                    self.log(Undo::LookDone(i));
                }
                self.pos = origin;
                self.pc = ok;
                Flow::Resume
            }
            LookKind::CondPos => {
                self.cut(i);
                self.pos = origin;
                self.pc = ok;
                Flow::Resume
            }
            LookKind::Neg | LookKind::CondNeg => {
                let trail = self.stack[i].trail;
                self.undo_to(trail);
                self.cut(i);
                if kind == LookKind::CondNeg {
                    self.pos = origin;
                    self.pc = ok;
                    return Flow::Resume;
                }
                Flow::End(End::NoMatch)
            }
        }
    }

    /// A lookaround barrier taken back: its body found no match.
    fn look_failed(&mut self, at: usize, origin: usize) -> bool {
        let Inst::LookStart { kind, alt, .. } = self.prog.insts[at] else {
            unreachable!()
        };
        if kind == LookKind::Pos {
            return false;
        }
        self.pos = origin;
        self.pc = alt;
        true
    }

    fn run(&mut self) -> Result<End, Stop> {
        let prog = self.prog;
        loop {
            self.total += 1;
            if self.total > TOTAL_STEPS {
                return Err(past_budget("steps"));
            }
            let ok = match &prog.insts[self.pc] {
                Inst::One(one) => match self.one_at(*one, self.pos)? {
                    Some(l) => {
                        self.pos += l;
                        self.pc += 1;
                        true
                    }
                    None => false,
                },
                Inst::Lit(bytes) => {
                    if self.s[self.pos..].starts_with(bytes) {
                        self.pos += bytes.len();
                        self.pc += 1;
                        true
                    } else {
                        false
                    }
                }
                Inst::Grapheme => match self.grapheme(self.pos) {
                    Some(end) => {
                        self.pos = end;
                        self.pc += 1;
                        true
                    }
                    None => false,
                },
                Inst::Bsr => match self.bsr(self.pos) {
                    Some(l) => {
                        self.pos += l;
                        self.pc += 1;
                        true
                    }
                    None => false,
                },
                Inst::Look(l) => {
                    if self.look(*l)? {
                        self.pc += 1;
                        true
                    } else {
                        false
                    }
                }
                &Inst::Rep { one, min, max, how } => self.rep(one, min, max, how)?,
                &Inst::Split {
                    first,
                    second,
                    scope,
                    looped,
                } => {
                    if looped {
                        self.deepen()?;
                    }
                    self.push(Choice::Alt { pc: second, scope }, self.pos)?;
                    self.pc = first;
                    true
                }
                &Inst::Jmp(t) => {
                    self.pc = t;
                    true
                }
                &Inst::Open(k) => {
                    let k = k as usize;
                    let old = self.pending[k];
                    self.log(Undo::Pending(k, old));
                    self.pending[k] = self.pos;
                    self.pc += 1;
                    true
                }
                &Inst::Close(k) => {
                    self.deepen()?;
                    self.close(k as usize);
                    self.pc += 1;
                    true
                }
                &Inst::LoopStart(r) => {
                    let r = r as usize;
                    let old = self.regs[r];
                    self.log(Undo::Reg(r, old));
                    self.regs[r] = self.pos;
                    self.pc += 1;
                    true
                }
                &Inst::ScriptRun(reg) => {
                    let from = self.regs[reg as usize];
                    if unicode::script_run(&self.s[from..self.pos], self.utf) {
                        self.pc += 1;
                        true
                    } else {
                        false
                    }
                }
                &Inst::LoopEnd { reg, back, exit } => {
                    self.pc = if self.pos == self.regs[reg as usize] {
                        exit
                    } else {
                        back
                    };
                    true
                }
                &Inst::ThenScope(id) => {
                    self.push(Choice::ThenScope(id), self.pos)?;
                    self.pc += 1;
                    true
                }
                &Inst::AtomicStart(id) => {
                    self.push(Choice::Atomic(id), self.pos)?;
                    self.pc += 1;
                    true
                }
                &Inst::AtomicEnd(id) => {
                    let i = (0..self.stack.len())
                        .rev()
                        .find(|&i| matches!(self.stack[i].choice, Choice::Atomic(j) if j == id))
                        .expect("an atomic group's end without its start");
                    self.cut(i);
                    self.pc += 1;
                    true
                }
                Inst::LookStart { .. } => {
                    let at = self.pc;
                    self.push(
                        Choice::Look {
                            at,
                            origin: self.pos,
                            done: false,
                        },
                        self.pos,
                    )?;
                    self.pc += 1;
                    true
                }
                &Inst::LbStart { min, max } => {
                    let mut k = 0;
                    let mut p = self.pos;
                    while k < max && p > 0 {
                        p = self.prev_char(p);
                        k += 1;
                    }
                    if k < min {
                        false
                    } else {
                        if k > min {
                            self.push(
                                Choice::LbNext {
                                    body: self.pc + 1,
                                    k,
                                    min,
                                },
                                p,
                            )?;
                        }
                        self.pos = p;
                        self.pc += 1;
                        true
                    }
                }
                &Inst::LbEnd(id) => {
                    let i = self.barrier(id);
                    let Choice::Look { origin, .. } = self.stack[i].choice else {
                        unreachable!()
                    };
                    if self.pos == origin {
                        self.pc += 1;
                        true
                    } else {
                        false
                    }
                }
                &Inst::LookEnd(id) => {
                    let i = self.barrier(id);
                    match self.look_matched(i) {
                        Flow::Resume => true,
                        Flow::End(_) => false,
                    }
                }
                Inst::Backref { groups, fold } => {
                    let set = groups
                        .iter()
                        .map(|&g| g as usize)
                        .find(|&g| self.slots[2 * g] != UNSET);
                    match set {
                        None => false,
                        Some(g) => match self.backref(
                            self.slots[2 * g],
                            self.slots[2 * g + 1],
                            *fold,
                            self.pos,
                        )? {
                            Some(l) => {
                                self.pos += l;
                                self.pc += 1;
                                true
                            }
                            None => false,
                        },
                    }
                }
                &Inst::Call { group, target } => {
                    self.deepen()?;
                    self.push(Choice::Call, self.pos)?;
                    let frame = Frame {
                        group,
                        ret: self.pc + 1,
                        saved: self.saved(),
                        barrier: self.stack.len() - 1,
                    };
                    self.frames.push(frame);
                    self.log(Undo::FramePush);
                    self.pc = target;
                    true
                }
                &Inst::Ret(k) => {
                    if self.frames.last().is_some_and(|f| f.group == k) {
                        self.return_from_call();
                    } else {
                        self.pc += 1;
                    }
                    true
                }
                Inst::CondGroup { groups, no } => {
                    let set = groups.iter().any(|&g| self.slots[2 * g as usize] != UNSET);
                    self.pc = if set { self.pc + 1 } else { *no };
                    true
                }
                Inst::CondRec { groups, no } => {
                    let yes = match groups {
                        None => !self.frames.is_empty(),
                        Some(gs) => self.frames.last().is_some_and(|f| gs.contains(&f.group)),
                    };
                    self.pc = if yes { self.pc + 1 } else { *no };
                    true
                }
                Inst::Keep => {
                    let old = self.start;
                    self.log(Undo::Start(old));
                    self.start = self.pos;
                    self.pc += 1;
                    true
                }
                Inst::Accept { closes } => {
                    for &k in closes.iter() {
                        self.close(k as usize);
                    }
                    match self.accept()? {
                        Some(end) => return Ok(end),
                        None => true,
                    }
                }
                Inst::Commit => {
                    self.verb_here(V::Commit)?;
                    self.pc += 1;
                    true
                }
                Inst::Prune | Inst::Then(None) if self.pruned => {
                    return Err(Stop::Refused(
                        "a (*PRUNE) met again after one moved the start, where PHP's JIT answers otherwise than PCRE's rules".into(),
                    ));
                }
                Inst::Prune => {
                    self.verb_here(V::Prune)?;
                    self.pc += 1;
                    true
                }
                Inst::Skip => {
                    self.verb_here(V::Skip(self.pos))?;
                    self.pc += 1;
                    true
                }
                &Inst::SkipTo(m) => {
                    if let Some(&(_, p)) = self.marks.iter().rev().find(|(n, _)| *n == m) {
                        self.verb_here(V::Skip(p))?;
                    }
                    self.pc += 1;
                    true
                }
                &Inst::Then(scope) => {
                    self.verb_here(V::Then(scope))?;
                    self.pc += 1;
                    true
                }
                &Inst::Mark { name, findable } => {
                    let old = self.mark;
                    self.log(Undo::Mark(old));
                    self.mark = Some(name);
                    if findable {
                        let n = self.marks.len();
                        self.log(Undo::Marks(n));
                        self.marks.push((name, self.pos));
                    }
                    self.pc += 1;
                    true
                }
                Inst::Fail => false,
                Inst::Match => {
                    if self.empty_refused() {
                        false
                    } else {
                        return Ok(End::Matched);
                    }
                }
            };
            if !ok {
                match self.fail()? {
                    Flow::Resume => {}
                    Flow::End(e) => return Ok(e),
                }
            }
        }
    }

    fn empty_refused(&self) -> bool {
        self.pos == self.start
            && (self.prog.notempty || (self.notempty_atstart && self.start == self.offset))
    }

    /// `(*ACCEPT)`: the innermost open lookaround or call ends here as matched, or the whole
    /// match does. None to go on from the machine's state.
    fn accept(&mut self) -> Result<Option<End>, Stop> {
        let call = self.frames.last().map(|f| f.barrier);
        for i in (0..self.stack.len()).rev() {
            match self.stack[i].choice {
                Choice::Look { done: false, .. } => {
                    return Ok(match self.look_matched(i) {
                        Flow::Resume => None,
                        Flow::End(_) => match self.fail()? {
                            Flow::Resume => None,
                            Flow::End(e) => Some(e),
                        },
                    });
                }
                Choice::Call if Some(i) == call => {
                    self.return_from_call();
                    return Ok(None);
                }
                _ => {}
            }
        }
        if self.empty_refused() {
            return Ok(match self.fail()? {
                Flow::Resume => None,
                Flow::End(e) => Some(e),
            });
        }
        Ok(Some(End::Matched))
    }

    fn rep(&mut self, one: One, min: u32, max: u32, how: How) -> Result<bool, Stop> {
        let mut count = 0u32;
        let mut p = self.pos;
        let want = if how == How::Lazy { min } else { max };
        while count < want {
            match self.one_at(one, p)? {
                Some(l) => {
                    p += l;
                    count += 1;
                }
                None => break,
            }
        }
        if count < min {
            return Ok(false);
        }
        match how {
            How::Greedy if count > min => {
                self.push(
                    Choice::RepBack {
                        next: self.pc + 1,
                        min,
                        count,
                    },
                    p,
                )?;
            }
            How::Lazy if count < max => {
                self.push(
                    Choice::RepMore {
                        rep: self.pc,
                        count,
                    },
                    p,
                )?;
            }
            _ => {}
        }
        self.pos = p;
        self.pc += 1;
        Ok(true)
    }

    /// Backtracks to the latest choice.
    fn fail(&mut self) -> Result<Flow, Stop> {
        loop {
            let Some(e) = self.stack.pop() else {
                return Ok(Flow::End(End::NoMatch));
            };
            self.undo_to(e.trail);
            self.steps += 1;
            if self.steps > ATTEMPT_STEPS {
                return Err(past_budget("steps"));
            }
            match e.choice {
                Choice::Alt { pc, .. } => {
                    self.pos = e.pos;
                    self.pc = pc;
                    return Ok(Flow::Resume);
                }
                Choice::ThenScope(_) | Choice::Atomic(_) | Choice::Call => {}
                Choice::Look { at, origin, .. } => {
                    if self.look_failed(at, origin) {
                        return Ok(Flow::Resume);
                    }
                }
                Choice::RepBack { next, min, count } => {
                    let p = self.prev_char(e.pos);
                    if count - 1 > min {
                        self.push(
                            Choice::RepBack {
                                next,
                                min,
                                count: count - 1,
                            },
                            p,
                        )?;
                    }
                    self.pos = p;
                    self.pc = next;
                    return Ok(Flow::Resume);
                }
                Choice::RepMore { rep, count } => {
                    let Inst::Rep { one, max, .. } = self.prog.insts[rep] else {
                        unreachable!()
                    };
                    if let Some(l) = self.one_at(one, e.pos)? {
                        let p = e.pos + l;
                        if count + 1 < max {
                            self.push(
                                Choice::RepMore {
                                    rep,
                                    count: count + 1,
                                },
                                p,
                            )?;
                        }
                        self.pos = p;
                        self.pc = rep + 1;
                        return Ok(Flow::Resume);
                    }
                }
                Choice::LbNext { body, k, min } => {
                    let p = self.next_char(e.pos);
                    if k - 1 > min {
                        self.push(
                            Choice::LbNext {
                                body,
                                k: k - 1,
                                min,
                            },
                            p,
                        )?;
                    }
                    self.pos = p;
                    self.pc = body;
                    return Ok(Flow::Resume);
                }
                Choice::Verb { v, call } => return self.verb(v, call),
            }
        }
    }

    /// Passes a verb: a choice that acts when backtracked onto.
    fn verb_here(&mut self, v: V) -> Result<(), Stop> {
        let call = self.frames.last().map(|f| f.barrier);
        self.push(Choice::Verb { v, call }, self.pos)
    }

    /// A verb backtracked onto: what it takes back, out to the boundary that holds it: a
    /// lookaround it was passed in, or the call it was passed in.
    fn verb(&mut self, v: V, call: Option<usize>) -> Result<Flow, Stop> {
        let then = match v {
            V::Then(s) => Some(s),
            _ => None,
        };
        loop {
            let Some(e) = self.stack.pop() else {
                return Ok(Flow::End(match v {
                    V::Commit => End::Commit,
                    V::Skip(p) => End::SkipTo(p),
                    _ => End::Prune,
                }));
            };
            self.undo_to(e.trail);
            match e.choice {
                Choice::Alt { pc, scope: Some(s) } if then == Some(Some(s)) => {
                    self.pos = e.pos;
                    self.pc = pc;
                    return Ok(Flow::Resume);
                }
                Choice::ThenScope(s) if then == Some(Some(s)) => return self.fail(),
                Choice::Look {
                    at,
                    origin,
                    done: false,
                } => {
                    let Inst::LookStart { kind, .. } = self.prog.insts[at] else {
                        unreachable!()
                    };
                    if kind == LookKind::Pos && then.is_none() {
                        continue;
                    }
                    if self.look_failed(at, origin) {
                        return Ok(Flow::Resume);
                    }
                    return self.fail();
                }
                Choice::Call if Some(self.stack.len()) == call => return self.fail(),
                _ => {}
            }
        }
    }
}
