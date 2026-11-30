// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What PDO reads of a statement's text before PostgreSQL has it: its own placeholders, `?` and
//! `:name`, rewritten as PostgreSQL's `$1`, `$2`, …, outside string literals, quoted names,
//! comments and dollar quotes; and how many statements the text holds.

use crate::sql::Params;

/// A statement's text as PDO rewrites it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Rewritten {
    /// The text with each placeholder written as its `$n`, and `??` as `?`.
    pub text: String,
    /// The named placeholders, each with its place, and how many places there are.
    pub params: Params,
}

/// What PDO refuses in a statement's text: `?` beside `:name`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Mixed;

fn name_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80
}

fn ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 0x80
}

/// The place past the literal or quoted name `q` opens at `i`: a doubled `q` inside it, and a
/// backslash's next byte where `escapes`.
fn literal(s: &[u8], i: usize, q: u8, escapes: bool) -> usize {
    let mut j = i + 1;
    while j < s.len() {
        if escapes && s[j] == b'\\' {
            j += 2;
            continue;
        }
        if s[j] == q {
            if s.get(j + 1) == Some(&q) {
                j += 2;
                continue;
            }
            return j + 1;
        }
        j += 1;
    }
    s.len()
}

/// The place past a dollar quote opened at `i`, or `None` where `$` opens none there.
fn dollar(s: &[u8], i: usize) -> Option<usize> {
    let mut j = i + 1;
    if s.get(j).is_some_and(|&c| ident_start(c)) {
        while s.get(j).is_some_and(|&c| ident(c) && c != b'$') {
            j += 1;
        }
    }
    if s.get(j) != Some(&b'$') {
        return None;
    }
    let tag = &s[i..=j];
    let body = j + 1;
    Some(
        s[body..]
            .windows(tag.len())
            .position(|w| w == tag)
            .map_or(s.len(), |p| body + p + tag.len()),
    )
}

/// The place past the token of plain text at `i` that holds no placeholder: a literal, a quoted
/// name, a comment, a dollar quote; or `None` where `i` starts none of them.
fn skipped(s: &[u8], i: usize) -> Option<usize> {
    let b = s[i];
    let after_ident = i > 0 && ident(s[i - 1]);
    match b {
        b'\'' => {
            let escapes = i > 0 && matches!(s[i - 1], b'e' | b'E') && !(i > 1 && ident(s[i - 2]));
            Some(literal(s, i, b'\'', escapes))
        }
        b'"' => Some(literal(s, i, b'"', false)),
        b'-' if s.get(i + 1) == Some(&b'-') => Some(
            s[i..]
                .iter()
                .position(|&c| c == b'\n')
                .map_or(s.len(), |p| i + p + 1),
        ),
        b'/' if s.get(i + 1) == Some(&b'*') => Some(
            s[i + 2..]
                .windows(2)
                .position(|w| w == b"*/")
                .map_or(s.len(), |p| i + 2 + p + 2),
        ),
        b'$' if !after_ident => match s.get(i + 1) {
            Some(c) if c.is_ascii_digit() => {
                let n = s[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
                Some(i + 1 + n)
            }
            _ => dollar(s, i),
        },
        _ => None,
    }
}

/// `sql` with PDO's placeholders rewritten: `?` as the next `$n`, each `:name` as the `$n` of
/// its first appearance, `??` as `?`. A `:name` written right after a letter, a digit or `_` is
/// text, as PDO reads it.
pub(crate) fn rewrite(sql: &str) -> Result<Rewritten, Mixed> {
    let s = sql.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(s.len() + 8);
    let mut params = Params::default();
    let (mut positional, mut named) = (false, false);
    let mut i = 0;
    while i < s.len() {
        if let Some(end) = skipped(s, i) {
            out.extend_from_slice(&s[i..end]);
            i = end;
            continue;
        }
        match s[i] {
            b'?' if s.get(i + 1) == Some(&b'?') => {
                out.push(b'?');
                i += 2;
            }
            b'?' => {
                positional = true;
                params.count += 1;
                out.extend_from_slice(format!("${}", params.count).as_bytes());
                i += 1;
            }
            b':' if s.get(i + 1) == Some(&b':') => {
                let n = s[i..].iter().take_while(|&&c| c == b':').count();
                out.extend_from_slice(&s[i..i + n]);
                i += n;
            }
            b':' if s.get(i + 1).is_some_and(|&c| name_char(c))
                && !(i > 0 && name_char(s[i - 1])) =>
            {
                named = true;
                let n = 1 + s[i + 1..].iter().take_while(|&&c| name_char(c)).count();
                let name = sql[i..i + n].to_string();
                let place = match params.place(&name) {
                    Some(p) => p,
                    None => {
                        params.count += 1;
                        params.names.push((name, params.count));
                        params.count
                    }
                };
                out.extend_from_slice(format!("${place}").as_bytes());
                i += n;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    if positional && named {
        return Err(Mixed);
    }
    let text = String::from_utf8(out).expect("rewritten at ASCII bytes of UTF-8 text");
    Ok(Rewritten { text, params })
}

/// How many statements `sql` holds as PostgreSQL reads it: none for spaces, comments and `;`
/// alone.
pub(crate) fn statements(sql: &str) -> usize {
    let s = sql.as_bytes();
    let mut count = 0;
    let mut content = false;
    let mut i = 0;
    while i < s.len() {
        let comment = matches!(
            (s[i], s.get(i + 1)),
            (b'-', Some(b'-')) | (b'/', Some(b'*'))
        );
        if let Some(end) = skipped(s, i) {
            content |= !comment;
            i = end;
            continue;
        }
        match s[i] {
            b';' => {
                count += usize::from(content);
                content = false;
            }
            b if b.is_ascii_whitespace() => {}
            _ => content = true,
        }
        i += 1;
    }
    count + usize::from(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(q: &str) -> String {
        rewrite(q).unwrap().text
    }

    #[test]
    fn placeholders_are_rewritten_where_pdo_reads_them() {
        assert_eq!(text("select ?, ?"), "select $1, $2");
        assert_eq!(text("select :x, :y, :x"), "select $1, $2, $1");
        assert_eq!(text("select :x::int + 1"), "select $1::int + 1");
        assert_eq!(
            text("select '?', ':x', \"?\", \"a\"\"?\", ?"),
            "select '?', ':x', \"?\", \"a\"\"?\", $1"
        );
        assert_eq!(
            text("select E'it\\'s ?', 'a\\', ?"),
            "select E'it\\'s ?', 'a\\', $1"
        );
        assert_eq!(text("select ? -- ? :x\n, ?"), "select $1 -- ? :x\n, $2");
        assert_eq!(text("select ? /* ? :x */, ?"), "select $1 /* ? :x */, $2");
        assert_eq!(
            text("select $$a ? :x$$, $t$ ? $$ ?$t$, ?"),
            "select $$a ? :x$$, $t$ ? $$ ?$t$, $1"
        );
        assert_eq!(
            text("select a ?? 'b', a ??| c, ?"),
            "select a ? 'b', a ?| c, $1"
        );
        assert_eq!(text("select ?1, $1, a$b, ?"), "select $11, $1, a$b, $2");
        assert_eq!(
            text("select :x:y:z, x:w, (:v):u"),
            "select $1:y:z, x:w, ($2)$3"
        );
        assert_eq!(
            text("select :a1, :_c, :1, :Ab, :é"),
            "select $1, $2, $3, $4, :é"
        );
        assert_eq!(text("select ? /* ?"), "select $1 /* ?");
        let r = rewrite("select :a, :b, :a").unwrap();
        assert_eq!((r.params.count, r.params.place(":b")), (2, Some(2)));
        assert_eq!(rewrite("select ? /* a /* b */ :x */"), Err(Mixed));
        assert_eq!(rewrite("select ?:y"), Err(Mixed));
    }

    #[test]
    fn statements_are_counted_as_postgresql_reads_them() {
        assert_eq!(statements("select 1"), 1);
        assert_eq!(statements("  -- c\n select 1;  "), 1);
        assert_eq!(statements("select 1;;"), 1);
        assert_eq!(statements("select ';'; select 2"), 2);
        assert_eq!(statements(" ; "), 0);
        assert_eq!(statements("-- c"), 0);
        assert_eq!(statements("/* c */ ;"), 0);
        assert_eq!(statements("select $$;$$"), 1);
    }
}
