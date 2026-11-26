// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! `json_encode`, `json_decode` and `json_validate`, as PHP gives them, over a [`Tree`] of plain
//! data.
//!
//! [`encode::encode`] writes a tree as `json_encode` writes the value it stands for, under its flags and
//! its depth, and gives back the text and the error it met; where the tree holds an
//! [`Tree::Opaque`], it asks its caller for that part at the moment PHP asks the object for it.
//! [`decode::decode`] reads a text into a tree as `json_decode` reads it, and [`decode::validate`] reads it as
//! `json_validate` does. [`encoded`], [`decoded`] and [`validated`] turn each into what the
//! function gives back, what it throws and what `json_last_error` gives after it. Turning PHP's
//! values into a tree and a tree into PHP's values (objects, `JsonSerializable`, references, an
//! array that holds itself) is the caller's.
//!
//! `json_encode` is wired on [`encode::encode`]; the other built-ins are wired in their own step.

#![allow(dead_code)]

pub(crate) mod decode;
pub(crate) mod encode;

#[cfg(test)]
mod census;

use encode::Encoded;

pub(crate) const HEX_TAG: i64 = 1;
pub(crate) const HEX_AMP: i64 = 2;
pub(crate) const HEX_APOS: i64 = 4;
pub(crate) const HEX_QUOT: i64 = 8;
pub(crate) const FORCE_OBJECT: i64 = 16;
pub(crate) const NUMERIC_CHECK: i64 = 32;
pub(crate) const UNESCAPED_SLASHES: i64 = 64;
pub(crate) const PRETTY_PRINT: i64 = 128;
pub(crate) const UNESCAPED_UNICODE: i64 = 256;
pub(crate) const PARTIAL_OUTPUT_ON_ERROR: i64 = 512;
pub(crate) const PRESERVE_ZERO_FRACTION: i64 = 1024;
pub(crate) const UNESCAPED_LINE_TERMINATORS: i64 = 2048;
pub(crate) const OBJECT_AS_ARRAY: i64 = 1;
pub(crate) const BIGINT_AS_STRING: i64 = 2;
pub(crate) const INVALID_UTF8_IGNORE: i64 = 1_048_576;
pub(crate) const INVALID_UTF8_SUBSTITUTE: i64 = 2_097_152;
pub(crate) const THROW_ON_ERROR: i64 = 4_194_304;

/// The depth `json_decode` and `json_validate` take when none is given.
pub(crate) const DEFAULT_DEPTH: i64 = 512;

/// A JSON error, numbered as `json_last_error` numbers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Error {
    Depth = 1,
    StateMismatch = 2,
    CtrlChar = 3,
    Syntax = 4,
    Utf8 = 5,
    Recursion = 6,
    InfOrNan = 7,
    UnsupportedType = 8,
    InvalidPropertyName = 9,
    Utf16 = 10,
    NonBackedEnum = 11,
}

impl Error {
    /// Its number, as `json_last_error` gives it and a `JsonException` carries it.
    pub(crate) fn code(self) -> i64 {
        self as i64
    }

    /// Its message, as `json_last_error_msg` gives it and a `JsonException` carries it.
    pub(crate) fn message(self) -> &'static [u8] {
        message(self.code())
    }
}

/// The message `json_last_error_msg` gives for an error's number; 0 is no error.
pub(crate) fn message(code: i64) -> &'static [u8] {
    match code {
        0 => b"No error",
        1 => b"Maximum stack depth exceeded",
        2 => b"State mismatch (invalid or malformed JSON)",
        3 => b"Control character error, possibly incorrectly encoded",
        4 => b"Syntax error",
        5 => b"Malformed UTF-8 characters, possibly incorrectly encoded",
        6 => b"Recursion detected",
        7 => b"Inf and NaN cannot be JSON encoded",
        8 => b"Type is not supported",
        9 => b"The decoded property name is invalid",
        10 => b"Single unpaired UTF-16 surrogate in unicode escape",
        11 => b"Non-backed enums have no default serialization",
        _ => b"Unknown error",
    }
}

/// An array's key: an int, or a string that does not read as one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    Int(i64),
    Bytes(Vec<u8>),
}

impl Key {
    /// A key as PHP's array holds a string given as one: a decimal integer written as PHP
    /// writes it is that integer.
    pub(crate) fn of(bytes: Vec<u8>) -> Key {
        match integer_key(&bytes) {
            Some(i) => Key::Int(i),
            None => Key::Bytes(bytes),
        }
    }
}

/// The integer a string names as an array key: digits with no leading zero (or `0`), after an
/// optional `-`, within an int, and never `-0`.
fn integer_key(b: &[u8]) -> Option<i64> {
    let digits = b.strip_prefix(b"-").unwrap_or(b);
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    if digits.len() > 1 && digits[0] == b'0' {
        return None;
    }
    if b == b"-0" {
        return None;
    }
    std::str::from_utf8(b).ok()?.parse().ok()
}

/// A value as JSON sees it.
///
/// A [`Tree::List`] is an array whose keys run 0, 1, 2 … in order and is written `[…]`; any other
/// array is a [`Tree::Map`], and an object a [`Tree::Object`], each written `{…}`.
/// [`Tree::array`] picks between the first two as PHP does.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) enum Tree {
    #[default]
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Bytes(Vec<u8>),
    List(Vec<Tree>),
    Map(Vec<(Key, Tree)>),
    Object(Vec<(Vec<u8>, Tree)>),
    /// A part the caller gives when [`encode`] reaches it, by the caller's own number: an object
    /// whose encoding is its own (`JsonSerializable`).
    Opaque(usize),
    /// An array or object met again inside itself.
    Recursion,
    /// A value JSON has no form for: a resource.
    Unsupported,
    /// An enum case with no backing value.
    NonBackedEnum,
}

impl Tree {
    /// An array as PHP's entries give it: a list where its keys run 0, 1, 2 … in order, a map
    /// otherwise.
    pub(crate) fn array(entries: Vec<(Key, Tree)>) -> Tree {
        let list = entries
            .iter()
            .enumerate()
            .all(|(i, (k, _))| *k == Key::Int(i as i64));
        if list {
            Tree::List(entries.into_iter().map(|(_, v)| v).collect())
        } else {
            Tree::Map(entries)
        }
    }

    /// Moves this tree's children onto `out`, leaving it with none.
    fn take_children(&mut self, out: &mut Vec<Tree>) {
        match self {
            Tree::List(v) => out.append(v),
            Tree::Map(v) => out.extend(v.drain(..).map(|(_, t)| t)),
            Tree::Object(v) => out.extend(v.drain(..).map(|(_, t)| t)),
            _ => {}
        }
    }
}

/// A tree is let go of from a list of its own, never on the thread's stack, however deep it is.
impl Drop for Tree {
    fn drop(&mut self) {
        let mut rest = Vec::new();
        self.take_children(&mut rest);
        while let Some(mut t) = rest.pop() {
            t.take_children(&mut rest);
        }
    }
}

/// What a JSON function gives back.
#[derive(Debug, PartialEq)]
pub(crate) enum Answer<T> {
    /// It returns this.
    Value(T),
    /// It throws a `JsonException` with this error's message and number.
    Throw(Error),
}

/// What a call to a JSON function comes to: its answer, and what `json_last_error` gives after
/// it, where it sets it (None leaves it as it was).
#[derive(Debug, PartialEq)]
pub(crate) struct Outcome<T> {
    pub answer: Answer<T>,
    pub last: Option<i64>,
}

/// `json_encode`'s outcome: the text, or false (None). Asked to throw and not to give back what it
/// wrote, it throws its error and leaves the last error as it was.
pub(crate) fn encoded(flags: i64, e: Encoded) -> Outcome<Option<Vec<u8>>> {
    let partial = flags & PARTIAL_OUTPUT_ON_ERROR != 0;
    if flags & THROW_ON_ERROR != 0 && !partial {
        return Outcome {
            answer: match e.error {
                Some(err) => Answer::Throw(err),
                None => Answer::Value(Some(e.text)),
            },
            last: None,
        };
    }
    let last = Some(e.error.map_or(0, Error::code));
    let text = if e.error.is_some() && !partial {
        None
    } else {
        Some(e.text)
    };
    Outcome {
        answer: Answer::Value(text),
        last,
    }
}

/// `json_decode`'s outcome: the tree, or null where it met an error. Asked to throw, it throws
/// its error and leaves the last error as it was, met or not.
pub(crate) fn decoded(flags: i64, r: Result<Tree, Error>) -> Outcome<Tree> {
    if flags & THROW_ON_ERROR != 0 {
        return Outcome {
            answer: match r {
                Ok(t) => Answer::Value(t),
                Err(e) => Answer::Throw(e),
            },
            last: None,
        };
    }
    match r {
        Ok(t) => Outcome {
            answer: Answer::Value(t),
            last: Some(0),
        },
        Err(e) => Outcome {
            answer: Answer::Value(Tree::Null),
            last: Some(e.code()),
        },
    }
}

/// `json_validate`'s outcome: whether the text is JSON, the last error set either way.
pub(crate) fn validated(r: Result<(), Error>) -> Outcome<bool> {
    Outcome {
        answer: Answer::Value(r.is_ok()),
        last: Some(r.err().map_or(0, Error::code)),
    }
}

/// Whether `json_decode` makes JSON's objects arrays: its `associative` where given, else its
/// `JSON_OBJECT_AS_ARRAY` flag.
pub(crate) fn as_arrays(associative: Option<bool>, flags: i64) -> bool {
    associative.unwrap_or(flags & OBJECT_AS_ARRAY != 0)
}

/// The `ValueError` `json_decode` throws for its depth, if any.
pub(crate) fn decode_args(depth: i64) -> Result<(), Vec<u8>> {
    depth_arg("json_decode", 3, depth)
}

/// The `ValueError` `json_validate` throws for its flags, then for its depth, if any.
pub(crate) fn validate_args(depth: i64, flags: i64) -> Result<(), Vec<u8>> {
    if flags & !INVALID_UTF8_IGNORE != 0 {
        return Err(b"json_validate(): Argument #3 ($flags) must be a valid flag (allowed flags: JSON_INVALID_UTF8_IGNORE)".to_vec());
    }
    depth_arg("json_validate", 2, depth)
}

fn depth_arg(function: &str, n: u32, depth: i64) -> Result<(), Vec<u8>> {
    if depth <= 0 {
        return Err(
            format!("{function}(): Argument #{n} ($depth) must be greater than 0").into_bytes(),
        );
    }
    if depth > i64::from(i32::MAX) {
        return Err(format!(
            "{function}(): Argument #{n} ($depth) must be less than {}",
            i32::MAX
        )
        .into_bytes());
    }
    Ok(())
}

/// The length of the UTF-8 character at the start of `s`, if one starts there: its lead byte
/// and as many continuation bytes as it names, together one character.
pub(crate) fn char_at(s: &[u8]) -> Option<usize> {
    let n = match s[0] {
        0x00..=0x7f => return Some(1),
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return None,
    };
    let bytes = s.get(..n)?;
    std::str::from_utf8(bytes).is_ok().then_some(n)
}
