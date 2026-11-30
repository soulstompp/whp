// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `str_getcsv`'s fields and the line `fputcsv` writes.

use super::{Arg, Failed, is_space, too_long};

/// The three bytes a CSV line is read and written with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dialect {
    pub separator: u8,
    pub enclosure: u8,
    /// None where the escape is the empty string, which turns it off.
    pub escape: Option<u8>,
}

/// The dialect a call's three strings give, or PHP's error where one is not a byte: `name` is
/// the function's, and `first` the number of its separator argument.
pub(crate) fn dialect(
    name: &str,
    first: usize,
    separator: &[u8],
    enclosure: &[u8],
    escape: &[u8],
) -> Result<Dialect, Failed> {
    let one = |s: &[u8], n: usize, what: &str| match s {
        [b] => Ok(*b),
        _ => Err(Failed::value_error(format!(
            "{name}(): Argument #{n} (${what}) must be a single character"
        ))),
    };
    let separator = one(separator, first, "separator")?;
    let enclosure = one(enclosure, first + 1, "enclosure")?;
    let escape = match escape {
        [] => None,
        [b] => Some(*b),
        _ => {
            return Err(Failed::value_error(format!(
                "{name}(): Argument #{} ($escape) must be empty or a single character",
                first + 2
            )));
        }
    };
    Ok(Dialect {
        separator,
        enclosure,
        escape,
    })
}

/// A line's end: `\r\n`, `\n` or `\r`, where `s` ends in one.
fn without_end(s: &[u8]) -> &[u8] {
    s.strip_suffix(b"\r\n")
        .or_else(|| s.strip_suffix(b"\n"))
        .or_else(|| s.strip_suffix(b"\r"))
        .unwrap_or(s)
}

/// The fields of one line, as `str_getcsv` reads them: None for the one field of a string that
/// is empty or only a line's end. A field in an enclosure that is never closed runs to the end of
/// the string, its line's end and all.
pub(crate) fn parse(whole: &[u8], d: Dialect) -> Vec<Option<Vec<u8>>> {
    let s = without_end(whole);
    if s.is_empty() {
        return vec![None];
    }
    let mut fields = Vec::new();
    let mut i = 0;
    loop {
        let mut j = i;
        while j < s.len() && is_space(s[j]) && s[j] != d.separator {
            j += 1;
        }
        let mut field = Vec::new();
        if j < s.len() && s[j] == d.enclosure {
            let mut k = j + 1;
            let closed = loop {
                let Some(&c) = whole.get(k) else { break false };
                if d.escape == Some(c) && c != d.enclosure {
                    field.push(c);
                    if let Some(&n) = whole.get(k + 1) {
                        field.push(n);
                    }
                    k += 2;
                    continue;
                }
                if c == d.enclosure {
                    if whole.get(k + 1) == Some(&d.enclosure) {
                        field.push(c);
                        k += 2;
                        continue;
                    }
                    k += 1;
                    break true;
                }
                field.push(c);
                k += 1;
            };
            if !closed {
                fields.push(Some(field));
                break;
            }
            while k < s.len() && s[k] != d.separator {
                field.push(s[k]);
                k += 1;
            }
            i = k;
        } else {
            let end = s[i..]
                .iter()
                .position(|&c| c == d.separator)
                .map_or(s.len(), |p| i + p);
            field.extend_from_slice(without_end(&s[i..end]));
            i = end;
        }
        fields.push(Some(field));
        if i >= s.len() {
            break;
        }
        i += 1;
    }
    fields
}

/// The line `fputcsv` writes for `fields`, `eol` after it.
pub(crate) fn line(fields: &[Arg], d: Dialect, eol: &[u8]) -> Result<Vec<u8>, Failed> {
    let mut out = Vec::new();
    for (n, field) in fields.iter().enumerate() {
        if n > 0 {
            out.push(d.separator);
        }
        let mut text = Vec::new();
        field.text(&mut text)?;
        let enclose = text.iter().any(|&c| {
            c == d.separator
                || c == d.enclosure
                || Some(c) == d.escape
                || matches!(c, b'\n' | b'\r' | b'\t' | b' ')
        });
        if !enclose {
            out.extend_from_slice(&text);
            continue;
        }
        out.push(d.enclosure);
        let mut escaped = false;
        for &c in &text {
            if Some(c) == d.escape {
                escaped = true;
            } else if escaped {
                escaped = false;
            } else if c == d.enclosure {
                out.push(c);
            }
            out.push(c);
        }
        out.push(d.enclosure);
        too_long(out.len(), super::MOST)?;
    }
    out.extend_from_slice(eol);
    too_long(out.len(), super::MOST)?;
    Ok(out)
}
