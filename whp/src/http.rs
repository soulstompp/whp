// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! What PHP's server reads off an HTTP request before the page's first line: `$_SERVER`'s keys
//! for the request line and the headers, and the query and the `Cookie` header as the variables
//! of `$_GET` and `$_COOKIE`, each name read the one way PHP reads every input variable's name.

use std::time::Duration;

/// What `whp serve` gives a request, as PHP's server gives its page: the connection, the address
/// it listens on, the directory it serves, the request as it was sent and the page its path
/// names, the server's environment, and when the request began.
#[derive(Debug, Clone, Default)]
pub struct HttpRequest {
    /// The served directory, resolved: `DOCUMENT_ROOT`.
    pub document_root: Vec<u8>,
    /// The client's address and port: `REMOTE_ADDR`, `REMOTE_PORT`.
    pub remote_addr: Vec<u8>,
    /// The client's port.
    pub remote_port: u16,
    /// What serves the page: `SERVER_SOFTWARE`.
    pub software: Vec<u8>,
    /// The request's protocol, as `HTTP/1.1`: `SERVER_PROTOCOL`.
    pub protocol: Vec<u8>,
    /// The address the server listens on, never the `Host` header: `SERVER_NAME`.
    pub server_name: Vec<u8>,
    /// The port the server listens on: `SERVER_PORT`.
    pub server_port: u16,
    /// The request's target as sent: `REQUEST_URI`.
    pub target: Vec<u8>,
    /// The request's method: `REQUEST_METHOD`.
    pub method: Vec<u8>,
    /// The page's path under the served directory, decoded, from `/`: `SCRIPT_NAME`.
    pub script_name: Vec<u8>,
    /// What the path holds past the page, decoded, from `/`: `PATH_INFO`.
    pub path_info: Option<Vec<u8>>,
    /// The target's query as sent, without its `?`: `QUERY_STRING`, and `$_GET`'s source.
    pub query: Vec<u8>,
    /// Each header line, its name and its value as sent, in the order sent.
    pub headers: Vec<(Vec<u8>, Vec<u8>)>,
    /// The server's environment as the process received it: `$_ENV`'s source.
    pub env: Vec<(Vec<u8>, Vec<u8>)>,
    /// When the request began, since the Unix epoch.
    pub time: Duration,
}

/// The most input variables PHP takes from one source, its `max_input_vars` by default.
pub(crate) const MAX_INPUT_VARS: usize = 1000;

/// The most bracket levels an input variable's name may hold, PHP's `max_input_nesting_level`
/// by default.
const MAX_NESTING: usize = 64;

/// What a request whose source holds more input variables than PHP takes is refused as: PHP warns
/// about it before the page.
pub(crate) const TOO_MANY_VARS: &str = "more input variables than max_input_vars";

/// One input variable: the name's first part, each key its brackets give after it (none where a
/// bracket is empty, which appends), and the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Var {
    pub top: Vec<u8>,
    pub keys: Vec<Option<Vec<u8>>>,
    pub value: Vec<u8>,
}

/// A name as PHP reads an input variable's: cut at a NUL, its leading spaces dropped; the part
/// before its first `[`, with `.` and space made `_`, and each bracket after it a key, the key
/// ending at its first `]`. A first `[` that no `]` follows is read as part of the name, made `_`
/// with every `.`, space and `[`. A name that is empty or starts with `[` names nothing, and one
/// deeper than PHP's nesting limit is dropped. After a `]`, anything but `[` ends the name, and so
/// does a later `[` that no `]` follows. A bracket empty or holding one whitespace byte appends.
pub(crate) fn read_name(name: &[u8], value: Vec<u8>) -> Option<Var> {
    let name = &name[..name.iter().position(|&b| b == 0).unwrap_or(name.len())];
    let start = name.iter().position(|&b| b != b' ').unwrap_or(name.len());
    let name = &name[start..];
    if name.is_empty() || name[0] == b'[' {
        return None;
    }
    let underscore = |b: u8| if b == b' ' || b == b'.' { b'_' } else { b };
    let open = name.iter().position(|&b| b == b'[');
    let closed = open.is_some_and(|o| name[o..].contains(&b']'));
    let Some(open) = open.filter(|_| closed) else {
        let top = name
            .iter()
            .map(|&b| if b == b'[' { b'_' } else { underscore(b) })
            .collect();
        return Some(Var {
            top,
            keys: Vec::new(),
            value,
        });
    };
    let top = name[..open].iter().map(|&b| underscore(b)).collect();
    let mut keys = Vec::new();
    let mut at = open;
    while at < name.len() && name[at] == b'[' {
        if keys.len() == MAX_NESTING {
            return None;
        }
        let Some(len) = name[at + 1..].iter().position(|&b| b == b']') else {
            break;
        };
        let key = &name[at + 1..at + 1 + len];
        let appends = matches!(key, [] | [b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r']);
        keys.push((!appends).then(|| key.to_vec()));
        at += len + 2;
    }
    Some(Var { top, keys, value })
}

/// `%XX` decoded, and `+` a space where `plus` says so; a `%` not followed by two hex digits is
/// kept as written.
pub(crate) fn decode(s: &[u8], plus: bool) -> Vec<u8> {
    let hex = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        match s[i] {
            b'%' if i + 2 < s.len() => {
                match (hex(s[i + 1]), hex(s[i + 2])) {
                    (Some(h), Some(l)) => {
                        out.push(h << 4 | l);
                        i += 3;
                        continue;
                    }
                    _ => out.push(b'%'),
                }
            }
            b'+' if plus => out.push(b' '),
            b => out.push(b),
        }
        i += 1;
    }
    out
}

/// The query's variables, as PHP reads them into `$_GET`: split on `&`, each piece's name before
/// its first `=` and its value after it, both decoded. Every piece that is not empty counts
/// against `max_input_vars`; past it, none.
pub(crate) fn query_vars(query: &[u8]) -> Option<Vec<Var>> {
    let pieces: Vec<&[u8]> = query.split(|&b| b == b'&').filter(|p| !p.is_empty()).collect();
    if pieces.len() > MAX_INPUT_VARS {
        return None;
    }
    Some(
        pieces
            .into_iter()
            .filter_map(|p| {
                let (name, value) = match p.iter().position(|&b| b == b'=') {
                    Some(e) => (&p[..e], &p[e + 1..]),
                    None => (p, &b""[..]),
                };
                read_name(&decode(name, true), decode(value, true))
            })
            .collect(),
    )
}

/// The `Cookie` header's variables, as PHP reads them into `$_COOKIE`: split on `;`, the spaces
/// and tabs before each name skipped, the name as sent and the value `%XX`-decoded with `+` kept.
/// A piece with no name is skipped; every other counts against `max_input_vars`; past it, none.
pub(crate) fn cookie_vars(header: &[u8]) -> Option<Vec<Var>> {
    let mut vars = Vec::new();
    let mut counted = 0;
    for piece in header.split(|&b| b == b';') {
        let start = piece
            .iter()
            .position(|&b| b != b' ' && b != b'\t')
            .unwrap_or(piece.len());
        let piece = &piece[start..];
        let (name, value) = match piece.iter().position(|&b| b == b'=') {
            Some(e) => (&piece[..e], &piece[e + 1..]),
            None => (piece, &b""[..]),
        };
        if name.is_empty() {
            continue;
        }
        counted += 1;
        if counted > MAX_INPUT_VARS {
            return None;
        }
        vars.extend(read_name(name, decode(value, false)));
    }
    Some(vars)
}

/// The request's headers as `$_SERVER` keys them, in PHP's order: the lines of one name, in any
/// case, joined with `, ` at the first one's place; each name then `HTTP_` and the name
/// uppercased with `-` and `.` made `_`, a later name that keys the same written over it in its
/// place; `Content-Type` and `Content-Length` (`_` read as `-`) also as `CONTENT_TYPE` and
/// `CONTENT_LENGTH`, just before their twins; `Proxy` dropped.
pub(crate) fn header_keys(headers: &[(Vec<u8>, Vec<u8>)]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut joined: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for (name, value) in headers {
        let lower = name.to_ascii_lowercase();
        match joined.iter_mut().find(|(n, _)| *n == lower) {
            Some((_, v)) => {
                v.extend_from_slice(b", ");
                v.extend_from_slice(value);
            }
            None => joined.push((lower, value.clone())),
        }
    }
    let mut keys: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let put = |keys: &mut Vec<(Vec<u8>, Vec<u8>)>, key: Vec<u8>, value: &[u8]| {
        match keys.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => *v = value.to_vec(),
            None => keys.push((key, value.to_vec())),
        }
    };
    for (name, value) in &joined {
        if name == b"proxy" {
            continue;
        }
        let upper = |dot: bool| -> Vec<u8> {
            name.iter()
                .map(|&b| match b {
                    b'-' => b'_',
                    b'.' if dot => b'_',
                    b => b.to_ascii_uppercase(),
                })
                .collect()
        };
        let twin = upper(false);
        if twin == b"CONTENT_TYPE" || twin == b"CONTENT_LENGTH" {
            put(&mut keys, twin, value);
        }
        let mut key = b"HTTP_".to_vec();
        key.extend(upper(true));
        put(&mut keys, key, value);
    }
    keys
}

/// The value of the request's header `name` (lower case), its lines joined, if it sent one.
pub(crate) fn header(headers: &[(Vec<u8>, Vec<u8>)], name: &[u8]) -> Option<Vec<u8>> {
    let mut lines = headers
        .iter()
        .filter(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_slice());
    let mut v = lines.next()?.to_vec();
    for l in lines {
        v.extend_from_slice(b", ");
        v.extend_from_slice(l);
    }
    Some(v)
}

/// `PHP_AUTH_USER`, `PHP_AUTH_PW` and `PHP_AUTH_DIGEST` as PHP's server reads an `Authorization`
/// header: `Basic ` and its credentials decoded as `base64_decode` decodes them, cut at a NUL, the
/// user before the first `:` and the password after it where there is one; `Digest ` and the text
/// after it. Each scheme in any case, followed by one space.
pub(crate) fn auth_keys(authorization: &[u8]) -> Vec<(&'static [u8], Vec<u8>)> {
    let scheme = |s: &[u8]| {
        authorization.len() > s.len()
            && authorization[..s.len()].eq_ignore_ascii_case(s)
            && authorization[s.len()] == b' '
    };
    if scheme(b"basic") {
        let decoded = base64_lenient(&authorization[6..]);
        let decoded = &decoded[..decoded.iter().position(|&b| b == 0).unwrap_or(decoded.len())];
        let Some(colon) = decoded.iter().position(|&b| b == b':') else {
            return Vec::new();
        };
        let mut keys = vec![(&b"PHP_AUTH_USER"[..], decoded[..colon].to_vec())];
        if colon + 1 < decoded.len() {
            keys.push((b"PHP_AUTH_PW", decoded[colon + 1..].to_vec()));
        }
        keys
    } else if scheme(b"digest") {
        vec![(b"PHP_AUTH_DIGEST", authorization[7..].to_vec())]
    } else {
        Vec::new()
    }
}

/// Base64 decoded as `base64_decode` decodes it without its strict flag: every byte outside the
/// alphabet skipped, `=` among them, and the bits left over at the end that fill no byte dropped.
fn base64_lenient(s: &[u8]) -> Vec<u8> {
    let six = |b: u8| -> Option<u32> {
        Some(match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let mut out = Vec::new();
    let (mut bits, mut held) = (0u32, 0u32);
    for v in s.iter().filter_map(|&b| six(b)) {
        bits = bits << 6 | v;
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((bits >> held) as u8);
            bits &= (1 << held) - 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn var(top: &str, keys: &[Option<&str>], value: &str) -> Var {
        Var {
            top: top.into(),
            keys: keys.iter().map(|k| k.map(|k| k.as_bytes().to_vec())).collect(),
            value: value.into(),
        }
    }

    #[test]
    fn names_are_read_as_php_reads_them() {
        let read = |n: &str| read_name(n.as_bytes(), b"v".to_vec());
        for (name, top, keys) in [
            ("a[b", "a_b", &[][..]),
            ("c]d", "c]d", &[]),
            ("e[f]g", "e", &[Some("f")]),
            ("h [i]", "h_", &[Some("i")]),
            (".j", "_j", &[]),
            (" k", "k", &[]),
            ("l[ m]", "l", &[Some(" m")]),
            ("n[]o", "n", &[None]),
            ("p[", "p_", &[]),
            ("q[r[s]", "q", &[Some("r[s")]),
            ("t]", "t]", &[]),
            ("u[v]]", "u", &[Some("v")]),
            ("p[x.y z", "p_x_y_z", &[]),
            ("a[[b", "a__b", &[]),
            ("a]b[c", "a]b_c", &[]),
            ("e[f][g", "e", &[Some("f")]),
            ("c[[d]]", "c", &[Some("[d")]),
            ("a[ ]", "a", &[None]),
            ("a[\t]", "a", &[None]),
            ("a[  ]", "a", &[Some("  ")]),
            ("a\0b", "a", &[]),
            ("c[d\0e]", "c_d", &[]),
            (" \tb", "\tb", &[]),
        ] {
            assert_eq!(read(name), Some(var(top, keys, "v")), "{name:?}");
        }
        for dropped in ["[w]", " ", "", " [a]"] {
            assert_eq!(read(dropped), None, "{dropped:?}");
        }
        let deep = |n: usize| format!("a{}", "[x]".repeat(n));
        assert_eq!(read(&deep(64)).map(|v| v.keys.len()), Some(64));
        assert_eq!(read(&deep(65)), None);
    }

    #[test]
    fn values_decode_as_phps_do() {
        assert_eq!(decode(b"%41%2B+b%2b", true), b"A+ b+");
        assert_eq!(decode(b"%zz%4", true), b"%zz%4");
        assert_eq!(decode(b"%4a%", true), b"J%");
        assert_eq!(decode(b"%%41", true), b"%A");
        assert_eq!(decode(b"%41+b", false), b"A+b");
    }

    #[test]
    fn the_query_and_cookies_count_their_pieces() {
        let q = |n: usize, tail: &str| format!("{}{tail}", "a=1&".repeat(n));
        assert!(query_vars(q(1000, "").as_bytes()).is_some());
        assert!(query_vars(q(1000, "&&").as_bytes()).is_some());
        assert!(query_vars(q(1000, "=x").as_bytes()).is_none());
        let c = |n: usize, tail: &str| format!("{}{tail}", "a=1; ".repeat(n));
        assert!(cookie_vars(c(1000, " ; ;=x").as_bytes()).is_some());
        assert!(cookie_vars(c(1000, "d").as_bytes()).is_none());
    }

    #[test]
    fn headers_key_as_phps_server_keys_them() {
        let h = |lines: &[(&str, &str)]| {
            header_keys(
                &lines
                    .iter()
                    .map(|(n, v)| (n.as_bytes().to_vec(), v.as_bytes().to_vec()))
                    .collect::<Vec<_>>(),
            )
            .into_iter()
            .map(|(k, v)| (String::from_utf8(k).unwrap(), String::from_utf8(v).unwrap()))
            .collect::<Vec<_>>()
        };
        let kv = |p: &[(&str, &str)]| -> Vec<(String, String)> {
            p.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
        };
        assert_eq!(
            h(&[("A", "1"), ("B", "2"), ("a", "3")]),
            kv(&[("HTTP_A", "1, 3"), ("HTTP_B", "2")])
        );
        assert_eq!(
            h(&[("X-Foo", "1"), ("X_Foo", "2"), ("X-Foo", "3")]),
            kv(&[("HTTP_X_FOO", "2")])
        );
        assert_eq!(
            h(&[("Content_Type", "x"), ("Content.Length", "1"), ("Proxy", "p")]),
            kv(&[
                ("CONTENT_TYPE", "x"),
                ("HTTP_CONTENT_TYPE", "x"),
                ("HTTP_CONTENT_LENGTH", "1")
            ])
        );
    }

    #[test]
    fn credentials_read_as_phps_server_reads_them() {
        let a = |s: &str| {
            auth_keys(s.as_bytes())
                .into_iter()
                .map(|(k, v)| (String::from_utf8_lossy(k).into_owned(), v))
                .collect::<Vec<_>>()
        };
        let user_pw = |u: &str, p: Option<&str>| {
            let mut v = vec![("PHP_AUTH_USER".to_string(), u.as_bytes().to_vec())];
            v.extend(p.map(|p| ("PHP_AUTH_PW".to_string(), p.as_bytes().to_vec())));
            v
        };
        assert_eq!(a("Basic dXNlcjpwYXNz"), user_pw("user", Some("pass")));
        assert_eq!(a("basic dTpwOnE="), user_pw("u", Some("p:q")));
        assert_eq!(a("Basic dXNlcjo="), user_pw("user", None));
        assert_eq!(a("Basic OnB3"), user_pw("", Some("pw")));
        assert_eq!(a("Basic dTpw=YTpi"), user_pw("u", Some("pa:b")));
        assert_eq!(a("Basic  dTpw"), user_pw("u", Some("p")));
        assert_eq!(a("Basic dTpwAHE="), user_pw("u", Some("p")));
        for none in ["Basic dQA6cA==", "Basic", "Basic ", "Basic\tdTpw", "BasicdTpw", "Basic !!!!", "Bearer t", "Digest"] {
            assert_eq!(a(none), Vec::new(), "{none:?}");
        }
        assert_eq!(a("DIGEST  x"), vec![("PHP_AUTH_DIGEST".to_string(), b" x".to_vec())]);
        assert_eq!(a("Digest "), vec![("PHP_AUTH_DIGEST".to_string(), b"".to_vec())]);
    }
}
