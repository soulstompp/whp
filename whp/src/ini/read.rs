// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The php.ini reader: one file, or one `-d` line, read as PHP reads it, into the configuration
//! the files and flags build together.
//!
//! A line is a comment (`;`, or `#` first on its line), a section (`[name]`), a name alone (which
//! sets nothing), or `name = value`, `name[] = value` or `name[key] = value`. A value is empty, a
//! boolean word (`on`, `yes`, `true` give `"1"`; `off`, `no`, `false`, `none` and `null` give
//! `""`), or an expression: pieces written one after another (bare text, a constant PHP has when
//! it reads its files, `"…"`, `'…'`, `${NAME}` or `${NAME:-fallback}`), and the operators `|`,
//! `&`, `^` (left to right, all of one rank), `~` and `!` over them, with parentheses. An operator
//! reads each side as a C `long` cut to 32 bits; parentheses alone keep their text.
//!
//! A syntax error ends the file at its line, keeping every assignment made before it, PHP's
//! message on stderr. A value already complete when the error comes is assigned first, as PHP
//! assigns it.

use std::collections::HashMap;

use super::table::{IniConstant, ini_constant};
use crate::Refusal;

/// An array key, as PHP's arrays keep one: a decimal integer string is an integer.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    /// An integer key.
    Int(i64),
    /// A string key.
    Str(Vec<u8>),
}

impl Key {
    /// The key PHP's arrays make of `text`.
    fn of(text: &[u8]) -> Key {
        match integer_key(text) {
            Some(n) => Key::Int(n),
            None => Key::Str(text.to_vec()),
        }
    }
}

/// `text` as an integer key, where PHP's arrays read it as one: `0` or a nonzero digit first, an
/// optional `-` before it (but never `-0`), and in range.
fn integer_key(text: &[u8]) -> Option<i64> {
    let digits = text.strip_prefix(b"-").unwrap_or(text);
    if digits.is_empty()
        || !digits.iter().all(u8::is_ascii_digit)
        || (digits[0] == b'0' && (digits.len() > 1 || text.len() > digits.len()))
    {
        return None;
    }
    std::str::from_utf8(text).ok()?.parse().ok()
}

/// What the files and flags gave a name: a value, or an array of them in the order first set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cfg {
    /// One value.
    Value(Vec<u8>),
    /// An array, from `name[] =` and `name[key] =` lines.
    Array(Vec<(Key, Vec<u8>)>),
}

/// The configuration the files and flags build, by name: what `get_cfg_var` reads. Two
/// configurations are equal where they hold the same values, wherever each was given.
#[derive(Debug, Clone, Default)]
pub struct Config {
    names: HashMap<Vec<u8>, Cfg>,
    /// Where each name was last given: the file, or `-d`, and its line there (0 for `-d`).
    origins: HashMap<Vec<u8>, (Vec<u8>, u32)>,
    /// What is being read now, and whether its lines count.
    from: (Vec<u8>, bool),
}

impl PartialEq for Config {
    fn eq(&self, other: &Config) -> bool {
        self.names == other.names
    }
}

impl Eq for Config {}

impl Config {
    /// What the configuration holds for `name`.
    pub fn get(&self, name: &[u8]) -> Option<&Cfg> {
        self.names.get(name)
    }

    /// Where `name` was last given by a file or a `-d`: the file's path, or `-d`, and the line
    /// there (0 for `-d`).
    pub fn origin(&self, name: &[u8]) -> Option<(&[u8], u32)> {
        self.origins.get(name).map(|(f, l)| (f.as_slice(), *l))
    }

    /// Says that what is read from now on comes from `from`, a file whose lines count, or a
    /// `-d`, whose do not.
    pub(crate) fn reading(&mut self, from: &[u8], lines: bool) {
        self.from = (from.to_vec(), lines);
    }

    /// Records that `name` was given on `line` of what is being read.
    fn given(&mut self, name: &[u8], line: u32) {
        let line = if self.from.1 { line } else { 0 };
        self.origins
            .insert(name.to_vec(), (self.from.0.clone(), line));
    }

    /// Every name the configuration holds, in no order.
    pub fn names(&self) -> impl Iterator<Item = &[u8]> {
        self.names.keys().map(Vec::as_slice)
    }

    /// Sets `name` to `value`, replacing whatever it held.
    pub(crate) fn set(&mut self, name: &[u8], value: Vec<u8>) {
        self.names.insert(name.to_vec(), Cfg::Value(value));
    }

    /// Sets an element of the array `name`, making it an array if it is not one: `None` appends
    /// after its largest integer key, as PHP's arrays do.
    fn set_element(&mut self, name: &[u8], key: Option<Key>, value: Vec<u8>) -> Result<(), String> {
        let entry = self
            .names
            .entry(name.to_vec())
            .or_insert_with(|| Cfg::Array(Vec::new()));
        if let Cfg::Value(_) = entry {
            *entry = Cfg::Array(Vec::new());
        }
        let Cfg::Array(items) = entry else {
            unreachable!("made an array above")
        };
        let key = match key {
            Some(k) => k,
            None => {
                let largest = items
                    .iter()
                    .filter_map(|(k, _)| match k {
                        Key::Int(n) => Some(*n),
                        Key::Str(_) => None,
                    })
                    .max();
                match largest {
                    None => Key::Int(0),
                    Some(n) => match n.checked_add(1) {
                        Some(next) => Key::Int(next),
                        None => {
                            return Err(format!(
                                "a php.ini array appended to after the key {n}, which PHP cannot \
                                 read (it stops)"
                            ));
                        }
                    },
                }
            }
        };
        match items.iter_mut().find(|(k, _)| *k == key) {
            Some(item) => item.1 = value,
            None => items.push((key, value)),
        }
        Ok(())
    }
}

/// A syntax error PHP reports in a file: its message after `syntax error, ` and the line it
/// reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError {
    /// What PHP says after `syntax error, `: `unexpected '='`, and what it expected where it
    /// says so.
    pub message: String,
    /// The line PHP reports, which may be a line past the error's own.
    pub line: u32,
}

/// How reading a file ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ended {
    /// At its end.
    Whole,
    /// Early and silently: a `'` no later `'` closes, after a complete value, is where PHP reads
    /// the end of the file.
    Early,
    /// At a syntax error.
    Error(SyntaxError),
}

/// Reads `src` into `config`, as PHP reads a php.ini, its `${NAME}` reading `config` so far and
/// then `env`. Gives how it ended; refuses what whp cannot read as PHP does.
pub(crate) fn read(
    src: &[u8],
    env: &dyn Fn(&[u8]) -> Option<Vec<u8>>,
    config: &mut Config,
) -> Result<Ended, Refusal> {
    let mut r = Reader {
        s: src,
        p: 0,
        line: 1,
        env,
        config,
        apart: false,
        given_on: 1,
    };
    if r.s.starts_with(b"\xEF\xBB\xBF") {
        r.p = 3;
    }
    match r.statements() {
        Ok(()) => Ok(Ended::Whole),
        Err(Stop::Early) => Ok(Ended::Early),
        Err(Stop::Syntax(message, line)) => Ok(Ended::Error(SyntaxError { message, line })),
        Err(Stop::Refused(what)) => Err(Refusal::at(what, r.line)),
    }
}

/// Why reading stopped before the end.
enum Stop {
    /// Where PHP reads the end of the file early, with no error.
    Early,
    /// PHP's syntax error, at the line it reports.
    Syntax(String, u32),
    /// What whp will not read.
    Refused(String),
}

/// A value as an expression gives it: text, or a number once an operator has read it.
enum Val {
    Text(Vec<u8>),
    Num(i32),
}

impl Val {
    fn text(self) -> Vec<u8> {
        match self {
            Val::Text(t) => t,
            Val::Num(n) => n.to_string().into_bytes(),
        }
    }

    fn num(&self) -> i32 {
        match self {
            Val::Text(t) => long_cut(t),
            Val::Num(n) => *n,
        }
    }
}

/// `text` as C reads a `long` from it (spaces first, a sign, digits, saturating), cut to 32
/// bits, as PHP's ini expressions read each side of an operator.
fn long_cut(text: &[u8]) -> i32 {
    let mut i = 0;
    while i < text.len() && matches!(text[i], b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r') {
        i += 1;
    }
    let negative = match text.get(i) {
        Some(b'-') => {
            i += 1;
            true
        }
        Some(b'+') => {
            i += 1;
            false
        }
        _ => false,
    };
    let mut n: i64 = 0;
    let mut saturated = false;
    while let Some(d) = text.get(i).filter(|d| d.is_ascii_digit()) {
        let digit = i64::from(d - b'0');
        let next = n.checked_mul(10).and_then(|m| {
            if negative {
                m.checked_sub(digit)
            } else {
                m.checked_add(digit)
            }
        });
        match next {
            Some(m) if !saturated => n = m,
            _ => {
                saturated = true;
                n = if negative { i64::MIN } else { i64::MAX };
            }
        }
        i += 1;
    }
    n as i32
}

/// What a boolean word gives.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    True,
    False,
    Null,
}

impl Word {
    fn of(run: &[u8]) -> Option<Word> {
        let lower = run.to_ascii_lowercase();
        match lower.as_slice() {
            b"on" | b"yes" | b"true" => Some(Word::True),
            b"off" | b"no" | b"false" | b"none" => Some(Word::False),
            b"null" => Some(Word::Null),
            _ => None,
        }
    }

    fn token(self) -> &'static str {
        match self {
            Word::True => "BOOL_TRUE",
            Word::False => "BOOL_FALSE",
            Word::Null => "NULL_NULL",
        }
    }

    fn text(self) -> &'static [u8] {
        match self {
            Word::True => b"1",
            _ => b"",
        }
    }
}

/// The next token of a value, by its kind, before it is taken.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tok {
    /// The end of the value: a newline, a comment, the end of the input, or `=`.
    Eol,
    /// A `'` no later `'` closes: PHP reads the end of the file there.
    Eof,
    Word(Word),
    Constant,
    Number,
    Str,
    Space,
    Quoted,
    Raw,
    Dollar,
    Op(u8),
    Unary(u8),
    Open,
    Close,
}

impl Tok {
    /// The token's name in PHP's messages.
    fn name(self) -> String {
        match self {
            Tok::Eol => "END_OF_LINE".into(),
            Tok::Eof => "end of file".into(),
            Tok::Word(w) => w.token().into(),
            Tok::Constant => "TC_CONSTANT".into(),
            Tok::Number => "TC_NUMBER".into(),
            Tok::Str => "TC_STRING".into(),
            Tok::Space => "TC_WHITESPACE".into(),
            Tok::Quoted => "'\"'".into(),
            Tok::Raw => "TC_RAW".into(),
            Tok::Dollar => "TC_DOLLAR_CURLY".into(),
            Tok::Op(c) | Tok::Unary(c) => format!("'{}'", c as char),
            Tok::Open => "'('".into(),
            Tok::Close => "')'".into(),
        }
    }

    fn piece(self) -> bool {
        matches!(
            self,
            Tok::Constant
                | Tok::Number
                | Tok::Str
                | Tok::Space
                | Tok::Quoted
                | Tok::Raw
                | Tok::Dollar
        )
    }
}

/// Whether `c` ends a run of bare text in a value.
fn ends_run(s: &[u8], i: usize) -> bool {
    match s[i] {
        b' ' | b'\t' | b'\n' | b'\r' | b'"' | b'\'' | b'|' | b'&' | b'^' | b'~' | b'!' | b'('
        | b')' | b'=' | b';' => true,
        b'$' => s.get(i + 1) == Some(&b'{'),
        _ => false,
    }
}

/// Whether `run` is a constant's name: a letter or `_`, then letters, digits and `_`.
fn constant_name(run: &[u8]) -> bool {
    run.first()
        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
        && run.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

/// Whether `run` is what PHP reads as a number: digits with a `.` and more digits after them,
/// an optional `-` before digits, or a `.` and digits.
fn number(run: &[u8]) -> bool {
    let body = run.strip_prefix(b"-").unwrap_or(run);
    let (int, frac) = match body.iter().position(|c| *c == b'.') {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    let digits = |p: &[u8]| p.iter().all(u8::is_ascii_digit);
    if !digits(int) || frac.is_some_and(|f| !digits(f)) {
        return false;
    }
    if int.is_empty() {
        run.len() == body.len() && frac.is_some_and(|f| !f.is_empty())
    } else {
        true
    }
}

/// Whether `c` cannot start a statement: PHP reports it unexpected.
fn line_special(c: u8) -> bool {
    matches!(
        c,
        b'=' | b'|' | b'&' | b'^' | b'~' | b'!' | b'(' | b')' | b'{' | b'}' | b']' | b'"' | b'$'
    )
}

struct Reader<'a> {
    s: &'a [u8],
    p: usize,
    line: u32,
    env: &'a dyn Fn(&[u8]) -> Option<Vec<u8>>,
    config: &'a mut Config,
    /// Inside a `[PATH=…]` or `[HOST=…]` section: nothing more of this file is assigned.
    apart: bool,
    /// The line the value being read began on.
    given_on: u32,
}

impl Reader<'_> {
    fn at(&self, i: usize) -> Option<u8> {
        self.s.get(self.p + i).copied()
    }

    fn syntax<T>(&self, message: impl Into<String>, line: u32) -> Result<T, Stop> {
        Err(Stop::Syntax(message.into(), line))
    }

    fn skip_blanks(&mut self) {
        while matches!(self.at(0), Some(b' ' | b'\t')) {
            self.p += 1;
        }
    }

    /// Takes one newline (`\n`, `\r\n` or `\r`) and counts it.
    fn newline(&mut self) {
        if self.at(0) == Some(b'\r') && self.at(1) == Some(b'\n') {
            self.p += 2;
        } else {
            self.p += 1;
        }
        self.line += 1;
    }

    fn skip_to_eol(&mut self) {
        while !matches!(self.at(0), None | Some(b'\n' | b'\r')) {
            self.p += 1;
        }
    }

    fn statements(&mut self) -> Result<(), Stop> {
        loop {
            self.skip_blanks();
            let Some(c) = self.at(0) else {
                return Ok(());
            };
            match c {
                b'\n' | b'\r' => self.newline(),
                b';' | b'#' => self.skip_to_eol(),
                b'[' => self.section()?,
                c if line_special(c) => {
                    return self.syntax(format!("unexpected '{}'", c as char), self.line);
                }
                _ => self.statement()?,
            }
        }
    }

    /// `[name]`: a plain section changes nothing; one whose name begins `PATH` or `HOST` and goes
    /// on holds every later line of the file apart.
    fn section(&mut self) -> Result<(), Stop> {
        self.p += 1;
        let start = self.p;
        loop {
            match self.at(0) {
                Some(b']') => break,
                None | Some(b'\n' | b'\r' | b';') => {
                    return self.syntax("unexpected end of file, expecting ']'", self.line);
                }
                _ => self.p += 1,
            }
        }
        let name = &self.s[start..self.p];
        if name.len() > 4
            && (name[..4].eq_ignore_ascii_case(b"PATH") || name[..4].eq_ignore_ascii_case(b"HOST"))
        {
            self.apart = true;
        }
        self.p += 1;
        self.line += 1;
        self.skip_blanks();
        if matches!(self.at(0), Some(b'\n' | b'\r')) {
            let line = self.line;
            self.newline();
            self.line = line;
        }
        Ok(())
    }

    fn statement(&mut self) -> Result<(), Stop> {
        let start = self.p;
        while let Some(c) = self.at(0) {
            if matches!(c, b'[' | b';' | b'\n' | b'\r') || line_special(c) {
                break;
            }
            self.p += 1;
        }
        let mut end = self.p;
        while end > start && matches!(self.s[end - 1], b' ' | b'\t') {
            end -= 1;
        }
        let name = self.s[start..end].to_vec();
        if let Some(w) = Word::of(&name) {
            return self.syntax(format!("unexpected {}", w.token()), self.line);
        }
        match self.at(0) {
            Some(b'=') => {
                self.p += 1;
                self.value(&name, None)
            }
            Some(b'[') => self.offset(&name),
            None | Some(b'\n' | b'\r' | b';') => Ok(()),
            Some(c) => self.syntax(format!("unexpected '{}'", c as char), self.line),
        }
    }

    /// `name[key] = value`, the key read as PHP reads it: `${…}`, quotes, and a constant written
    /// alone.
    fn offset(&mut self, name: &[u8]) -> Result<(), Stop> {
        self.p += 1;
        self.skip_blanks();
        let mut key = Vec::new();
        let mut plain = true;
        loop {
            match self.at(0) {
                Some(b']') => break,
                None | Some(b'\n' | b'\r' | b';') => {
                    return self.syntax("unexpected end of file, expecting ']'", self.line);
                }
                Some(b'$') if self.at(1) == Some(b'{') => {
                    plain = false;
                    let v = self.dollar()?;
                    key.extend(v);
                    self.skip_blanks();
                }
                Some(b'$') => {
                    return self.syntax("unexpected end of file, expecting ']'", self.line);
                }
                Some(b'"') => {
                    plain = false;
                    let v = self.quoted()?;
                    key.extend(v);
                }
                Some(b'\'') => {
                    plain = false;
                    match self.raw() {
                        Some(v) => key.extend(v),
                        None => return self.syntax("unexpected end of file", self.line),
                    }
                }
                Some(c) => {
                    key.push(c);
                    self.p += 1;
                }
            }
        }
        self.p += 1;
        if plain && let Some(v) = self.alone_constant(&key)? {
            key = v;
        }
        let key = if key.is_empty() {
            None
        } else {
            Some(Key::of(&key))
        };
        self.skip_blanks();
        match self.at(0) {
            Some(b'=') => {
                self.p += 1;
            }
            None => return self.syntax("unexpected end of file, expecting '='", self.line),
            Some(b'\n' | b'\r') => {
                self.newline();
                return self.syntax("unexpected END_OF_LINE, expecting '='", self.line);
            }
            Some(b';') => {
                self.skip_to_eol();
                if self.at(0).is_some() {
                    self.newline();
                }
                return self.syntax("unexpected END_OF_LINE, expecting '='", self.line);
            }
            Some(b'[') => return self.syntax("unexpected TC_SECTION, expecting '='", self.line),
            Some(c) if line_special(c) => {
                return self.syntax(
                    format!("unexpected '{}', expecting '='", c as char),
                    self.line,
                );
            }
            Some(_) => return self.syntax("unexpected TC_LABEL, expecting '='", self.line),
        }
        self.value(name, Some(key))
    }

    /// The value of `text` where it is a constant's name alone (`TRUE`, `FALSE` and `NULL` in
    /// any case among them); `None` where it is not one.
    fn alone_constant(&self, text: &[u8]) -> Result<Option<Vec<u8>>, Stop> {
        if !constant_name(text) {
            return Ok(None);
        }
        let lower = text.to_ascii_lowercase();
        match lower.as_slice() {
            b"true" => return Ok(Some(b"1".to_vec())),
            b"false" | b"null" => return Ok(Some(Vec::new())),
            _ => {}
        }
        self.constant(text).map(Some)
    }

    /// The constant `name`, as PHP has it when it reads its files; text where PHP has none by
    /// that name then.
    fn constant(&self, name: &[u8]) -> Result<Vec<u8>, Stop> {
        match ini_constant(name) {
            IniConstant::Has(v) => Ok(v.to_vec()),
            IniConstant::Lacks => Err(Stop::Refused(format!(
                "the constant {} in a php.ini, which whp does not have",
                String::from_utf8_lossy(name)
            ))),
            IniConstant::None => Ok(name.to_vec()),
        }
    }

    /// `= value` to its end, then the assignment: the value is assigned where PHP assigns it,
    /// before an error that comes once it is complete.
    fn value(&mut self, name: &[u8], key: Option<Option<Key>>) -> Result<(), Stop> {
        self.given_on = self.line;
        self.skip_blanks();
        let (tok, line) = self.peek();
        let text = match tok {
            Tok::Eol => {
                self.take_eol();
                return self.assign(name, key, Vec::new());
            }
            Tok::Word(w) => {
                self.take_run();
                self.skip_blanks();
                w.text().to_vec()
            }
            Tok::Op(_) | Tok::Close | Tok::Eof => {
                return self.syntax(format!("unexpected {}", tok.name()), line);
            }
            _ => self.expr(0)?.text(),
        };
        let (next, line) = self.peek();
        match next {
            Tok::Eol => {
                self.take_eol();
                self.assign(name, key, text)
            }
            Tok::Eof => {
                self.assign(name, key, text)?;
                Err(Stop::Early)
            }
            _ => {
                self.assign(name, key, text)?;
                self.syntax(format!("unexpected {}", next.name()), line)
            }
        }
    }

    fn assign(&mut self, name: &[u8], key: Option<Option<Key>>, text: Vec<u8>) -> Result<(), Stop> {
        if self.apart {
            return Ok(());
        }
        self.config.given(name, self.given_on);
        match key {
            None => {
                self.config.set(name, text);
                Ok(())
            }
            Some(k) => self
                .config
                .set_element(name, k, text)
                .map_err(Stop::Refused),
        }
    }

    /// The next token of a value and the line PHP reports it on, without taking it.
    fn peek(&self) -> (Tok, u32) {
        peek_at(self.s, self.p, self.line)
    }

    /// Takes the end of a value: a newline, a comment and its newline, or nothing at `=` and at
    /// the end of the input.
    fn take_eol(&mut self) {
        self.skip_blanks();
        if self.at(0) == Some(b';') {
            self.skip_to_eol();
        }
        if matches!(self.at(0), Some(b'\n' | b'\r')) {
            self.newline();
        }
    }

    fn take_run(&mut self) -> &[u8] {
        let start = self.p;
        while self.p < self.s.len() && !ends_run(self.s, self.p) {
            self.p += 1;
        }
        &self.s[start..self.p]
    }

    /// An expression, to its end: at `)` inside parentheses, before anything that cannot go on
    /// with it outside them.
    fn expr(&mut self, depth: u32) -> Result<Val, Stop> {
        let mut v = self.term()?;
        loop {
            let (tok, line) = self.peek();
            match tok {
                Tok::Op(c) => {
                    self.p += 1;
                    self.skip_blanks();
                    let r = self.term()?;
                    let (a, b) = (v.num(), r.num());
                    v = Val::Num(match c {
                        b'|' => a | b,
                        b'&' => a & b,
                        _ => a ^ b,
                    });
                }
                Tok::Close if depth > 0 => {
                    self.p += 1;
                    self.skip_blanks();
                    return Ok(v);
                }
                _ if depth > 0 => {
                    return self.syntax(
                        format!(
                            "unexpected {}, expecting '^' or '|' or '&' or ')'",
                            tok.name()
                        ),
                        line,
                    );
                }
                _ => return Ok(v),
            }
        }
    }

    /// An operand: `~` or `!` before one, an expression in parentheses, or pieces of text.
    fn term(&mut self) -> Result<Val, Stop> {
        let (tok, line) = self.peek();
        match tok {
            Tok::Unary(c) => {
                self.p += 1;
                self.skip_blanks();
                let n = self.term()?.num();
                Ok(Val::Num(if c == b'~' { !n } else { i32::from(n == 0) }))
            }
            Tok::Open => {
                self.p += 1;
                self.skip_blanks();
                self.expr(1)
            }
            t if t.piece() => {
                let mut text = Vec::new();
                while self.peek().0.piece() {
                    let piece = self.piece()?;
                    text.extend(piece);
                }
                Ok(Val::Text(text))
            }
            _ => self.syntax(format!("unexpected {}", tok.name()), line),
        }
    }

    /// Takes one piece of text and gives what it reads as.
    fn piece(&mut self) -> Result<Vec<u8>, Stop> {
        let (tok, _) = self.peek();
        match tok {
            Tok::Space => {
                let start = self.p;
                self.skip_blanks();
                Ok(self.s[start..self.p].to_vec())
            }
            Tok::Quoted => {
                let v = self.quoted()?;
                self.skip_blanks();
                Ok(v)
            }
            Tok::Raw => Ok(self.raw().unwrap_or_default()),
            Tok::Dollar => self.dollar(),
            Tok::Constant => {
                let run = self.take_run().to_vec();
                self.constant(&run)
            }
            _ => Ok(self.take_run().to_vec()),
        }
    }

    /// `"…"` from its opening quote: `\"`, `\\` and `\$` unescaped (`\"` last on its line is a
    /// backslash and the closing quote), `${…}` read, newlines counted.
    fn quoted(&mut self) -> Result<Vec<u8>, Stop> {
        self.skip_blanks();
        self.p += 1;
        let mut out = Vec::new();
        loop {
            match self.at(0) {
                None => {
                    return self.syntax(
                        "unexpected end of file, expecting TC_DOLLAR_CURLY or TC_QUOTED_STRING \
                         or '\"'",
                        self.line,
                    );
                }
                Some(b'"') => {
                    self.p += 1;
                    return Ok(out);
                }
                Some(b'\\') => match self.at(1) {
                    Some(b'"') => {
                        if matches!(self.at(2), None | Some(b'\n' | b'\r')) {
                            out.push(b'\\');
                            self.p += 2;
                            return Ok(out);
                        }
                        out.push(b'"');
                        self.p += 2;
                    }
                    Some(c @ (b'\\' | b'$')) => {
                        out.push(c);
                        self.p += 2;
                    }
                    _ => {
                        out.push(b'\\');
                        self.p += 1;
                    }
                },
                Some(b'$') if self.at(1) == Some(b'{') => {
                    let v = self.dollar()?;
                    out.extend(v);
                }
                Some(b'\n' | b'\r') => {
                    let start = self.p;
                    self.newline();
                    out.extend_from_slice(&self.s[start..self.p]);
                }
                Some(c) => {
                    out.push(c);
                    self.p += 1;
                }
            }
        }
    }

    /// `'…'` from its opening quote, nothing unescaped and newlines not counted; `None` where no
    /// quote closes it.
    fn raw(&mut self) -> Option<Vec<u8>> {
        let close = self.s[self.p + 1..].iter().position(|c| *c == b'\'')?;
        let v = self.s[self.p + 1..self.p + 1 + close].to_vec();
        self.p += close + 2;
        Some(v)
    }

    /// `${NAME}` or `${NAME:-fallback}` from its `$`: the setting read so far, else the
    /// environment, else the fallback.
    fn dollar(&mut self) -> Result<Vec<u8>, Stop> {
        self.p += 2;
        let start = self.p;
        loop {
            match self.at(0) {
                None | Some(b'\n' | b'\r' | b'$' | b'{' | b'"') => {
                    let expecting = if self.p == start {
                        "TC_VARNAME"
                    } else {
                        "TC_FALLBACK or '}'"
                    };
                    return self.syntax(
                        format!("unexpected end of file, expecting {expecting}"),
                        self.line,
                    );
                }
                Some(b'}') => {
                    if self.p == start {
                        return self.syntax("unexpected '}', expecting TC_VARNAME", self.line);
                    }
                    let name = trim(&self.s[start..self.p]).to_vec();
                    self.p += 1;
                    return self.lookup(&name, None);
                }
                Some(b':') if self.at(1) == Some(b'-') => {
                    if self.p - start < 2 {
                        return self
                            .syntax("unexpected TC_FALLBACK, expecting TC_VARNAME", self.line);
                    }
                    let name = trim(&self.s[start..self.p]).to_vec();
                    self.p += 2;
                    let fallback = self.fallback()?;
                    return self.lookup(&name, Some(fallback));
                }
                Some(_) => self.p += 1,
            }
        }
    }

    /// A fallback after `:-`, to its `}`: text, `"…"` and `${…}`, and a constant written alone.
    fn fallback(&mut self) -> Result<Vec<u8>, Stop> {
        let mut out = Vec::new();
        let mut plain = true;
        loop {
            match self.at(0) {
                Some(b'}') => {
                    self.p += 1;
                    break;
                }
                None | Some(b'\n' | b'\r' | b'\'') => {
                    return self.syntax("unexpected end of file, expecting '}'", self.line);
                }
                Some(b'"') => {
                    plain = false;
                    let v = self.quoted()?;
                    out.extend(v);
                }
                Some(b'$') if self.at(1) == Some(b'{') => {
                    plain = false;
                    let v = self.dollar()?;
                    out.extend(v);
                }
                Some(c) => {
                    out.push(c);
                    self.p += 1;
                }
            }
        }
        if plain && let Some(v) = self.alone_constant(&out)? {
            return Ok(v);
        }
        Ok(out)
    }

    fn lookup(&self, name: &[u8], fallback: Option<Vec<u8>>) -> Result<Vec<u8>, Stop> {
        match self.config.get(name) {
            Some(Cfg::Value(v)) => Ok(v.clone()),
            Some(Cfg::Array(_)) => Err(Stop::Refused(format!(
                "${{{}}} naming an array in a php.ini, which PHP cannot read (it runs out of \
                 memory)",
                String::from_utf8_lossy(name)
            ))),
            None => Ok((self.env)(name).or(fallback).unwrap_or_default()),
        }
    }
}

/// The token of a value at `p` of `s`, read on `line`, and the line PHP reports it on: blanks
/// before the end of the value or before `"` belong to what follows them.
fn peek_at(s: &[u8], p: usize, line: u32) -> (Tok, u32) {
    let Some(c) = s.get(p).copied() else {
        return (Tok::Eol, line);
    };
    let tok = match c {
        b'\n' | b'\r' => return (Tok::Eol, line + 1),
        b';' => {
            let mut i = p;
            while i < s.len() && !matches!(s[i], b'\n' | b'\r') {
                i += 1;
            }
            return (Tok::Eol, line + u32::from(i < s.len()));
        }
        b'=' => Tok::Eol,
        b' ' | b'\t' => {
            let mut i = p;
            while i < s.len() && matches!(s[i], b' ' | b'\t') {
                i += 1;
            }
            match s.get(i) {
                None | Some(b'\n' | b'\r' | b';' | b'"') => return peek_at(s, i, line),
                _ => Tok::Space,
            }
        }
        b'"' => Tok::Quoted,
        b'\'' => {
            if s[p + 1..].contains(&b'\'') {
                Tok::Raw
            } else {
                Tok::Eof
            }
        }
        b'$' if s.get(p + 1) == Some(&b'{') => Tok::Dollar,
        b'|' | b'&' | b'^' => Tok::Op(c),
        b'~' | b'!' => Tok::Unary(c),
        b'(' => Tok::Open,
        b')' => Tok::Close,
        _ => {
            let mut i = p;
            while i < s.len() && !ends_run(s, i) {
                i += 1;
            }
            let run = &s[p..i];
            if constant_name(run) {
                match Word::of(run) {
                    Some(w) => Tok::Word(w),
                    None => Tok::Constant,
                }
            } else if number(run) {
                Tok::Number
            } else {
                Tok::Str
            }
        }
    };
    (tok, line)
}

fn trim(s: &[u8]) -> &[u8] {
    let mut a = 0;
    let mut b = s.len();
    while a < b && matches!(s[a], b' ' | b'\t') {
        a += 1;
    }
    while b > a && matches!(s[b - 1], b' ' | b'\t') {
        b -= 1;
    }
    &s[a..b]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(src: &str) -> (Config, Option<SyntaxError>) {
        let mut c = Config::default();
        let env = |n: &[u8]| (n == b"HOME").then(|| b"/home/x".to_vec());
        let e = match read(src.as_bytes(), &env, &mut c).unwrap() {
            Ended::Error(e) => Some(e),
            _ => None,
        };
        (c, e)
    }

    fn value(c: &Config, name: &str) -> Option<String> {
        match c.get(name.as_bytes()) {
            Some(Cfg::Value(v)) => Some(String::from_utf8_lossy(v).into_owned()),
            _ => None,
        }
    }

    #[test]
    fn reads_pieces_and_operators() {
        let (c, e) = cfg("a = 1 | 2\nb = x \"y\" 'z' w\nc = ( 1 )\nd = ${HOME:-q}\n");
        assert!(e.is_none());
        assert_eq!(value(&c, "a").as_deref(), Some("3"));
        assert_eq!(value(&c, "b").as_deref(), Some("xyz w"));
        assert_eq!(value(&c, "c").as_deref(), Some("1 "));
        assert_eq!(value(&c, "d").as_deref(), Some("/home/x"));
    }

    #[test]
    fn assigns_before_a_late_error() {
        let (c, e) = cfg("a = x yes\nb = 1\n");
        assert_eq!(value(&c, "a").as_deref(), Some("x "));
        assert_eq!(value(&c, "b"), None);
        assert_eq!(e.unwrap().message, "unexpected BOOL_TRUE");
    }

    #[test]
    fn keys() {
        assert_eq!(Key::of(b"5"), Key::Int(5));
        assert_eq!(Key::of(b"-3"), Key::Int(-3));
        assert_eq!(Key::of(b"007"), Key::Str(b"007".to_vec()));
        assert_eq!(Key::of(b"-0"), Key::Str(b"-0".to_vec()));
        assert_eq!(long_cut(b"2147483648"), i32::MIN);
        assert_eq!(long_cut(b"99999999999999999999"), -1);
    }
}
