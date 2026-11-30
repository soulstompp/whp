// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The base's settings, as the oracle answers for each: its default, who may change it, how it
//! reads a value, the extension it belongs to, and what PHP keeps of the values it was given.
//! Read from `settings.txt` beside this file, which `docs/plans/whp/settings.nu` writes from
//! PHP's own answers.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::Refusal;

/// Who may change a setting: a page (`USER`), a directory's file (`PERDIR`), the process's own
/// files and flags (`SYSTEM`), as PHP's `INI_*` bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Access(u8);

impl Access {
    /// A page may change it, with `ini_set`.
    pub const USER: Access = Access(1);
    /// A directory's file may change it.
    pub const PERDIR: Access = Access(2);
    /// The process's files and flags may change it.
    pub const SYSTEM: Access = Access(4);
    /// Anyone may change it.
    pub const ALL: Access = Access(7);

    /// PHP's `INI_*` bits.
    pub fn bits(self) -> u8 {
        self.0
    }

    /// Whether every one of `other`'s bits is among these.
    pub fn allows(self, other: Access) -> bool {
        self.0 & other.0 == other.0
    }
}

/// How a setting reads its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// On or off.
    Boolean,
    /// A whole number.
    Integer,
    /// A whole number with an optional `K`, `M` or `G`, read as [`quantity`] reads it.
    Quantity,
    /// A number with a fraction.
    Float,
    /// Several values in one: names, paths or letters.
    List,
    /// Text.
    Text,
}

/// What PHP keeps of a value a setting was given at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The value, as written.
    Kept,
    /// The setting's default, silently.
    Default,
    /// Something PHP warns about at startup, or a startup that does not run the page.
    Warns,
}

/// One of the base's settings.
#[derive(Debug)]
pub struct Setting {
    name: String,
    extension: String,
    access: Access,
    reading: Reading,
    default: Option<Vec<u8>>,
    takes_any: bool,
    answers: HashMap<Vec<u8>, Answer>,
}

impl Setting {
    /// The setting's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The extension it belongs to, by the name `ini_get_all` takes.
    pub fn extension(&self) -> &str {
        &self.extension
    }

    /// Who may change it.
    pub fn access(&self) -> Access {
        self.access
    }

    /// How it reads its value.
    pub fn reading(&self) -> Reading {
        self.reading
    }

    /// PHP's default, with no file and no flag; `None` where PHP holds no value (`ini_get`
    /// gives `""` for it).
    pub fn default(&self) -> Option<&[u8]> {
        self.default.as_deref()
    }

    /// What the setting holds when the files and flags give it `value`: the value itself, or
    /// its default where PHP silently keeps that. A value PHP warns about, or one whose answer
    /// was not read off the oracle for a setting that does not keep every value, is refused.
    pub fn take(&self, value: &[u8]) -> Result<Option<Vec<u8>>, Refusal> {
        let answer = match self.answer(value) {
            Some(a) => a,
            None => {
                return Err(Refusal::at(
                    format!(
                        "the setting {} = {:?}, a value whp has not read PHP's answer for",
                        self.name,
                        String::from_utf8_lossy(value)
                    ),
                    0,
                ));
            }
        };
        match answer {
            Answer::Kept => Ok(Some(value.to_vec())),
            Answer::Default => Ok(self.default.clone()),
            Answer::Warns => Err(Refusal::at(
                format!(
                    "the setting {} = {:?}, which PHP warns about at startup",
                    self.name,
                    String::from_utf8_lossy(value)
                ),
                0,
            )),
        }
    }

    /// What PHP keeps of `value` given at startup, where its answer was read off the oracle.
    pub(crate) fn answer(&self, value: &[u8]) -> Option<Answer> {
        match self.answers.get(value) {
            Some(a) => Some(*a),
            None if self.takes_any => Some(Answer::Kept),
            // The two precisions keep every value that reads as a whole number from -1 up, and
            // their default for any other, as every value read off the oracle shows.
            None if matches!(self.name.as_str(), "precision" | "serialize_precision") => {
                Some(match super::kinds::leading_int(value) {
                    -1.. => Answer::Kept,
                    _ => Answer::Default,
                })
            }
            // The memory limits keep -1 and every quantity of at least the chunk PHP holds, and
            // warn about the rest.
            None if matches!(self.name.as_str(), "memory_limit" | "max_memory_limit") => {
                Some(match quantity(value) {
                    Some(-1) => Answer::Kept,
                    Some(n) if n >= crate::block::CHUNK as i64 => Answer::Kept,
                    _ => Answer::Warns,
                })
            }
            // A list of directories is kept as written, the empty one listed with its default.
            None if self.name == "include_path" => Some(Answer::Kept),
            // So is a list of letters, the empty one listed with its default.
            None if self.name == "variables_order" => Some(Answer::Kept),
            // A page to run before or after the entry page is kept as named; one that cannot be
            // opened is the run's to answer for.
            None if matches!(self.name.as_str(), "auto_prepend_file" | "auto_append_file") => {
                Some(Answer::Kept)
            }
            // The bytes a trace shows of a string are kept from 0 to 1000000.
            None if self.name == "zend.exception_string_param_max_len" => {
                Some(match super::kinds::leading_int(value) {
                    0..=1_000_000 => Answer::Kept,
                    _ => Answer::Default,
                })
            }
            None => None,
        }
    }
}

/// The place of the base's setting `name` among [`settings`].
pub(crate) fn index_of(name: &[u8]) -> Option<usize> {
    table().by_name.get(name).copied()
}

/// A constant as PHP has it while reading its files.
pub(crate) enum IniConstant<'a> {
    /// PHP has it, with this value, and so does whp.
    Has(&'a [u8]),
    /// PHP has it and whp does not.
    Lacks,
    /// PHP has no constant by that name then: the name is text.
    None,
}

struct Table {
    settings: Vec<Setting>,
    by_name: HashMap<Vec<u8>, usize>,
    constants: HashMap<Vec<u8>, Option<Vec<u8>>>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| parse(include_str!("settings.txt")))
}

/// A field of `settings.txt`: `\\`, `\t`, `\n` and `\r` unescaped, and `\N` for no value.
fn field(text: &str) -> Option<Vec<u8>> {
    if text == "\\N" {
        return None;
    }
    let mut out = Vec::new();
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        if b != b'\\' {
            out.push(b);
            continue;
        }
        match bytes.next() {
            Some(b't') => out.push(b'\t'),
            Some(b'n') => out.push(b'\n'),
            Some(b'r') => out.push(b'\r'),
            Some(b'x') => {
                let hex: String = bytes.by_ref().take(2).map(char::from).collect();
                out.push(u8::from_str_radix(&hex, 16).expect("a \\x escape in settings.txt"));
            }
            Some(other) => out.push(other),
            None => out.push(b'\\'),
        }
    }
    Some(out)
}

fn parse(text: &str) -> Table {
    let mut t = Table {
        settings: Vec::new(),
        by_name: HashMap::new(),
        constants: HashMap::new(),
    };
    for line in text.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "setting" => {
                let access = f[3].split('|').fold(0, |a, part| {
                    a | match part {
                        "ALL" => 7,
                        "USER" => 1,
                        "PERDIR" => 2,
                        "SYSTEM" => 4,
                        other => panic!("settings.txt: access {other}"),
                    }
                });
                let reading = match f[4] {
                    "boolean" => Reading::Boolean,
                    "integer" => Reading::Integer,
                    "quantity" => Reading::Quantity,
                    "float" => Reading::Float,
                    "list" => Reading::List,
                    "text" => Reading::Text,
                    other => panic!("settings.txt: reading {other}"),
                };
                t.by_name.insert(f[1].as_bytes().to_vec(), t.settings.len());
                t.settings.push(Setting {
                    name: f[1].to_string(),
                    extension: f[2].to_string(),
                    access: Access(access),
                    reading,
                    default: field(f[5]),
                    takes_any: f[6] == "any",
                    answers: HashMap::new(),
                });
            }
            kind @ ("kept" | "default" | "warns") => {
                let i = t.by_name[f[1].as_bytes()];
                let answer = match kind {
                    "kept" => Answer::Kept,
                    "default" => Answer::Default,
                    _ => Answer::Warns,
                };
                for v in &f[2..] {
                    let value = field(v).unwrap_or_default();
                    t.settings[i].answers.insert(value, answer);
                }
            }
            "constant" => {
                let value = field(f[2]).unwrap_or_default();
                let has = f[3] == "has";
                t.constants
                    .insert(f[1].as_bytes().to_vec(), has.then_some(value));
            }
            other => panic!("settings.txt: a line of kind {other}"),
        }
    }
    t
}

/// The base's settings, in the order `ini_get_all` lists them.
pub fn settings() -> &'static [Setting] {
    &table().settings
}

/// The base's setting by this name.
pub fn setting(name: &[u8]) -> Option<&'static Setting> {
    let t = table();
    t.by_name.get(name).map(|i| &t.settings[*i])
}

pub(crate) fn ini_constant(name: &[u8]) -> IniConstant<'static> {
    match table().constants.get(name) {
        Some(Some(v)) => IniConstant::Has(v),
        Some(None) => IniConstant::Lacks,
        None => IniConstant::None,
    }
}

/// `text` as PHP's `ini_parse_quantity` reads it, where PHP takes it without a warning: blanks
/// around it, a sign, `0x`, `0o` or `0b` (or a leading `0` for octal), digits, and one `K`, `M`
/// or `G` in either case; `""` is 0. `None` where PHP warns.
pub fn quantity(text: &[u8]) -> Option<i64> {
    let blank = |c: &u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\x0b' | b'\x0c');
    let mut s = text;
    while s.first().is_some_and(blank) {
        s = &s[1..];
    }
    while s.last().is_some_and(blank) {
        s = &s[..s.len() - 1];
    }
    if s.is_empty() {
        return Some(0);
    }
    let (shift, mut s) = match s.last().map(u8::to_ascii_lowercase) {
        Some(b'k') => (10, &s[..s.len() - 1]),
        Some(b'm') => (20, &s[..s.len() - 1]),
        Some(b'g') => (30, &s[..s.len() - 1]),
        _ => (0, s),
    };
    while s.last().is_some_and(blank) {
        s = &s[..s.len() - 1];
    }
    let (negative, s) = match s.first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let (radix, digits) = match s {
        [b'0', b'x' | b'X', rest @ ..] => (16, rest),
        [b'0', b'o' | b'O', rest @ ..] => (8, rest),
        [b'0', b'b' | b'B', rest @ ..] => (2, rest),
        [b'0', rest @ ..] if !rest.is_empty() => (8, rest),
        _ => (10, s),
    };
    if digits.is_empty() {
        return None;
    }
    let mut n: u64 = 0;
    for d in digits {
        let v = char::from(*d).to_digit(radix)?;
        n = n.checked_mul(u64::from(radix))?.checked_add(u64::from(v))?;
    }
    let n = if negative {
        0i64.checked_sub_unsigned(n)?
    } else {
        i64::try_from(n).ok()?
    };
    n.checked_mul(1i64 << shift)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_holds_the_base() {
        assert_eq!(settings().len(), 174);
        let p = setting(b"precision").unwrap();
        assert_eq!(p.default(), Some(&b"14"[..]));
        assert_eq!(p.access(), Access::ALL);
        assert_eq!(p.reading(), Reading::Integer);
        assert_eq!(
            setting(b"memory_limit").unwrap().reading(),
            Reading::Quantity
        );
        assert!(setting(b"session.save_path").is_none());
    }

    #[test]
    fn quantities() {
        assert_eq!(quantity(b"128M"), Some(128 << 20));
        assert_eq!(quantity(b" 1k "), Some(1024));
        assert_eq!(quantity(b"0x10"), Some(16));
        assert_eq!(quantity(b"010"), Some(8));
        assert_eq!(quantity(b"-1"), Some(-1));
        assert_eq!(quantity(b""), Some(0));
        assert_eq!(quantity(b"12Q"), None);
        assert_eq!(quantity(b"1.5M"), None);
    }
}
