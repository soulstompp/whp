// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The string functions that search, compare and replace: each over the bytes it is given, its
//! arguments already taken into their parameters' types by the signature table. Case is folded
//! for the ASCII letters only, whatever the locale, as PHP folds it.

use super::*;

/// A value's bytes, as PHP writes it as a string: an object of a class with no `__toString`, as
/// an array may hold one, is the error PHP throws.
fn bytes(b: &Blocks, v: Value, line: u32) -> Result<Vec<u8>, Refusal> {
    if let Value::Object(o) = v
        && !stringable(b, o)
    {
        let m = format!(
            "Object of class {} could not be converted to string",
            String::from_utf8_lossy(&crate::types::given(b, v))
        );
        return Err(Refusal::throws(b"Error", m, line));
    }
    Ok(text(b, text_piece(b, v, line)?).into_owned())
}

/// An `?int` parameter: none where it is null.
fn maybe_int(b: &Blocks, v: Option<&Value>, line: u32) -> Result<Option<i64>, Refusal> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(&v) => int_arg(b, v, line).map(Some),
    }
}

/// A `bool` parameter that defaults to false.
fn flag(b: &Blocks, v: Option<&Value>, name: &str, line: u32) -> Result<bool, Refusal> {
    match v {
        None => Ok(false),
        Some(&v) => bool_arg(b, v, name, line),
    }
}

fn value_error(m: String, line: u32) -> Refusal {
    Refusal::throws(VALUE_ERROR, m, line)
}

/// What PHP throws for a search offset outside the haystack.
fn not_contained(name: &str, line: u32) -> Refusal {
    value_error(
        format!("{name}(): Argument #3 ($offset) must be contained in argument #1 ($haystack)"),
        line,
    )
}

/// Where `n` first starts in `h` at or after `from`.
fn find_from(h: &[u8], n: &[u8], from: usize) -> Option<usize> {
    if n.len() > h.len() {
        return None;
    }
    (from..=h.len() - n.len()).find(|&i| &h[i..i + n.len()] == n)
}

/// Two strings compared byte by byte: the difference of the first two bytes that differ, or else
/// -1, 0 or 1 as the first is shorter, as long or longer.
fn compared(x: &[u8], y: &[u8]) -> i64 {
    match x.iter().zip(y).find(|(p, q)| p != q) {
        Some((&p, &q)) => p as i64 - q as i64,
        None => x.len().cmp(&y.len()) as i64,
    }
}

/// Where a search starts: counted from the end where the offset is negative; none where that
/// lies outside the haystack.
fn start(len: usize, offset: i64) -> Option<usize> {
    let len = len as i64;
    let from = if offset < 0 { len + offset } else { offset };
    (0..=len).contains(&from).then_some(from as usize)
}

/// The bytes a window over a string of `len` bytes keeps, as `substr` cuts it: from the offset,
/// counted from the end where it is negative, for the length, or to the end, or up to that many
/// bytes before the end where it is negative.
fn window(len: usize, offset: i64, length: Option<i64>) -> (usize, usize) {
    let len = len as i64;
    let from = if offset < 0 {
        (len + offset).max(0)
    } else {
        offset.min(len)
    };
    let to = match length {
        None => len,
        Some(n) if n < 0 => (len + n).max(from),
        Some(n) => from.saturating_add(n).min(len),
    };
    (from as usize, to.max(from) as usize)
}

/// A new array of strings, each under its key or, where none, the next int key; let go again
/// where one cannot be written.
fn listed(b: &mut Blocks, items: Vec<(Option<Key>, Vec<u8>)>, line: u32) -> Result<Value, Refusal> {
    let list = b.new_array(b.current_block());
    for (k, s) in items {
        let v = made(b, s);
        let written = match k {
            Some(k) => b.set(list, k, v, line),
            None => b.push(list, v, line).map(|_| ()),
        };
        if let Err(r) = written {
            b.release_temp(Value::Array(list));
            return Err(r);
        }
    }
    Ok(Value::Array(list))
}

/// Where a search found its needle, or false.
fn found(at: Option<usize>) -> Value {
    at.map_or(Value::Bool(false), |i| Value::Int(i as i64))
}

/// `strpos`'s kin: `stripos` folding case.
pub(super) fn stripos(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let h = bytes(b, args[0], line)?.to_ascii_lowercase();
    let n = bytes(b, args[1], line)?.to_ascii_lowercase();
    let offset = maybe_int(b, args.get(2), line)?.unwrap_or(0);
    let Some(from) = start(h.len(), offset) else {
        return Err(not_contained("stripos", line));
    };
    Ok(found(find_from(&h, &n, from)))
}

/// `strrpos` and `strripos`: where the needle last starts, at or after the offset, or where the
/// offset is negative at or before that many bytes from the end.
fn last(
    b: &mut Blocks,
    args: &[Value],
    name: &str,
    fold: bool,
    line: u32,
) -> Result<Value, Refusal> {
    let mut h = bytes(b, args[0], line)?;
    let mut n = bytes(b, args[1], line)?;
    if fold {
        h.make_ascii_lowercase();
        n.make_ascii_lowercase();
    }
    let offset = maybe_int(b, args.get(2), line)?.unwrap_or(0);
    let len = h.len();
    if start(len, offset).is_none() {
        return Err(not_contained(name, line));
    }
    // PHP's `strripos` never finds a needle of one byte past 0x7F.
    if fold && matches!(n[..], [c] if c > 0x7f) {
        return Ok(Value::Bool(false));
    }
    let (lo, hi) = if offset >= 0 {
        (offset as usize, len)
    } else {
        (0, (len as i64 + offset) as usize)
    };
    let Some(top) = len.checked_sub(n.len()).map(|t| t.min(hi)) else {
        return Ok(Value::Bool(false));
    };
    if top < lo {
        return Ok(Value::Bool(false));
    }
    Ok(found((lo..=top).rev().find(|&i| h[i..].starts_with(&n))))
}

pub(super) fn strrpos(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    last(b, args, "strrpos", false, line)
}

pub(super) fn strripos(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    last(b, args, "strripos", true, line)
}

/// `strstr`, `strchr` and `stristr`: the haystack from where the needle first starts, or the part
/// before it, or false.
fn from_first(
    b: &mut Blocks,
    args: &[Value],
    name: &str,
    fold: bool,
    line: u32,
) -> Result<Value, Refusal> {
    let h = bytes(b, args[0], line)?;
    let n = bytes(b, args[1], line)?;
    let before = flag(b, args.get(2), name, line)?;
    let at = if fold {
        find_from(&h.to_ascii_lowercase(), &n.to_ascii_lowercase(), 0)
    } else {
        find_from(&h, &n, 0)
    };
    Ok(match at {
        None => Value::Bool(false),
        Some(i) if before => made(b, h[..i].to_vec()),
        Some(i) => made(b, h[i..].to_vec()),
    })
}

pub(super) fn strstr(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    from_first(b, args, "strstr", false, line)
}

pub(super) fn strchr(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    from_first(b, args, "strchr", false, line)
}

pub(super) fn stristr(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    from_first(b, args, "stristr", true, line)
}

/// `strrchr($haystack, $needle, $before_needle)`: the haystack from the last of the needle's
/// first byte (a NUL where the needle is empty), or the part before it, or false.
pub(super) fn strrchr(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let h = bytes(b, args[0], line)?;
    let c = bytes(b, args[1], line)?.first().copied().unwrap_or(0);
    let before = flag(b, args.get(2), "strrchr", line)?;
    Ok(match h.iter().rposition(|&x| x == c) {
        None => Value::Bool(false),
        Some(i) if before => made(b, h[..i].to_vec()),
        Some(i) => made(b, h[i..].to_vec()),
    })
}

/// `strpbrk($string, $characters)`: the string from the first of the characters, or false.
pub(super) fn strpbrk(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let s = bytes(b, args[0], line)?;
    let chars = bytes(b, args[1], line)?;
    if chars.is_empty() {
        return Err(value_error(
            "strpbrk(): Argument #2 ($characters) must be a non-empty string".into(),
            line,
        ));
    }
    Ok(match s.iter().position(|c| chars.contains(c)) {
        None => Value::Bool(false),
        Some(i) => made(b, s[i..].to_vec()),
    })
}

/// `strspn` and `strcspn`: how many bytes the window of the string starts with that are among the
/// characters, or that are not.
fn span(b: &mut Blocks, args: &[Value], among: bool, line: u32) -> Result<Value, Refusal> {
    let s = bytes(b, args[0], line)?;
    let chars = bytes(b, args[1], line)?;
    let offset = maybe_int(b, args.get(2), line)?.unwrap_or(0);
    let length = maybe_int(b, args.get(3), line)?;
    let mut set = [false; 256];
    for &c in &chars {
        set[c as usize] = true;
    }
    let (from, to) = window(s.len(), offset, length);
    let n = s[from..to]
        .iter()
        .take_while(|&&c| set[c as usize] == among)
        .count();
    Ok(Value::Int(n as i64))
}

pub(super) fn strspn(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    span(b, args, true, line)
}

pub(super) fn strcspn(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    span(b, args, false, line)
}

/// `substr_count($haystack, $needle, $offset, $length)`: how many times the needle occurs in the
/// part of the haystack named, without overlapping.
pub(super) fn substr_count(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let h = bytes(b, args[0], line)?;
    let n = bytes(b, args[1], line)?;
    if n.is_empty() {
        return Err(value_error(
            "substr_count(): Argument #2 ($needle) must not be empty".into(),
            line,
        ));
    }
    let len = h.len() as i64;
    let mut from = maybe_int(b, args.get(2), line)?.unwrap_or(0);
    if from < 0 {
        from += len;
    }
    if !(0..=len).contains(&from) {
        return Err(not_contained("substr_count", line));
    }
    let to = match maybe_int(b, args.get(3), line)? {
        None => len,
        Some(mut l) => {
            if l < 0 {
                l += len - from;
            }
            if l < 0 || l > len - from {
                return Err(value_error(
                    "substr_count(): Argument #4 ($length) must be contained in argument #1 ($haystack)"
                        .into(),
                    line,
                ));
            }
            from + l
        }
    };
    let part = &h[from as usize..to as usize];
    let (mut count, mut i) = (0, 0);
    while let Some(p) = find_from(part, &n, i) {
        count += 1;
        i = p + n.len();
    }
    Ok(Value::Int(count))
}

/// `strcasecmp`, `strncmp` and `strncasecmp`: the two strings compared, as far as the length
/// where one is given, the ASCII capitals folded where `fold`.
fn cmp(
    b: &mut Blocks,
    args: &[Value],
    name: &str,
    fold: bool,
    line: u32,
) -> Result<Value, Refusal> {
    let mut x = bytes(b, args[0], line)?;
    let mut y = bytes(b, args[1], line)?;
    if let Some(&v) = args.get(2) {
        let n = int_arg(b, v, line)?;
        if n < 0 {
            return Err(value_error(
                format!("{name}(): Argument #3 ($length) must be greater than or equal to 0"),
                line,
            ));
        }
        let n = usize::try_from(n).unwrap_or(usize::MAX);
        x.truncate(n);
        y.truncate(n);
    }
    if fold {
        x.make_ascii_lowercase();
        y.make_ascii_lowercase();
    }
    Ok(Value::Int(compared(&x, &y)))
}

pub(super) fn strcasecmp(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    cmp(b, args, "strcasecmp", true, line)
}

pub(super) fn strncmp(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    cmp(b, args, "strncmp", false, line)
}

pub(super) fn strncasecmp(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    cmp(b, args, "strncasecmp", true, line)
}

/// `strnatcmp` and `strnatcasecmp`: runs of digits compared as numbers.
fn natural(b: &mut Blocks, args: &[Value], fold: bool, line: u32) -> Result<Value, Refusal> {
    let x = bytes(b, args[0], line)?;
    let y = bytes(b, args[1], line)?;
    Ok(Value::Int(crate::text::natural::compare(&x, &y, fold)))
}

pub(super) fn strnatcmp(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    natural(b, args, false, line)
}

pub(super) fn strnatcasecmp(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    natural(b, args, true, line)
}

/// `substr_compare($haystack, $needle, $offset, $length, $case_insensitive)`: the haystack from
/// the offset compared with the needle, as far as the length where one is given.
pub(super) fn substr_compare(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let h = bytes(b, args[0], line)?;
    let n = bytes(b, args[1], line)?;
    let offset = int_arg(b, args[2], line)?;
    let length = maybe_int(b, args.get(3), line)?;
    let fold = flag(b, args.get(4), "substr_compare", line)?;
    if length.is_some_and(|l| l < 0) {
        return Err(value_error(
            "substr_compare(): Argument #4 ($length) must be greater than or equal to 0".into(),
            line,
        ));
    }
    let len = h.len() as i64;
    let from = if offset < 0 {
        (len + offset).max(0)
    } else {
        offset
    };
    if from > len {
        return Err(not_contained("substr_compare", line));
    }
    let rest = &h[from as usize..];
    let (mut x, mut y) = (rest.to_vec(), n);
    if let Some(l) = length {
        let l = usize::try_from(l).unwrap_or(usize::MAX);
        x.truncate(l);
        y.truncate(l);
    }
    if fold {
        x.make_ascii_lowercase();
        y.make_ascii_lowercase();
    }
    Ok(Value::Int(compared(&x, &y)))
}

/// `str_split($string, $length)`: the string in pieces of the length, the last holding the rest.
pub(super) fn str_split(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let s = bytes(b, args[0], line)?;
    let n = maybe_int(b, args.get(1), line)?.unwrap_or(1);
    if n < 1 {
        return Err(value_error(
            "str_split(): Argument #2 ($length) must be greater than 0".into(),
            line,
        ));
    }
    let n = usize::try_from(n).unwrap_or(usize::MAX);
    // PHP makes room for every piece before it cuts any; each piece is a string of its own.
    let subject = matches!(args[0], Value::Str(Str::Made(_))).then_some(s.len());
    let count = s.len().div_ceil(n) as u64;
    let lens = || s.chunks(n).map(<[u8]>::len);
    let how = (subject, false, crate::block::Made::AtItsSize(count));
    b.pieces_made_fit_now("str_split", lens, how, args)
        .map_err(|o| o.refusal(line))?;
    let whole = (s.len() / n) as u64;
    let strings = Blocks::piece_bytes(n.min(s.len()), false)
        .saturating_mul(whole)
        .saturating_add(Blocks::piece_bytes(s.len() % n, false));
    b.pieces_fit_now(count, strings, None, args, line)?;
    let pieces = s.chunks(n).map(|p| (None, p.to_vec())).collect();
    listed(b, pieces, line)
}

pub(super) fn strrev(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let s = bytes(b, args[0], line)?;
    Ok(made(b, crate::strings::strrev(&s)))
}

pub(super) fn str_rot13(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let s = bytes(b, args[0], line)?;
    Ok(made(b, crate::text::codes::rot13(&s)))
}

/// `chop`, `rtrim` by another name.
pub(super) fn chop(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    trimmed(b, args, "chop", (false, true), line)
}

/// `join`, `implode` by another name.
pub(super) fn join(
    b: &mut Blocks,
    args: &[Value],
    out: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    implode(b, args, out, line)
}

/// `strtok($string, $token)`, or `strtok($token)` going on with the string the request last
/// started: the next run of bytes that are none of the token's, or false at the end.
pub(super) fn strtok(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let (string, token) = match args {
        [t] | [t, Value::Null] => (None, *t),
        [s, t] => (Some(*s), *t),
        _ => unreachable!("one or two arguments"),
    };
    let token = bytes(b, token, line)?;
    if let Some(s) = string {
        let s = bytes(b, s, line)?;
        *b.tokens() = Some((s, 0));
    }
    let mut set = [false; 256];
    for &c in &token {
        set[c as usize] = true;
    }
    let state = b.tokens();
    let Some((s, at)) = state else {
        return Err(Refusal::at(
            "strtok() going on with no string started, which PHP warns about",
            line,
        ));
    };
    if *at >= s.len() {
        return Ok(Value::Bool(false));
    }
    let from = *at + s[*at..].iter().take_while(|&&c| set[c as usize]).count();
    if from == s.len() {
        *state = None;
        return Ok(Value::Bool(false));
    }
    let to = from + s[from..].iter().take_while(|&&c| !set[c as usize]).count();
    let piece = s[from..to].to_vec();
    *at = (to + 1).min(s.len());
    Ok(made(b, piece))
}

/// `strtr($string, $from, $to)`, each byte of `$from` turned into the byte of `$to` at its place;
/// or `strtr($string, $replace_pairs)`, the longest key at each place replaced by its value.
pub(super) fn strtr(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let s = bytes(b, args[0], line)?;
    let out = match args {
        [_, Value::Array(a)] => {
            let mut pairs = Vec::new();
            for (k, v) in b.entries(*a) {
                let key = match k {
                    Key::Int(i) => i.to_string().into_bytes(),
                    Key::Str(k) => b.bytes(k).to_vec(),
                };
                pairs.push((key, bytes(b, v, line)?));
            }
            crate::strings::strtr_pairs(&s, &pairs).map_err(|f| f.refusal(line))?
        }
        [_, from, to] => {
            let from = bytes(b, *from, line)?;
            let to = bytes(b, *to, line)?;
            crate::strings::strtr_string(&s, &from, &to)
        }
        _ => unreachable!("the signature checks strtr's arguments"),
    };
    b.string_fits(out.len(), line)?;
    Ok(made(b, out))
}

/// The next element of an array walked beside another, if any is left.
struct Beside {
    values: std::vec::IntoIter<(Key, Value)>,
}

impl Beside {
    fn of(b: &Blocks, v: Value) -> Option<Beside> {
        match v {
            Value::Array(a) => Some(Beside {
                values: b.entries(a).into_iter(),
            }),
            _ => None,
        }
    }

    fn next(&mut self) -> Option<Value> {
        self.values.next().map(|(_, v)| v)
    }
}

/// One string with the bytes at the offset, for the length, replaced: the offset counted from the
/// end where negative, the length to the end where none, or up to that many bytes before the end
/// where negative, each held inside the string.
fn spliced(
    s: &[u8],
    with: &[u8],
    (offset, length): (i64, Option<i64>),
    most: usize,
    line: u32,
) -> Result<Vec<u8>, Refusal> {
    let len = s.len() as i64;
    let from = if offset < 0 {
        (len + offset).max(0)
    } else {
        offset.min(len)
    };
    let room = len - from;
    let n = match length {
        None => room,
        Some(l) if l < 0 => (room + l).max(0),
        Some(l) => l.min(room),
    };
    let (from, n) = (from as usize, n as usize);
    fits_room(s.len() - n + with.len(), most, line)?;
    let mut out = Vec::with_capacity(s.len() - n + with.len());
    out.extend_from_slice(&s[..from]);
    out.extend_from_slice(with);
    out.extend_from_slice(&s[from + n..]);
    Ok(out)
}

/// `substr_replace($string, $replace, $offset, $length)`: the part of the string at the offset,
/// for the length, replaced. Given an array of strings, each is replaced, taking the next of the
/// replacements, offsets and lengths that are arrays in turn: once one runs out, the empty
/// string, 0 and the whole string.
pub(super) fn substr_replace(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let (string, replace, offset) = (args[0], args[1], args[2]);
    let length = args.get(3).copied().unwrap_or(Value::Null);
    let Value::Array(strings) = string else {
        for (n, v) in [(3, offset), (4, length)] {
            if let Value::Array(_) = v {
                let param = if n == 3 { "offset" } else { "length" };
                return Err(Refusal::throws(
                    TYPE_ERROR,
                    format!(
                        "substr_replace(): Argument #{n} (${param}) cannot be an array when working on a single string"
                    ),
                    line,
                ));
            }
        }
        let s = bytes(b, string, line)?;
        let with = match Beside::of(b, replace) {
            Some(mut r) => match r.next() {
                Some(v) => bytes(b, v, line)?,
                None => Vec::new(),
            },
            None => bytes(b, replace, line)?,
        };
        let offset = int_arg(b, offset, line)?;
        let length = maybe_int(b, Some(&length), line)?;
        let out = spliced(&s, &with, (offset, length), b.string_room(), line)?;
        return Ok(made(b, out));
    };
    let mut withs = Beside::of(b, replace);
    let mut offsets = Beside::of(b, offset);
    let mut lengths = Beside::of(b, length);
    let mut items = Vec::new();
    for (k, v) in b.entries(strings) {
        let s = bytes(b, v, line)?;
        let with = match &mut withs {
            Some(r) => match r.next() {
                Some(v) => bytes(b, v, line)?,
                None => Vec::new(),
            },
            None => bytes(b, replace, line)?,
        };
        let at = match &mut offsets {
            Some(o) => match o.next() {
                Some(v) => to_int(b, v, line)?,
                None => 0,
            },
            None => int_arg(b, offset, line)?,
        };
        let n = match &mut lengths {
            Some(l) => match l.next() {
                Some(v) => Some(to_int(b, v, line)?),
                None => None,
            },
            None => maybe_int(b, Some(&length), line)?,
        };
        items.push((Some(k), spliced(&s, &with, (at, n), b.string_room(), line)?));
    }
    listed(b, items, line)
}

/// The subject with every occurrence of `search` replaced, left to right and without
/// overlapping, the ASCII capitals folded where `fold`; each one counted.
fn replace_all(
    subject: &[u8],
    (search, with): (&[u8], &[u8]),
    (fold, room): (bool, usize),
    count: &mut i64,
    line: u32,
) -> Result<Vec<u8>, Refusal> {
    let folded;
    let (hay, needle): (&[u8], Cow<'_, [u8]>) = if fold {
        folded = subject.to_ascii_lowercase();
        (&folded, Cow::Owned(search.to_ascii_lowercase()))
    } else {
        (subject, Cow::Borrowed(search))
    };
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(p) = find_from(hay, &needle, i) {
        out.extend_from_slice(&subject[i..p]);
        out.extend_from_slice(with);
        fits_room(out.len(), room, line)?;
        i = p + needle.len();
        *count += 1;
    }
    if i == 0 {
        return Ok(subject.to_vec());
    }
    out.extend_from_slice(&subject[i..]);
    fits_room(out.len(), room, line)?;
    Ok(out)
}

/// Whether a string of `len` bytes fits in `room`, the most the request's memory leaves one:
/// refused by name where it does not.
fn fits_room(len: usize, room: usize, line: u32) -> Result<(), Refusal> {
    if len > room {
        return Err(Refusal::at(
            format!(
                "a string of {len} bytes, past the {room} bytes the request's memory_limit leaves one"
            ),
            line,
        ));
    }
    Ok(())
}

/// `str_replace` and `str_ireplace` (`fold`): the subject, or each string of it, with each
/// search string replaced in turn by its replacement, and how many were replaced.
fn replaced(
    b: &mut Blocks,
    args: &[Value],
    name: &str,
    fold: bool,
    line: u32,
) -> Result<(Value, Value), Refusal> {
    let (search, replace, subject) = (args[0], args[1], args[2]);
    let mut pairs = Vec::new();
    match Beside::of(b, search) {
        Some(mut searches) => {
            let mut withs = Beside::of(b, replace);
            while let Some(s) = searches.next() {
                let s = bytes(b, s, line)?;
                let with = match &mut withs {
                    Some(r) => match r.next() {
                        Some(v) => bytes(b, v, line)?,
                        None => Vec::new(),
                    },
                    None => bytes(b, replace, line)?,
                };
                pairs.push((s, with));
            }
        }
        None => {
            if let Value::Array(_) = replace {
                return Err(Refusal::throws(
                    TYPE_ERROR,
                    format!(
                        "{name}(): Argument #2 ($replace) must be of type string when argument #1 ($search) is a string"
                    ),
                    line,
                ));
            }
            pairs.push((bytes(b, search, line)?, bytes(b, replace, line)?));
        }
    }
    let mut count = 0;
    let mut each = |b: &Blocks, v: Value| -> Result<Vec<u8>, Refusal> {
        let mut s = bytes(b, v, line)?;
        let room = b.string_room();
        for (search, with) in &pairs {
            if !search.is_empty() {
                s = replace_all(&s, (search, with), (fold, room), &mut count, line)?;
            }
        }
        Ok(s)
    };
    let r = match subject {
        Value::Array(a) => {
            let mut items = Vec::new();
            for (k, v) in b.entries(a) {
                items.push((Some(k), each(b, v)?));
            }
            listed(b, items, line)?
        }
        v => {
            let s = each(b, v)?;
            made(b, s)
        }
    };
    Ok((r, Value::Int(count)))
}

pub(super) fn str_replace(
    b: &mut Blocks,
    args: &[Value],
    line: u32,
) -> Result<(Value, Value), Refusal> {
    replaced(b, args, "str_replace", false, line)
}

pub(super) fn str_ireplace(
    b: &mut Blocks,
    args: &[Value],
    line: u32,
) -> Result<(Value, Value), Refusal> {
    replaced(b, args, "str_ireplace", true, line)
}
