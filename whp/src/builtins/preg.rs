// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The `preg_*` functions, on whp's own regex engine: matching, replacing, splitting, quoting and
//! filtering as PHP does them, with the error each call leaves for `preg_last_error`. A pattern
//! compiled once is kept, by its text, for the rest of the request. A pattern
//! PHP does not compile is one PHP warns about, so it is refused. The two that call a callback
//! back take their matches from here, and the machine calls the callback for each.

use std::sync::Arc;

use super::{TYPE_ERROR, VALUE_ERROR, int_arg, made, string_arg, text};
use crate::Refusal;
use crate::block::{Blocks, Home, Made};
use crate::pcre::{Captures, Regex, Stop, preg};
use crate::value::{ArrayRef, CellRef, Key, Str, Value, text_piece};

/// `preg_last_error()`'s codes whp can leave.
const INTERNAL_ERROR: i64 = 1;
const BAD_UTF8_ERROR: i64 = 4;
const BAD_UTF8_OFFSET_ERROR: i64 = 5;

/// `PREG_OFFSET_CAPTURE` and `PREG_UNMATCHED_AS_NULL`.
const OFFSET_CAPTURE: i64 = 256;
const UNMATCHED_AS_NULL: i64 = 512;
/// `preg_match_all`'s set order; 0 and 1 are its pattern order.
const SET_ORDER: i64 = 2;

/// The matches a callback replaces: in a list the array the callback is given for each, and
/// each one's span.
pub type Matched = (ArrayRef, Vec<(usize, usize)>);

/// The matches of `pattern` in `subject` a callback replaces, the first `limit` of them where
/// there is a limit, each match's array as `flags` asks. None where PHP's PCRE does not take the
/// subject, its error left for `preg_last_error()`.
pub fn callback_matches(
    b: &mut Blocks,
    (pattern, subject): (&[u8], &[u8]),
    limit: Option<usize>,
    flags: i64,
    line: u32,
) -> Result<Option<Matched>, Refusal> {
    if flags & !(OFFSET_CAPTURE | UNMATCHED_AS_NULL) != 0 {
        return Err(Refusal::at(
            "a preg_replace_callback() flag whp does not run",
            line,
        ));
    }
    let re = compiled(b, pattern, line)?;
    let how = (flags & OFFSET_CAPTURE != 0, flags & UNMATCHED_AS_NULL != 0);
    b.set_preg_error(0);
    if let Err(stop) = re.check(subject, 0) {
        b.set_preg_error(checked(stop, line)?);
        return Ok(None);
    }
    // The matches are an array whp makes, refused by name where it would not fit.
    let most = b.array_most();
    let past = |n: usize| b.array_past_text(n);
    let mut found = match preg::match_all(&re, subject, 0, most, &past) {
        Ok(found) => found,
        Err(stop) => {
            b.set_preg_error(checked(stop, line)?);
            return Ok(None);
        }
    };
    if let Some(n) = limit {
        found.truncate(n);
    }
    let home = b.current_block();
    let list = b.new_array(home);
    let mut spans = Vec::with_capacity(found.len());
    for m in &found {
        let one = match_array(b, home, (&re, subject), m, how, line)?;
        b.push(list, Value::Array(one), line)?;
        spans.push(m.groups[0].expect("a match's whole span"));
    }
    Ok(Some((list, spans)))
}

/// A pattern compiled, the one the request kept where it compiled this text before, or the
/// engine's refusal of it: a pattern PHP does not compile is one PHP warns about. Every match
/// is refused while the request holds a PCRE limit below PHP's default.
fn compiled(b: &mut Blocks, pattern: &[u8], line: u32) -> Result<Arc<Regex>, Refusal> {
    if let Some(name) = b.pcre_lowered {
        return Err(Refusal::at(
            format!(
                "a regex match under {name} below PHP's default, a limit PCRE counts and whp's engine does not"
            ),
            line,
        ));
    }
    if let Some(re) = b.kept_pattern(pattern) {
        return Ok(re);
    }
    let re = Arc::new(Regex::new(pattern).map_err(|stop| stopped(stop, line))?);
    b.keep_pattern(pattern, Arc::clone(&re));
    Ok(re)
}

/// The refusal of what the engine stopped at.
fn stopped(stop: Stop, line: u32) -> Refusal {
    match stop {
        Stop::Refused(why) if why.starts_with("a pattern PHP does not compile") => {
            Refusal::at(format!("{why}, which PHP warns about"), line)
        }
        Stop::Refused(why) => Refusal::at(why, line),
        Stop::BadUtf8 | Stop::BadUtf8Offset => {
            Refusal::at("a regex subject PHP's check would have stopped", line)
        }
    }
}

/// The error a subject's check leaves, or the refusal of what else stopped it.
fn checked(stop: Stop, line: u32) -> Result<i64, Refusal> {
    match stop {
        Stop::BadUtf8 => Ok(BAD_UTF8_ERROR),
        Stop::BadUtf8Offset => Ok(BAD_UTF8_OFFSET_ERROR),
        stop => Err(stopped(stop, line)),
    }
}

/// The bytes of an array's element where a `preg_*` function takes it as a string.
fn element_text(b: &Blocks, v: Value, line: u32) -> Result<Vec<u8>, Refusal> {
    Ok(text(b, text_piece(b, v, line)?).into_owned())
}

/// Writes `v` into the variable a call took by reference at position `n`, where it passed one.
fn write_back(b: &mut Blocks, cells: &[(u32, CellRef)], n: u32, v: Value) {
    match cells.iter().find(|&&(i, _)| i == n) {
        Some(&(_, c)) => {
            let old = b.hold_cell(c, v);
            b.release(old);
        }
        None => b.release(v),
    }
}

/// The block the variable taken by reference at position `n` lives in, or the call's own.
fn home_of(b: &Blocks, cells: &[(u32, CellRef)], n: u32) -> Home {
    match cells.iter().find(|&&(i, _)| i == n) {
        Some(&(_, c)) => b.cell_home(c),
        None => b.current_block(),
    }
}

/// A string of block `home`.
fn bytes_in(b: &mut Blocks, home: Home, s: &[u8]) -> Value {
    match s {
        [] => Value::Str(Str::Page(b"")),
        // PHP shares a string of one byte, holding nothing more for it.
        &[c] => Value::Str(crate::value::byte(c)),
        _ => Value::Str(b.adopt(home, s.to_vec())),
    }
}

/// A group's value as a match's array holds it: its text, or "" (null where `nulls`) where it is
/// unset; with its offset, -1 where unset, where `offsets`.
fn group_value(
    b: &mut Blocks,
    home: Home,
    s: &[u8],
    g: Option<(usize, usize)>,
    (offsets, nulls): (bool, bool),
    line: u32,
) -> Result<Value, Refusal> {
    let v = match g {
        Some((x, y)) => bytes_in(b, home, &s[x..y]),
        None if nulls => Value::Null,
        None => Value::Str(Str::Page(b"")),
    };
    if !offsets {
        return Ok(v);
    }
    let pair = b.new_array(home);
    b.push(pair, v, line)?;
    let at = g.map_or(-1, |(x, _)| x as i64);
    b.push(pair, Value::Int(at), line)?;
    Ok(Value::Array(pair))
}

/// The key of a match's array.
fn key_of(b: &mut Blocks, home: Home, re: &Regex, k: preg::Key) -> Key {
    match k {
        preg::Key::Group(g) => Key::Int(g as i64),
        preg::Key::Name(n) => {
            let name = re.names()[n].0.clone();
            Key::Str(b.adopt(home, name))
        }
    }
}

/// One match as `preg_match` and `preg_match_all`'s set order give it: its groups by number and
/// name, then its mark.
fn match_array(
    b: &mut Blocks,
    home: Home,
    (re, s): (&Regex, &[u8]),
    m: &Captures,
    how: (bool, bool),
    line: u32,
) -> Result<ArrayRef, Refusal> {
    let groups = preg::shown_groups(m, how.1);
    let a = b.new_array(home);
    for (k, g) in preg::keys(re, groups) {
        let key = key_of(b, home, re, k);
        let v = group_value(b, home, s, groups[g], how, line)?;
        b.set(a, key, v, line)?;
    }
    if let Some(mark) = &m.mark {
        let v = bytes_in(b, home, mark);
        b.set(a, Key::Str(Str::Page(b"MARK")), v, line)?;
    }
    Ok(a)
}

/// Every match as `preg_match_all`'s pattern order gives them: a list for each group, by number
/// and name, and the marks by the match they were met in.
fn columns(
    b: &mut Blocks,
    home: Home,
    (re, s): (&Regex, &[u8]),
    all: &[Captures],
    how: (bool, bool),
    line: u32,
) -> Result<ArrayRef, Refusal> {
    let a = b.new_array(home);
    for (k, g) in preg::column_keys(re) {
        let key = key_of(b, home, re, k);
        let col = b.new_array(home);
        for m in all {
            let v = group_value(b, home, s, m.groups.get(g).copied().flatten(), how, line)?;
            b.push(col, v, line)?;
        }
        b.set(a, key, Value::Array(col), line)?;
    }
    if all.iter().any(|m| m.mark.is_some()) {
        let marks = b.new_array(home);
        for (i, m) in all.iter().enumerate() {
            if let Some(mark) = &m.mark {
                let v = bytes_in(b, home, mark);
                b.set(marks, Key::Int(i as i64), v, line)?;
            }
        }
        b.set(a, Key::Str(Str::Page(b"MARK")), Value::Array(marks), line)?;
    }
    Ok(a)
}

/// `preg_match($pattern, $subject, &$matches, $flags, $offset)`.
pub(super) fn preg_match(
    b: &mut Blocks,
    args: &[Value],
    cells: &[(u32, CellRef)],
    line: u32,
) -> Result<Value, Refusal> {
    matching(b, args, cells, false, line)
}

/// `preg_match_all($pattern, $subject, &$matches, $flags, $offset)`.
pub(super) fn preg_match_all(
    b: &mut Blocks,
    args: &[Value],
    cells: &[(u32, CellRef)],
    line: u32,
) -> Result<Value, Refusal> {
    matching(b, args, cells, true, line)
}

/// `preg_match` and, where `all`, `preg_match_all`: the first match from the offset, or every
/// match, its groups written into `$matches`; false where the subject or the offset is one PHP's
/// PCRE does not take, with the error it leaves.
fn matching(
    b: &mut Blocks,
    args: &[Value],
    cells: &[(u32, CellRef)],
    all: bool,
    line: u32,
) -> Result<Value, Refusal> {
    let name = if all { "preg_match_all" } else { "preg_match" };
    let pattern = string_arg(b, args[0], line)?.into_owned();
    let s = string_arg(b, args[1], line)?.into_owned();
    let flags = match args.get(3) {
        Some(&v) => int_arg(b, v, line)?,
        None => 0,
    };
    let offset = match args.get(4) {
        Some(&v) => int_arg(b, v, line)?,
        None => 0,
    };
    let re = compiled(b, &pattern, line)?;
    let order = flags & 0xff;
    let order_ok = if all { order <= SET_ORDER } else { order == 0 };
    if !order_ok {
        return Err(Refusal::throws(
            VALUE_ERROR,
            format!("{name}(): Argument #4 ($flags) must be a PREG_* constant"),
            line,
        ));
    }
    if offset == i64::MIN {
        return Err(Refusal::throws(
            VALUE_ERROR,
            format!("{name}(): Argument #5 ($offset) must be greater than -9223372036854775808"),
            line,
        ));
    }
    let set_order = all && order == SET_ORDER;
    let how = (flags & OFFSET_CAPTURE != 0, flags & UNMATCHED_AS_NULL != 0);
    b.set_preg_error(0);
    let home = home_of(b, cells, 2);
    let offset = if offset < 0 {
        (s.len() as i64 + offset).max(0) as usize
    } else {
        offset as usize
    };
    if offset > s.len() {
        b.set_preg_error(INTERNAL_ERROR);
        let empty = b.new_array(home);
        write_back(b, cells, 2, Value::Array(empty));
        return Ok(Value::Bool(false));
    }
    if let Err(stop) = re.check(&s, offset) {
        b.set_preg_error(checked(stop, line)?);
        let empty = if all && !set_order {
            columns(b, home, (&re, &s), &[], how, line)?
        } else {
            b.new_array(home)
        };
        write_back(b, cells, 2, Value::Array(empty));
        return Ok(Value::Bool(false));
    }
    if !all {
        let found = re
            .find_at(&s, offset, Default::default())
            .map_err(|e| stopped(e, line))?;
        let shown = match &found {
            Some(m) => match_array(b, home, (&re, &s), m, how, line)?,
            None => b.new_array(home),
        };
        write_back(b, cells, 2, Value::Array(shown));
        return Ok(Value::Int(i64::from(found.is_some())));
    }
    if !cells.iter().any(|&(i, _)| i == 2) {
        // Only the count is wanted: no match is kept.
        let mut m = preg::Matches::new(&re, &s, offset);
        let mut n = 0i64;
        while m.next_match().map_err(|e| stopped(e, line))?.is_some() {
            n += 1;
        }
        return Ok(Value::Int(n));
    }
    let most = b.array_most();
    let past = |n: usize| b.array_past_text(n);
    let found = preg::match_all(&re, &s, offset, most, &past).map_err(|e| stopped(e, line))?;
    let plain = !set_order && re.groups() == 0 && how == (false, false);
    if plain && found.iter().all(|m| m.mark.is_none()) {
        let subject = matches!(args[1], Value::Str(Str::Made(_))).then_some(s.len());
        let lens = || {
            let at = |m: &Captures| m.groups.first().copied().flatten();
            found.iter().map(move |m| at(m).map_or(0, |(x, y)| y - x))
        };
        b.pieces_made_fit_now(
            "preg_match_all",
            lens,
            (subject, true, Made::Appended),
            args,
        )
        .map_err(|o| o.refusal(line))?;
    }
    // What PHP holds at least beside the outer array: each group's text, each match's array in
    // set order or each other group's column, and each offset's pair.
    let groups = found.first().map_or(1, |m| m.groups.len());
    let strings = found
        .iter()
        .flat_map(|m| m.groups.iter().flatten())
        .map(|&(x, y)| Blocks::piece_bytes(y - x, true))
        .fold(0u64, u64::saturating_add);
    // In set order a match's array holds the groups it shows; in pattern order every column a
    // value for each match.
    let shown = |m: &Captures| match set_order {
        true => preg::shown_groups(m, how.1).len(),
        false => groups,
    };
    let pair = match how.0 {
        true => Blocks::list_bytes(2),
        false => 0,
    };
    // What a match makes as it is met: its pairs, and its own array in set order.
    let made = |m: &Captures| {
        let own = match set_order {
            true => Blocks::list_bytes(shown(m)),
            false => 0,
        };
        pair.saturating_mul(shown(m) as u64).saturating_add(own)
    };
    let other_columns = match set_order {
        true => 0,
        false => Blocks::list_bytes(found.len()).saturating_mul(groups as u64 - 1),
    };
    let more = found
        .iter()
        .map(made)
        .fold(strings.saturating_add(other_columns), u64::saturating_add);
    let each = found.iter().map(made).min().unwrap_or(0);
    b.pieces_fit_now(found.len() as u64, more, Some(each), args, line)?;
    let shown = if set_order {
        let list = b.new_array(home);
        for m in &found {
            let one = match_array(b, home, (&re, &s), m, how, line)?;
            b.push(list, Value::Array(one), line)?;
        }
        list
    } else {
        columns(b, home, (&re, &s), &found, how, line)?
    };
    write_back(b, cells, 2, Value::Array(shown));
    Ok(Value::Int(found.len() as i64))
}

/// A pattern, a replacement or a subject as `preg_replace` takes it: one string, or an array's
/// elements, each with its key.
enum Given {
    One(Vec<u8>),
    Many(Vec<(Key, Value, Vec<u8>)>),
}

fn given(b: &Blocks, v: Value, line: u32) -> Result<Given, Refusal> {
    match v {
        Value::Array(a) => {
            let mut out = Vec::new();
            for (k, e) in b.entries(a) {
                let t = element_text(b, e, line)?;
                out.push((k, e, t));
            }
            Ok(Given::Many(out))
        }
        v => Ok(Given::One(string_arg(b, v, line)?.into_owned())),
    }
}

/// `preg_replace($pattern, $replacement, $subject, $limit, &$count)`.
pub(super) fn preg_replace(
    b: &mut Blocks,
    args: &[Value],
    cells: &[(u32, CellRef)],
    line: u32,
) -> Result<Value, Refusal> {
    replacing(b, args, cells, false, line)
}

/// `preg_filter($pattern, $replacement, $subject, $limit, &$count)`.
pub(super) fn preg_filter(
    b: &mut Blocks,
    args: &[Value],
    cells: &[(u32, CellRef)],
    line: u32,
) -> Result<Value, Refusal> {
    replacing(b, args, cells, true, line)
}

/// `preg_replace` and, where `filter`, `preg_filter`: each subject with every pattern's matches
/// replaced in turn, up to the limit for each; a subject PHP's PCRE does not take is null, or
/// left out of an array. `preg_filter` keeps only the subjects a pattern matched.
fn replacing(
    b: &mut Blocks,
    args: &[Value],
    cells: &[(u32, CellRef)],
    filter: bool,
    line: u32,
) -> Result<Value, Refusal> {
    let name = if filter {
        "preg_filter"
    } else {
        "preg_replace"
    };
    if matches!(args[1], Value::Array(_)) && !matches!(args[0], Value::Array(_)) {
        return Err(Refusal::throws(
            TYPE_ERROR,
            format!(
                "{name}(): Argument #1 ($pattern) must be of type array when argument #2 ($replacement) is an array, string given"
            ),
            line,
        ));
    }
    let patterns: Vec<Vec<u8>> = match given(b, args[0], line)? {
        Given::One(p) => vec![p],
        Given::Many(ps) => ps.into_iter().map(|(_, _, t)| t).collect(),
    };
    let replacements: Vec<Vec<preg::Part>> = match given(b, args[1], line)? {
        Given::One(r) => vec![preg::replacement(&r); patterns.len()],
        Given::Many(rs) => {
            let mut rs: Vec<_> = rs
                .into_iter()
                .map(|(_, _, t)| preg::replacement(&t))
                .collect();
            rs.resize(patterns.len(), Vec::new());
            rs
        }
    };
    let subjects = given(b, args[2], line)?;
    let limit = match args.get(3) {
        Some(&v) => int_arg(b, v, line)?,
        None => -1,
    };
    let limit = usize::try_from(limit).ok();
    let mut regexes: Vec<Option<Arc<Regex>>> = (0..patterns.len()).map(|_| None).collect();
    let mut count = 0usize;
    // One subject through every pattern: its text and whether a pattern matched, or none where
    // PHP's PCRE does not take it.
    let mut one = |b: &mut Blocks, s: Vec<u8>| -> Result<Option<(Vec<u8>, bool)>, Refusal> {
        let mut s = s;
        let mut matched = false;
        for (i, p) in patterns.iter().enumerate() {
            if regexes[i].is_none() {
                regexes[i] = Some(compiled(b, p, line)?);
            }
            let re = regexes[i].as_ref().expect("compiled");
            b.set_preg_error(0);
            match preg::replace(re, &s, &replacements[i], limit) {
                Ok((out, n)) => {
                    count += n;
                    matched |= n > 0;
                    s = out;
                }
                Err(stop) => {
                    b.set_preg_error(checked(stop, line)?);
                    return Ok(None);
                }
            }
        }
        Ok(Some((s, matched)))
    };
    let r = match subjects {
        Given::One(s) => match one(b, s)? {
            Some((out, matched)) if matched || !filter => made(b, out),
            _ => Value::Null,
        },
        Given::Many(subjects) => {
            let list = b.new_array(b.current_block());
            for (k, _, s) in subjects {
                if let Some((out, matched)) = one(b, s)?
                    && (matched || !filter)
                {
                    let v = made(b, out);
                    b.set(list, k, v, line)?;
                }
            }
            Value::Array(list)
        }
    };
    write_back(b, cells, 4, Value::Int(count as i64));
    Ok(r)
}

/// `preg_split($pattern, $subject, $limit, $flags)`: the pieces between the matches, false where
/// PHP's PCRE does not take the subject.
pub(super) fn preg_split(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let pattern = string_arg(b, args[0], line)?.into_owned();
    let s = string_arg(b, args[1], line)?.into_owned();
    let limit = match args.get(2) {
        Some(&v) => int_arg(b, v, line)?,
        None => -1,
    };
    let flags = match args.get(3) {
        Some(&v) => int_arg(b, v, line)?,
        None => 0,
    };
    let re = compiled(b, &pattern, line)?;
    let cut = preg::Cut {
        no_empty: flags & 1 != 0,
        delim: flags & 2 != 0,
    };
    let offsets = flags & 4 != 0;
    b.set_preg_error(0);
    let most = b.array_most();
    let pieces = match preg::split(&re, &s, limit, cut, most) {
        Ok(p) => p,
        Err(stop) => {
            b.set_preg_error(checked(stop, line)?);
            return Ok(Value::Bool(false));
        }
    };
    // Cut short past the room `memory_limit` leaves: PHP's fatal where the pieces so far make it
    // certain, refused otherwise.
    let short = pieces.len() > most;
    if !offsets {
        let subject = matches!(args[1], Value::Str(Str::Made(_))).then_some(s.len());
        let lens = || pieces.iter().map(|p| p.map_or(0, |(x, y)| y - x));
        b.pieces_made_fit_now("preg_split", lens, (subject, true, Made::Appended), args)
            .map_err(|o| o.refusal(line))?;
    }
    if short {
        return Err(Refusal::at(b.array_past_text(pieces.len()), line));
    }
    let strings = pieces
        .iter()
        .flatten()
        .map(|&(x, y)| Blocks::piece_bytes(y - x, true))
        .fold(0u64, u64::saturating_add);
    // With their offsets, each piece is a pair.
    let pairs = match offsets {
        true => Blocks::list_bytes(2).saturating_mul(pieces.len() as u64),
        false => 0,
    };
    let each = match offsets {
        true => Blocks::list_bytes(2),
        false => 0,
    };
    b.pieces_fit_now(
        pieces.len() as u64,
        strings.saturating_add(pairs),
        Some(each),
        args,
        line,
    )?;
    let home = b.current_block();
    let list = b.new_array(home);
    for p in pieces {
        let v = group_value(b, home, &s, p, (offsets, false), line)?;
        b.push(list, v, line)?;
    }
    Ok(Value::Array(list))
}

/// `preg_quote($str, $delimiter)`: the string with what a pattern reads as syntax escaped, and the
/// delimiter's first byte too.
pub(super) fn preg_quote(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let s = string_arg(b, args[0], line)?.into_owned();
    let delim = match args.get(1) {
        None | Some(Value::Null) => None,
        Some(&v) => string_arg(b, v, line)?.first().copied(),
    };
    Ok(made(b, preg::quote(&s, delim)))
}

/// `preg_grep($pattern, $array, $flags)`: the elements that match, or with `PREG_GREP_INVERT`
/// those that do not, with their keys; it stops at a subject PHP's PCRE does not take.
pub(super) fn preg_grep(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let pattern = string_arg(b, args[0], line)?.into_owned();
    let Value::Array(a) = args[1] else {
        return Err(Refusal::at(
            "preg_grep() given something other than an array",
            line,
        ));
    };
    let flags = match args.get(2) {
        Some(&v) => int_arg(b, v, line)?,
        None => 0,
    };
    let invert = flags & 1 != 0;
    let re = compiled(b, &pattern, line)?;
    b.set_preg_error(0);
    let list = b.new_array(b.current_block());
    // An element held by a reference elsewhere is kept as that reference.
    for (k, slot) in b.slots(a) {
        let v = b.deref(slot);
        let s = element_text(b, v, line)?;
        if let Err(stop) = re.check(&s, 0) {
            b.set_preg_error(checked(stop, line)?);
            break;
        }
        let found = re
            .find_at(&s, 0, Default::default())
            .map_err(|e| stopped(e, line))?;
        if found.is_some() != invert {
            let kept = super::arrays::taken_slot(b, slot);
            b.replace(list, k, kept, line)?;
        }
    }
    Ok(Value::Array(list))
}

/// `preg_last_error()`.
pub(super) fn preg_last_error(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    super::arity(args, 0, 0, "preg_last_error", line)?;
    Ok(Value::Int(b.preg_error()))
}

/// `preg_last_error_msg()`.
pub(super) fn preg_last_error_msg(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    super::arity(args, 0, 0, "preg_last_error_msg", line)?;
    let m: &'static [u8] = match b.preg_error() {
        0 => b"No error",
        BAD_UTF8_ERROR => b"Malformed UTF-8 characters, possibly incorrectly encoded",
        BAD_UTF8_OFFSET_ERROR => {
            b"The offset did not correspond to the beginning of a valid UTF-8 code point"
        }
        _ => b"Internal error",
    };
    Ok(Value::Str(Str::Page(m)))
}
