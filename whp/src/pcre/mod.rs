// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! whp's own regex engine: a pattern as PHP's `preg_*` functions take it, delimiters and
//! modifiers included, and one match from an offset, as PHP's PCRE gives it.
//!
//! A pattern compiles to a program ([`Regex::new`]), and [`Regex::find_at`] runs it from an offset
//! by backtracking over its own stacks, in PCRE's order: the leftmost match, each alternative and
//! each repeat tried as PCRE tries it, every group's offsets in bytes. What the engine cannot
//! answer as PHP does, it refuses by name ([`Stop::Refused`]): a pattern PHP does not compile, a
//! Unicode table the engine does not hold, a match past its own budget. Unicode's tables (the
//! properties, the classes under UCP, the caseless sets and `\X`) are read off the oracle into
//! `tables.rs`, generated. What the `preg_*` functions make of the matches is in [`preg`].

mod class;
mod compile;
mod exec;
mod parse;
pub(crate) mod preg;
// Generated; its ORACLE is read only by the census.
#[cfg_attr(not(test), allow(dead_code))]
mod tables;
mod unicode;

#[cfg(test)]
mod census;
#[cfg(test)]
mod unicode_census;

pub(crate) use exec::Captures;

/// Why a pattern or a match gives no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    /// whp refuses, naming what it met.
    Refused(String),
    /// PHP's own answer: the subject is not UTF-8 under `u` (`PREG_BAD_UTF8_ERROR`).
    BadUtf8,
    /// PHP's own answer: the offset is not at the start of a character under `u`
    /// (`PREG_BAD_UTF8_OFFSET_ERROR`).
    BadUtf8Offset,
}

/// A refusal of a pattern PHP itself does not compile, the construct named.
pub(crate) fn not_compiled(what: impl Into<String>) -> Stop {
    Stop::Refused(format!("a pattern PHP does not compile: {}", what.into()))
}

/// A refusal of what only Unicode's tables answer and the tables read off the oracle do not
/// hold, named.
pub(crate) fn unicode_table(what: &str) -> Stop {
    Stop::Refused(format!("a regex reading Unicode's tables: {what}"))
}

/// A refusal of a match past the engine's own budget.
pub(crate) fn past_budget(what: &str) -> Stop {
    Stop::Refused(format!("a regex match past whp's own budget of {what}"))
}

/// The modifiers after the closing delimiter, as PHP reads them.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Modifiers {
    pub caseless: bool,
    pub multiline: bool,
    pub dotall: bool,
    pub extended: bool,
    pub anchored: bool,
    pub dollar_endonly: bool,
    pub ungreedy: bool,
    pub dupnames: bool,
    pub utf: bool,
    pub no_auto_capture: bool,
    pub caseless_restrict: bool,
}

/// How one match is asked for, as the `preg_*` functions ask PCRE.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Options {
    /// Only at the offset itself.
    pub anchored: bool,
    /// No empty match at the offset (the retry after an empty match).
    pub notempty_atstart: bool,
}

/// A compiled pattern.
pub(crate) struct Regex {
    prog: compile::Program,
}

impl Regex {
    /// Compiles a pattern as PHP's `preg_*` functions take it: optional leading whitespace, a
    /// delimiter, the pattern, the closing delimiter and the modifiers.
    pub(crate) fn new(pattern: &[u8]) -> Result<Regex, Stop> {
        let (body, mods) = split_delimiters(pattern)?;
        let parsed = parse::parse(body, &mods)?;
        let prog = compile::compile(parsed)?;
        Ok(Regex { prog })
    }

    /// The number of capture groups, group 0 not counted.
    pub(crate) fn groups(&self) -> usize {
        self.prog.groups as usize
    }

    /// The group names, each with the group numbers that carry it, in the order PCRE's name
    /// table holds them.
    pub(crate) fn names(&self) -> &[(Vec<u8>, Vec<u32>)] {
        &self.prog.names
    }

    /// Whether the pattern reads its subject as UTF-8 (`u`, or `(*UTF)`).
    pub(crate) fn utf(&self) -> bool {
        self.prog.utf
    }

    /// Checks a subject for a match under `u` from `offset`, as PHP's PCRE checks it: the
    /// subject must be UTF-8 from as far back as the pattern looks behind the offset, and the
    /// offset at the start of a character. Under `(*UTF)` alone PHP checks nothing, and a subject
    /// that is not UTF-8 is refused.
    pub(crate) fn check(&self, subject: &[u8], offset: usize) -> Result<(), Stop> {
        if !self.prog.utf {
            return Ok(());
        }
        if !self.prog.php_utf {
            return if std::str::from_utf8(subject).is_ok() {
                Ok(())
            } else {
                Err(Stop::Refused(
                    "a subject that is not UTF-8 under (*UTF) without the u modifier".into(),
                ))
            };
        }
        let offset = offset.min(subject.len());
        let mut from = offset;
        for _ in 0..self.prog.max_lookbehind {
            if from == 0 {
                break;
            }
            from -= 1;
            while from > 0 && subject[from] & 0xC0 == 0x80 {
                from -= 1;
            }
        }
        if offset < subject.len() && subject[offset] & 0xC0 == 0x80 {
            return Err(Stop::BadUtf8Offset);
        }
        if std::str::from_utf8(&subject[from..]).is_err() {
            return Err(Stop::BadUtf8);
        }
        Ok(())
    }

    /// The first match at or after `offset` (a byte offset, at a character's start under UTF),
    /// or None. The subject must have passed [`Regex::check`].
    pub(crate) fn find_at(
        &self,
        subject: &[u8],
        offset: usize,
        opts: Options,
    ) -> Result<Option<Captures>, Stop> {
        exec::find_at(&self.prog, subject, offset, opts)
    }
}

/// Splits a PHP pattern into the pattern between its delimiters and its modifiers.
fn split_delimiters(p: &[u8]) -> Result<(&[u8], Modifiers), Stop> {
    let mut i = 0;
    while i < p.len() && matches!(p[i], b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) {
        i += 1;
    }
    if i == p.len() {
        return Err(not_compiled("an empty regular expression"));
    }
    let open = p[i];
    if open.is_ascii_alphanumeric() || open == b'\\' || open == 0 {
        return Err(not_compiled(
            "a delimiter that is alphanumeric, a backslash or NUL",
        ));
    }
    let close = match open {
        b'(' => b')',
        b'[' => b']',
        b'{' => b'}',
        b'<' => b'>',
        c => c,
    };
    let start = i + 1;
    let mut j = start;
    let mut depth = 1usize;
    let end = loop {
        if j >= p.len() {
            return Err(not_compiled(if open == close {
                "no ending delimiter"
            } else {
                "no ending matching delimiter"
            }));
        }
        let c = p[j];
        if c == b'\\' && j + 1 < p.len() {
            j += 2;
            continue;
        }
        if open != close && c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                break j;
            }
        }
        j += 1;
    };
    let mut m = Modifiers::default();
    for &c in &p[end + 1..] {
        match c {
            b'i' => m.caseless = true,
            b'm' => m.multiline = true,
            b's' => m.dotall = true,
            b'x' => m.extended = true,
            b'A' => m.anchored = true,
            b'D' => m.dollar_endonly = true,
            b'S' | b'X' => {}
            b'U' => m.ungreedy = true,
            b'u' => m.utf = true,
            b'J' => m.dupnames = true,
            b'n' => m.no_auto_capture = true,
            b'r' => m.caseless_restrict = true,
            b' ' | b'\n' | b'\r' => {}
            0 => return Err(not_compiled("a NUL byte among the modifiers")),
            c => {
                return Err(not_compiled(format!(
                    "the unknown modifier {}",
                    String::from_utf8_lossy(&[c])
                )));
            }
        }
    }
    Ok((&p[start..end], m))
}
