// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Reading the Unicode tables read off the oracle (`tables.rs`): the sets `\p` names, the classes
//! under UCP, the caseless sets, and `\X`'s classes and joins.

use std::sync::OnceLock;

use super::tables::{
    FOLD_AT, FOLD_MEMBERS, GRAPHEME, GRAPHEME_JOIN, NAMES, NONE, RANGES, SET_AT, UCP,
};

/// A set of the tables, by its number.
pub(super) type SetId = u16;

/// Every set's ranges, each its first and last code point, decoded once.
fn decoded() -> &'static [Vec<(u32, u32)>] {
    static SETS: OnceLock<Vec<Vec<(u32, u32)>>> = OnceLock::new();
    SETS.get_or_init(|| {
        SET_AT
            .windows(2)
            .map(|w| {
                let mut next = 0u32;
                (w[0] as usize..w[1] as usize)
                    .map(|k| {
                        let lo = next + RANGES[2 * k];
                        let hi = lo + RANGES[2 * k + 1];
                        next = hi + 1;
                        (lo, hi)
                    })
                    .collect()
            })
            .collect()
    })
}

/// A set's ranges, in order.
pub(super) fn ranges(set: SetId) -> &'static [(u32, u32)] {
    &decoded()[set as usize]
}

/// Whether `c` is in a set's ranges.
pub(super) fn contains(ranges: &[(u32, u32)], c: u32) -> bool {
    ranges
        .binary_search_by(|&(lo, hi)| {
            if hi < c {
                std::cmp::Ordering::Less
            } else if lo > c {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// How a property name is asked for: bare, or as a script under `sc=` or `scx=`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    Bare,
    Script,
    Extensions,
}

/// The set a property name (as PCRE compares names) gives, if PCRE takes it.
pub(super) fn property(name: &str, asked: Asked) -> Option<SetId> {
    let i = NAMES.binary_search_by(|e| e.0.cmp(name)).ok()?;
    let (_, bare, script, extensions) = NAMES[i];
    let set = match asked {
        Asked::Bare => bare,
        Asked::Script => script,
        Asked::Extensions => extensions,
    };
    (set != NONE).then_some(set)
}

/// A class under UCP, by how a pattern writes it (`\w`, `[:alpha:]`): its set, and whether the
/// class is every code point outside it.
pub(super) fn ucp_class(key: &str) -> (SetId, bool) {
    let &(_, set, negated) = UCP
        .iter()
        .find(|e| e.0 == key)
        .expect("a class the tables hold");
    (set, negated)
}

/// Whether `c` is a word character under UCP.
pub(super) fn is_word(c: u32) -> bool {
    static WORD: OnceLock<SetId> = OnceLock::new();
    let set = *WORD.get_or_init(|| ucp_class("\\w").0);
    contains(ranges(set), c)
}

/// Whether `c` may start a group name under UTF, and whether it may continue one.
pub(super) fn name_char(c: u32) -> (bool, bool) {
    static SETS: OnceLock<(SetId, SetId)> = OnceLock::new();
    let &(letter, digit) = SETS.get_or_init(|| {
        let set = |n| property(n, Asked::Bare).expect("a property the tables hold");
        (set("l"), set("nd"))
    });
    let start = c == u32::from(b'_') || contains(ranges(letter), c);
    (start, start || contains(ranges(digit), c))
}

/// Each code point with another caseless member, in order, with its set.
fn fold_index() -> &'static [(u32, u32)] {
    static INDEX: OnceLock<Vec<(u32, u32)>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut v: Vec<(u32, u32)> = FOLD_AT
            .windows(2)
            .enumerate()
            .flat_map(|(k, w)| {
                FOLD_MEMBERS[w[0] as usize..w[1] as usize]
                    .iter()
                    .map(move |&c| (c, k as u32))
            })
            .collect();
        v.sort_unstable();
        v
    })
}

/// The caseless set of `c` under iu, `c` among it; empty where `c` has no other member.
pub(super) fn caseless_set(c: u32) -> &'static [u32] {
    let index = fold_index();
    match index.binary_search_by_key(&c, |e| e.0) {
        Ok(i) => {
            let k = index[i].1 as usize;
            &FOLD_MEMBERS[FOLD_AT[k] as usize..FOLD_AT[k + 1] as usize]
        }
        Err(_) => &[],
    }
}

/// The code points from `lo` to `hi` with another caseless member.
pub(super) fn caseless_within(lo: u32, hi: u32) -> impl Iterator<Item = u32> {
    let index = fold_index();
    let from = index.partition_point(|e| e.0 < lo);
    index[from..]
        .iter()
        .take_while(move |e| e.0 <= hi)
        .map(|e| e.0)
}

/// The members `c` matches caseless besides itself: under `r` only those on its side of 128, and
/// only those below `limit`.
pub(super) fn caseless_others(c: u32, restrict: bool, limit: u32) -> impl Iterator<Item = u32> {
    caseless_set(c)
        .iter()
        .copied()
        .filter(move |&d| d != c && d < limit && (!restrict || (d < 128) == (c < 128)))
}

/// Whether `c` and `d` match each other caseless.
pub(super) fn caseless_eq(c: u32, d: u32, restrict: bool) -> bool {
    c == d || caseless_others(c, restrict, u32::MAX).any(|x| x == d)
}

/// The scripts, each its set as Script and as Script_Extensions, with the places in that list of
/// the scripts a script run treats apart, and the decimal digits.
struct Scripts {
    list: Vec<(SetId, SetId)>,
    common: usize,
    inherited: usize,
    unknown: usize,
    han: usize,
    hiragana: usize,
    katakana: usize,
    hangul: usize,
    bopomofo: usize,
    digits: SetId,
}

/// A set of scripts, by their places in [`Scripts::list`].
type ScriptBits = [u64; 4];

fn scripts() -> &'static Scripts {
    static SCRIPTS: OnceLock<Scripts> = OnceLock::new();
    SCRIPTS.get_or_init(|| {
        let mut list: Vec<(SetId, SetId)> = Vec::new();
        for &(_, _, script, extensions) in &NAMES {
            if script != NONE && !list.iter().any(|e| e.0 == script) {
                list.push((script, extensions));
            }
        }
        assert!(list.len() <= 256, "the scripts fit their bits");
        let at = |name: &str| {
            let set = property(name, Asked::Script).expect("a script the tables hold");
            list.iter().position(|e| e.0 == set).unwrap()
        };
        Scripts {
            common: at("zyyy"),
            inherited: at("zinh"),
            unknown: at("zzzz"),
            han: at("hani"),
            hiragana: at("hira"),
            katakana: at("kana"),
            hangul: at("hang"),
            bopomofo: at("bopo"),
            digits: property("nd", Asked::Bare).expect("the decimal digits"),
            list,
        }
    })
}

fn set_bit(bits: &mut ScriptBits, k: usize) {
    bits[k / 64] |= 1 << (k % 64);
}

fn has_bit(bits: &ScriptBits, k: usize) -> bool {
    bits[k / 64] & (1 << (k % 64)) != 0
}

/// Which scripts Han may share a run with, once the run has met Han or one of them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Han {
    /// Begun with Han: any of the others may still join, and Hiragana, Katakana and Hangul
    /// alone leave it so.
    Pending,
    /// Han with Hiragana and Katakana.
    Japanese,
    /// Han with Bopomofo.
    Chinese,
    /// Han with Hangul.
    Korean,
}

/// What a script run requires of its next character.
#[derive(Clone, Copy)]
enum Run {
    /// Nothing yet: only Common, Inherited and digits so far.
    Unset,
    Han(Han),
    /// One script.
    Single(usize),
    /// One of a character's several scripts, those it shares with every one before it.
    List(ScriptBits),
}

impl Scripts {
    fn han_with(&self, s: usize) -> Option<Han> {
        if s == self.hiragana || s == self.katakana {
            Some(Han::Japanese)
        } else if s == self.bopomofo {
            Some(Han::Chinese)
        } else if s == self.hangul {
            Some(Han::Korean)
        } else {
            None
        }
    }

    fn han_allows(&self, h: Han, s: usize) -> bool {
        s == self.han
            || match h {
                Han::Pending => self.han_with(s).is_some(),
                Han::Japanese => s == self.hiragana || s == self.katakana,
                Han::Chinese => s == self.bopomofo,
                Han::Korean => s == self.hangul,
            }
    }

    /// What a run begun with Han becomes after a character of several scripts: the one of the
    /// three ways Han joins others that its scripts name, or as it was where they name more.
    fn han_after(&self, own: &ScriptBits) -> Option<Run> {
        let ways = [
            (
                Han::Japanese,
                has_bit(own, self.hiragana) || has_bit(own, self.katakana),
            ),
            (Han::Chinese, has_bit(own, self.bopomofo)),
            (Han::Korean, has_bit(own, self.hangul)),
        ];
        let named: Vec<Han> = ways.iter().filter(|w| w.1).map(|w| w.0).collect();
        match named.len() {
            0 => None,
            1 => Some(Run::Han(named[0])),
            _ => Some(Run::Han(Han::Pending)),
        }
    }

    /// The run a character of the one script `s` starts.
    fn start(&self, s: usize) -> Run {
        if s == self.han {
            Run::Han(Han::Pending)
        } else if let Some(h) = self.han_with(s) {
            Run::Han(h)
        } else {
            Run::Single(s)
        }
    }

    /// The run after a character, if it continues: `only` its one script where its Script is
    /// that and its Script_Extensions no more, `own` its Script_Extensions (Common and Inherited
    /// aside) otherwise.
    fn next(&self, run: Run, only: Option<usize>, own: &ScriptBits) -> Option<Run> {
        match (run, only) {
            (Run::Unset, Some(s)) => Some(self.start(s)),
            (Run::Unset, None) => Some(Run::List(*own)),
            (Run::Han(h), Some(s)) => {
                if !self.han_allows(h, s) {
                    None
                } else if h == Han::Pending && s == self.bopomofo {
                    Some(Run::Han(Han::Chinese))
                } else {
                    Some(run)
                }
            }
            (Run::Han(Han::Pending), None) => self.han_after(own),
            (Run::Han(h), None) => (0..256)
                .any(|k| has_bit(own, k) && self.han_allows(h, k))
                .then_some(run),
            (Run::Single(t), _) => has_bit(own, t).then_some(run),
            (Run::List(list), Some(s)) => has_bit(&list, s).then(|| self.start(s)),
            (Run::List(list), None) => {
                let mut both = list;
                for i in 0..4 {
                    both[i] &= own[i];
                }
                (both != [0; 4]).then_some(Run::List(both))
            }
        }
    }
}

/// Whether `text` (UTF-8, or bytes where not `utf`) is a script run, as PCRE reads one: every
/// character's scripts, Common and Inherited aside, agree with those before it (Han with
/// Hiragana and Katakana, with Bopomofo or with Hangul); every decimal digit is of one set of ten;
/// and a character of no script stands alone.
pub(super) fn script_run(text: &[u8], utf: bool) -> bool {
    let sc = scripts();
    let chars: Vec<u32> = if utf {
        String::from_utf8_lossy(text)
            .chars()
            .map(u32::from)
            .collect()
    } else {
        text.iter().map(|&b| u32::from(b)).collect()
    };
    let digits = ranges(sc.digits);
    let mut zero: Option<u32> = None;
    let mut run = Run::Unset;
    for &c in &chars {
        let i = digits.partition_point(|&(_, hi)| hi < c);
        if let Some(&(lo, hi)) = digits.get(i)
            && lo <= c
            && c <= hi
        {
            // A digit's set of ten starts at its zero.
            let z = lo + (c - lo) / 10 * 10;
            if zero.is_some_and(|x| x != z) {
                return false;
            }
            zero = Some(z);
        }
        let mut own: ScriptBits = [0; 4];
        let mut script = None;
        for (k, &(alone, extensions)) in sc.list.iter().enumerate() {
            if k != sc.common && k != sc.inherited && contains(ranges(extensions), c) {
                set_bit(&mut own, k);
            }
            if script.is_none() && contains(ranges(alone), c) {
                script = Some(k);
            }
        }
        if has_bit(&own, sc.unknown) {
            return chars.len() == 1;
        }
        if own == [0; 4] {
            continue;
        }
        let count: u32 = own.iter().map(|w| w.count_ones()).sum();
        let only = script.filter(|&s| count == 1 && has_bit(&own, s));
        match sc.next(run, only, &own) {
            Some(r) => run = r,
            None => return false,
        }
    }
    true
}

/// \X's class of `c`.
pub(super) fn grapheme_class(c: u32) -> u8 {
    let runs = GRAPHEME.len() / 2;
    // The last run starting at or before `c`.
    let (mut lo, mut hi) = (0usize, runs);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if GRAPHEME[2 * mid] <= c {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    GRAPHEME[2 * lo + 1] as u8
}

/// Whether \X joins a code point of class `next` to one of class `prev` before it.
pub(super) fn grapheme_joins(prev: u8, next: u8) -> bool {
    GRAPHEME_JOIN[prev as usize] & (1 << next) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_in_order() {
        assert!(NAMES.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn sets_decode_in_order() {
        for set in decoded() {
            assert!(set.windows(2).all(|w| w[0].1 < w[1].0));
            assert!(set.iter().all(|&(lo, hi)| lo <= hi && hi <= 0x10FFFF));
        }
    }
}
