// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Reading a pattern into its tree, as PCRE reads it: the start-of-pattern settings, escapes,
//! classes, groups of every kind, quantifiers, inline options and comments.

use super::class::{Builder, Mode, Named, Set};
use super::unicode::{self, Asked, SetId};
use super::{Modifiers, Stop, not_compiled, unicode_table};

/// The most groups a pattern may nest.
const NEST_LIMIT: usize = 250;
/// The largest number a quantifier may hold.
const QUANT_LIMIT: u32 = 65535;
/// The most capture groups a pattern may hold.
const GROUP_LIMIT: u32 = 65535;
/// The longest name a group may have.
const NAME_LIMIT: usize = 128;

/// The newline conventions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Newline {
    Lf,
    Cr,
    CrLf,
    AnyCrLf,
    Any,
    Nul,
}

/// A zero-width assertion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    /// `^` without `m`, and `\A`.
    SubjectStart,
    /// `^` under `m`.
    LineStart,
    /// `$` without `m` or `D`, and `\Z`.
    End,
    /// `$` under `D`, and `\z`.
    SubjectEnd,
    /// `$` under `m`.
    LineEnd,
    /// `\G`.
    MatchStart,
    /// `\b`, `\B`; `ucp` when a character from 128 up needs the tables.
    Word { negated: bool, ucp: bool },
}

/// How a quantifier repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum How {
    Greedy,
    Lazy,
    Possessive,
}

/// What a group is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Plain,
    Capture(u32),
    Atomic,
    /// A script run, `(*sr:` (`atomic` for `(*asr:`): what the body matched must be one.
    ScriptRun {
        atomic: bool,
    },
    /// A lookaround; `atomic` false for `(?*` and `(*napla:`.
    Look {
        behind: bool,
        negated: bool,
        atomic: bool,
    },
}

/// A reference to a group, by number or by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Ref {
    Num(u32),
    Name(Vec<u8>),
}

/// What a conditional tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Cond {
    Group(Ref),
    /// `(?(R)`, `(?(Rn)`, `(?(R&name)`: None for any recursion.
    Recursion(Option<Ref>),
    Define,
    Version(bool),
    /// A lookaround (a `Group` of kind `Look`).
    Assert(Box<Node>),
}

/// A backtracking verb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Verb {
    Accept,
    Fail,
    Commit,
    Prune,
    Skip,
    SkipTo(Vec<u8>),
    Then,
    Mark,
}

/// A node of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Node {
    Empty,
    /// A character: a byte, or a code point under UTF; `fold` when caseless.
    Char {
        c: u32,
        fold: bool,
        restrict: bool,
    },
    /// `.` (`dotall` under `s`) and `\N`.
    Any {
        dotall: bool,
    },
    /// `\C`.
    CodeUnit,
    Set(Box<Set>),
    /// `\R`.
    Bsr,
    /// `\X`.
    Grapheme,
    Assert(Look),
    /// `\K`.
    Keep,
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    Group(Box<Node>, Kind),
    Repeat {
        node: Box<Node>,
        min: u32,
        max: Option<u32>,
        how: How,
    },
    Backref {
        r: Ref,
        fold: bool,
    },
    Call(Ref),
    Cond {
        cond: Cond,
        yes: Box<Node>,
        no: Option<Box<Node>>,
    },
    /// A verb, with its name (`(*MARK:NAME)`, `(*PRUNE:NAME)` and the others).
    Verb(Verb, Option<Vec<u8>>),
}

/// A pattern read whole.
pub(super) struct Parsed {
    pub node: Node,
    pub groups: u32,
    pub names: Vec<(Vec<u8>, Vec<u32>)>,
    pub utf: bool,
    /// UTF from the `u` modifier (whose subject PHP checks), not `(*UTF)` alone.
    pub php_utf: bool,
    pub ucp: bool,
    pub newline: Newline,
    pub bsr_anycrlf: bool,
    pub anchored: bool,
    pub no_start_opt: bool,
    pub no_auto_possess: bool,
    pub notempty: bool,
    pub notempty_atstart: bool,
}

/// The options that change as a pattern is read.
#[derive(Clone, Copy, Debug)]
struct Flags {
    caseless: bool,
    multiline: bool,
    dotall: bool,
    extended: bool,
    extended_more: bool,
    no_auto_capture: bool,
    ungreedy: bool,
    dupnames: bool,
    restrict: bool,
    ascii_digit: bool,
    ascii_space: bool,
    ascii_word: bool,
    ascii_posix: bool,
}

struct Parser<'a> {
    p: &'a [u8],
    i: usize,
    utf: bool,
    ucp: bool,
    dollar_endonly: bool,
    newline: Newline,
    groups: u32,
    names: Vec<(Vec<u8>, u32)>,
    depth: usize,
    /// Whether the reader is inside `\Q...\E`.
    quoting: bool,
}

/// One escape, read.
enum Escape {
    Char(u32),
    Named(Named, bool),
    /// `\p` and `\P`: a set of the tables, or every code point outside it.
    Prop(SetId, bool),
    Node(Node),
    /// `\Q` or `\E`.
    Quote,
}

fn hex(b: u8) -> Option<u32> {
    (b as char).to_digit(16)
}

pub(super) fn parse(p: &[u8], m: &Modifiers) -> Result<Parsed, Stop> {
    let mut parsed = Parsed {
        node: Node::Empty,
        groups: 0,
        names: Vec::new(),
        utf: m.utf,
        php_utf: m.utf,
        ucp: m.utf,
        newline: Newline::Lf,
        bsr_anycrlf: false,
        anchored: m.anchored,
        no_start_opt: false,
        no_auto_possess: false,
        notempty: false,
        notempty_atstart: false,
    };
    let mut i = 0;
    // The settings PCRE reads at the very start of a pattern.
    while p[i..].starts_with(b"(*") {
        let Some(close) = p[i..].iter().position(|&c| c == b')') else {
            break;
        };
        let name = &p[i + 2..i + close];
        let (word, num) = match name.iter().position(|&c| c == b'=') {
            Some(eq) => (&name[..eq], Some(&name[eq + 1..])),
            None => (name, None),
        };
        let known = match (word, num) {
            (b"UTF", None) => {
                parsed.utf = true;
                true
            }
            (b"UCP", None) => {
                parsed.ucp = true;
                true
            }
            (b"NOTEMPTY", None) => {
                parsed.notempty = true;
                true
            }
            (b"NOTEMPTY_ATSTART", None) => {
                parsed.notempty_atstart = true;
                true
            }
            (b"NO_AUTO_POSSESS", None) => {
                parsed.no_auto_possess = true;
                true
            }
            (b"NO_START_OPT", None) => {
                parsed.no_start_opt = true;
                true
            }
            (b"NO_DOTSTAR_ANCHOR", None) | (b"NO_JIT", None) => true,
            (b"CR", None) => {
                parsed.newline = Newline::Cr;
                true
            }
            (b"LF", None) => {
                parsed.newline = Newline::Lf;
                true
            }
            (b"CRLF", None) => {
                parsed.newline = Newline::CrLf;
                true
            }
            (b"ANYCRLF", None) => {
                parsed.newline = Newline::AnyCrLf;
                true
            }
            (b"ANY", None) => {
                parsed.newline = Newline::Any;
                true
            }
            (b"NUL", None) => {
                parsed.newline = Newline::Nul;
                true
            }
            (b"BSR_ANYCRLF", None) => {
                parsed.bsr_anycrlf = true;
                true
            }
            (b"BSR_UNICODE", None) => {
                parsed.bsr_anycrlf = false;
                true
            }
            (b"LIMIT_MATCH", Some(d)) if !d.is_empty() && d.iter().all(u8::is_ascii_digit) => {
                return Err(Stop::Refused(
                    "a regex with (*LIMIT_MATCH=), whose count is PCRE's own".into(),
                ));
            }
            (b"LIMIT_DEPTH" | b"LIMIT_RECURSION" | b"LIMIT_HEAP", Some(d))
                if !d.is_empty() && d.iter().all(u8::is_ascii_digit) =>
            {
                true
            }
            _ => false,
        };
        if !known {
            break;
        }
        i += close + 1;
    }
    if p[..i].windows(8).any(|w| w == b"(*NO_JIT") && p[..i].windows(8).any(|w| w == b"(*LIMIT_") {
        return Err(Stop::Refused(
            "a regex with (*NO_JIT) and a (*LIMIT_) setting, whose count is PCRE's own".into(),
        ));
    }
    if parsed.utf && std::str::from_utf8(p).is_err() {
        return Err(not_compiled("a pattern that is not UTF-8"));
    }
    let flags = Flags {
        caseless: m.caseless,
        multiline: m.multiline,
        dotall: m.dotall,
        extended: m.extended,
        extended_more: false,
        no_auto_capture: m.no_auto_capture,
        ungreedy: m.ungreedy,
        dupnames: m.dupnames,
        restrict: m.caseless_restrict,
        ascii_digit: false,
        ascii_space: false,
        ascii_word: false,
        ascii_posix: false,
    };
    let mut ps = Parser {
        p,
        i,
        utf: parsed.utf,
        ucp: parsed.ucp,
        dollar_endonly: m.dollar_endonly,
        newline: parsed.newline,
        groups: 0,
        names: Vec::new(),
        depth: 0,
        quoting: false,
    };
    let mut f = flags;
    let node = ps.alternation(&mut f)?;
    if ps.i < p.len() {
        // Only an unmatched `)` stops the top level early.
        return Err(not_compiled("an unmatched closing parenthesis"));
    }
    parsed.node = node;
    parsed.groups = ps.groups;
    // The name table, by name, each with its numbers in order.
    let mut names: Vec<(Vec<u8>, Vec<u32>)> = Vec::new();
    for (name, n) in ps.names {
        match names.iter_mut().find(|(m, _)| *m == name) {
            Some((_, ns)) => {
                if !ns.contains(&n) {
                    ns.push(n);
                }
            }
            None => names.push((name, vec![n])),
        }
    }
    names.sort_by(|a, b| a.0.cmp(&b.0));
    parsed.names = names;
    check_refs(&parsed.node, &parsed)?;
    Ok(parsed)
}

/// Every reference names a group the pattern holds.
fn check_refs(node: &Node, p: &Parsed) -> Result<(), Stop> {
    let check = |r: &Ref| -> Result<(), Stop> {
        match r {
            Ref::Num(n) if *n > p.groups => {
                Err(not_compiled("a reference to a group that does not exist"))
            }
            Ref::Name(name) if !p.names.iter().any(|(m, _)| m == name) => {
                Err(not_compiled("a reference to a name no group has"))
            }
            _ => Ok(()),
        }
    };
    match node {
        Node::Seq(v) | Node::Alt(v) => v.iter().try_for_each(|n| check_refs(n, p)),
        Node::Group(n, _) => check_refs(n, p),
        Node::Repeat { node, .. } => check_refs(node, p),
        Node::Backref { r, .. } | Node::Call(r) => check(r),
        Node::Cond { cond, yes, no } => {
            match cond {
                Cond::Group(r) | Cond::Recursion(Some(r)) => check(r)?,
                Cond::Assert(a) => check_refs(a, p)?,
                _ => {}
            }
            check_refs(yes, p)?;
            if let Some(no) = no {
                check_refs(no, p)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.p.get(self.i).copied()
    }

    fn at(&self, k: usize) -> Option<u8> {
        self.p.get(self.i + k).copied()
    }

    fn rest(&self) -> &'a [u8] {
        &self.p[self.i..]
    }

    /// The character at the reader, and its length: a byte, or a UTF-8 character under UTF.
    fn char_at(&self, i: usize) -> (u32, usize) {
        let b = self.p[i];
        if !self.utf || b < 0x80 {
            return (b as u32, 1);
        }
        let len = match b {
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            _ => 4,
        };
        let s = &self.p[i..(i + len).min(self.p.len())];
        let c = std::str::from_utf8(s)
            .ok()
            .and_then(|s| s.chars().next())
            .map_or(0xFFFD, |c| c as u32);
        (c, len)
    }

    fn is_newline_at(&self, i: usize) -> bool {
        let c = self.p[i];
        match self.newline {
            Newline::Lf => c == b'\n',
            Newline::Cr => c == b'\r',
            Newline::CrLf => c == b'\r' && self.p.get(i + 1) == Some(&b'\n'),
            Newline::AnyCrLf => c == b'\r' || c == b'\n',
            Newline::Any => {
                matches!(c, 0x0A..=0x0D)
                    || (!self.utf && c == 0x85)
                    || self.p[i..].starts_with(b"\xc2\x85")
                    || self.p[i..].starts_with(b"\xe2\x80\xa8")
                    || self.p[i..].starts_with(b"\xe2\x80\xa9")
            }
            Newline::Nul => c == 0,
        }
    }

    /// Skips what `x` ignores: white space and `#` comments to the end of the line.
    fn skip_extended(&mut self, f: &Flags) {
        if !f.extended {
            return;
        }
        while let Some(c) = self.peek() {
            if matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) {
                self.i += 1;
            } else if c == b'#' {
                while self.i < self.p.len() && !self.is_newline_at(self.i) {
                    self.i += 1;
                }
            } else {
                break;
            }
        }
    }

    /// Skips comments `(?#...)` and, under `x`, white space; also `\E` outside a quote, which
    /// does nothing.
    fn skip_ignored(&mut self, f: &Flags) -> Result<(), Stop> {
        loop {
            if self.quoting {
                return Ok(());
            }
            self.skip_extended(f);
            if self.rest().starts_with(b"(?#") {
                match self.rest().iter().position(|&c| c == b')') {
                    Some(k) => self.i += k + 1,
                    None => return Err(not_compiled("a comment with no closing parenthesis")),
                }
                continue;
            }
            if self.rest().starts_with(b"\\E") {
                self.i += 2;
                continue;
            }
            if self.rest().starts_with(b"\\Q\\E") {
                self.i += 4;
                continue;
            }
            if self.rest().starts_with(b"\\Q") {
                self.i += 2;
                self.quoting = true;
                return Ok(());
            }
            return Ok(());
        }
    }

    fn alternation(&mut self, f: &mut Flags) -> Result<Node, Stop> {
        let mut alts = vec![self.sequence(f)?];
        while self.peek() == Some(b'|') && !self.quoting {
            self.i += 1;
            alts.push(self.sequence(f)?);
        }
        Ok(if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            Node::Alt(alts)
        })
    }

    /// Alternatives of a branch-reset group: each starts numbering from the same group.
    fn reset_alternation(&mut self, f: &mut Flags) -> Result<Node, Stop> {
        let base = self.groups;
        let mut top = base;
        let mut alts = Vec::new();
        loop {
            self.groups = base;
            alts.push(self.sequence(f)?);
            top = top.max(self.groups);
            if self.peek() == Some(b'|') && !self.quoting {
                self.i += 1;
            } else {
                break;
            }
        }
        self.groups = top;
        Ok(if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            Node::Alt(alts)
        })
    }

    fn sequence(&mut self, f: &mut Flags) -> Result<Node, Stop> {
        let mut items = Vec::new();
        loop {
            self.skip_ignored(f)?;
            if self.quoting {
                if self.rest().starts_with(b"\\E") {
                    self.i += 2;
                    self.quoting = false;
                    continue;
                }
                if self.i >= self.p.len() {
                    self.quoting = false;
                    break;
                }
                let (c, len) = self.char_at(self.i);
                self.i += len;
                let node = self.literal(c, f);
                let node = self.quantifier(node, true, f)?;
                items.push(node);
                continue;
            }
            match self.peek() {
                None | Some(b'|') | Some(b')') => break,
                _ => {}
            }
            let (node, repeatable) = self.atom(f)?;
            let Some(node) = node else { continue };
            let node = self.quantifier(node, repeatable, f)?;
            items.push(node);
        }
        Ok(match items.len() {
            0 => Node::Empty,
            1 => items.pop().unwrap(),
            _ => Node::Seq(items),
        })
    }

    fn literal(&self, c: u32, f: &Flags) -> Node {
        let limit = if self.utf { 0x110000 } else { 256 };
        let fold = f.caseless
            && if c < 128 {
                (c as u8).is_ascii_alphabetic()
            } else {
                (self.utf || self.ucp)
                    && unicode::caseless_others(c, f.restrict, limit)
                        .next()
                        .is_some()
            };
        Node::Char {
            c,
            fold,
            restrict: f.restrict,
        }
    }

    fn class_mode(&self, f: &Flags) -> Mode {
        Mode {
            utf: self.utf,
            ucp: self.ucp,
            caseless: f.caseless,
            restrict: f.restrict,
            ascii_digit: f.ascii_digit,
            ascii_space: f.ascii_space,
            ascii_word: f.ascii_word,
            ascii_posix: f.ascii_posix,
        }
    }

    fn named_set(&self, n: Named, negated: bool, f: &Flags) -> Node {
        let mut b = Builder::new(Mode {
            caseless: false,
            ..self.class_mode(f)
        });
        b.named(n, false, false);
        Node::Set(Box::new(b.finish(negated)))
    }

    fn property_set(&self, set: SetId, negated: bool, f: &Flags) -> Node {
        let mut b = Builder::new(Mode {
            caseless: false,
            ..self.class_mode(f)
        });
        b.property(set, negated);
        Node::Set(Box::new(b.finish(false)))
    }

    /// Reads a quantifier after `node`, if one follows.
    fn quantifier(&mut self, node: Node, repeatable: bool, f: &Flags) -> Result<Node, Stop> {
        let save_quote = self.quoting;
        if !self.quoting {
            self.skip_ignored(f)?;
        }
        if self.quoting && !save_quote {
            // `\Q` began: no quantifier follows here.
            return Ok(node);
        }
        if self.quoting {
            // A quantifier never follows inside a quote; `\E` may end it first.
            if !self.rest().starts_with(b"\\E") {
                return Ok(node);
            }
            self.i += 2;
            self.quoting = false;
            self.skip_ignored(f)?;
            if self.quoting {
                return Ok(node);
            }
        }
        let start = self.i;
        let (min, max) = match self.peek() {
            Some(b'*') => {
                self.i += 1;
                (0, None)
            }
            Some(b'+') => {
                self.i += 1;
                (1, None)
            }
            Some(b'?') => {
                self.i += 1;
                (0, Some(1))
            }
            Some(b'{') => match self.braces()? {
                Some(q) => q,
                None => return Ok(node),
            },
            _ => return Ok(node),
        };
        if !repeatable {
            self.i = start;
            return Err(not_compiled(
                "a quantifier that does not follow a repeatable item",
            ));
        }
        let mut how = if f.ungreedy { How::Lazy } else { How::Greedy };
        match self.peek() {
            Some(b'?') => {
                self.i += 1;
                how = if f.ungreedy { How::Greedy } else { How::Lazy };
            }
            Some(b'+') => {
                self.i += 1;
                how = How::Possessive;
            }
            _ => {}
        }
        // An assertion repeats at most once.
        let node = match node {
            Node::Group(
                body,
                Kind::Look {
                    behind,
                    negated,
                    atomic,
                },
            ) => {
                let g = Node::Group(
                    body,
                    Kind::Look {
                        behind,
                        negated,
                        atomic,
                    },
                );
                if max == Some(0) {
                    return self.after_quantifier(Node::Empty, f);
                }
                if min > 0 {
                    return self.after_quantifier(g, f);
                }
                return self.after_quantifier(
                    Node::Repeat {
                        node: Box::new(g),
                        min: 0,
                        max: Some(1),
                        how,
                    },
                    f,
                );
            }
            n => n,
        };
        self.after_quantifier(
            Node::Repeat {
                node: Box::new(node),
                min,
                max,
                how,
            },
            f,
        )
    }

    /// A quantifier may not follow another.
    fn after_quantifier(&mut self, node: Node, f: &Flags) -> Result<Node, Stop> {
        self.skip_ignored(f)?;
        if self.quoting {
            return Ok(node);
        }
        match self.peek() {
            Some(b'*') | Some(b'+') | Some(b'?') => Err(not_compiled(
                "a quantifier that does not follow a repeatable item",
            )),
            Some(b'{') => {
                let save = self.i;
                if self.braces()?.is_some() {
                    return Err(not_compiled(
                        "a quantifier that does not follow a repeatable item",
                    ));
                }
                self.i = save;
                Ok(node)
            }
            _ => Ok(node),
        }
    }

    /// Reads `{n}`, `{n,}`, `{n,m}` or `{,m}`; None (the reader unmoved) where the brace is a
    /// literal.
    fn braces(&mut self) -> Result<Option<(u32, Option<u32>)>, Stop> {
        let save = self.i;
        self.i += 1;
        let spaces = |s: &mut Self| {
            while matches!(s.peek(), Some(b' ' | b'\t')) {
                s.i += 1;
            }
        };
        let number = |s: &mut Self| -> Result<Option<u32>, Stop> {
            let st = s.i;
            let mut v: u64 = 0;
            while let Some(d) = s.peek().filter(u8::is_ascii_digit) {
                v = (v * 10 + (d - b'0') as u64).min(u64::from(u32::MAX));
                s.i += 1;
            }
            if s.i == st {
                return Ok(None);
            }
            Ok(Some(v.min(u64::from(u32::MAX)) as u32))
        };
        spaces(self);
        let lo = number(self)?;
        spaces(self);
        let result = if self.peek() == Some(b'}') {
            lo.map(|n| (n, Some(n)))
        } else if self.peek() == Some(b',') {
            self.i += 1;
            spaces(self);
            let hi = number(self)?;
            spaces(self);
            if self.peek() != Some(b'}') {
                None
            } else {
                match (lo, hi) {
                    (None, None) => None,
                    (lo, hi) => Some((lo.unwrap_or(0), hi)),
                }
            }
        } else {
            None
        };
        let Some((lo, hi)) = result else {
            self.i = save;
            return Ok(None);
        };
        self.i += 1;
        if lo > QUANT_LIMIT || hi.is_some_and(|h| h > QUANT_LIMIT) {
            return Err(not_compiled("a number too big in a {} quantifier"));
        }
        if hi.is_some_and(|h| h < lo) {
            return Err(not_compiled("numbers out of order in a {} quantifier"));
        }
        Ok(Some((lo, hi)))
    }

    /// One atom; None where it was only a setting. The flag says whether a quantifier may
    /// follow it.
    fn atom(&mut self, f: &mut Flags) -> Result<(Option<Node>, bool), Stop> {
        let c = self.peek().unwrap();
        match c {
            b'(' => self.group(f),
            b'[' => {
                self.i += 1;
                let set = self.class(f)?;
                Ok((Some(set), true))
            }
            b'.' => {
                self.i += 1;
                Ok((Some(Node::Any { dotall: f.dotall }), true))
            }
            b'^' => {
                self.i += 1;
                Ok((
                    Some(Node::Assert(if f.multiline {
                        Look::LineStart
                    } else {
                        Look::SubjectStart
                    })),
                    false,
                ))
            }
            b'$' => {
                self.i += 1;
                let look = if f.multiline {
                    Look::LineEnd
                } else if self.dollar_endonly {
                    Look::SubjectEnd
                } else {
                    Look::End
                };
                Ok((Some(Node::Assert(look)), false))
            }
            b'\\' => {
                let e = self.escape(false, f)?;
                Ok(match e {
                    Escape::Char(c) => (Some(self.literal(c, f)), true),
                    Escape::Named(n, neg) => (Some(self.named_set(n, neg, f)), true),
                    Escape::Prop(set, neg) => (Some(self.property_set(set, neg, f)), true),
                    Escape::Node(n) => {
                        let rep = !matches!(n, Node::Assert(_) | Node::Keep);
                        (Some(n), rep)
                    }
                    Escape::Quote => (None, false),
                })
            }
            b'*' | b'+' | b'?' => Err(not_compiled(
                "a quantifier that does not follow a repeatable item",
            )),
            b'{' => {
                let save = self.i;
                if self.braces()?.is_some() {
                    return Err(not_compiled(
                        "a quantifier that does not follow a repeatable item",
                    ));
                }
                self.i = save + 1;
                Ok((Some(self.literal(b'{' as u32, f)), true))
            }
            _ => {
                let (c, len) = self.char_at(self.i);
                self.i += len;
                Ok((Some(self.literal(c, f)), true))
            }
        }
    }

    /// Reads a name made of word characters, ended by `end`.
    fn name(&mut self, end: u8) -> Result<Vec<u8>, Stop> {
        let st = self.i;
        if self.peek().is_some_and(|c| c.is_ascii_digit()) {
            return Err(not_compiled("a group name that starts with a digit"));
        }
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == b'_' {
                self.i += 1;
            } else if c >= 0x80 && self.utf {
                // Under UTF a name may hold letters, and after its first character decimal
                // digits, from 128 up as well.
                let (ch, len) = self.char_at(self.i);
                let (start, more) = unicode::name_char(ch);
                if !(if self.i == st { start } else { more }) {
                    break;
                }
                self.i += len;
            } else {
                break;
            }
        }
        let name = self.p[st..self.i].to_vec();
        if self.peek() != Some(end) {
            return Err(not_compiled(
                "a group name that is malformed or not terminated",
            ));
        }
        if name.is_empty() {
            return Err(not_compiled("a group name that is missing"));
        }
        if name.len() > NAME_LIMIT {
            return Err(not_compiled("a group name that is too long"));
        }
        self.i += 1;
        Ok(name)
    }

    /// Reads a group number, signed or not, ended by `end`, resolved to its group.
    fn number_ref(&mut self, end: u8) -> Result<Option<u32>, Stop> {
        let st = self.i;
        let sign = match self.peek() {
            Some(b'+') => {
                self.i += 1;
                1
            }
            Some(b'-') => {
                self.i += 1;
                -1
            }
            _ => 0,
        };
        let ds = self.i;
        let mut v: u64 = 0;
        while let Some(d) = self.peek().filter(u8::is_ascii_digit) {
            v = (v * 10 + (d - b'0') as u64).min(1 << 40);
            self.i += 1;
        }
        if self.i == ds || self.peek() != Some(end) {
            self.i = st;
            return Ok(None);
        }
        self.i += 1;
        let n = match sign {
            0 => v,
            1 => u64::from(self.groups) + v,
            _ => {
                if v == 0 || v > u64::from(self.groups) {
                    return Err(not_compiled(
                        "a relative reference to a group that does not exist",
                    ));
                }
                u64::from(self.groups) + 1 - v
            }
        };
        if sign != 0 && v == 0 {
            return Err(not_compiled("a relative reference of zero"));
        }
        if n > u64::from(GROUP_LIMIT) {
            return Err(not_compiled("a group number that is too big"));
        }
        Ok(Some(n as u32))
    }

    fn open_capture(&mut self, name: Option<Vec<u8>>, f: &Flags) -> Result<u32, Stop> {
        if self.groups >= GROUP_LIMIT {
            return Err(not_compiled("too many capture groups"));
        }
        self.groups += 1;
        let n = self.groups;
        if let Some(name) = name {
            // A name may stand for one number only, unless duplicates are allowed; a number may
            // carry one name only.
            for (m, k) in &self.names {
                if *k == n && *m != name {
                    return Err(not_compiled(
                        "different names for groups of the same number",
                    ));
                }
                if *m == name && *k != n && !f.dupnames {
                    return Err(not_compiled("two named groups with the same name"));
                }
            }
            self.names.push((name, n));
        }
        Ok(n)
    }

    fn enter(&mut self) -> Result<(), Stop> {
        self.depth += 1;
        if self.depth > NEST_LIMIT {
            return Err(not_compiled("parentheses nested too deeply"));
        }
        Ok(())
    }

    fn close_paren(&mut self) -> Result<(), Stop> {
        if self.peek() != Some(b')') {
            return Err(not_compiled("a missing closing parenthesis"));
        }
        self.i += 1;
        self.depth -= 1;
        Ok(())
    }

    /// The body of a group and its closing parenthesis, under its own copy of the flags.
    fn body(&mut self, f: &Flags, reset: bool) -> Result<Node, Stop> {
        let mut inner = *f;
        let node = if reset {
            self.reset_alternation(&mut inner)?
        } else {
            self.alternation(&mut inner)?
        };
        self.close_paren()?;
        Ok(node)
    }

    fn group(&mut self, f: &mut Flags) -> Result<(Option<Node>, bool), Stop> {
        let rest = self.rest();
        if rest.starts_with(b"(*") {
            return self.star(f);
        }
        if !rest.starts_with(b"(?") {
            self.i += 1;
            self.enter()?;
            if f.no_auto_capture {
                let b = self.body(f, false)?;
                return Ok((Some(Node::Group(Box::new(b), Kind::Plain)), true));
            }
            let n = self.open_capture(None, f)?;
            let b = self.body(f, false)?;
            return Ok((Some(Node::Group(Box::new(b), Kind::Capture(n))), true));
        }
        self.i += 2;
        let look = |behind, negated, atomic| Kind::Look {
            behind,
            negated,
            atomic,
        };
        let kind = match self.peek() {
            Some(b':') => Some((1, Kind::Plain)),
            Some(b'|') => {
                self.i += 1;
                self.enter()?;
                let b = self.body(f, true)?;
                return Ok((Some(Node::Group(Box::new(b), Kind::Plain)), true));
            }
            Some(b'>') => Some((1, Kind::Atomic)),
            Some(b'=') => Some((1, look(false, false, true))),
            Some(b'!') => Some((1, look(false, true, true))),
            Some(b'*') => Some((1, look(false, false, false))),
            Some(b'<') => match self.at(1) {
                Some(b'=') => Some((2, look(true, false, true))),
                Some(b'!') => Some((2, look(true, true, true))),
                Some(b'*') => Some((2, look(true, false, false))),
                _ => None,
            },
            _ => None,
        };
        if let Some((skip, kind)) = kind {
            self.i += skip;
            self.enter()?;
            let b = self.body(f, false)?;
            return Ok((Some(Node::Group(Box::new(b), kind)), true));
        }
        match self.peek() {
            Some(b'<') | Some(b'\'') => {
                let end = if self.peek() == Some(b'<') {
                    b'>'
                } else {
                    b'\''
                };
                self.i += 1;
                let name = self.name(end)?;
                self.named_group(name, f)
            }
            Some(b'P') => match self.at(1) {
                Some(b'<') => {
                    self.i += 2;
                    let name = self.name(b'>')?;
                    self.named_group(name, f)
                }
                Some(b'=') => {
                    self.i += 2;
                    let name = self.name(b')')?;
                    Ok((
                        Some(Node::Backref {
                            r: Ref::Name(name),
                            fold: f.caseless,
                        }),
                        true,
                    ))
                }
                Some(b'>') => {
                    self.i += 2;
                    let name = self.name(b')')?;
                    Ok((Some(Node::Call(Ref::Name(name))), true))
                }
                _ => Err(not_compiled("an unrecognized character after (?P")),
            },
            Some(b'&') => {
                self.i += 1;
                let name = self.name(b')')?;
                Ok((Some(Node::Call(Ref::Name(name))), true))
            }
            Some(b'R') if self.at(1) == Some(b')') => {
                self.i += 2;
                Ok((Some(Node::Call(Ref::Num(0))), true))
            }
            Some(c)
                if c.is_ascii_digit()
                    || ((c == b'+' || c == b'-')
                        && self.at(1).is_some_and(|d| d.is_ascii_digit())) =>
            {
                match self.number_ref(b')')? {
                    Some(n) => Ok((Some(Node::Call(Ref::Num(n))), true)),
                    None => Err(not_compiled("a malformed group number")),
                }
            }
            Some(b'(') => self.conditional(f),
            Some(b'C') => {
                // A callout: PHP sets no callout function, so it does nothing.
                self.i += 1;
                match self.peek() {
                    Some(b')') => {}
                    Some(d) if d.is_ascii_digit() => {
                        let mut v = 0u32;
                        while let Some(d) = self.peek().filter(u8::is_ascii_digit) {
                            v = v * 10 + (d - b'0') as u32;
                            if v > 255 {
                                return Err(not_compiled("a callout number that is too big"));
                            }
                            self.i += 1;
                        }
                    }
                    Some(q @ (b'`' | b'\'' | b'"' | b'^' | b'%' | b'#' | b'$' | b'{')) => {
                        let close = if q == b'{' { b'}' } else { q };
                        self.i += 1;
                        loop {
                            match self.peek() {
                                None => {
                                    return Err(not_compiled(
                                        "a callout string that is not terminated",
                                    ));
                                }
                                Some(c) if c == close => {
                                    if close != b'}' && self.at(1) == Some(close) {
                                        self.i += 2;
                                        continue;
                                    }
                                    self.i += 1;
                                    break;
                                }
                                _ => self.i += 1,
                            }
                        }
                    }
                    _ => return Err(not_compiled("a malformed callout")),
                }
                if self.peek() != Some(b')') {
                    return Err(not_compiled("a callout with no closing parenthesis"));
                }
                self.i += 1;
                Ok((None, false))
            }
            _ => self.options(f),
        }
    }

    fn named_group(&mut self, name: Vec<u8>, f: &Flags) -> Result<(Option<Node>, bool), Stop> {
        self.enter()?;
        let n = self.open_capture(Some(name), f)?;
        let b = self.body(f, false)?;
        Ok((Some(Node::Group(Box::new(b), Kind::Capture(n))), true))
    }

    /// `(?flags)` and `(?flags:...)`.
    fn options(&mut self, f: &mut Flags) -> Result<(Option<Node>, bool), Stop> {
        let mut g = *f;
        let mut on = true;
        if self.peek() == Some(b'^') {
            self.i += 1;
            g.caseless = false;
            g.multiline = false;
            g.dotall = false;
            g.extended = false;
            g.extended_more = false;
            g.no_auto_capture = false;
            g.ungreedy = false;
            g.dupnames = false;
            g.restrict = false;
            g.ascii_digit = false;
            g.ascii_space = false;
            g.ascii_word = false;
            g.ascii_posix = false;
        }
        loop {
            match self.peek() {
                Some(b'-') if on => {
                    on = false;
                    self.i += 1;
                }
                Some(b'i') => {
                    g.caseless = on;
                    self.i += 1;
                }
                Some(b'm') => {
                    g.multiline = on;
                    self.i += 1;
                }
                Some(b's') => {
                    g.dotall = on;
                    self.i += 1;
                }
                Some(b'n') => {
                    g.no_auto_capture = on;
                    self.i += 1;
                }
                Some(b'U') => {
                    g.ungreedy = on;
                    self.i += 1;
                }
                Some(b'J') => {
                    g.dupnames = on;
                    self.i += 1;
                }
                Some(b'r') => {
                    g.restrict = on;
                    self.i += 1;
                }
                Some(b'x') => {
                    self.i += 1;
                    if self.peek() == Some(b'x') {
                        self.i += 1;
                        g.extended_more = on;
                    } else if !on {
                        g.extended_more = false;
                    }
                    g.extended = on;
                }
                Some(b'a') => {
                    self.i += 1;
                    match self.peek() {
                        Some(b'D') => {
                            self.i += 1;
                            g.ascii_digit = on;
                        }
                        Some(b'S') => {
                            self.i += 1;
                            g.ascii_space = on;
                        }
                        Some(b'W') => {
                            self.i += 1;
                            g.ascii_word = on;
                        }
                        Some(b'P') | Some(b'T') => {
                            return Err(Stop::Refused(
                                "a regex with the ASCII option (?aP) or (?aT), which whp does not run yet".into(),
                            ));
                        }
                        _ => {
                            g.ascii_digit = on;
                            g.ascii_space = on;
                            g.ascii_word = on;
                            g.ascii_posix = on;
                        }
                    }
                }
                Some(b')') => {
                    self.i += 1;
                    *f = g;
                    return Ok((None, false));
                }
                Some(b':') => {
                    self.i += 1;
                    self.enter()?;
                    let b = self.body(&g, false)?;
                    return Ok((Some(Node::Group(Box::new(b), Kind::Plain)), true));
                }
                _ => return Err(not_compiled("an unrecognized character after (? or (?-")),
            }
        }
    }

    fn conditional(&mut self, f: &mut Flags) -> Result<(Option<Node>, bool), Stop> {
        // At `(` after `(?`.
        self.enter()?;
        self.i += 1;
        let cond = if self.peek() == Some(b'?') || self.peek() == Some(b'*') {
            // An assertion: read as a group from its own `(`.
            self.i -= 1;
            let (node, _) = self.group(f)?;
            match node {
                Some(n @ Node::Group(_, Kind::Look { .. })) => Cond::Assert(Box::new(n)),
                _ => return Err(not_compiled("an assertion expected after (?(")),
            }
        } else if let Some(n) = self.number_ref(b')')? {
            Cond::Group(Ref::Num(n))
        } else if self.peek() == Some(b'<') || self.peek() == Some(b'\'') {
            let end = if self.peek() == Some(b'<') {
                b'>'
            } else {
                b'\''
            };
            self.i += 1;
            let name = self.name(end)?;
            if self.peek() != Some(b')') {
                return Err(not_compiled("a malformed condition after (?("));
            }
            self.i += 1;
            Cond::Group(Ref::Name(name))
        } else if self.rest().starts_with(b"R&") {
            self.i += 2;
            Cond::Recursion(Some(Ref::Name(self.name(b')')?)))
        } else if self.rest().starts_with(b"R)") {
            self.i += 2;
            Cond::Recursion(None)
        } else if self.peek() == Some(b'R') && self.at(1).is_some_and(|d| d.is_ascii_digit()) {
            self.i += 1;
            let mut v = 0u64;
            while let Some(d) = self.peek().filter(u8::is_ascii_digit) {
                v = (v * 10 + (d - b'0') as u64).min(1 << 40);
                self.i += 1;
            }
            if self.peek() != Some(b')') {
                return Err(not_compiled("a malformed recursion condition"));
            }
            self.i += 1;
            if v > u64::from(GROUP_LIMIT) {
                return Err(not_compiled("a group number that is too big"));
            }
            Cond::Recursion(Some(Ref::Num(v as u32)))
        } else if self.rest().starts_with(b"DEFINE)") {
            self.i += 7;
            Cond::Define
        } else if self.rest().starts_with(b"VERSION") {
            self.i += 7;
            let ge = if self.peek() == Some(b'>') && self.at(1) == Some(b'=') {
                self.i += 2;
                true
            } else if self.peek() == Some(b'=') {
                self.i += 1;
                false
            } else {
                return Err(not_compiled("a malformed VERSION condition"));
            };
            let mut major = 0u32;
            let ds = self.i;
            while let Some(d) = self.peek().filter(u8::is_ascii_digit) {
                major = major.saturating_mul(10).saturating_add((d - b'0') as u32);
                self.i += 1;
            }
            if self.i == ds {
                return Err(not_compiled("a malformed VERSION condition"));
            }
            let mut minor = 0u32;
            if self.peek() == Some(b'.') {
                self.i += 1;
                let ms = self.i;
                while let Some(d) = self.peek().filter(u8::is_ascii_digit) {
                    minor = minor.saturating_mul(10).saturating_add((d - b'0') as u32);
                    self.i += 1;
                }
                if self.i == ms || self.i - ms > 2 {
                    return Err(not_compiled("a malformed VERSION condition"));
                }
            }
            if self.peek() != Some(b')') {
                return Err(not_compiled("a malformed VERSION condition"));
            }
            self.i += 1;
            let have = (10u32, 44u32);
            Cond::Version(if ge {
                have >= (major, minor)
            } else {
                have == (major, minor)
            })
        } else {
            // A bare name.
            let st = self.i;
            while self
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_')
            {
                self.i += 1;
            }
            if self.i == st || self.peek() != Some(b')') || self.p[st].is_ascii_digit() {
                return Err(not_compiled("a malformed condition after (?("));
            }
            let name = self.p[st..self.i].to_vec();
            self.i += 1;
            Cond::Group(Ref::Name(name))
        };
        let mut inner = *f;
        let body = self.alternation(&mut inner)?;
        self.close_paren()?;
        let (yes, no) = match body {
            Node::Alt(mut alts) => {
                if alts.len() > 2 {
                    return Err(not_compiled(
                        "a conditional group with more than two branches",
                    ));
                }
                let no = alts.pop().unwrap();
                (alts.pop().unwrap(), Some(Box::new(no)))
            }
            other => (other, None),
        };
        if cond == Cond::Define && no.is_some() {
            return Err(not_compiled("a DEFINE group with more than one branch"));
        }
        Ok((
            Some(Node::Cond {
                cond,
                yes: Box::new(yes),
                no,
            }),
            true,
        ))
    }

    /// `(*...)`: a verb or an assertion spelt in words.
    fn star(&mut self, f: &mut Flags) -> Result<(Option<Node>, bool), Stop> {
        self.i += 2;
        let st = self.i;
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            self.i += 1;
        }
        let word = self.p[st..self.i].to_vec();
        if self.peek() == Some(b':') && word.first().is_some_and(u8::is_ascii_lowercase) {
            self.i += 1;
            let look = |behind, negated, atomic| Kind::Look {
                behind,
                negated,
                atomic,
            };
            let kind = match &word[..] {
                b"pla" | b"positive_lookahead" => look(false, false, true),
                b"nla" | b"negative_lookahead" => look(false, true, true),
                b"plb" | b"positive_lookbehind" => look(true, false, true),
                b"nlb" | b"negative_lookbehind" => look(true, true, true),
                b"napla" | b"non_atomic_positive_lookahead" => look(false, false, false),
                b"naplb" | b"non_atomic_positive_lookbehind" => look(true, false, false),
                b"atomic" => Kind::Atomic,
                b"sr" | b"script_run" => Kind::ScriptRun { atomic: false },
                b"asr" | b"atomic_script_run" => Kind::ScriptRun { atomic: true },
                _ => {
                    return Err(not_compiled(
                        "an alphabetic assertion that is not recognized",
                    ));
                }
            };
            self.enter()?;
            let b = self.body(f, false)?;
            return Ok((Some(Node::Group(Box::new(b), kind)), true));
        }
        if word.first().is_some_and(u8::is_ascii_lowercase) {
            return Err(not_compiled(
                "an alphabetic assertion that is not recognized",
            ));
        }
        let arg = if self.peek() == Some(b':') {
            self.i += 1;
            let a = self.i;
            while self.peek().is_some_and(|c| c != b')') {
                self.i += 1;
            }
            Some(self.p[a..self.i].to_vec())
        } else {
            None
        };
        if self.peek() != Some(b')') {
            return Err(not_compiled("a verb that is not terminated"));
        }
        self.i += 1;
        let arg = arg.filter(|a| !a.is_empty());
        let had_colon = self.p[st..self.i].contains(&b':');
        let verb = match &word[..] {
            b"ACCEPT" => Verb::Accept,
            b"FAIL" | b"F" => Verb::Fail,
            b"COMMIT" => Verb::Commit,
            b"PRUNE" => Verb::Prune,
            b"SKIP" => match &arg {
                Some(a) => Verb::SkipTo(a.clone()),
                None => Verb::Skip,
            },
            b"THEN" => Verb::Then,
            b"MARK" | b"" => {
                if arg.is_none() {
                    return Err(not_compiled("(*MARK) without a name"));
                }
                Verb::Mark
            }
            _ => return Err(not_compiled("a verb that is not recognized")),
        };
        if had_colon && arg.is_none() && matches!(verb, Verb::Mark) {
            return Err(not_compiled("(*MARK) without a name"));
        }
        let name = match verb {
            Verb::SkipTo(_) | Verb::Fail => None,
            _ => arg,
        };
        let repeatable = verb == Verb::Accept;
        Ok((Some(Node::Verb(verb, name)), repeatable))
    }

    /// A character class, the reader just past `[`.
    fn class(&mut self, f: &Flags) -> Result<Node, Stop> {
        let mut b = Builder::new(self.class_mode(f));
        let mut negated = false;
        if self.peek() == Some(b'^') {
            negated = true;
            self.i += 1;
        }
        let mut first = true;
        // The previous single character, which a `-` may make the start of a range.
        let mut prev: Option<u32> = None;
        let mut quote = false;
        loop {
            let Some(c) = self.peek() else {
                return Err(not_compiled(
                    "a missing terminating ] for a character class",
                ));
            };
            if quote {
                if self.rest().starts_with(b"\\E") {
                    self.i += 2;
                    quote = false;
                    continue;
                }
                let (ch, len) = self.char_at(self.i);
                self.i += len;
                self.class_char(&mut b, &mut prev, ch, f)?;
                first = false;
                continue;
            }
            if f.extended_more && (c == b' ' || c == b'\t') {
                self.i += 1;
                continue;
            }
            if c == b']' && !first {
                self.i += 1;
                break;
            }
            first = false;
            if c == b'['
                && matches!(self.at(1), Some(b':' | b'.' | b'='))
                && let Some((name, neg, kind)) = self.posix_syntax()
            {
                if kind != b':' {
                    return Err(not_compiled("POSIX collating elements"));
                }
                let Some(n) = Named::posix(&name) else {
                    return Err(not_compiled("an unknown POSIX class name"));
                };
                if self.peek() == Some(b'-') && self.at(1).is_some_and(|c| c != b']') {
                    return Err(not_compiled("an invalid range in a character class"));
                }
                b.named(n, neg, true);
                prev = None;
                continue;
            }
            if c == b'\\' {
                if self.rest().starts_with(b"\\Q") {
                    self.i += 2;
                    quote = true;
                    continue;
                }
                if self.rest().starts_with(b"\\E") {
                    self.i += 2;
                    continue;
                }
                match self.escape(true, f)? {
                    Escape::Char(ch) => self.class_char(&mut b, &mut prev, ch, f)?,
                    Escape::Named(n, neg) => {
                        if self.peek() == Some(b'-') && self.at(1).is_some_and(|c| c != b']') {
                            return Err(not_compiled("an invalid range in a character class"));
                        }
                        b.named(n, neg, false);
                        prev = None;
                    }
                    Escape::Prop(set, neg) => {
                        if self.peek() == Some(b'-') && self.at(1).is_some_and(|c| c != b']') {
                            return Err(not_compiled("an invalid range in a character class"));
                        }
                        b.property(set, neg);
                        prev = None;
                    }
                    Escape::Quote | Escape::Node(_) => {
                        return Err(not_compiled(
                            "an escape sequence that is invalid in a character class",
                        ));
                    }
                }
                continue;
            }
            let (ch, len) = self.char_at(self.i);
            self.i += len;
            self.class_char(&mut b, &mut prev, ch, f)?;
        }
        Ok(Node::Set(Box::new(b.finish(negated))))
    }

    /// A single character in a class: a member, or the end of a range `prev-c`.
    fn class_char(
        &mut self,
        b: &mut Builder,
        prev: &mut Option<u32>,
        c: u32,
        f: &Flags,
    ) -> Result<(), Stop> {
        // A `-` then a character other than `]` makes a range.
        if self.peek() == Some(b'-') && self.at(1).is_some_and(|x| x != b']') {
            let save = self.i;
            self.i += 1;
            let hi = if self.rest().starts_with(b"\\Q") || self.rest().starts_with(b"\\E") {
                None
            } else if self.peek() == Some(b'[')
                && matches!(self.at(1), Some(b':' | b'.' | b'='))
                && self.posix_peek()
            {
                return Err(not_compiled("an invalid range in a character class"));
            } else if self.peek() == Some(b'\\') {
                match self.escape(true, f)? {
                    Escape::Char(h) => Some(h),
                    Escape::Named(..) | Escape::Prop(..) => {
                        return Err(not_compiled("an invalid range in a character class"));
                    }
                    _ => {
                        return Err(not_compiled(
                            "an escape sequence that is invalid in a character class",
                        ));
                    }
                }
            } else {
                let (h, len) = self.char_at(self.i);
                self.i += len;
                Some(h)
            };
            match hi {
                Some(h) => {
                    if h < c {
                        return Err(not_compiled("a range out of order in a character class"));
                    }
                    b.range(c, h);
                    *prev = None;
                    return Ok(());
                }
                None => self.i = save,
            }
        }
        b.range(c, c);
        *prev = Some(c);
        Ok(())
    }

    fn posix_peek(&mut self) -> bool {
        let save = self.i;
        let r = self.posix_syntax().is_some();
        self.i = save;
        r
    }

    /// At `[:`, `[.` or `[=`: the name up to the matching `:]`, `.]` or `=]`, if the syntax is
    /// whole; the reader moves past it only then.
    fn posix_syntax(&mut self) -> Option<(Vec<u8>, bool, u8)> {
        let kind = self.at(1)?;
        let mut j = self.i + 2;
        let neg = kind == b':' && self.p.get(j) == Some(&b'^');
        if neg {
            j += 1;
        }
        let st = j;
        while j < self.p.len() {
            let c = self.p[j];
            if c == b'\\' || c == b'[' {
                return None;
            }
            if c == b']' {
                return None;
            }
            if c == kind && self.p.get(j + 1) == Some(&b']') {
                let name = self.p[st..j].to_vec();
                self.i = j + 2;
                return Some((name, neg, kind));
            }
            j += 1;
        }
        None
    }

    /// Reads an escape, the reader at its `\`.
    fn escape(&mut self, in_class: bool, f: &Flags) -> Result<Escape, Stop> {
        self.i += 1;
        let Some(c) = self.peek() else {
            return Err(not_compiled("a \\ at the end of the pattern"));
        };
        if c >= 0x80 {
            let (ch, len) = self.char_at(self.i);
            self.i += len;
            return Ok(Escape::Char(ch));
        }
        self.i += 1;
        let ch = |v: u32| Ok(Escape::Char(v));
        match c {
            b'a' => ch(0x07),
            b'e' => ch(0x1B),
            b'f' => ch(0x0C),
            b'n' => ch(0x0A),
            b'r' => ch(0x0D),
            b't' => ch(0x09),
            b'd' => Ok(Escape::Named(Named::Digit, false)),
            b'D' => Ok(Escape::Named(Named::Digit, true)),
            b'w' => Ok(Escape::Named(Named::Word, false)),
            b'W' => Ok(Escape::Named(Named::Word, true)),
            b's' => Ok(Escape::Named(Named::Space, false)),
            b'S' => Ok(Escape::Named(Named::Space, true)),
            b'h' => Ok(Escape::Named(Named::HSpace, false)),
            b'H' => Ok(Escape::Named(Named::HSpace, true)),
            b'v' => Ok(Escape::Named(Named::VSpace, false)),
            b'V' => Ok(Escape::Named(Named::VSpace, true)),
            b'b' if in_class => ch(0x08),
            b'x' => {
                if self.peek() == Some(b'{') {
                    let st = self.i + 1;
                    let mut j = st;
                    let mut v: u64 = 0;
                    while let Some(d) = self.p.get(j).copied().and_then(hex) {
                        v = (v << 4 | d as u64).min(1 << 40);
                        j += 1;
                    }
                    if self.p.get(j) == Some(&b'}') && j > st {
                        self.i = j + 1;
                        return self.code_point(v);
                    }
                    if j == st && self.p.get(j) == Some(&b'}') {
                        return Err(not_compiled("an empty \\x{}"));
                    }
                    return Err(not_compiled("a malformed \\x{...}"));
                }
                let mut v = 0u32;
                for _ in 0..2 {
                    match self.peek().and_then(hex) {
                        Some(d) => {
                            v = v << 4 | d;
                            self.i += 1;
                        }
                        None => break,
                    }
                }
                ch(v)
            }
            b'o' => {
                if self.peek() != Some(b'{') {
                    return Err(not_compiled("a \\o not followed by {"));
                }
                let st = self.i + 1;
                let mut j = st;
                let mut v: u64 = 0;
                while let Some(d) = self.p.get(j).copied().filter(|d| (b'0'..=b'7').contains(d)) {
                    v = (v << 3 | (d - b'0') as u64).min(1 << 40);
                    j += 1;
                }
                if j == st || self.p.get(j) != Some(&b'}') {
                    return Err(not_compiled("a malformed \\o{...}"));
                }
                self.i = j + 1;
                self.code_point(v)
            }
            b'c' => {
                let Some(x) = self.peek() else {
                    return Err(not_compiled("a \\c at the end of the pattern"));
                };
                if !(0x20..0x7F).contains(&x) {
                    return Err(not_compiled(
                        "a \\c not followed by a printable ASCII character",
                    ));
                }
                self.i += 1;
                ch((x.to_ascii_uppercase() ^ 0x40) as u32)
            }
            b'0' => {
                let mut v = 0u32;
                for _ in 0..2 {
                    match self.peek().filter(|d| (b'0'..=b'7').contains(d)) {
                        Some(d) => {
                            v = v * 8 + (d - b'0') as u32;
                            self.i += 1;
                        }
                        None => break,
                    }
                }
                ch(v)
            }
            b'1'..=b'9' => {
                let st = self.i - 1;
                if !in_class {
                    let mut j = st;
                    let mut v: u64 = 0;
                    while let Some(d) = self.p.get(j).copied().filter(u8::is_ascii_digit) {
                        v = (v * 10 + (d - b'0') as u64).min(1 << 40);
                        j += 1;
                    }
                    if v < 10 || c == b'8' || c == b'9' || v <= u64::from(self.groups) {
                        self.i = j;
                        if v > u64::from(GROUP_LIMIT) {
                            return Err(not_compiled("a group number that is too big"));
                        }
                        return Ok(Escape::Node(Node::Backref {
                            r: Ref::Num(v as u32),
                            fold: f.caseless,
                        }));
                    }
                }
                if c == b'8' || c == b'9' {
                    if in_class {
                        return ch(c as u32);
                    }
                    return Err(not_compiled("an unrecognized character after \\"));
                }
                // Up to three octal digits.
                self.i = st;
                let mut v = 0u32;
                for _ in 0..3 {
                    match self.peek().filter(|d| (b'0'..=b'7').contains(d)) {
                        Some(d) => {
                            v = v * 8 + (d - b'0') as u32;
                            self.i += 1;
                        }
                        None => break,
                    }
                }
                if !self.utf && v > 0xFF {
                    return Err(not_compiled(
                        "an octal value greater than \\377 outside UTF-8 mode",
                    ));
                }
                ch(v)
            }
            b'N' if !in_class => {
                if self.peek() == Some(b'{') {
                    if !self.rest().starts_with(b"{U+") {
                        return Err(not_compiled("\\N{name}, which PCRE does not support"));
                    }
                    if !self.utf {
                        return Err(not_compiled("\\N{U+dddd} outside UTF mode"));
                    }
                    let st = self.i + 3;
                    let mut j = st;
                    let mut v: u64 = 0;
                    while let Some(d) = self.p.get(j).copied().and_then(hex) {
                        v = (v << 4 | d as u64).min(1 << 40);
                        j += 1;
                    }
                    if j == st || self.p.get(j) != Some(&b'}') {
                        return Err(not_compiled("a malformed \\N{U+dddd}"));
                    }
                    self.i = j + 1;
                    return self.code_point(v);
                }
                Ok(Escape::Node(Node::Any { dotall: false }))
            }
            b'p' | b'P' => self.property(c == b'P'),
            b'X' if !in_class => Ok(Escape::Node(Node::Grapheme)),
            b'R' if !in_class => Ok(Escape::Node(Node::Bsr)),
            b'C' if !in_class => {
                if self.utf {
                    return Err(not_compiled("\\C under UTF"));
                }
                Ok(Escape::Node(Node::CodeUnit))
            }
            b'A' if !in_class => Ok(Escape::Node(Node::Assert(Look::SubjectStart))),
            b'z' if !in_class => Ok(Escape::Node(Node::Assert(Look::SubjectEnd))),
            b'Z' if !in_class => Ok(Escape::Node(Node::Assert(Look::End))),
            b'G' if !in_class => Ok(Escape::Node(Node::Assert(Look::MatchStart))),
            b'b' | b'B' if !in_class => Ok(Escape::Node(Node::Assert(Look::Word {
                negated: c == b'B',
                ucp: self.ucp && !f.ascii_word,
            }))),
            b'K' if !in_class => Ok(Escape::Node(Node::Keep)),
            b'Q' | b'E' => Ok(Escape::Quote),
            b'g' if !in_class => self.g_escape(f),
            b'k' if !in_class => {
                let end = match self.peek() {
                    Some(b'<') => b'>',
                    Some(b'\'') => b'\'',
                    Some(b'{') => b'}',
                    _ => return Err(not_compiled("a \\k not followed by a name in <>, '' or {}")),
                };
                self.i += 1;
                let name = self.name(end)?;
                Ok(Escape::Node(Node::Backref {
                    r: Ref::Name(name),
                    fold: f.caseless,
                }))
            }
            b'L' | b'l' | b'U' | b'u' | b'N' => Err(not_compiled(
                "\\F, \\L, \\l, \\N{name}, \\U or \\u, which PCRE does not support",
            )),
            c if c.is_ascii_alphanumeric() => {
                if in_class {
                    Err(not_compiled(
                        "an escape sequence that is invalid in a character class",
                    ))
                } else {
                    Err(not_compiled("an unrecognized character after \\"))
                }
            }
            c => ch(c as u32),
        }
    }

    /// `\p` or `\P` (`negated`), the reader past its letter: a property by its name, as PCRE
    /// takes names, letters in either case and spaces, underscores and hyphens left out.
    fn property(&mut self, mut negated: bool) -> Result<Escape, Stop> {
        let unknown = || not_compiled("an unknown property name after \\p or \\P");
        let mut raw: &[u8] = if self.peek() == Some(b'{') {
            let st = self.i + 1;
            let Some(k) = self.p[st..].iter().position(|&c| c == b'}') else {
                return Err(not_compiled("a malformed \\p or \\P"));
            };
            self.i = st + k + 1;
            &self.p[st..st + k]
        } else {
            if self.peek().is_none() {
                return Err(not_compiled("a malformed \\p or \\P"));
            }
            self.i += 1;
            &self.p[self.i - 1..self.i]
        };
        if raw.first() == Some(&b'^') {
            negated = !negated;
            raw = &raw[1..];
        }
        let mut name = String::new();
        for &c in raw {
            match c {
                b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r' | b'_' | b'-' => {}
                0x80.. => return Err(unknown()),
                c => name.push(c.to_ascii_lowercase() as char),
            }
        }
        let set = match name.find(['=', ':']) {
            Some(at) => {
                let value = &name[at + 1..];
                match &name[..at] {
                    "bc" | "bidiclass" => unicode::property(&format!("bidi{value}"), Asked::Bare),
                    "sc" | "script" => unicode::property(value, Asked::Script),
                    "scx" | "scriptextensions" => unicode::property(value, Asked::Extensions),
                    _ => None,
                }
            }
            None => unicode::property(&name, Asked::Bare),
        };
        match set {
            Some(s) => Ok(Escape::Prop(s, negated)),
            // Every name of up to five letters was read off the oracle; a longer one it may take
            // is not known.
            None if name
                .split(['=', ':'])
                .all(|w| w.len() <= 5 && w.bytes().all(|c| c.is_ascii_lowercase())) =>
            {
                Err(unknown())
            }
            None => Err(unicode_table("a property name the tables do not hold")),
        }
    }

    fn code_point(&self, v: u64) -> Result<Escape, Stop> {
        if self.utf {
            if v > 0x10FFFF {
                return Err(not_compiled("a code point too large in \\x{} or \\o{}"));
            }
            if (0xD800..0xE000).contains(&v) {
                return Err(not_compiled("a surrogate code point"));
            }
        } else if v > 0xFF {
            return Err(not_compiled("a code point too large in \\x{} or \\o{}"));
        }
        Ok(Escape::Char(v as u32))
    }

    /// `\g`: a backreference (`\gn`, `\g{n}`, `\g{-n}`, `\g{name}`) or a call (`\g<..>`, `\g'..'`).
    fn g_escape(&mut self, f: &Flags) -> Result<Escape, Stop> {
        match self.peek() {
            Some(b'<') | Some(b'\'') => {
                let end = if self.peek() == Some(b'<') {
                    b'>'
                } else {
                    b'\''
                };
                self.i += 1;
                if let Some(n) = self.number_ref(end)? {
                    return Ok(Escape::Node(Node::Call(Ref::Num(n))));
                }
                let name = self.name(end)?;
                Ok(Escape::Node(Node::Call(Ref::Name(name))))
            }
            Some(b'{') => {
                self.i += 1;
                if self.peek() != Some(b'+')
                    && let Some(n) = self.number_ref(b'}')?
                {
                    if n == 0 {
                        return Err(not_compiled("a backreference to group zero"));
                    }
                    return Ok(Escape::Node(Node::Backref {
                        r: Ref::Num(n),
                        fold: f.caseless,
                    }));
                }
                let name = self.name(b'}')?;
                Ok(Escape::Node(Node::Backref {
                    r: Ref::Name(name),
                    fold: f.caseless,
                }))
            }
            Some(c) if c.is_ascii_digit() || c == b'-' => {
                let neg = c == b'-';
                if neg {
                    self.i += 1;
                }
                let mut v: u64 = 0;
                let ds = self.i;
                while let Some(d) = self.peek().filter(u8::is_ascii_digit) {
                    v = (v * 10 + (d - b'0') as u64).min(1 << 40);
                    self.i += 1;
                }
                if self.i == ds {
                    return Err(not_compiled("a malformed \\g"));
                }
                let n = if neg {
                    if v == 0 || v > u64::from(self.groups) {
                        return Err(not_compiled(
                            "a relative reference to a group that does not exist",
                        ));
                    }
                    u64::from(self.groups) + 1 - v
                } else {
                    v
                };
                if n == 0 {
                    return Err(not_compiled("a backreference to group zero"));
                }
                if n > u64::from(GROUP_LIMIT) {
                    return Err(not_compiled("a group number that is too big"));
                }
                Ok(Escape::Node(Node::Backref {
                    r: Ref::Num(n as u32),
                    fold: f.caseless,
                }))
            }
            _ => Err(not_compiled("a \\g not followed by a number or a name")),
        }
    }
}
