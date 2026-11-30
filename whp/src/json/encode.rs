// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A tree as `json_encode` writes it.

use super::{
    Error, FORCE_OBJECT, HEX_AMP, HEX_APOS, HEX_QUOT, HEX_TAG, INVALID_UTF8_IGNORE,
    INVALID_UTF8_SUBSTITUTE, Key, NUMERIC_CHECK, PARTIAL_OUTPUT_ON_ERROR, PRESERVE_ZERO_FRACTION,
    PRETTY_PRINT, Tree, UNESCAPED_LINE_TERMINATORS, UNESCAPED_SLASHES, UNESCAPED_UNICODE,
};
use crate::value::{Numeric, numeric};

/// What [`encode_at`] asks of its caller: the tree an [`Tree::Opaque`] stands for, at the moment PHP
/// asks the object for its encoding. Asking may stop the encoding (a call that throws).
pub(crate) trait Supply {
    /// What stops the encoding.
    type Stop;
    /// The tree the caller's part `id` stands for.
    fn expand(&mut self, id: usize) -> Result<Tree, Self::Stop>;
}

/// What [`encode_at`] wrote: the text so far, the last error it met, and the most arrays and
/// objects it was inside at once.
#[derive(Debug, PartialEq)]
pub(crate) struct Encoded {
    pub text: Vec<u8>,
    pub error: Option<Error>,
    pub deepest: usize,
}

/// Why [`encode_at`] wrote no text.
#[derive(Debug, PartialEq)]
pub(crate) enum Failed<S> {
    /// The text reached the ceiling the caller gave, at this many bytes: PHP runs out of memory
    /// writing it.
    TooLong(usize),
    /// The caller stopped it.
    Stopped(S),
}

/// The text of `tree` as [`encode_at`] writes it, its floats at PHP's own `serialize_precision`.
#[cfg(test)]
pub(crate) fn encode<S: Supply>(
    tree: Tree,
    flags: i64,
    depth: i64,
    supply: &mut S,
    ceiling: usize,
) -> Result<Encoded, Failed<S::Stop>> {
    encode_at(
        tree,
        flags,
        depth,
        supply,
        ceiling,
        crate::print::SERIALIZE_PRECISION,
    )
}

/// The text of `tree` as `json_encode($value, $flags, $depth)` writes it, its floats at a
/// `serialize_precision` holding `precision`. An error PHP stops at ends the text there unless
/// `JSON_PARTIAL_OUTPUT_ON_ERROR` is given, where the part in error is written in its place
/// (`null`, `0` or `""`) and the text goes on; the error kept is the last one met. An array or
/// object deeper than `depth` is an error once it is closed. The arrays and objects being written
/// are kept on a list of the walk's own, never on the thread's stack.
pub(crate) fn encode_at<S: Supply>(
    tree: Tree,
    flags: i64,
    depth: i64,
    supply: &mut S,
    ceiling: usize,
    precision: i64,
) -> Result<Encoded, Failed<S::Stop>> {
    let mut w = Writer {
        flags,
        text: Vec::new(),
        error: None,
        precision,
    };
    let mut walk: Vec<Open> = Vec::new();
    let mut deepest = 0;
    let mut next = Some(tree);
    loop {
        if let Some(t) = next.take() {
            match w.value(t, supply)? {
                Wrote::Done => {}
                Wrote::Stop => break,
                Wrote::Open(o) => {
                    walk.push(o);
                    deepest = deepest.max(walk.len());
                }
            }
        } else {
            let level = walk.len();
            let Some(top) = walk.last_mut() else { break };
            let item = top.items.next();
            match item {
                Some((key, t)) => {
                    let top = walk.last_mut().expect("an open array");
                    if top.written > 0 {
                        w.text.push(b',');
                    }
                    top.written += 1;
                    w.indent(level);
                    if let Some(k) = key
                        && !w.key(k)
                    {
                        break;
                    }
                    next = Some(t);
                }
                None => {
                    let done = walk.pop().expect("an open array");
                    if done.written > 0 {
                        w.indent(level - 1);
                    }
                    w.text.push(done.close);
                    if level as i64 > depth && !w.met(Error::Depth) {
                        break;
                    }
                }
            }
        }
        if w.text.len() >= ceiling {
            return Err(Failed::TooLong(w.text.len()));
        }
    }
    Ok(Encoded {
        text: w.text,
        error: w.error,
        deepest,
    })
}

/// The entries of an open array or object, each with the key written before it, if any.
enum Items {
    List(std::vec::IntoIter<Tree>),
    Indexed(std::iter::Enumerate<std::vec::IntoIter<Tree>>),
    Map(std::vec::IntoIter<(Key, Tree)>),
    Object(std::vec::IntoIter<(Vec<u8>, Tree)>),
}

impl Items {
    fn next(&mut self) -> Option<(Option<Key>, Tree)> {
        match self {
            Items::List(it) => it.next().map(|t| (None, t)),
            Items::Indexed(it) => it.next().map(|(i, t)| (Some(Key::Int(i as i64)), t)),
            Items::Map(it) => it.next().map(|(k, t)| (Some(k), t)),
            Items::Object(it) => it.next().map(|(k, t)| (Some(Key::Bytes(k)), t)),
        }
    }
}

/// An array or object being written: its entries, how many are written, and its closing bracket.
struct Open {
    items: Items,
    written: usize,
    close: u8,
}

/// What writing one value came to.
enum Wrote {
    Done,
    /// An array or object, opened.
    Open(Open),
    /// An error PHP stops at.
    Stop,
}

struct Writer {
    flags: i64,
    text: Vec<u8>,
    error: Option<Error>,
    /// The `serialize_precision` floats are written at.
    precision: i64,
}

impl Writer {
    fn has(&self, flag: i64) -> bool {
        self.flags & flag != 0
    }

    /// An error met: kept as the last, and whether the text goes on.
    fn met(&mut self, e: Error) -> bool {
        self.error = Some(e);
        self.has(PARTIAL_OUTPUT_ON_ERROR)
    }

    fn indent(&mut self, level: usize) {
        if self.has(PRETTY_PRINT) {
            self.text.push(b'\n');
            self.text.extend(std::iter::repeat_n(b' ', level * 4));
        }
    }

    /// One value: written whole, or opened.
    fn value<S: Supply>(&mut self, mut t: Tree, supply: &mut S) -> Result<Wrote, Failed<S::Stop>> {
        while let Tree::Opaque(id) = t {
            t = supply.expand(id).map_err(Failed::Stopped)?;
        }
        let fault: &[u8] = match &mut t {
            Tree::Null => {
                self.text.extend_from_slice(b"null");
                return Ok(Wrote::Done);
            }
            Tree::Bool(b) => {
                let text: &[u8] = if *b { b"true" } else { b"false" };
                self.text.extend_from_slice(text);
                return Ok(Wrote::Done);
            }
            Tree::Int(i) => {
                self.text.extend_from_slice(i.to_string().as_bytes());
                return Ok(Wrote::Done);
            }
            Tree::Float(x) => {
                self.float(*x);
                return Ok(Wrote::Done);
            }
            Tree::Bytes(s) => {
                if self.has(NUMERIC_CHECK) {
                    match numeric(s) {
                        Numeric::Int(i) => {
                            self.text.extend_from_slice(i.to_string().as_bytes());
                            return Ok(Wrote::Done);
                        }
                        Numeric::Float(x) if x.is_finite() => {
                            self.float(x);
                            return Ok(Wrote::Done);
                        }
                        _ => {}
                    }
                }
                if self.string(s) {
                    return Ok(Wrote::Done);
                }
                if !self.met(Error::Utf8) {
                    return Ok(Wrote::Stop);
                }
                self.text.extend_from_slice(b"null");
                return Ok(Wrote::Done);
            }
            Tree::List(v) => {
                let v = std::mem::take(v).into_iter();
                return Ok(Wrote::Open(if self.has(FORCE_OBJECT) {
                    self.text.push(b'{');
                    Open {
                        items: Items::Indexed(v.enumerate()),
                        written: 0,
                        close: b'}',
                    }
                } else {
                    self.text.push(b'[');
                    Open {
                        items: Items::List(v),
                        written: 0,
                        close: b']',
                    }
                }));
            }
            Tree::Map(v) => {
                self.text.push(b'{');
                return Ok(Wrote::Open(Open {
                    items: Items::Map(std::mem::take(v).into_iter()),
                    written: 0,
                    close: b'}',
                }));
            }
            Tree::Object(v) => {
                self.text.push(b'{');
                return Ok(Wrote::Open(Open {
                    items: Items::Object(std::mem::take(v).into_iter()),
                    written: 0,
                    close: b'}',
                }));
            }
            Tree::Opaque(_) => unreachable!("expanded above"),
            Tree::Recursion => {
                if !self.met(Error::Recursion) {
                    return Ok(Wrote::Stop);
                }
                b"null"
            }
            Tree::Unsupported => {
                if !self.met(Error::UnsupportedType) {
                    return Ok(Wrote::Stop);
                }
                b"null"
            }
            Tree::NonBackedEnum => {
                if !self.met(Error::NonBackedEnum) {
                    return Ok(Wrote::Stop);
                }
                b"0"
            }
        };
        self.text.extend_from_slice(fault);
        Ok(Wrote::Done)
    }

    /// A key and the colon after it. One that is not UTF-8 is an error, written `""` where the
    /// text goes on; false where it stops.
    fn key(&mut self, k: Key) -> bool {
        match k {
            Key::Int(i) => {
                self.text.push(b'"');
                self.text.extend_from_slice(i.to_string().as_bytes());
                self.text.push(b'"');
            }
            Key::Bytes(s) => {
                if !self.string(&s) {
                    if !self.met(Error::Utf8) {
                        return false;
                    }
                    self.text.extend_from_slice(b"\"\"");
                }
            }
        }
        self.text.push(b':');
        if self.has(PRETTY_PRINT) {
            self.text.push(b' ');
        }
        true
    }

    /// A float at `serialize_precision`: unless set, the fewest digits that read back; `e` for the
    /// exponent, `.0` after a whole number under `JSON_PRESERVE_ZERO_FRACTION`. INF and NAN are an
    /// error PHP writes on through, as `0`.
    fn float(&mut self, x: f64) {
        if !x.is_finite() {
            self.met(Error::InfOrNan);
            self.text.push(b'0');
            return;
        }
        let start = self.text.len();
        crate::print::json_at(x, self.precision, &mut self.text);
        let fraction = self.text[start..].iter().any(|&c| c == b'.' || c == b'E');
        if self.has(PRESERVE_ZERO_FRACTION) && !fraction {
            self.text.extend_from_slice(b".0");
        }
        for c in &mut self.text[start..] {
            if *c == b'E' {
                *c = b'e';
            }
        }
    }

    /// A string in double quotes, escaped as the flags ask. False, with nothing written, where it
    /// holds what is not UTF-8 and the flags neither drop nor replace it.
    fn string(&mut self, s: &[u8]) -> bool {
        let start = self.text.len();
        self.text.push(b'"');
        let mut at = 0;
        while at < s.len() {
            let (n, c) = unit(&s[at..]);
            let bytes = &s[at..at + n];
            at += n;
            let Some(c) = c else {
                if self.has(INVALID_UTF8_IGNORE) {
                    continue;
                }
                if !self.has(INVALID_UTF8_SUBSTITUTE) {
                    self.text.truncate(start);
                    return false;
                }
                if self.has(UNESCAPED_UNICODE) {
                    self.text.extend_from_slice("\u{FFFD}".as_bytes());
                } else {
                    self.text.extend_from_slice(b"\\ufffd");
                }
                continue;
            };
            if n > 1 {
                let line_end = c == '\u{2028}' || c == '\u{2029}';
                if self.has(UNESCAPED_UNICODE)
                    && (!line_end || self.has(UNESCAPED_LINE_TERMINATORS))
                {
                    self.text.extend_from_slice(bytes);
                } else {
                    let mut units = [0u16; 2];
                    for u in c.encode_utf16(&mut units) {
                        self.text
                            .extend_from_slice(format!("\\u{u:04x}").as_bytes());
                    }
                }
                continue;
            }
            let b = bytes[0];
            let escaped: &[u8] = match b {
                b'"' if self.has(HEX_QUOT) => b"\\u0022",
                b'"' => b"\\\"",
                b'\\' => b"\\\\",
                b'/' if !self.has(UNESCAPED_SLASHES) => b"\\/",
                0x08 => b"\\b",
                0x0c => b"\\f",
                b'\n' => b"\\n",
                b'\r' => b"\\r",
                b'\t' => b"\\t",
                0..0x20 => {
                    self.text
                        .extend_from_slice(format!("\\u{b:04x}").as_bytes());
                    continue;
                }
                b'<' if self.has(HEX_TAG) => b"\\u003C",
                b'>' if self.has(HEX_TAG) => b"\\u003E",
                b'&' if self.has(HEX_AMP) => b"\\u0026",
                b'\'' if self.has(HEX_APOS) => b"\\u0027",
                _ => {
                    self.text.push(b);
                    continue;
                }
            };
            self.text.extend_from_slice(escaped);
        }
        self.text.push(b'"');
        true
    }
}

/// The unit of a string `json_encode` reads at the start of `s`: its length, and the character
/// where it is one. A lead byte names a length and takes the bytes that follow it, up to that
/// length, while each is neither ASCII nor a lead byte; fewer, or a sequence that is no character,
/// is one unit that is not.
fn unit(s: &[u8]) -> (usize, Option<char>) {
    let n = match s[0] {
        0x00..=0x7f => return (1, Some(char::from(s[0]))),
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return (1, None),
    };
    let taken = 1 + s[1..]
        .iter()
        .take(n - 1)
        .take_while(|&&b| b >= 0x80 && !(0xc2..=0xf4).contains(&b))
        .count();
    if taken < n {
        return (taken, None);
    }
    let c = std::str::from_utf8(&s[..n])
        .ok()
        .and_then(|t| t.chars().next());
    (n, c)
}
