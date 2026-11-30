// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A text as `json_decode` and `json_validate` read it.
//!
//! The text is read a token at a time, each token when the reading needs it, so the first error
//! met in the text's order is the one given. PHP's reader keeps a stack of its own states, at most
//! [`STATES`]; one more ends the reading as a syntax error, so the stack is counted here as PHP's
//! grows: two for each array or object opened, one for each element, comma, key and colon, and one
//! for the token being taken.

use std::collections::HashMap;

use super::{
    BIGINT_AS_STRING, Error, INVALID_UTF8_IGNORE, INVALID_UTF8_SUBSTITUTE, Key, Tree, char_at,
};

/// The states PHP's reader holds at once: the one it starts in among them.
const STATES: usize = 9_999;

/// `json_decode($text, $associative, $depth, $flags)`: the tree, objects as maps where
/// `as_arrays` and as objects otherwise, or the error it met. `depth` is taken as checked
/// ([`super::decode_args`]).
pub(crate) fn decode(text: &[u8], as_arrays: bool, depth: i64, flags: i64) -> Result<Tree, Error> {
    Reader::new(text, flags, depth, Some(as_arrays)).read()
}

/// `json_validate($text, $depth, $flags)`: whether the text is JSON, or the error it met. Its
/// arguments are taken as checked ([`super::validate_args`]).
pub(crate) fn validate(text: &[u8], depth: i64, flags: i64) -> Result<(), Error> {
    Reader::new(text, flags, depth, None).read().map(drop)
}

/// One token.
enum Token {
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Colon,
    Comma,
    Value(Tree),
    /// A string, which may be a key.
    Str(Vec<u8>),
    End,
}

/// Where an open array or object is in its reading.
#[derive(Clone, Copy, PartialEq)]
enum At {
    /// Just opened.
    Open,
    /// After an element or a member.
    Value,
    /// After a comma.
    Comma,
    /// After an object's key.
    Key,
    /// After an object's colon.
    Colon,
}

/// An open array or object and what it holds so far.
enum Open {
    Array(Vec<Tree>),
    Object {
        entries: Vec<(Key, Tree)>,
        index: HashMap<Key, usize>,
        key: Vec<u8>,
        /// The members read so far.
        members: usize,
    },
}

struct Reader<'a> {
    s: &'a [u8],
    at: usize,
    flags: i64,
    depth: i64,
    /// None for `json_validate`, which builds nothing; else whether objects are maps.
    build: Option<bool>,
    states: usize,
}

impl<'a> Reader<'a> {
    fn new(s: &'a [u8], flags: i64, depth: i64, build: Option<bool>) -> Self {
        Reader {
            s,
            at: 0,
            flags,
            depth,
            build,
            states: 1,
        }
    }

    /// One more state on the stack, past the most an error.
    fn push(&mut self) -> Result<(), Error> {
        self.states += 1;
        if self.states > STATES {
            return Err(Error::Syntax);
        }
        Ok(())
    }

    fn read(mut self) -> Result<Tree, Error> {
        let mut open: Vec<(Open, At)> = Vec::new();
        loop {
            let token = self.token()?;
            let expects_value = match open.last() {
                None => true,
                Some((Open::Array(_), at)) => matches!(at, At::Open | At::Comma),
                Some((Open::Object { .. }, at)) => *at == At::Colon,
            };
            // The value just read, to be put where the reading is.
            let value = match token {
                Token::LBracket | Token::LBrace if expects_value => {
                    self.push()?;
                    if open.len() as i64 + 1 >= self.depth {
                        return Err(Error::Depth);
                    }
                    self.push()?;
                    open.push(if matches!(token, Token::LBracket) {
                        (Open::Array(Vec::new()), At::Open)
                    } else {
                        (
                            Open::Object {
                                entries: Vec::new(),
                                index: HashMap::new(),
                                key: Vec::new(),
                                members: 0,
                            },
                            At::Open,
                        )
                    });
                    continue;
                }
                Token::Value(t) if expects_value => {
                    self.push()?;
                    t
                }
                Token::Str(s) if expects_value => {
                    self.push()?;
                    Tree::Bytes(s)
                }
                token => {
                    let Some((o, at)) = open.last_mut() else {
                        return Err(Error::Syntax);
                    };
                    let array = matches!(o, Open::Array(_));
                    match (token, *at) {
                        (Token::RBracket, At::Open | At::Value) if array => {
                            self.push()?;
                            let (o, at) = open.pop().expect("an open array");
                            self.close(o, at)
                        }
                        (Token::RBrace, At::Open | At::Value) if !array => {
                            self.push()?;
                            let (o, at) = open.pop().expect("an open object");
                            self.close(o, at)
                        }
                        (Token::RBrace | Token::RBracket, At::Open | At::Value) => {
                            self.push()?;
                            return Err(Error::StateMismatch);
                        }
                        (Token::Comma, At::Value) => {
                            self.push()?;
                            *at = At::Comma;
                            continue;
                        }
                        (Token::Str(k), At::Open | At::Comma) if !array => {
                            self.push()?;
                            *at = At::Key;
                            if let Open::Object { key, .. } = o {
                                *key = k;
                            }
                            continue;
                        }
                        (Token::Colon, At::Key) => {
                            self.push()?;
                            *at = At::Colon;
                            continue;
                        }
                        _ => return Err(Error::Syntax),
                    }
                }
            };
            // The value taken into where it stands, which loses the states the value completes:
            // an element after a comma joins those before it, and `key : value` is a member, which
            // after a comma joins those before it.
            match open.last_mut() {
                None => {
                    return match self.token()? {
                        Token::End => Ok(value),
                        _ => Err(Error::Syntax),
                    };
                }
                Some((Open::Array(items), at)) => {
                    if *at == At::Comma {
                        self.states -= 2;
                    }
                    *at = At::Value;
                    if self.build.is_some() {
                        items.push(value);
                    }
                }
                Some((
                    Open::Object {
                        entries,
                        index,
                        key,
                        members,
                    },
                    at,
                )) => {
                    self.states -= if *members == 0 { 2 } else { 4 };
                    *members += 1;
                    *at = At::Value;
                    let key = std::mem::take(key);
                    self.member(entries, index, key, value)?;
                }
            }
        }
    }

    /// One member put into an object: as an array, a key set again keeps its place and takes the
    /// later value; as an object, each member is kept as written, for its properties to be set in
    /// that order, and a key starting with a NUL byte is an error.
    fn member(
        &mut self,
        entries: &mut Vec<(Key, Tree)>,
        index: &mut HashMap<Key, usize>,
        key: Vec<u8>,
        value: Tree,
    ) -> Result<(), Error> {
        let Some(as_arrays) = self.build else {
            return Ok(());
        };
        let key = if as_arrays {
            Key::of(key)
        } else {
            if key.first() == Some(&0) {
                return Err(Error::InvalidPropertyName);
            }
            entries.push((Key::Bytes(key), value));
            return Ok(());
        };
        match index.get(&key) {
            Some(&i) => entries[i].1 = value,
            None => {
                index.insert(key.clone(), entries.len());
                entries.push((key, value));
            }
        }
        Ok(())
    }

    /// A closed array or object as a tree. The stack loses what it held, two states for the
    /// opening and one for what it holds, if anything.
    fn close(&mut self, o: Open, at: At) -> Tree {
        self.states -= if at == At::Open { 2 } else { 3 };
        match o {
            Open::Array(items) => Tree::List(items),
            Open::Object { entries, .. } => match self.build {
                Some(false) => Tree::Object(
                    entries
                        .into_iter()
                        .map(|(k, v)| match k {
                            Key::Bytes(b) => (b, v),
                            Key::Int(i) => (i.to_string().into_bytes(), v),
                        })
                        .collect(),
                ),
                _ => Tree::Map(entries),
            },
        }
    }

    /// The next token, after the whitespace before it.
    fn token(&mut self) -> Result<Token, Error> {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.s.get(self.at) {
            self.at += 1;
        }
        let Some(&c) = self.s.get(self.at) else {
            return Ok(Token::End);
        };
        let one = |t| Ok(t);
        let token = match c {
            b'{' => one(Token::LBrace),
            b'}' => one(Token::RBrace),
            b'[' => one(Token::LBracket),
            b']' => one(Token::RBracket),
            b':' => one(Token::Colon),
            b',' => one(Token::Comma),
            b'"' => {
                self.at += 1;
                return self.string().map(Token::Str);
            }
            b'-' | b'0'..=b'9' => return self.number(),
            b't' | b'f' | b'n' => {
                for (word, t) in [
                    (&b"true"[..], Tree::Bool(true)),
                    (b"false", Tree::Bool(false)),
                    (b"null", Tree::Null),
                ] {
                    if self.s[self.at..].starts_with(word) {
                        self.at += word.len();
                        return Ok(Token::Value(t));
                    }
                }
                Err(Error::Syntax)
            }
            0..0x20 => Err(Error::CtrlChar),
            0x80.. if char_at(&self.s[self.at..]).is_none() => Err(Error::Utf8),
            _ => Err(Error::Syntax),
        };
        self.at += 1;
        token
    }

    /// A number: an int where it has no fraction and no exponent and fits one; past an int, a
    /// float, or its digits under `JSON_BIGINT_AS_STRING`.
    fn number(&mut self) -> Result<Token, Error> {
        let s = self.s;
        let start = self.at;
        let mut i = start;
        if s[i] == b'-' {
            i += 1;
        }
        let digits = |from: usize| s[from..].iter().take_while(|b| b.is_ascii_digit()).count();
        match s.get(i) {
            Some(b'0') => i += 1,
            Some(b'1'..=b'9') => i += digits(i),
            _ => return Err(Error::Syntax),
        }
        let mut float = false;
        if s.get(i) == Some(&b'.') && digits(i + 1) > 0 {
            i += 1 + digits(i + 1);
            float = true;
        }
        if let Some(b'e' | b'E') = s.get(i) {
            let mut j = i + 1;
            if let Some(b'+' | b'-') = s.get(j) {
                j += 1;
            }
            if digits(j) > 0 {
                i = j + digits(j);
                float = true;
            }
        }
        self.at = i;
        let text = std::str::from_utf8(&s[start..i]).expect("ASCII");
        if !float {
            if let Ok(n) = text.parse::<i64>() {
                return Ok(Token::Value(Tree::Int(n)));
            }
            if self.flags & BIGINT_AS_STRING != 0 {
                return Ok(Token::Value(Tree::Bytes(text.as_bytes().to_vec())));
            }
        }
        Ok(Token::Value(Tree::Float(text.parse().expect("a number"))))
    }

    /// A string's bytes after its opening quote, to its closing one.
    fn string(&mut self) -> Result<Vec<u8>, Error> {
        let s = self.s;
        let mut out = Vec::new();
        loop {
            let Some(&c) = s.get(self.at) else {
                return Err(Error::CtrlChar);
            };
            match c {
                b'"' => {
                    self.at += 1;
                    return Ok(out);
                }
                b'\\' => {
                    let Some(&e) = s.get(self.at + 1) else {
                        return Err(Error::Syntax);
                    };
                    self.at += 2;
                    let b = match e {
                        b'"' => b'"',
                        b'\\' => b'\\',
                        b'/' => b'/',
                        b'b' => 0x08,
                        b'f' => 0x0c,
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        b'u' => {
                            let u = self.hex4().ok_or(Error::Syntax)?;
                            let c = match u {
                                0xd800..=0xdbff => {
                                    let low = (s.get(self.at..self.at + 2) == Some(b"\\u"))
                                        .then(|| {
                                            self.at += 2;
                                            self.hex4()
                                        })
                                        .flatten()
                                        .filter(|l| (0xdc00..=0xdfff).contains(l))
                                        .ok_or(Error::Utf16)?;
                                    0x10000 + ((u - 0xd800) << 10) + (low - 0xdc00)
                                }
                                0xdc00..=0xdfff => return Err(Error::Utf16),
                                u => u,
                            };
                            let c = char::from_u32(c).expect("a character");
                            let mut buf = [0; 4];
                            out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                            continue;
                        }
                        _ => return Err(Error::Syntax),
                    };
                    out.push(b);
                }
                0..0x20 => return Err(Error::CtrlChar),
                0x20..0x80 => {
                    out.push(c);
                    self.at += 1;
                }
                _ => match char_at(&s[self.at..]) {
                    Some(n) => {
                        out.extend_from_slice(&s[self.at..self.at + n]);
                        self.at += n;
                    }
                    None => {
                        if self.flags & INVALID_UTF8_SUBSTITUTE != 0 {
                            out.extend_from_slice("\u{FFFD}".as_bytes());
                        } else if self.flags & INVALID_UTF8_IGNORE == 0 {
                            return Err(Error::Utf8);
                        }
                        self.at += 1;
                    }
                },
            }
        }
    }

    /// Four hex digits after `\u`, as the code unit they write.
    fn hex4(&mut self) -> Option<u32> {
        let h = self.s.get(self.at..self.at + 4)?;
        if !h.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        self.at += 4;
        u32::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()
    }
}
