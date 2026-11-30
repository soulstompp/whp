// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The string functions that are an algorithm over bytes: distances and likenesses, phonetic
//! keys, the mail encodings, line breaking, translation, word and character counts, and C-style
//! escapes.

use super::{Fault, char_list};

/// `levenshtein($a, $b, $insertion_cost, $replacement_cost, $deletion_cost)`: the cheapest edit
/// of `a` into `b`.
pub(crate) fn levenshtein(a: &[u8], b: &[u8], insert: i64, replace: i64, delete: i64) -> i64 {
    if a.is_empty() {
        return (b.len() as i64).wrapping_mul(insert);
    }
    if b.is_empty() {
        return (a.len() as i64).wrapping_mul(delete);
    }
    let mut above: Vec<i64> = (0..=b.len() as i64)
        .map(|j| j.wrapping_mul(insert))
        .collect();
    let mut row = vec![0i64; b.len() + 1];
    for &ca in a {
        row[0] = above[0].wrapping_add(delete);
        for (j, &cb) in b.iter().enumerate() {
            let mut best = above[j].wrapping_add(if ca == cb { 0 } else { replace });
            let removed = above[j + 1].wrapping_add(delete);
            if removed < best {
                best = removed;
            }
            let inserted = row[j].wrapping_add(insert);
            if inserted < best {
                best = inserted;
            }
            row[j + 1] = best;
        }
        std::mem::swap(&mut above, &mut row);
    }
    above[b.len()]
}

/// The first longest common part of `a` and `b`: where it starts in each, and its length.
fn longest_common(a: &[u8], b: &[u8]) -> (usize, usize, usize) {
    let mut best = (0, 0, 0);
    for p in 0..a.len() {
        if a.len() - p <= best.2 {
            break;
        }
        for q in 0..b.len() {
            let n = a[p..]
                .iter()
                .zip(&b[q..])
                .take_while(|(x, y)| x == y)
                .count();
            if n > best.2 {
                best = (p, q, n);
            }
        }
    }
    best
}

/// `similar_text($a, $b, $percent)`: the bytes the two have in common, found as the first
/// longest common part and then the same on each side of it, and the percent that is of both.
pub(crate) fn similar_text(a: &[u8], b: &[u8]) -> (i64, f64) {
    let total = a.len() + b.len();
    if total == 0 {
        return (0, 0.0);
    }
    let mut same = 0usize;
    let mut work = vec![(a, b)];
    while let Some((x, y)) = work.pop() {
        let (p, q, n) = longest_common(x, y);
        if n == 0 {
            continue;
        }
        same += n;
        if p + n < x.len() && q + n < y.len() {
            work.push((&x[p + n..], &y[q + n..]));
        }
        if p > 0 && q > 0 {
            work.push((&x[..p], &y[..q]));
        }
    }
    (same as i64, same as f64 * 2.0 * 100.0 / total as f64)
}

/// Each letter's Soundex digit, `0` for those that take none.
const SOUNDEX: &[u8; 26] = b"01230120022455012623010202";

/// `soundex($string)`: the letter that starts it and the digits of the sounds after, four
/// characters in all; `0000` where it holds no letter.
pub(crate) fn soundex(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4);
    let mut last = 0u8;
    for &c in s {
        let c = c.to_ascii_uppercase();
        if !c.is_ascii_uppercase() {
            continue;
        }
        let code = SOUNDEX[(c - b'A') as usize];
        if out.is_empty() {
            out.push(c);
            last = code;
        } else if code != last {
            if code != b'0' {
                out.push(code);
            }
            last = code;
        }
        if out.len() == 4 {
            break;
        }
    }
    out.resize(4, b'0');
    out
}

/// Whether a letter is a vowel, for `metaphone`.
fn vowel(c: u8) -> bool {
    matches!(c, b'A' | b'E' | b'I' | b'O' | b'U')
}

/// Whether a letter makes `C`, `G` and `T` soft after it.
fn softens(c: u8) -> bool {
    matches!(c, b'E' | b'I' | b'Y')
}

/// `metaphone($string, $max_phonemes)`: the string up to its first NUL as Metaphone keys its
/// sound; where `max` is above 0, no sound is begun once there are `max`, though `X`, written
/// `KS`, may end one past it.
pub(crate) fn metaphone(s: &[u8], max: i64) -> Result<Vec<u8>, Fault> {
    if max < 0 {
        return Err(Fault::Value(
            "metaphone(): Argument #2 ($max_phonemes) must be greater than or equal to 0".into(),
        ));
    }
    let w: Vec<u8> = s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())].to_ascii_uppercase();
    let at = |i: usize| -> u8 {
        w.get(i)
            .copied()
            .filter(u8::is_ascii_uppercase)
            .unwrap_or(0)
    };
    let mut out = Vec::new();
    let full = |out: &Vec<u8>| max > 0 && out.len() as i64 >= max;
    let mut i = w.iter().position(u8::is_ascii_uppercase).unwrap_or(w.len());
    if i >= w.len() {
        return Ok(out);
    }
    match (at(i), at(i + 1)) {
        (b'A', b'E') => {
            out.push(b'E');
            i += 2;
        }
        (b'G' | b'K' | b'P', b'N') => {
            out.push(b'N');
            i += 2;
        }
        (b'W', b'R') => {
            out.push(b'R');
            i += 2;
        }
        (b'W', b'H') => {
            out.push(b'W');
            i += 2;
        }
        (b'W', n) if vowel(n) => {
            out.push(b'W');
            i += 1;
        }
        (b'X', _) => {
            out.push(b'S');
            i += 1;
        }
        (c, _) if vowel(c) => {
            out.push(c);
            i += 1;
        }
        _ => {}
    }
    while i < w.len() && !full(&out) {
        let c = w[i];
        if !c.is_ascii_uppercase() {
            i += 1;
            continue;
        }
        let prev = if i > 0 { at(i - 1) } else { 0 };
        if c == prev && c != b'C' {
            i += 1;
            continue;
        }
        let next = at(i + 1);
        let after = at(i + 2);
        let mut skip = 0;
        match c {
            b'B' => {
                if prev != b'M' {
                    out.push(b'B');
                }
            }
            b'C' => {
                if softens(next) {
                    if next == b'I' && after == b'A' {
                        out.push(b'X');
                    } else if prev != b'S' {
                        out.push(b'S');
                    }
                } else if next == b'H' {
                    out.push(b'X');
                    skip = 1;
                } else {
                    out.push(b'K');
                }
            }
            b'D' => {
                if next == b'G' && softens(after) {
                    out.push(b'J');
                    skip = 1;
                } else {
                    out.push(b'T');
                }
            }
            b'G' => {
                if next == b'H' {
                    // Silent where B, D or H stands three letters back, or H four back.
                    let back = |k: usize| if i >= k { w[i - k] } else { 0 };
                    if !(matches!(back(3), b'B' | b'D' | b'H') || back(4) == b'H') {
                        out.push(b'F');
                        skip = 1;
                    }
                } else if next == b'N' {
                    if !(after == 0 || (after == b'E' && at(i + 3) == b'D')) {
                        out.push(b'K');
                    }
                } else if softens(next) && prev != b'G' {
                    out.push(b'J');
                } else {
                    out.push(b'K');
                }
            }
            b'H' => {
                if vowel(next) && !matches!(prev, b'C' | b'G' | b'P' | b'S' | b'T') {
                    out.push(b'H');
                }
            }
            b'K' => {
                if prev != b'C' {
                    out.push(b'K');
                }
            }
            b'P' => {
                if next == b'H' {
                    out.push(b'F');
                } else {
                    out.push(b'P');
                }
            }
            b'Q' => out.push(b'K'),
            b'S' => {
                if next == b'I' && matches!(after, b'O' | b'A') {
                    out.push(b'X');
                } else if next == b'H' {
                    out.push(b'X');
                    skip = 1;
                } else {
                    out.push(b'S');
                }
            }
            b'T' => {
                if next == b'I' && matches!(after, b'O' | b'A') {
                    out.push(b'X');
                } else if next == b'H' {
                    out.push(b'0');
                    skip = 1;
                } else if !(next == b'C' && after == b'H') {
                    out.push(b'T');
                }
            }
            b'V' => out.push(b'F'),
            b'W' | b'Y' => {
                if vowel(next) {
                    out.push(c);
                }
            }
            b'X' => {
                out.push(b'K');
                out.push(b'S');
            }
            b'Z' => out.push(b'S'),
            b'F' | b'J' | b'L' | b'M' | b'N' | b'R' => out.push(c),
            _ => {}
        }
        i += 1 + skip;
    }
    Ok(out)
}

const UPPER_HEX: &[u8; 16] = b"0123456789ABCDEF";

/// `quoted_printable_encode($string)`: the string in RFC 2045's quoted-printable form, its lines
/// broken softly before 76 characters, never inside a character of UTF-8 where it can be helped;
/// a byte from 0xF5 up never breaks a line.
pub(crate) fn quoted_printable_encode(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3);
    let mut line = 0usize;
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c == b'\r' && s.get(i + 1) == Some(&b'\n') {
            out.extend_from_slice(b"\r\n");
            i += 2;
            line = 0;
            continue;
        }
        let before_cr = c == b' ' && s.get(i + 1) == Some(&b'\r');
        if c.is_ascii_control() || c >= 0x7f || c == b'=' || before_cr {
            line += 3;
            // A byte of UTF-8 breaks the line where the rest of its character would not fit.
            let room = match c {
                0x00..=0x7f => line > 75,
                0x80..=0xdf => line + 3 > 75,
                0xe0..=0xef => line + 6 > 75,
                0xf0..=0xf4 => line + 9 > 75,
                _ => false,
            };
            if room {
                out.extend_from_slice(b"=\r\n");
                line = 3;
            }
            out.extend_from_slice(&[
                b'=',
                UPPER_HEX[(c >> 4) as usize],
                UPPER_HEX[(c & 15) as usize],
            ]);
        } else {
            line += 1;
            if line > 75 {
                out.extend_from_slice(b"=\r\n");
                line = 1;
            }
            out.push(c);
        }
        i += 1;
    }
    out
}

fn hex_value(c: u8) -> Option<u8> {
    (c as char).to_digit(16).map(|d| d as u8)
}

/// `quoted_printable_decode($string)`: each `=XX` as its byte, and each soft line break, `=` and
/// the line's end, taken out; the string ends at its first NUL.
pub(crate) fn quoted_printable_decode(s: &[u8]) -> Vec<u8> {
    let s = &s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())];
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i] != b'=' {
            out.push(s[i]);
            i += 1;
            continue;
        }
        if let (Some(h), Some(l)) = (
            s.get(i + 1).and_then(|&c| hex_value(c)),
            s.get(i + 2).and_then(|&c| hex_value(c)),
        ) {
            out.push(h << 4 | l);
            i += 3;
            continue;
        }
        let mut k = i + 1;
        while k < s.len() && matches!(s[k], b' ' | b'\t') {
            k += 1;
        }
        if k >= s.len() {
            i = k;
        } else if s[k] == b'\r' && s.get(k + 1) == Some(&b'\n') {
            i = k + 2;
        } else if s[k] == b'\n' || s[k] == b'\r' {
            i = k + 1;
        } else {
            out.push(b'=');
            i += 1;
        }
    }
    out
}

/// One six-bit group as uuencode writes it.
fn uu_char(c: u8) -> u8 {
    if c & 63 == 0 { b'`' } else { (c & 63) + b' ' }
}

/// `convert_uuencode($string)`: the string uuencoded, 45 bytes a line.
pub(crate) fn convert_uuencode(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 4 / 3 + s.len() / 45 * 2 + 8);
    for chunk in s.chunks(45) {
        out.push(uu_char(chunk.len() as u8));
        for g in chunk.chunks(3) {
            let a = g[0];
            let b = g.get(1).copied().unwrap_or(0);
            let c = g.get(2).copied().unwrap_or(0);
            out.push(uu_char(a >> 2));
            out.push(uu_char(a << 4 | b >> 4));
            out.push(uu_char(b << 2 | c >> 6));
            out.push(uu_char(c));
        }
        out.push(b'\n');
    }
    out.extend_from_slice(b"`\n");
    out
}

/// `convert_uudecode($string)`: the bytes a uuencoded string holds, line by line: a line's first
/// character gives its length, a line shorter than 45 bytes is the last, and the byte after a
/// full line is passed over as its end. An empty string, or a line shorter than its length says,
/// is the warning PHP prints.
pub(crate) fn convert_uudecode(s: &[u8]) -> Result<Vec<u8>, Fault> {
    let bad = || Fault::Warns("convert_uudecode() of a string that is not uuencoded".into());
    let dec = |c: u8| c.wrapping_sub(b' ') & 63;
    let mut out = Vec::new();
    if s.is_empty() {
        return Err(bad());
    }
    let mut i = 0;
    while let Some(&lc) = s.get(i) {
        let n = dec(lc) as usize;
        i += 1;
        if n == 0 {
            break;
        }
        let chars = n.div_ceil(3) * 4;
        if i + chars > s.len() {
            return Err(bad());
        }
        let mut line = Vec::with_capacity(chars / 4 * 3);
        for g in s[i..i + chars].chunks(4) {
            let (a, b, c, d) = (dec(g[0]), dec(g[1]), dec(g[2]), dec(g[3]));
            line.push(a << 2 | b >> 4);
            line.push(b << 4 | c >> 2);
            line.push(c << 6 | d);
        }
        line.truncate(n);
        out.extend_from_slice(&line);
        i += chars;
        if n < 45 {
            break;
        }
        i += 1;
    }
    Ok(out)
}

/// `nl2br($string, $use_xhtml)`: a `<br />` (or `<br>`) before each line break, `\r\n` and
/// `\n\r` each one break.
pub(crate) fn nl2br(s: &[u8], xhtml: bool) -> Vec<u8> {
    let br: &[u8] = if xhtml { b"<br />" } else { b"<br>" };
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c == b'\r' || c == b'\n' {
            out.extend_from_slice(br);
            out.push(c);
            let pair = if c == b'\r' { b'\n' } else { b'\r' };
            if s.get(i + 1) == Some(&pair) {
                out.push(pair);
                i += 1;
            }
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// `wordwrap($string, $width, $break, $cut_long_words)`: the string broken at spaces into lines
/// of at most `width`, a word longer than that cut where `cut` is set.
pub(crate) fn wordwrap(s: &[u8], width: i64, brk: &[u8], cut: bool) -> Result<Vec<u8>, Fault> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    if brk.is_empty() {
        return Err(Fault::Value(
            "wordwrap(): Argument #3 ($break) must not be empty".into(),
        ));
    }
    if width == 0 && cut {
        return Err(Fault::Value(
            "wordwrap(): Argument #4 ($cut_long_words) cannot be true when argument #2 ($width) is 0"
                .into(),
        ));
    }
    let past = |current: usize, start: usize| (current - start) as i64 >= width;
    if brk.len() == 1 && !cut {
        let mut out = s.to_vec();
        let (mut start, mut space) = (0usize, 0usize);
        for current in 0..s.len() {
            if s[current] == brk[0] {
                start = current + 1;
                space = current + 1;
            } else if s[current] == b' ' {
                if past(current, start) {
                    out[current] = brk[0];
                    start = current + 1;
                }
                space = current;
            } else if past(current, start) && start != space {
                out[space] = brk[0];
                start = space + 1;
            }
        }
        return Ok(out);
    }
    let mut out = Vec::with_capacity(s.len() + s.len() / 4 * brk.len());
    let (mut start, mut space) = (0usize, 0usize);
    let mut current = 0;
    while current < s.len() {
        if s[current] == brk[0] && s[current..].starts_with(brk) {
            out.extend_from_slice(&s[start..current + brk.len()]);
            current += brk.len() - 1;
            start = current + 1;
            space = current + 1;
        } else if s[current] == b' ' {
            if past(current, start) {
                out.extend_from_slice(&s[start..current]);
                out.extend_from_slice(brk);
                start = current + 1;
            }
            space = current;
        } else if past(current, start) && cut && start >= space {
            out.extend_from_slice(&s[start..current]);
            out.extend_from_slice(brk);
            start = current;
            space = current;
        } else if past(current, start) && start < space {
            out.extend_from_slice(&s[start..space]);
            out.extend_from_slice(brk);
            start = space + 1;
            space = start;
        }
        current += 1;
    }
    if start != current {
        out.extend_from_slice(&s[start..current]);
    }
    Ok(out)
}

/// `chunk_split($string, $length, $separator)`: the string in pieces of `length`, each followed
/// by the separator.
pub(crate) fn chunk_split(s: &[u8], length: i64, end: &[u8]) -> Result<Vec<u8>, Fault> {
    if length < 1 {
        return Err(Fault::Value(
            "chunk_split(): Argument #2 ($length) must be greater than 0".into(),
        ));
    }
    let length = length as u64;
    if length > s.len() as u64 {
        let mut out = s.to_vec();
        out.extend_from_slice(end);
        return Ok(out);
    }
    let length = length as usize;
    let mut out = Vec::with_capacity(s.len() + s.len().div_ceil(length) * end.len());
    for piece in s.chunks(length) {
        out.extend_from_slice(piece);
        out.extend_from_slice(end);
    }
    Ok(out)
}

/// `strtr($string, $from, $to)`: each byte of `from` turned into the byte of `to` at its place,
/// as far as the shorter goes.
pub(crate) fn strtr_string(s: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let n = from.len().min(to.len());
    if n == 0 {
        return s.to_vec();
    }
    let mut map: [u8; 256] = std::array::from_fn(|i| i as u8);
    for i in 0..n {
        map[from[i] as usize] = to[i];
    }
    s.iter().map(|&c| map[c as usize]).collect()
}

/// `strtr($string, $replace_pairs)`: at each place the longest key that starts there replaced by
/// its value, and the search going on after it. A later pair with the same key replaces an
/// earlier one; an empty key is the warning PHP prints.
pub(crate) fn strtr_pairs(s: &[u8], pairs: &[(Vec<u8>, Vec<u8>)]) -> Result<Vec<u8>, Fault> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    let mut map: std::collections::HashMap<&[u8], &[u8]> = std::collections::HashMap::new();
    let (mut shortest, mut longest) = (usize::MAX, 0);
    for (k, v) in pairs {
        if k.is_empty() {
            return Err(Fault::Warns("strtr() with an empty key".into()));
        }
        map.insert(k, v);
        shortest = shortest.min(k.len());
        longest = longest.max(k.len());
    }
    if map.is_empty() {
        return Ok(s.to_vec());
    }
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    'at: while i < s.len() {
        let top = longest.min(s.len() - i);
        if top >= shortest {
            for n in (shortest..=top).rev() {
                if let Some(v) = map.get(&s[i..i + n]) {
                    out.extend_from_slice(v);
                    i += n;
                    continue 'at;
                }
            }
        }
        out.push(s[i]);
        i += 1;
    }
    Ok(out)
}

/// What `str_word_count` gives, by its format.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Words {
    /// Format 0: how many words.
    Count(i64),
    /// Format 1: the words.
    List(Vec<Vec<u8>>),
    /// Format 2: each word by the offset it starts at.
    Offsets(Vec<(i64, Vec<u8>)>),
}

/// `str_word_count($string, $format, $characters)`: the words of the string, a word being ASCII
/// letters, `'`, `-` and the bytes `characters` names; neither `'` nor `-` starts the string's
/// first word and no `-` ends its last, unless `characters` names it.
pub(crate) fn str_word_count(
    s: &[u8],
    format: i64,
    characters: Option<&[u8]>,
) -> Result<Words, Fault> {
    if !(0..=2).contains(&format) {
        return Err(Fault::Value(
            "str_word_count(): Argument #2 ($format) must be a valid format value".into(),
        ));
    }
    let extra = match characters {
        Some(c) if !s.is_empty() => char_list(c, "str_word_count")?,
        _ => [false; 256],
    };
    let word = |c: u8| c.is_ascii_alphabetic() || extra[c as usize] || c == b'\'' || c == b'-';
    let mut p = 0;
    let mut end = s.len();
    if let Some(&c) = s.first()
        && ((c == b'\'' && !extra[b'\'' as usize]) || (c == b'-' && !extra[b'-' as usize]))
    {
        p = 1;
    }
    if end > 0 && s[end - 1] == b'-' && !extra[b'-' as usize] {
        end -= 1;
    }
    let mut found: Vec<(usize, usize)> = Vec::new();
    while p < end {
        let start = p;
        while p < end && word(s[p]) {
            p += 1;
        }
        if p > start {
            found.push((start, p));
        } else {
            p += 1;
        }
    }
    Ok(match format {
        0 => Words::Count(found.len() as i64),
        1 => Words::List(found.iter().map(|&(a, b)| s[a..b].to_vec()).collect()),
        _ => Words::Offsets(
            found
                .iter()
                .map(|&(a, b)| (a as i64, s[a..b].to_vec()))
                .collect(),
        ),
    })
}

/// `ucwords($string, $separators)`: the string with its first byte and each byte after a
/// separator in ASCII upper case.
pub(crate) fn ucwords(s: &[u8], separators: &[u8]) -> Result<Vec<u8>, Fault> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    let set = char_list(separators, "ucwords")?;
    let mut out = s.to_vec();
    if let Some(first) = out.first_mut() {
        *first = first.to_ascii_uppercase();
    }
    for i in 1..out.len() {
        if set[out[i - 1] as usize] {
            out[i] = out[i].to_ascii_uppercase();
        }
    }
    Ok(out)
}

/// What `count_chars` gives, by its mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CountChars {
    /// Modes 0 to 2: each byte with its count.
    Counts(Vec<(u8, i64)>),
    /// Modes 3 and 4: the bytes, in order.
    Bytes(Vec<u8>),
}

/// `count_chars($string, $mode)`: how often each byte occurs (mode 0), only those that do (1)
/// or do not (2), or the bytes that do (3) or do not (4).
pub(crate) fn count_chars(s: &[u8], mode: i64) -> Result<CountChars, Fault> {
    if !(0..=4).contains(&mode) {
        return Err(Fault::Value(
            "count_chars(): Argument #2 ($mode) must be between 0 and 4 (inclusive)".into(),
        ));
    }
    let mut counts = [0i64; 256];
    for &c in s {
        counts[c as usize] += 1;
    }
    let all = (0..=255u8).map(|c| (c, counts[c as usize]));
    Ok(match mode {
        0 => CountChars::Counts(all.collect()),
        1 => CountChars::Counts(all.filter(|&(_, n)| n > 0).collect()),
        2 => CountChars::Counts(all.filter(|&(_, n)| n == 0).collect()),
        3 => CountChars::Bytes(all.filter(|&(_, n)| n > 0).map(|(c, _)| c).collect()),
        _ => CountChars::Bytes(all.filter(|&(_, n)| n == 0).map(|(c, _)| c).collect()),
    })
}

/// `addcslashes($string, $characters)`: each byte `characters` names behind a backslash, those
/// outside printable ASCII as C writes them.
pub(crate) fn addcslashes(s: &[u8], characters: &[u8]) -> Result<Vec<u8>, Fault> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    let set = char_list(characters, "addcslashes")?;
    let mut out = Vec::with_capacity(s.len());
    for &c in s {
        if !set[c as usize] {
            out.push(c);
            continue;
        }
        out.push(b'\\');
        if (32..=126).contains(&c) {
            out.push(c);
            continue;
        }
        match c {
            b'\n' => out.push(b'n'),
            b'\t' => out.push(b't'),
            b'\r' => out.push(b'r'),
            7 => out.push(b'a'),
            11 => out.push(b'v'),
            8 => out.push(b'b'),
            12 => out.push(b'f'),
            _ => out.extend_from_slice(&[b'0' + (c >> 6), b'0' + (c >> 3 & 7), b'0' + (c & 7)]),
        }
    }
    Ok(out)
}

/// `stripcslashes($string)`: each C escape read as the byte it names, and every other backslash
/// taken off the byte after it.
pub(crate) fn stripcslashes(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i] != b'\\' || i + 1 >= s.len() {
            out.push(s[i]);
            i += 1;
            continue;
        }
        i += 1;
        match s[i] {
            b'n' => out.push(b'\n'),
            b't' => out.push(b'\t'),
            b'r' => out.push(b'\r'),
            b'a' => out.push(7),
            b'v' => out.push(11),
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'x' if s.get(i + 1).and_then(|&c| hex_value(c)).is_some() => {
                let mut v = 0u8;
                let mut k = 0;
                while k < 2
                    && let Some(d) = s.get(i + 1).and_then(|&c| hex_value(c))
                {
                    v = v << 4 | d;
                    i += 1;
                    k += 1;
                }
                out.push(v);
            }
            b'0'..=b'7' => {
                let mut v = 0u32;
                let mut k = 0;
                while k < 3
                    && let Some(&c @ b'0'..=b'7') = s.get(i)
                {
                    v = v * 8 + u32::from(c - b'0');
                    i += 1;
                    k += 1;
                }
                out.push(v as u8);
                continue;
            }
            c => out.push(c),
        }
        i += 1;
    }
    out
}

/// `quotemeta($string)`: a backslash before each of `. \ + * ? [ ^ ] $ ( )`.
pub(crate) fn quotemeta(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for &c in s {
        if matches!(
            c,
            b'.' | b'\\' | b'+' | b'*' | b'?' | b'[' | b'^' | b']' | b'$' | b'(' | b')'
        ) {
            out.push(b'\\');
        }
        out.push(c);
    }
    out
}

/// `strrev($string)`: the bytes in the other order.
pub(crate) fn strrev(s: &[u8]) -> Vec<u8> {
    s.iter().rev().copied().collect()
}
