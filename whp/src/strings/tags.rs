// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `strip_tags`: the string with its HTML and PHP tags and its comments taken out, the tags it
//! is told to allow kept.

/// The tags `strip_tags` keeps, as `<name>` in small letters one after another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Allowed(Vec<u8>);

impl Allowed {
    /// None kept.
    pub(crate) fn none() -> Self {
        Allowed(Vec::new())
    }

    /// The tags a string names, written as `<a><b>`.
    pub(crate) fn from_string(s: &[u8]) -> Self {
        Allowed(s.to_ascii_lowercase())
    }

    /// The tags an array names, each by its name alone.
    pub(crate) fn from_names(names: &[Vec<u8>]) -> Self {
        let mut s = Vec::new();
        for n in names {
            s.push(b'<');
            s.extend_from_slice(n);
            s.push(b'>');
        }
        Allowed(s.to_ascii_lowercase())
    }

    /// Whether the tag `tag` is one to keep: its name, read from after its `<`, the spaces after
    /// it and one `/`, up to a space, its `>` or a `/` just before it, in small letters as
    /// `<name>`, found in the allowed tags.
    fn keeps(&self, tag: &[u8]) -> bool {
        let mut name = vec![b'<'];
        let mut i = 1;
        while i < tag.len() && tag[i].is_ascii_whitespace() {
            i += 1;
        }
        if tag.get(i) == Some(&b'/') {
            i += 1;
        }
        while i < tag.len()
            && !tag[i].is_ascii_whitespace()
            && tag[i] != b'>'
            && !(tag[i] == b'/' && tag.get(i + 1) == Some(&b'>'))
        {
            name.push(tag[i].to_ascii_lowercase());
            i += 1;
        }
        name.push(b'>');
        self.0.windows(name.len()).any(|w| w == name.as_slice())
    }
}

/// Where `strip_tags` is in the string.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Text,
    Tag,
    Php,
    Bang,
    Comment,
}

fn space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// `strip_tags($string, $allowed_tags)`.
pub(crate) fn strip_tags(s: &[u8], allowed: &Allowed) -> Vec<u8> {
    let keep = !allowed.0.is_empty();
    let mut out = Vec::with_capacity(s.len());
    let mut tag: Vec<u8> = Vec::new();
    let mut state = State::Text;
    let mut depth = 0usize;
    // The quote a tag is inside, and the one PHP code is.
    let mut quote = 0u8;
    let mut php_quote = 0u8;
    let mut parens = 0i64;
    // A tag that opened as `<?xml`, which a `->` does not end.
    let mut xml = false;
    let before = |i: usize, k: usize| if i >= k { s[i - k] } else { 0 };
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        match c {
            0 => {}
            b'<' => {
                if quote != 0 {
                } else if s.get(i + 1).is_some_and(|&n| space(n)) {
                    match state {
                        State::Text => out.push(c),
                        State::Tag if keep => tag.push(c),
                        _ => {}
                    }
                } else if state == State::Text {
                    state = State::Tag;
                    if keep {
                        tag.clear();
                        tag.push(c);
                    }
                } else if state == State::Tag {
                    depth += 1;
                }
            }
            b'(' | b')' if state == State::Php => {
                if php_quote == 0 {
                    parens += if c == b'(' { 1 } else { -1 };
                }
            }
            b'>' => {
                if state == State::Comment {
                    // A comment ends at `-->` however deep the tag it opened in, unless a quote
                    // opened before it is still open.
                    if quote == 0 && before(i, 1) == b'-' && before(i, 2) == b'-' {
                        state = State::Text;
                    }
                } else if depth > 0 {
                    depth -= 1;
                } else if quote != 0 {
                } else {
                    match state {
                        State::Tag => {
                            if !(xml && before(i, 1) == b'-') {
                                state = State::Text;
                                xml = false;
                                if keep {
                                    tag.push(c);
                                    if allowed.keeps(&tag) {
                                        out.extend_from_slice(&tag);
                                    }
                                    tag.clear();
                                }
                            }
                        }
                        State::Php => {
                            if parens == 0 && php_quote != b'"' && before(i, 1) == b'?' {
                                state = State::Text;
                                quote = 0;
                            }
                        }
                        State::Bang => {
                            state = State::Text;
                            quote = 0;
                        }
                        State::Comment => {}
                        State::Text => out.push(c),
                    }
                }
            }
            b'"' | b'\'' => {
                if state == State::Comment {
                } else {
                    if state == State::Php && before(i, 1) != b'\\' {
                        if php_quote == c {
                            php_quote = 0;
                        } else if php_quote != b'\\' {
                            php_quote = c;
                        }
                    } else if state == State::Text {
                        out.push(c);
                    } else if keep && state == State::Tag {
                        tag.push(c);
                    }
                    if state != State::Text
                        && i > 0
                        && (state == State::Tag || before(i, 1) != b'\\')
                        && (quote == 0 || c == quote)
                    {
                        quote = if quote != 0 { 0 } else { c };
                    }
                }
            }
            b'!' if state == State::Tag && before(i, 1) == b'<' => {
                state = State::Bang;
            }
            b'-' if state == State::Bang && before(i, 1) == b'-' && before(i, 2) == b'!' => {
                state = State::Comment;
            }
            b'?' if state == State::Tag && before(i, 1) == b'<' => {
                parens = 0;
                state = State::Php;
            }
            b'E' | b'e'
                if state == State::Bang
                    && i >= 6
                    && s[i - 6..i].eq_ignore_ascii_case(b"doctyp") =>
            {
                state = State::Tag;
            }
            // `<?xml` turns PHP code into a tag, though not at the string's very start.
            b'L' | b'l'
                if state == State::Php && i > 4 && s[i - 4..i].eq_ignore_ascii_case(b"<?xm") =>
            {
                state = State::Tag;
                xml = true;
            }
            _ => match state {
                State::Text => out.push(c),
                State::Tag if keep => tag.push(c),
                _ => {}
            },
        }
        i += 1;
    }
    out
}
