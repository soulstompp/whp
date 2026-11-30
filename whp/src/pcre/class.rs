// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Character sets: the classes `[...]`, the escapes `\d \w \s \h \v` and their negations, the
//! POSIX classes and the Unicode properties, as PHP's PCRE reads them: with its default (C locale)
//! tables, and under UCP with Unicode's, as read off the oracle.

use super::unicode::{self, SetId};

/// A set of characters: bytes, or code points under UTF.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Set {
    /// Members below 256 (below 128 under UTF, where the ranges hold the rest).
    pub bits: [u64; 4],
    /// Members from 128 up, under UTF: in order, apart from each other.
    pub ranges: Vec<(u32, u32)>,
    pub negated: bool,
    /// Whether a CR or an LF is written as a member.
    pub crlf: bool,
    /// The ranges and properties the pattern writes, counted toward its compiled size.
    pub written: u32,
}

/// The class escapes and POSIX classes, before negation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Named {
    Digit,
    Word,
    Space,
    HSpace,
    VSpace,
    Alpha,
    Alnum,
    Blank,
    Cntrl,
    Graph,
    Print,
    Punct,
    Upper,
    Lower,
    XDigit,
    Ascii,
}

impl Named {
    /// The POSIX class of that name.
    pub(super) fn posix(name: &[u8]) -> Option<Named> {
        Some(match name {
            b"alpha" => Named::Alpha,
            b"digit" => Named::Digit,
            b"alnum" => Named::Alnum,
            b"space" => Named::Space,
            b"blank" => Named::Blank,
            b"cntrl" => Named::Cntrl,
            b"graph" => Named::Graph,
            b"print" => Named::Print,
            b"punct" => Named::Punct,
            b"upper" => Named::Upper,
            b"lower" => Named::Lower,
            b"xdigit" => Named::XDigit,
            b"word" => Named::Word,
            b"ascii" => Named::Ascii,
            _ => return None,
        })
    }

    /// Whether the byte `b` is a member, by the C locale's tables.
    pub(super) fn has_byte(self, b: u8) -> bool {
        match self {
            Named::Digit => b.is_ascii_digit(),
            Named::Word => b.is_ascii_alphanumeric() || b == b'_',
            Named::Space => matches!(b, 0x09..=0x0D | 0x20),
            Named::HSpace => matches!(b, 0x09 | 0x20 | 0xA0),
            Named::VSpace => matches!(b, 0x0A..=0x0D | 0x85),
            Named::Alpha => b.is_ascii_alphabetic(),
            Named::Alnum => b.is_ascii_alphanumeric(),
            Named::Blank => matches!(b, 0x09 | 0x20),
            Named::Cntrl => b < 0x20 || b == 0x7F,
            Named::Graph => (0x21..=0x7E).contains(&b),
            Named::Print => (0x20..=0x7E).contains(&b),
            Named::Punct => b.is_ascii_punctuation(),
            Named::Upper => b.is_ascii_uppercase(),
            Named::Lower => b.is_ascii_lowercase(),
            Named::XDigit => b.is_ascii_hexdigit(),
            Named::Ascii => b < 0x80,
        }
    }

    /// The members from 128 up under UTF that need no table: the fixed lists of `\h` and `\v`.
    fn high_ranges(self) -> &'static [(u32, u32)] {
        match self {
            Named::HSpace => &[
                (0xA0, 0xA0),
                (0x1680, 0x1680),
                (0x180E, 0x180E),
                (0x2000, 0x200A),
                (0x202F, 0x202F),
                (0x205F, 0x205F),
                (0x3000, 0x3000),
            ],
            Named::VSpace => &[(0x85, 0x85), (0x2028, 0x2029)],
            _ => &[],
        }
    }

    /// Whether the class reads Unicode's tables when the pattern reads Unicode properties (UCP).
    fn ucp_table(self) -> bool {
        !matches!(self, Named::HSpace | Named::VSpace | Named::Ascii)
    }

    /// The class under UCP as the tables name it: by its escape, or as a POSIX class.
    fn ucp_key(self, posix: bool) -> &'static str {
        match (self, posix) {
            (Named::Digit, false) => "\\d",
            (Named::Word, false) => "\\w",
            (Named::Space, false) => "\\s",
            (Named::Digit, true) => "[:digit:]",
            (Named::Word, true) => "[:word:]",
            (Named::Space, true) => "[:space:]",
            (Named::Alpha, _) => "[:alpha:]",
            (Named::Alnum, _) => "[:alnum:]",
            (Named::Blank, _) => "[:blank:]",
            (Named::Cntrl, _) => "[:cntrl:]",
            (Named::Graph, _) => "[:graph:]",
            (Named::Print, _) => "[:print:]",
            (Named::Punct, _) => "[:punct:]",
            (Named::Upper, _) => "[:upper:]",
            (Named::Lower, _) => "[:lower:]",
            (Named::XDigit, _) => "[:xdigit:]",
            (Named::HSpace | Named::VSpace | Named::Ascii, _) => "",
        }
    }
}

/// How a set is being built: the pattern's mode where the set is written.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mode {
    pub utf: bool,
    pub ucp: bool,
    pub caseless: bool,
    pub restrict: bool,
    /// `(?aD)`, `(?aS)`, `(?aW)`, `(?aP)`: the classes kept to ASCII under UCP.
    pub ascii_digit: bool,
    pub ascii_space: bool,
    pub ascii_word: bool,
    pub ascii_posix: bool,
}

impl Mode {
    fn named_ucp(&self, n: Named, posix: bool) -> bool {
        if !self.ucp || !n.ucp_table() {
            return false;
        }
        if posix && self.ascii_posix {
            return false;
        }
        match n {
            Named::Digit => !self.ascii_digit,
            Named::Space => !self.ascii_space,
            Named::Word => !self.ascii_word,
            _ => true,
        }
    }
}

/// A set being built, before case closure and negation.
pub(super) struct Builder {
    /// The members case closure reaches: the characters and ranges written, and the classes
    /// of the C locale.
    set: Set,
    /// The members case closure leaves as they are: what Unicode's tables give.
    plain_bits: [u64; 4],
    plain: Vec<(u32, u32)>,
    mode: Mode,
}

fn bit(bits: &mut [u64; 4], b: u32) {
    bits[(b >> 6) as usize] |= 1 << (b & 63);
}

fn has(bits: &[u64; 4], b: u32) -> bool {
    bits[(b >> 6) as usize] & (1 << (b & 63)) != 0
}

/// The code points outside `ranges` (in order).
fn outside(ranges: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut next = 0;
    for &(lo, hi) in ranges {
        if lo > next {
            out.push((next, lo - 1));
        }
        next = hi + 1;
    }
    if next <= 0x10FFFF {
        out.push((next, 0x10FFFF));
    }
    out
}

/// Ranges put in order and joined where they touch.
fn merged(mut v: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
    v.sort_unstable();
    let mut out: Vec<(u32, u32)> = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        match out.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

impl Builder {
    pub(super) fn new(mode: Mode) -> Builder {
        Builder {
            set: Set::default(),
            plain_bits: [0; 4],
            plain: Vec::new(),
            mode,
        }
    }

    fn low_limit(&self) -> u32 {
        if self.mode.utf { 128 } else { 256 }
    }

    /// Adds the characters `lo..=hi`.
    pub(super) fn range(&mut self, lo: u32, hi: u32) {
        if (lo..=hi).contains(&10) || (lo..=hi).contains(&13) {
            self.set.crlf = true;
        }
        let limit = self.low_limit();
        for c in lo..=hi.min(limit - 1) {
            bit(&mut self.set.bits, c);
        }
        if hi >= limit {
            self.set.ranges.push((lo.max(limit), hi));
            self.set.written += 1;
        }
    }

    /// Adds the members of a set of the tables, or every code point outside it.
    fn table(&mut self, set: SetId, negated: bool) {
        let ranges = unicode::ranges(set);
        let members = if negated {
            outside(ranges)
        } else {
            ranges.to_vec()
        };
        let limit = self.low_limit();
        for &(lo, hi) in &members {
            for c in lo..=hi.min(limit - 1) {
                bit(&mut self.plain_bits, c);
            }
            if self.mode.utf && hi >= limit {
                self.plain.push((lo.max(limit), hi));
            }
        }
        self.set.written += 1;
    }

    /// Adds a Unicode property, or every code point outside it (`\p`, `\P`).
    pub(super) fn property(&mut self, set: SetId, negated: bool) {
        self.table(set, negated);
    }

    /// Adds a named class, or its complement.
    pub(super) fn named(&mut self, n: Named, negated: bool, posix: bool) {
        if self.mode.named_ucp(n, posix) {
            let (set, outside) = unicode::ucp_class(n.ucp_key(posix));
            self.table(set, outside != negated);
            return;
        }
        let limit = self.low_limit();
        // Caseless, a class closes over case before it is negated.
        let closed = self.mode.caseless;
        let member =
            |b: u8| n.has_byte(b) || (closed && b.is_ascii_alphabetic() && n.has_byte(b ^ 0x20));
        for b in 0..limit {
            if member(b as u8) != negated {
                bit(&mut self.set.bits, b);
            }
        }
        if !self.mode.utf {
            return;
        }
        // UTF without UCP: from 128 up only the fixed lists are members.
        let high = n.high_ranges();
        self.set.written += high.len() as u32 + u32::from(negated);
        if !negated {
            self.set.ranges.extend_from_slice(high);
        } else {
            let mut from = 0x80;
            for &(lo, hi) in high {
                if lo > from {
                    self.set.ranges.push((from, lo - 1));
                }
                from = hi + 1;
            }
            self.set.ranges.push((from, 0x10FFFF));
        }
    }

    /// The finished set: case closure applied, then negation.
    pub(super) fn finish(mut self, negated: bool) -> Set {
        if self.mode.caseless {
            if self.mode.utf || self.mode.ucp {
                self.close_unicode();
            } else {
                let mut closed = self.set.bits;
                for c in 0..128 {
                    let b = c as u8;
                    if has(&self.set.bits, c) && b.is_ascii_alphabetic() {
                        bit(&mut closed, (b ^ 0x20) as u32);
                    }
                }
                self.set.bits = closed;
            }
        }
        for i in 0..4 {
            self.set.bits[i] |= self.plain_bits[i];
        }
        let mut ranges = std::mem::take(&mut self.set.ranges);
        ranges.append(&mut self.plain);
        self.set.ranges = merged(ranges);
        self.set.negated = negated;
        self.set.crlf &= !negated;
        self.set
    }

    /// Closes the members case closure reaches over Unicode's caseless sets: every member's set
    /// joins the class.
    fn close_unicode(&mut self) {
        let limit = if self.mode.utf { 0x110000 } else { 256 };
        let restrict = self.mode.restrict;
        let low = self.low_limit();
        let mut add = Vec::new();
        for c in 0..low {
            if has(&self.set.bits, c) {
                add.extend(unicode::caseless_others(c, restrict, limit));
            }
        }
        for &(lo, hi) in &self.set.ranges {
            for c in unicode::caseless_within(lo, hi) {
                add.extend(unicode::caseless_others(c, restrict, limit));
            }
        }
        for c in add {
            if c < low {
                bit(&mut self.set.bits, c);
            } else {
                self.set.ranges.push((c, c));
                self.set.written += 1;
            }
        }
    }
}

impl Set {
    /// Whether `c` (a byte, or a code point under UTF) is a member.
    pub(super) fn test(&self, c: u32, utf: bool) -> bool {
        let inside = if c < 128 || !utf {
            c < 256 && has(&self.bits, c)
        } else {
            unicode::contains(&self.ranges, c)
        };
        inside != self.negated
    }

    /// The bytes that can begin a member, for the start of a match; None where any byte can.
    pub(super) fn first_bytes(&self, utf: bool) -> Option<[u64; 4]> {
        if self.negated {
            return None;
        }
        let mut bits = [0u64; 4];
        for c in 0..256u32 {
            if has(&self.bits, c) && (!utf || c < 128) {
                bit(&mut bits, c);
            }
        }
        if utf {
            for &(lo, hi) in &self.ranges {
                for lead in lead_bytes(lo, hi) {
                    bit(&mut bits, lead as u32);
                }
            }
        }
        Some(bits)
    }
}

/// The lead bytes of the UTF-8 encodings of `lo..=hi` (all from 128 up).
fn lead_bytes(lo: u32, hi: u32) -> std::ops::RangeInclusive<u8> {
    let enc = |c: u32| -> u8 {
        let mut buf = [0u8; 4];
        char::from_u32(c)
            .map(|ch| ch.encode_utf8(&mut buf).as_bytes()[0])
            .unwrap_or(0xED)
    };
    // The lead byte grows with the code point, so every lead between the ends is reached.
    enc(lo)..=enc(hi.min(0x10FFFF))
}
