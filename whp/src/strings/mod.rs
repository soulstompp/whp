// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The string functions of milestone 10 whose work is an exact algorithm or a table: each a
//! function over bytes and the plain arguments it takes, giving PHP's answer.
//!
//! The HTML entity tables (`entities.txt`) are read off PHP itself (`ORACLE` names the PHP) and
//! built into whp. Where PHP throws, a function gives the [`Fault`] PHP throws; where PHP prints a
//! warning or a notice, it gives the [`Fault`] that refuses the call by name, until the warnings
//! milestone. `htmlspecialchars` is wired to its function here; the other built-ins are wired in
//! their own waves.

#![allow(dead_code, unused_imports)]

#[cfg(test)]
mod census;
mod entities;
mod tags;
mod text;

pub(crate) use entities::{
    Charset, Doctype, EntityFlags, Table, charset, html_entity_decode, htmlentities,
    htmlspecialchars, translation_table,
};
pub(crate) use tags::{Allowed, strip_tags};
pub(crate) use text::{
    CountChars, Words, addcslashes, chunk_split, convert_uudecode, convert_uuencode, count_chars,
    levenshtein, metaphone, nl2br, quoted_printable_decode, quoted_printable_encode, quotemeta,
    similar_text, soundex, str_word_count, stripcslashes, strrev, strtr_pairs, strtr_string,
    ucwords, wordwrap,
};

use crate::Refusal;

/// What PHP does instead of answering: it throws, or it prints a warning or a notice, which whp
/// refuses by name until the warnings milestone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    /// PHP throws a `ValueError` with this message.
    Value(String),
    /// PHP prints a warning or a notice: what the call meets, in plain words.
    Warns(String),
    /// whp does not read this call: what it meets, in plain words.
    Refused(String),
}

impl Fault {
    /// The refusal of the call on `line`: what PHP throws, or the warning it prints, by name.
    pub(crate) fn refusal(self, line: u32) -> Refusal {
        match self {
            Fault::Value(message) => Refusal::throws(b"ValueError", message, line),
            Fault::Warns(what) => Refusal::at(format!("{what}, which PHP warns about"), line),
            Fault::Refused(what) => Refusal::at(what, line),
        }
    }
}

/// The bytes a character list names: each byte, and each `a..z` as the bytes from the one to the
/// other. A `..` that is no such range is the warning PHP prints, named by `function`.
pub(crate) fn char_list(list: &[u8], function: &str) -> Result<[bool; 256], Fault> {
    let mut set = [false; 256];
    let mut i = 0;
    while i < list.len() {
        let c = list[i];
        if i + 3 < list.len() && &list[i + 1..i + 3] == b".." && list[i + 3] >= c {
            for x in c..=list[i + 3] {
                set[x as usize] = true;
            }
            i += 4;
            continue;
        }
        if list[i..].starts_with(b"..") {
            return Err(Fault::Warns(format!(
                "{function}() with a '..' that is no range"
            )));
        }
        set[c as usize] = true;
        i += 1;
    }
    Ok(set)
}
