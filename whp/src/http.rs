// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! What PHP's server reads off an HTTP request before the page's first line: `$_SERVER`'s keys
//! for the request line and the headers, and the query and the `Cookie` header as the variables
//! of `$_GET` and `$_COOKIE`, and a `POST`'s form as the variables of `$_POST` and the files of
//! `$_FILES`, each name read the one way PHP reads every input variable's name.

use std::time::Duration;

use crate::Refusal;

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
    /// Its body, as PHP's server reads it into `$_POST` and `$_FILES`: empty but for a `POST`
    /// of a form.
    pub form: Form,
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


/// The most bytes PHP's server takes of a `POST` body, its `post_max_size` by default, read
/// against the request's `Content-Length`.
pub const POST_MAX_SIZE: u64 = 8 * 1024 * 1024;

/// The largest file PHP takes from a multipart body, its `upload_max_filesize` by default.
const UPLOAD_MAX_FILESIZE: usize = 2 * 1024 * 1024;

/// The most files PHP takes from one multipart body, its `max_file_uploads` by default.
const MAX_FILE_UPLOADS: usize = 20;

/// What a `POST` whose `Content-Length` is past [`POST_MAX_SIZE`] is refused as: PHP warns
/// about it before the page.
const TOO_LARGE: &str = "a body larger than post_max_size";

/// What a multipart body holding more files than PHP takes is refused as: PHP warns about it.
const TOO_MANY_FILES: &str = "more files than max_file_uploads";

/// What a multipart `POST` with no boundary is refused as: PHP warns about it.
const NO_BOUNDARY: &str = "a multipart body without a boundary";

/// What a multipart body written otherwise than the form whp serve reads is refused as: one PHP
/// finds garbled and warns about, or one it reads by rules whp serve does not hold.
const UNREAD_MULTIPART: &str = "a multipart body whp serve does not read";

/// How PHP's server reads a request's body into `$_POST` and `$_FILES`: as a urlencoded form,
/// or as a multipart form with its boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyForm {
    /// `application/x-www-form-urlencoded`.
    Urlencoded,
    /// `multipart/form-data`, with its boundary.
    Multipart(Vec<u8>),
}

/// A request's body as PHP's server reads it: the fields of `$_POST` and the files of `$_FILES`.
#[derive(Debug, Clone, Default)]
pub struct Form {
    pub(crate) fields: Vec<Var>,
    /// Each file part, in the order the parts came.
    pub uploads: Vec<Upload>,
}

/// One file part of a multipart body, as `$_FILES` holds it.
#[derive(Debug, Clone)]
pub struct Upload {
    pub(crate) at: Var,
    pub(crate) name: Vec<u8>,
    pub(crate) full_path: Vec<u8>,
    pub(crate) kind: Vec<u8>,
    pub(crate) size: usize,
    /// PHP's upload error: 0 for a file taken, 1 past `upload_max_filesize`, 2 past the form's
    /// `MAX_FILE_SIZE`, 4 for a part with no file in it.
    pub error: u8,
    /// Where the file's bytes lie in the body.
    pub data: std::ops::Range<usize>,
    /// The temporary file its host wrote the bytes to: `tmp_name`.
    pub tmp_name: Vec<u8>,
}

/// How PHP's server reads the body of a request with `method` and `headers`, as they were sent:
/// only a `POST`, and only a urlencoded or multipart form. Refuses, before any of it is read, a
/// `POST` whose `Content-Length` is past `post_max_size` and a multipart `POST` with no boundary,
/// which PHP warns about.
pub fn body_form(method: &[u8], headers: &[(Vec<u8>, Vec<u8>)]) -> Result<Option<BodyForm>, Refusal> {
    if method != b"POST" {
        return Ok(None);
    }
    let length = header(headers, b"content-length")
        .and_then(|l| std::str::from_utf8(&l).ok()?.trim().parse::<u64>().ok());
    if length.is_some_and(|l| l > POST_MAX_SIZE) {
        return Err(Refusal::at(TOO_LARGE, 0));
    }
    let Some(content_type) = header(headers, b"content-type") else {
        return Ok(None);
    };
    let mut params = content_type.split(|&b| b == b';');
    let media = params.next().unwrap_or_default().trim_ascii();
    if media.eq_ignore_ascii_case(b"application/x-www-form-urlencoded") {
        return Ok(Some(BodyForm::Urlencoded));
    }
    if !media.eq_ignore_ascii_case(b"multipart/form-data") {
        return Ok(None);
    }
    let unread = || Refusal::at(UNREAD_MULTIPART, 0);
    for p in params {
        let p = p.trim_ascii_start();
        if p.len() < 9 || !p[..9].eq_ignore_ascii_case(b"boundary=") {
            continue;
        }
        let v = &p[9..];
        let boundary = match v.strip_prefix(b"\"") {
            Some(q) => {
                let end = q.iter().position(|&b| b == b'"').ok_or_else(unread)?;
                if q[..end].contains(&b'\\') || !q[end + 1..].trim_ascii().is_empty() {
                    return Err(unread());
                }
                &q[..end]
            }
            None => {
                let v = &v[..v.iter().position(|&b| b == b',').unwrap_or(v.len())];
                if v.iter().any(|b| b.is_ascii_whitespace() || *b == b'"') {
                    return Err(unread());
                }
                v
            }
        };
        if boundary.is_empty() {
            return Err(unread());
        }
        return Ok(Some(BodyForm::Multipart(boundary.to_vec())));
    }
    Err(Refusal::at(NO_BOUNDARY, 0))
}

/// The form a body holds, read as `form` says. Refuses a body holding more input variables or
/// more files than PHP takes, and a multipart body written otherwise than whp serve reads.
pub fn read_form(form: &BodyForm, body: &[u8]) -> Result<Form, Refusal> {
    match form {
        BodyForm::Urlencoded => Ok(Form {
            fields: query_vars(body).ok_or_else(|| Refusal::at(TOO_MANY_VARS, 0))?,
            uploads: Vec::new(),
        }),
        BodyForm::Multipart(boundary) => multipart(boundary, body),
    }
}

/// The next delimiter line of a multipart body at or after `from`, where a line begins (at the
/// body's start, or after a line feed): where its line begins, where the next line begins, and
/// whether it closes the body. None where there is none; a line that begins with the delimiter
/// and goes on otherwise is refused.
fn delimiter(body: &[u8], delim: &[u8], from: usize) -> Result<Option<(usize, usize, bool)>, Refusal> {
    let mut at = from;
    while at + delim.len() <= body.len() {
        let Some(p) = body[at..].windows(delim.len()).position(|w| w == delim) else {
            return Ok(None);
        };
        let p = at + p;
        if p == 0 || body[p - 1] == b'\n' {
            let rest = &body[p + delim.len()..];
            let eol = rest.iter().position(|&b| b == b'\n');
            let line = &rest[..eol.unwrap_or(rest.len())];
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            let next = eol.map_or(body.len(), |e| p + delim.len() + e + 1);
            return match line {
                b"--" => Ok(Some((p, next, true))),
                b"" if eol.is_some() => Ok(Some((p, next, false))),
                _ => Err(Refusal::at(UNREAD_MULTIPART, 0)),
            };
        }
        at = p + 1;
    }
    Ok(None)
}

/// A part's `Content-Disposition` as PHP reads it: `form-data`, then each parameter after a `;`,
/// its value quoted (a backslash keeping the `"` or `\` after it, and kept before any other
/// byte) or written plain. Its `name` and its `filename`; none where it is written otherwise.
fn disposition(v: &[u8]) -> Option<(Vec<u8>, Option<Vec<u8>>)> {
    if v.len() < 9 || !v[..9].eq_ignore_ascii_case(b"form-data") {
        return None;
    }
    let mut rest = &v[9..];
    let (mut name, mut filename) = (None, None);
    while !rest.is_empty() {
        rest = rest.strip_prefix(b";")?;
        rest = &rest[rest.iter().position(|&b| b != b' ' && b != b'\t').unwrap_or(rest.len())..];
        if rest.is_empty() {
            break;
        }
        let eq = rest.iter().position(|&b| b == b'=')?;
        let key = &rest[..eq];
        if key.is_empty() || key.iter().any(|&b| b.is_ascii_whitespace() || b == b';') {
            return None;
        }
        rest = &rest[eq + 1..];
        let value = if let Some(q) = rest.strip_prefix(b"\"") {
            let mut value = Vec::new();
            let mut i = 0;
            loop {
                match *q.get(i)? {
                    b'"' => break,
                    b'\\' if matches!(q.get(i + 1), Some(b'"' | b'\\')) => {
                        value.push(q[i + 1]);
                        i += 2;
                    }
                    b => {
                        value.push(b);
                        i += 1;
                    }
                }
            }
            rest = &q[i + 1..];
            rest = &rest[rest.iter().position(|&b| b != b' ' && b != b'\t').unwrap_or(rest.len())..];
            value
        } else {
            let end = rest.iter().position(|&b| b == b';').unwrap_or(rest.len());
            let value = &rest[..end];
            if value.iter().any(|&b| b.is_ascii_whitespace() || b == b'"' || b == b'\\') {
                return None;
            }
            rest = &rest[end..];
            value.to_vec()
        };
        let slot = if key.eq_ignore_ascii_case(b"name") {
            &mut name
        } else if key.eq_ignore_ascii_case(b"filename") {
            &mut filename
        } else {
            continue;
        };
        if slot.replace(value).is_some() {
            return None;
        }
    }
    Some((name?, filename))
}

/// A `MAX_FILE_SIZE` field's value as PHP reads it: leading whitespace, a sign and the digits
/// after it, held at the bounds of an int; 0 where there are none.
fn leading_int(v: &[u8]) -> i64 {
    let v = &v[v.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(v.len())..];
    let (negative, v) = match v.first() {
        Some(b'-') => (true, &v[1..]),
        Some(b'+') => (false, &v[1..]),
        _ => (false, v),
    };
    let mut n: i64 = 0;
    for &d in v.iter().take_while(|b| b.is_ascii_digit()) {
        let d = i64::from(d - b'0');
        n = if negative {
            n.saturating_mul(10).saturating_sub(d)
        } else {
            n.saturating_mul(10).saturating_add(d)
        };
    }
    n
}

/// A multipart body as PHP reads it into `$_POST` and `$_FILES` (RFC 7578): what comes before the
/// first delimiter skipped, each part's header lines up to an empty line, its bytes up to the line
/// end before the next delimiter, and what comes after the closing delimiter skipped. A part with
/// no `Content-Disposition` is skipped; one with a `filename` is a file, any other a field.
fn multipart(boundary: &[u8], body: &[u8]) -> Result<Form, Refusal> {
    let unread = || Refusal::at(UNREAD_MULTIPART, 0);
    let mut form = Form::default();
    if body.is_empty() {
        return Ok(form);
    }
    let mut delim = b"--".to_vec();
    delim.extend_from_slice(boundary);
    let (_, mut at, mut closed) = delimiter(body, &delim, 0)?.ok_or_else(unread)?;
    let (mut fields, mut files) = (0, 0);
    let mut max_file_size = 0;
    while !closed {
        let mut disposition_value = None;
        let mut content_type = None;
        loop {
            let eol = body[at..].iter().position(|&b| b == b'\n').ok_or_else(unread)?;
            let line = &body[at..at + eol];
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            at += eol + 1;
            if line.is_empty() {
                break;
            }
            let colon = line.iter().position(|&b| b == b':').ok_or_else(unread)?;
            let name = &line[..colon];
            if name.is_empty() || name.iter().any(|b| b.is_ascii_whitespace()) {
                return Err(unread());
            }
            let value = line[colon + 1..].trim_ascii_start();
            if name.eq_ignore_ascii_case(b"content-disposition") {
                disposition_value.get_or_insert(value);
            } else if name.eq_ignore_ascii_case(b"content-type") {
                content_type.get_or_insert(value);
            }
        }
        let (end, next, close) = delimiter(body, &delim, at)?.ok_or_else(unread)?;
        if end == at {
            return Err(unread());
        }
        let mut data_end = end - 1;
        if data_end > at && body[data_end - 1] == b'\r' {
            data_end -= 1;
        }
        let data = at..data_end;
        (at, closed) = (next, close);
        let Some(disposition_value) = disposition_value else {
            continue;
        };
        let (name, filename) = disposition(disposition_value).ok_or_else(unread)?;
        let Some(filename) = filename else {
            fields += 1;
            if fields > MAX_INPUT_VARS {
                return Err(Refusal::at(TOO_MANY_VARS, 0));
            }
            if name == b"MAX_FILE_SIZE" {
                max_file_size = leading_int(&body[data.clone()]);
            }
            form.fields.extend(read_name(&name, body[data].to_vec()));
            continue;
        };
        if name.is_empty() {
            return Err(unread());
        }
        let size = data.len();
        let mut upload = Upload {
            at: Var {
                top: Vec::new(),
                keys: Vec::new(),
                value: Vec::new(),
            },
            name: Vec::new(),
            full_path: Vec::new(),
            kind: Vec::new(),
            size: 0,
            error: 4,
            data: 0..0,
            tmp_name: Vec::new(),
        };
        if !filename.is_empty() {
            files += 1;
            if files > MAX_FILE_UPLOADS {
                return Err(Refusal::at(TOO_MANY_FILES, 0));
            }
            let base = filename.iter().rposition(|&b| b == b'/' || b == b'\\');
            upload.name = filename[base.map_or(0, |b| b + 1)..].to_vec();
            upload.full_path = filename;
            upload.error = if size > UPLOAD_MAX_FILESIZE {
                1
            } else if max_file_size != 0 && size as i64 > max_file_size {
                2
            } else {
                0
            };
        }
        if upload.error == 0 {
            let kind = content_type.unwrap_or_default();
            let kind = kind[..kind.iter().position(|&b| b == b';').unwrap_or(kind.len())].trim_ascii_end();
            if kind.iter().any(|b| b.is_ascii_whitespace()) {
                return Err(unread());
            }
            upload.kind = kind.to_vec();
            upload.size = size;
            upload.data = data;
        }
        let Some(at_name) = read_name(&name, Vec::new()) else {
            continue;
        };
        upload.at = at_name;
        form.uploads.push(upload);
    }
    Ok(form)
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

    fn hs(lines: &[(&str, &str)]) -> Vec<(Vec<u8>, Vec<u8>)> {
        lines
            .iter()
            .map(|(n, v)| (n.as_bytes().to_vec(), v.as_bytes().to_vec()))
            .collect()
    }

    #[test]
    fn a_body_is_read_as_its_method_and_type_say() {
        let form = |m: &str, lines: &[(&str, &str)]| body_form(m.as_bytes(), &hs(lines));
        let url = ("Content-Type", "application/x-www-form-urlencoded");
        assert_eq!(form("POST", &[url]), Ok(Some(BodyForm::Urlencoded)));
        assert_eq!(
            form("POST", &[("content-type", "Application/X-WWW-Form-Urlencoded ;charset=x")]),
            Ok(Some(BodyForm::Urlencoded))
        );
        assert_eq!(form("PUT", &[url]), Ok(None));
        assert_eq!(form("GET", &[url]), Ok(None));
        assert_eq!(form("POST", &[("Content-Type", "text/plain")]), Ok(None));
        assert_eq!(form("POST", &[]), Ok(None));
        let mp = |b: &str| Ok(Some(BodyForm::Multipart(b.as_bytes().to_vec())));
        let ct = |v: &'static str| [("Content-Type", v)];
        assert_eq!(form("POST", &ct("multipart/form-data; boundary=BOUND")), mp("BOUND"));
        assert_eq!(form("POST", &ct("Multipart/Form-Data; BOUNDARY=B")), mp("B"));
        assert_eq!(form("POST", &ct("multipart/form-data; boundary=\"Q B\"")), mp("Q B"));
        assert_eq!(form("POST", &ct("multipart/form-data; boundary=B,x")), mp("B"));
        assert_eq!(form("POST", &ct("multipart/form-data; boundary=B; charset=x")), mp("B"));
        let refused = |r: Result<Option<BodyForm>, Refusal>| r.unwrap_err().what;
        assert_eq!(refused(form("POST", &ct("multipart/form-data"))), NO_BOUNDARY);
        assert_eq!(form("PUT", &ct("multipart/form-data")), Ok(None));
        let length = |l: &'static str| [("Content-Type", "text/plain"), ("Content-Length", l)];
        assert_eq!(form("POST", &length("8388608")), Ok(None));
        assert_eq!(refused(form("POST", &length("8388609"))), TOO_LARGE);
        assert_eq!(form("PUT", &length("8388609")), Ok(None));
    }

    /// A multipart body of `parts`, each its header lines and its bytes, with the boundary `B`.
    fn mp(parts: &[(&str, &str)]) -> Vec<u8> {
        let mut body = String::new();
        for (head, data) in parts {
            body.push_str(&format!("--B\r\n{head}\r\n\r\n{data}\r\n"));
        }
        body.push_str("--B--\r\n");
        body.into_bytes()
    }

    fn fields(form: &Form) -> Vec<(String, String)> {
        form.fields
            .iter()
            .map(|v| {
                let mut name = String::from_utf8_lossy(&v.top).into_owned();
                for k in &v.keys {
                    name.push_str(&format!("[{}]", k.as_deref().map(String::from_utf8_lossy).unwrap_or_default()));
                }
                (name, String::from_utf8_lossy(&v.value).into_owned())
            })
            .collect()
    }

    fn files(form: &Form, body: &[u8]) -> Vec<(String, String, String, String, u8, usize, String)> {
        let s = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        form.uploads
            .iter()
            .map(|u| {
                (s(&u.at.top), s(&u.name), s(&u.full_path), s(&u.kind), u.error, u.size, s(&body[u.data.clone()]))
            })
            .collect()
    }

    fn pairs(p: &[(&str, &str)]) -> Vec<(String, String)> {
        p.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn a_multipart_body_is_read_as_phps_server_reads_it() {
        let read = |body: &[u8]| multipart(b"B", body);
        let cd = |p: &str| format!("Content-Disposition: form-data; {p}");
        let body = mp(&[
            (&cd("name=\"a\""), "1"),
            (&cd("name=\"b[]\""), "3\r\nwith CRLF"),
            (&format!("{}\r\nContent-Type: text/plain", cd("name=\"f\"; filename=\"x.txt\"")), "hello\n"),
            (&cd("name=\"g\"; filename=\"dir/sub\\\\c\\\\n.txt\""), "N"),
            (&format!("{}\r\nContent-Type: text/plain", cd("name=\"empty\"; filename=\"\"")), "data"),
            (&cd("name=\"zero\"; filename=\"zero.txt\""), ""),
            (&cd("name=\"d.e f\""), "v"),
            (&cd("NAME=x; X=y"), "2"),
            (&cd("name=\"q\\\"q\\x\""), "3"),
            ("X-Other: 1", "skipped"),
            ("content-disposition: Form-Data; name=\"t\"; filename=\"t\"\r\nContent-Type:  text/plain; charset=x ", "T"),
        ]);
        let form = read(&body).unwrap();
        assert_eq!(
            fields(&form),
            pairs(&[("a", "1"), ("b[]", "3\r\nwith CRLF"), ("d_e_f", "v"), ("x", "2"), ("q\"q\\x", "3")])
        );
        let f = |t: &str, n: &str, p: &str, k: &str, e: u8, s: usize, d: &str| {
            (t.into(), n.into(), p.into(), k.into(), e, s, d.into())
        };
        assert_eq!(
            files(&form, &body),
            vec![
                f("f", "x.txt", "x.txt", "text/plain", 0, 6, "hello\n"),
                f("g", "n.txt", "dir/sub\\c\\n.txt", "", 0, 1, "N"),
                f("empty", "", "", "", 4, 0, ""),
                f("zero", "zero.txt", "zero.txt", "", 0, 0, ""),
                f("t", "t", "t", "text/plain", 0, 1, "T"),
            ]
        );
        // What comes before the first delimiter and after the last is skipped; a body of LF lines
        // reads as one of CRLF lines; a delimiter inside a line is the part's.
        let form = read(b"junk\r\n--B\nContent-Disposition: form-data; name=\"a\"\n\nx--B y\n--B--\nafter").unwrap();
        assert_eq!(fields(&form), pairs(&[("a", "x--B y")]));
        assert!(read(b"").unwrap().fields.is_empty());
        assert!(read(b"--B--\r\n").unwrap().fields.is_empty());
        for unread in [
            &b"no delimiter"[..],
            b"--B\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n",
            b"--B\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--Bx\r\n",
            b"--B\r\nContent-Disposition: form-data\r\n\r\n1\r\n--B--\r\n",
            b"--B\r\nContent-Disposition: form-data; filename=\"a\"\r\n\r\n1\r\n--B--\r\n",
            b"--B\r\nContent-Disposition:   form-data ;  name = \"a\" \r\n\r\n1\r\n--B--\r\n",
            b"--B\r\nContent-Disposition: form-data;\r\n name=\"a\"\r\n\r\n1\r\n--B--\r\n",
        ] {
            assert_eq!(read(unread).unwrap_err().what, UNREAD_MULTIPART, "{:?}", String::from_utf8_lossy(unread));
        }
    }

    #[test]
    fn a_multipart_body_keeps_phps_limits() {
        let read = |body: &[u8]| multipart(b"B", body);
        let file = |n: &str, d: &str| (format!("Content-Disposition: form-data; name=\"{n}\"; filename=\"{n}.txt\""), d.to_string());
        let field = |n: &str, d: &str| (format!("Content-Disposition: form-data; name=\"{n}\""), d.to_string());
        let body = |parts: Vec<(String, String)>| {
            mp(&parts.iter().map(|(h, d)| (h.as_str(), d.as_str())).collect::<Vec<_>>())
        };
        let errors = |parts: Vec<(String, String)>| {
            read(&body(parts)).unwrap().uploads.iter().map(|u| (u.error, u.size)).collect::<Vec<_>>()
        };
        let big = "z".repeat(UPLOAD_MAX_FILESIZE + 1);
        assert_eq!(
            errors(vec![field("MAX_FILE_SIZE", "5"), file("a", &big), file("b", "zzzzzz"), file("c", "zzzzz")]),
            vec![(1, 0), (2, 0), (0, 5)]
        );
        assert_eq!(errors(vec![field("MAX_FILE_SIZE", " 3x"), file("a", "zzzz")]), vec![(2, 0)]);
        assert_eq!(errors(vec![field("MAX_FILE_SIZE", "-1"), file("a", "zz")]), vec![(2, 0)]);
        assert_eq!(errors(vec![field("MAX_FILE_SIZE", "2"), field("MAX_FILE_SIZE", "0"), file("a", "zzz")]), vec![(0, 3)]);
        assert_eq!(errors(vec![field("MAX_FILE_SIZE[]", "2"), file("a", "zzz")]), vec![(0, 3)]);
        assert_eq!(errors(vec![field("MAX_FILE_SIZE", "99999999999999999999"), file("a", "zzz")]), vec![(0, 3)]);
        let deep = format!("f{}", "[x]".repeat(65));
        assert_eq!(errors(vec![file(&deep, "d"), file("g", "e")]), vec![(0, 1)]);
        let files = |n: usize| (1..=n).map(|i| file(&format!("f{i}"), "1")).collect::<Vec<_>>();
        assert_eq!(read(&body(files(MAX_FILE_UPLOADS))).unwrap().uploads.len(), MAX_FILE_UPLOADS);
        assert_eq!(read(&body(files(MAX_FILE_UPLOADS + 1))).unwrap_err().what, TOO_MANY_FILES);
        let mut empties: Vec<_> = (0..=MAX_FILE_UPLOADS)
            .map(|i| (format!("Content-Disposition: form-data; name=\"e{i}\"; filename=\"\""), String::new()))
            .collect();
        empties.push(file("real", "r"));
        assert_eq!(read(&body(empties)).unwrap().uploads.len(), MAX_FILE_UPLOADS + 2);
        let fields = |n: usize| (1..=n).map(|i| field(&format!("m{i}"), "1")).collect::<Vec<_>>();
        assert_eq!(read(&body(fields(MAX_INPUT_VARS))).unwrap().fields.len(), MAX_INPUT_VARS);
        assert_eq!(read(&body(fields(MAX_INPUT_VARS + 1))).unwrap_err().what, TOO_MANY_VARS);
    }
}
