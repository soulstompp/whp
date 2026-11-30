// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What the `preg_*` functions make of the engine's matches, as PHP makes it: every match from an
//! offset in the order `preg_match_all` takes them, a replacement and its references as
//! `preg_replace` reads them, the pieces `preg_split` cuts, and `preg_quote`'s escapes. Nothing
//! here knows the interpreter's values.

use super::{Captures, Options, Regex, Stop};

/// The matches of a pattern over a subject from an offset, one at a time: each match's end the
/// next start, and after an empty match a try at the same place that may not be empty, then one
/// character on. The subject must have passed [`Regex::check`].
pub(crate) struct Matches<'a> {
    re: &'a Regex,
    s: &'a [u8],
    at: usize,
    retry: bool,
    done: bool,
}

impl<'a> Matches<'a> {
    pub(crate) fn new(re: &'a Regex, s: &'a [u8], offset: usize) -> Self {
        Matches {
            re,
            s,
            at: offset,
            retry: false,
            done: false,
        }
    }

    /// The next match, or None once there is none.
    pub(crate) fn next_match(&mut self) -> Result<Option<Captures>, Stop> {
        while !self.done {
            let opts = Options {
                anchored: self.retry,
                notempty_atstart: self.retry,
            };
            match self.re.find_at(self.s, self.at, opts)? {
                Some(m) => {
                    let (a, b) = m.groups[0].expect("a match's whole span");
                    self.retry = b == a;
                    self.at = b;
                    return Ok(Some(m));
                }
                None => {
                    if !self.retry || self.at >= self.s.len() {
                        self.done = true;
                        break;
                    }
                    self.retry = false;
                    self.at += 1;
                    if self.re.utf() {
                        while self.at < self.s.len() && self.s[self.at] & 0xC0 == 0x80 {
                            self.at += 1;
                        }
                    }
                }
            }
        }
        Ok(None)
    }
}

/// Every match `preg_match_all` takes from `offset`: refused, as `past` words it for the count
/// reached, once there are more than `most`.
pub(crate) fn match_all(
    re: &Regex,
    s: &[u8],
    offset: usize,
    most: usize,
    past: &dyn Fn(usize) -> String,
) -> Result<Vec<Captures>, Stop> {
    let mut out = Vec::new();
    let mut m = Matches::new(re, s, offset);
    while let Some(c) = m.next_match()? {
        if out.len() >= most {
            return Err(Stop::Refused(past(out.len() + 1)));
        }
        out.push(c);
    }
    Ok(out)
}

/// The groups of a match as PHP's arrays hold them: every group where `all`, else up to the last
/// one set, the trailing unset ones dropped.
pub(crate) fn shown_groups(m: &Captures, all: bool) -> &[Option<(usize, usize)>] {
    if all {
        return &m.groups;
    }
    let count = m
        .groups
        .iter()
        .rposition(Option::is_some)
        .map_or(0, |i| i + 1);
    &m.groups[..count]
}

/// The keys of one match as PHP's array holds them, each with its group: group 0, then each
/// group's name (where it has one) before its number. A name met twice keeps its first place
/// and takes the last of its groups that is set, or its first where none is.
pub(crate) fn keys(re: &Regex, groups: &[Option<(usize, usize)>]) -> Vec<(Key, usize)> {
    let mut keys: Vec<(Key, usize)> = vec![(Key::Group(0), 0)];
    for (k, g) in groups.iter().enumerate().skip(1) {
        if let Some(n) = name_of(re, k) {
            let named = Key::Name(n);
            match keys.iter_mut().find(|(key, _)| *key == named) {
                Some(slot) if g.is_some() => slot.1 = k,
                Some(_) => {}
                None => keys.push((named, k)),
            }
        }
        keys.push((Key::Group(k), k));
    }
    keys
}

/// The keys of `preg_match_all`'s pattern order, each with its group: every group, its name (where
/// it has one) before its number, a name met twice taking the later group in its first place.
pub(crate) fn column_keys(re: &Regex) -> Vec<(Key, usize)> {
    let mut keys: Vec<(Key, usize)> = vec![(Key::Group(0), 0)];
    for k in 1..=re.groups() {
        if let Some(n) = name_of(re, k) {
            match keys.iter_mut().find(|(key, _)| *key == Key::Name(n)) {
                Some(slot) => slot.1 = k,
                None => keys.push((Key::Name(n), k)),
            }
        }
        keys.push((Key::Group(k), k));
    }
    keys
}

/// A key of a match's array: a group's number, or the place of its name among the pattern's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    Group(usize),
    Name(usize),
}

fn name_of(re: &Regex, group: usize) -> Option<usize> {
    re.names()
        .iter()
        .position(|(_, ns)| ns.contains(&(group as u32)))
}

/// One part of a replacement: bytes written as they are, or a group's text (none where the
/// group is unset or the pattern has no such group).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Bytes(Vec<u8>),
    Group(usize),
}

/// A replacement as `preg_replace` reads it: `\n`, `$n` and `${n}` (n one or two digits) name a
/// group; a backslash before a backslash or a dollar writes that one; anything else is itself.
pub(crate) fn replacement(r: &[u8]) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut lit = Vec::new();
    let mut i = 0;
    let digits = |from: usize| {
        let n = r[from..]
            .iter()
            .take(2)
            .take_while(|c| c.is_ascii_digit())
            .count();
        let v = r[from..from + n]
            .iter()
            .fold(0usize, |v, &c| v * 10 + (c - b'0') as usize);
        (n, v)
    };
    while i < r.len() {
        let c = r[i];
        if c == b'\\' || c == b'$' {
            if c == b'\\' && matches!(r.get(i + 1), Some(b'\\' | b'$')) {
                lit.push(r[i + 1]);
                i += 2;
                continue;
            }
            let (n, v) = digits(i + 1);
            if n > 0 {
                parts.push(Part::Bytes(std::mem::take(&mut lit)));
                parts.push(Part::Group(v));
                i += 1 + n;
                continue;
            }
            if c == b'$' && r.get(i + 1) == Some(&b'{') {
                let (n, v) = digits(i + 2);
                if n > 0 && r.get(i + 2 + n) == Some(&b'}') {
                    parts.push(Part::Bytes(std::mem::take(&mut lit)));
                    parts.push(Part::Group(v));
                    i += 3 + n;
                    continue;
                }
            }
        }
        lit.push(c);
        i += 1;
    }
    parts.push(Part::Bytes(lit));
    parts.retain(|p| !matches!(p, Part::Bytes(b) if b.is_empty()));
    parts
}

/// `s` with each match of `re`, up to `limit` of them (all where none), replaced by `parts`,
/// and how many were replaced. The subject is checked first, as PHP's PCRE checks it, unless no
/// match is wanted.
pub(crate) fn replace(
    re: &Regex,
    s: &[u8],
    parts: &[Part],
    limit: Option<usize>,
) -> Result<(Vec<u8>, usize), Stop> {
    if limit == Some(0) {
        return Ok((s.to_vec(), 0));
    }
    re.check(s, 0)?;
    let mut out = Vec::with_capacity(s.len());
    let mut last = 0;
    let mut n = 0;
    let mut it = Matches::new(re, s, 0);
    while limit.is_none_or(|l| n < l) {
        let Some(m) = it.next_match()? else {
            break;
        };
        let (a, b) = m.groups[0].expect("a match's whole span");
        if a < last {
            return Err(Stop::Refused(
                "a regex match starting before the end of the one before it".into(),
            ));
        }
        out.extend_from_slice(&s[last..a]);
        for p in parts {
            match p {
                Part::Bytes(x) => out.extend_from_slice(x),
                Part::Group(g) => {
                    if let Some(Some((x, y))) = m.groups.get(*g) {
                        out.extend_from_slice(&s[*x..*y]);
                    }
                }
            }
        }
        last = b;
        n += 1;
    }
    out.extend_from_slice(&s[last..]);
    Ok((out, n))
}

/// How `preg_split` cuts: without empty pieces, with the groups of each match between the
/// pieces.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Cut {
    pub no_empty: bool,
    pub delim: bool,
}

/// The pieces `preg_split` cuts `s` into, each a span, or none for a group that is unset: at most
/// `limit` pieces cut by matches where `limit` is more than 0 (-1 and 0 for no limit), each
/// match's groups after the piece before it where `cut.delim`, empty ones left out where
/// `cut.no_empty`. The subject is checked first, as PHP's PCRE checks it, unless no cut is
/// wanted. Cut short once there are more than `most`, so that a list longer than `most` holds
/// only the first pieces.
pub(crate) fn split(
    re: &Regex,
    s: &[u8],
    limit: i64,
    cut: Cut,
    most: usize,
) -> Result<Vec<Option<(usize, usize)>>, Stop> {
    let unlimited = limit == -1 || limit == 0;
    let mut left = limit;
    let mut out = Vec::new();
    let mut last = 0;
    if unlimited || left > 1 {
        re.check(s, 0)?;
        let mut it = Matches::new(re, s, 0);
        while unlimited || left > 1 {
            let Some(m) = it.next_match()? else {
                break;
            };
            let (a, b) = m.groups[0].expect("a match's whole span");
            if a < last {
                return Err(Stop::Refused(
                    "a regex match starting before the end of the one before it".into(),
                ));
            }
            if !(cut.no_empty && a == last) {
                out.push(Some((last, a)));
                left -= 1;
            }
            if cut.delim {
                for g in &shown_groups(&m, false)[1..] {
                    match g {
                        Some((x, y)) if cut.no_empty && x == y => {}
                        None if cut.no_empty => {}
                        g => out.push(*g),
                    }
                }
            }
            last = b;
            if out.len() > most {
                return Ok(out);
            }
        }
    }
    if !(cut.no_empty && last >= s.len()) {
        out.push(Some((last, s.len())));
    }
    Ok(out)
}

/// `s` with each byte a pattern reads as syntax escaped, as `preg_quote` escapes it: a backslash
/// before each, NUL as `\000`, and `delim` too where it is given.
pub(crate) fn quote(s: &[u8], delim: Option<u8>) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for &c in s {
        match c {
            0 => out.extend_from_slice(b"\\000"),
            b'.' | b'\\' | b'+' | b'*' | b'?' | b'[' | b'^' | b']' | b'$' | b'(' | b')' | b'{'
            | b'}' | b'=' | b'!' | b'<' | b'>' | b'|' | b':' | b'-' | b'#' => {
                out.push(b'\\');
                out.push(c);
            }
            c if Some(c) == delim => {
                out.push(b'\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacements_read_as_php_reads_them() {
        use Part::{Bytes as B, Group as G};
        assert_eq!(
            replacement(b"[$0|\\1|${12}]"),
            vec![
                B(b"[".to_vec()),
                G(0),
                B(b"|".to_vec()),
                G(1),
                B(b"|".to_vec()),
                G(12),
                B(b"]".to_vec())
            ]
        );
        assert_eq!(replacement(b"$123"), vec![G(12), B(b"3".to_vec())]);
        assert_eq!(replacement(b"\\$1\\\\"), vec![B(b"$1\\".to_vec())]);
        assert_eq!(replacement(b"${012}${1"), vec![B(b"${012}${1".to_vec())]);
        assert_eq!(replacement(b"\\x$"), vec![B(b"\\x$".to_vec())]);
    }
}
