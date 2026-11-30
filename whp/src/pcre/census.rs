// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The engine's census: every case of `tests/pcre/census.out`, PHP's answers through
//! `preg_match_all` with `PREG_SET_ORDER | PREG_OFFSET_CAPTURE | PREG_UNMATCHED_AS_NULL` from the
//! case's offset, and over the whole subject through `preg_replace`, `preg_split` (twice) and
//! `preg_quote`, each run on the engine the way those functions run PCRE and compared.

use super::preg::{self, Cut};
use super::{Regex, Stop};

/// The replacement every case's `preg_replace` writes.
const REPLACEMENT: &[u8] = b"[$0|$1|\\2|${3}]";

/// One case as PHP answered it.
struct Case {
    feature: String,
    number: u32,
    pattern: Vec<u8>,
    subject: Vec<u8>,
    offset: usize,
    warnings: Vec<String>,
    answer: Answer,
    /// `preg_replace`'s, `preg_split`'s, `preg_split`'s with a limit and no empty pieces, and
    /// `preg_quote`'s answers, as the census writes them.
    replace: String,
    split: String,
    splitn: String,
    quote: String,
}

#[derive(Debug, PartialEq, Eq)]
enum Answer {
    /// preg_match_all returned false, with `preg_last_error_msg()`.
    False(String),
    /// Every match: its keys in PHP's order, each `Some((offset, length))` or None, and the mark.
    Matches(Vec<Match>),
}

type Keys = Vec<(String, Option<(usize, usize)>)>;
type Match = (Keys, Option<Vec<u8>>);

fn unescape(v: &str) -> Vec<u8> {
    let v = v.strip_prefix('=').expect("a value after =");
    let b = v.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && b.get(i + 1) == Some(&b'x') {
            out.push(u8::from_str_radix(&v[i + 2..i + 4], 16).unwrap());
            i += 4;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

/// A value as the census page's `esc()` writes it.
fn escape(s: &[u8]) -> String {
    let mut o = String::from("=");
    for &b in s {
        if b > 0x20 && b < 0x7F && b != 0x5C {
            o.push(b as char);
        } else {
            o.push_str(&format!("\\x{b:02x}"));
        }
    }
    o
}

/// PHP's `crc32()`.
fn crc32(s: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in s {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xEDB8_8320
            } else {
                c >> 1
            };
        }
    }
    !c
}

/// A string as the census page's `long()` writes it.
fn long(s: &[u8]) -> String {
    if s.len() > 1024 {
        format!("~{},{}", s.len(), crc32(s))
    } else {
        escape(s)
    }
}

fn read() -> Vec<Case> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/pcre/census.out");
    let text = std::fs::read_to_string(path).expect("tests/pcre/census.out");
    let mut cases = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let (feature, number) = {
            let rest = line.strip_prefix("case ").expect("a case");
            let (f, n) = rest.rsplit_once(' ').unwrap();
            (String::from_utf8(unescape(f)).unwrap(), n.parse().unwrap())
        };
        let field = |l: Option<&str>, name: &str| -> String {
            l.unwrap()
                .strip_prefix(name)
                .unwrap()
                .strip_prefix(' ')
                .unwrap()
                .to_string()
        };
        let pattern = unescape(&field(lines.next(), "pattern"));
        let subject = unescape(&field(lines.next(), "subject"));
        let offset = field(lines.next(), "offset").parse().unwrap();
        let mut warnings = Vec::new();
        let mut matches = Vec::new();
        let mut answer = None;
        let (mut replace, mut split, mut splitn, mut quote) =
            (String::new(), String::new(), String::new(), String::new());
        for l in lines.by_ref() {
            if l == "end" {
                break;
            }
            if let Some(w) = l.strip_prefix("warning ") {
                warnings.push(String::from_utf8_lossy(&unescape(w)).into_owned());
            } else if let Some(r) = l.strip_prefix("replace ") {
                replace = r.to_string();
            } else if let Some(r) = l.strip_prefix("splitn") {
                splitn = r.to_string();
            } else if let Some(r) = l.strip_prefix("split") {
                split = r.to_string();
            } else if let Some(r) = l.strip_prefix("quote ") {
                quote = r.to_string();
            } else if let Some(r) = l.strip_prefix("result ") {
                if let Some(msg) = r.strip_prefix("false ") {
                    answer = Some(Answer::False(String::from_utf8(unescape(msg)).unwrap()));
                }
            } else if let Some(m) = l.strip_prefix("match") {
                let mut keys = Vec::new();
                let mut mark = None;
                for tok in m.split(' ').filter(|t| !t.is_empty()) {
                    if let Some(v) = tok.strip_prefix("!mark") {
                        mark = Some(unescape(v));
                        continue;
                    }
                    let (k, v) = tok.split_once('=').unwrap();
                    let key = String::from_utf8(unescape(&format!("={k}"))).unwrap();
                    let value = if v == "-" {
                        None
                    } else {
                        let (o, l) = v.split_once(',').unwrap();
                        Some((o.parse().unwrap(), l.parse().unwrap()))
                    };
                    keys.push((key, value));
                }
                matches.push((keys, mark));
            }
        }
        let answer = answer.unwrap_or(Answer::Matches(matches));
        cases.push(Case {
            feature,
            number,
            pattern,
            subject,
            offset,
            warnings,
            answer,
            replace,
            split,
            splitn,
            quote,
        });
    }
    cases
}

/// The keys of one match as PHP's array holds them, each with its span as offset and length.
fn php_keys(re: &Regex, groups: &[Option<(usize, usize)>]) -> Keys {
    let span = |g: &Option<(usize, usize)>| g.map(|(a, b)| (a, b.saturating_sub(a)));
    preg::keys(re, groups)
        .into_iter()
        .map(|(k, g)| {
            let key = match k {
                preg::Key::Group(n) => n.to_string(),
                preg::Key::Name(n) => String::from_utf8(re.names()[n].0.clone()).unwrap(),
            };
            (key, span(&groups[g]))
        })
        .collect()
}

/// What whp gives for one of a case's questions: PHP's answer as the census writes it, or a
/// refusal.
#[derive(Debug, PartialEq, Eq)]
enum Given<T> {
    Answer(T),
    Refused(String),
}

/// The census's words for the error a subject's check leaves.
fn error_text(stop: &Stop) -> Option<&'static str> {
    match stop {
        Stop::BadUtf8 => Some("Malformed UTF-8 characters, possibly incorrectly encoded"),
        Stop::BadUtf8Offset => {
            Some("The offset did not correspond to the beginning of a valid UTF-8 code point")
        }
        Stop::Refused(_) => None,
    }
}

/// `preg_match_all` over the engine.
fn run_match(re: &Regex, c: &Case) -> Given<Answer> {
    if let Err(stop) = re.check(&c.subject, c.offset) {
        return match error_text(&stop) {
            Some(m) => Given::Answer(Answer::False(m.into())),
            None => Given::Refused(format!("{stop:?}")),
        };
    }
    match preg::match_all(re, &c.subject, c.offset, usize::MAX, &|n| n.to_string()) {
        Ok(all) => Given::Answer(Answer::Matches(
            all.iter()
                .map(|m| (php_keys(re, &m.groups), m.mark.clone()))
                .collect(),
        )),
        Err(Stop::Refused(why)) => Given::Refused(why),
        Err(e) => panic!("a match that stops with {e:?}"),
    }
}

/// A failure the way the census writes it, or a refusal.
fn failed(stop: Stop) -> Given<String> {
    match error_text(&stop) {
        Some(m) => Given::Answer(format!("false {}", escape(m.as_bytes()))),
        None => match stop {
            Stop::Refused(why) => Given::Refused(why),
            _ => unreachable!(),
        },
    }
}

/// `preg_replace` over the engine, as the census line writes it.
fn run_replace(re: &Regex, c: &Case) -> Given<String> {
    let parts = preg::replacement(REPLACEMENT);
    match preg::replace(re, &c.subject, &parts, None) {
        Ok((out, n)) => Given::Answer(format!("{n} {}", long(&out))),
        Err(stop) => failed(stop),
    }
}

/// `preg_split` over the engine, as the census line writes it.
fn run_split(re: &Regex, c: &Case, limit: i64, cut: Cut) -> Given<String> {
    match preg::split(re, &c.subject, limit, cut, usize::MAX) {
        Ok(pieces) => Given::Answer(
            pieces
                .iter()
                .map(|p| match p {
                    Some((a, b)) => format!(" {a},{}", b - a),
                    None => " -1,0".to_string(),
                })
                .collect(),
        ),
        Err(stop) => match failed(stop) {
            Given::Answer(a) => Given::Answer(format!(" {a}")),
            r => r,
        },
    }
}

/// `preg_quote` over the engine, and its pattern matched over the subject, as the census line
/// writes them.
fn run_quote(c: &Case) -> Given<String> {
    let q = preg::quote(&c.subject, Some(b'/'));
    let mut pattern = b"/".to_vec();
    pattern.extend_from_slice(&q);
    pattern.push(b'/');
    let re = match Regex::new(&pattern) {
        Ok(re) => re,
        Err(Stop::Refused(why)) => return Given::Refused(why),
        Err(e) => panic!("a compile that stops with {e:?}"),
    };
    match re.find_at(&c.subject, 0, Default::default()) {
        Ok(Some(m)) => {
            let (a, b) = m.groups[0].unwrap();
            Given::Answer(format!("1 {a},{} {}", b - a, long(&q)))
        }
        Ok(None) => Given::Answer(format!("0 - {}", long(&q))),
        Err(Stop::Refused(why)) => Given::Refused(why),
        Err(e) => panic!("a match that stops with {e:?}"),
    }
}

/// What PHP's refusal of a question is, where PHP gives no answer whp can give: the pattern
/// does not compile, or PHP stops at one of its limits.
fn php_refuses(c: &Case, failure: Option<&str>) -> Option<&'static str> {
    if !c.warnings.is_empty() {
        return Some("compile");
    }
    match failure {
        Some(m) if m.contains("limit") => Some("limit"),
        _ => None,
    }
}

/// The tally of one question over every case.
#[derive(Default)]
struct Tally {
    same: usize,
    refused_alike: usize,
    refused: Vec<String>,
    differ: Vec<String>,
}

impl Tally {
    fn add<T: PartialEq + std::fmt::Debug>(
        &mut self,
        label: &str,
        given: Given<T>,
        php: &T,
        refuses: Option<&str>,
    ) {
        match (given, refuses) {
            (Given::Refused(why), Some("compile")) => {
                if why.starts_with("a pattern PHP does not compile") {
                    self.refused_alike += 1;
                } else {
                    self.refused
                        .push(format!("{label}: {why} (PHP does not compile it either)"));
                }
            }
            (Given::Refused(why), Some(_)) => {
                if why.contains("budget") {
                    self.refused_alike += 1;
                } else {
                    self.refused
                        .push(format!("{label}: {why} (PHP stops at its limit)"));
                }
            }
            (Given::Refused(why), None) => {
                if why.starts_with("a pattern PHP does not compile") {
                    self.differ.push(format!(
                        "{label}: refused as not compiled, PHP answers {php:?}"
                    ));
                } else {
                    self.refused.push(format!("{label}: {why}"));
                }
            }
            (Given::Answer(a), Some(why)) => {
                self.differ
                    .push(format!("{label}: PHP refuses ({why}), whp answers {a:?}"));
            }
            (Given::Answer(a), None) => {
                if a == *php {
                    self.same += 1;
                } else {
                    self.differ
                        .push(format!("{label}: PHP {php:?}\n      whp {a:?}"));
                }
            }
        }
    }
}

/// The stack the census runs on: its most deeply nested pattern, parsed in a build with debug
/// assertions, takes more than a test's own thread holds.
const CENSUS_STACK: usize = 8 * 1024 * 1024;

#[test]
fn census() {
    let run = std::thread::Builder::new()
        .name("pcre-census".into())
        .stack_size(CENSUS_STACK)
        .spawn(every_case)
        .expect("a thread for the census");
    if let Err(panic) = run.join() {
        std::panic::resume_unwind(panic);
    }
}

fn every_case() {
    let cases = read();
    assert!(!cases.is_empty());
    let mut tallies: [(&str, Tally); 5] = [
        ("match_all", Tally::default()),
        ("replace", Tally::default()),
        ("split", Tally::default()),
        ("split limited", Tally::default()),
        ("quote", Tally::default()),
    ];
    let mut features: Vec<(String, u32)> = Vec::new();
    for c in &cases {
        match features.iter_mut().find(|(f, _)| *f == c.feature) {
            Some(f) => f.1 += 1,
            None => features.push((c.feature.clone(), 1)),
        }
        let label = format!("{} #{}", c.feature, c.number);
        let re = Regex::new(&c.pattern);
        let on = |f: &dyn Fn(&Regex) -> Given<String>| match &re {
            Ok(re) => f(re),
            Err(Stop::Refused(why)) => Given::Refused(why.clone()),
            Err(e) => panic!("a compile that stops with {e:?}"),
        };
        let matched = match &re {
            Ok(re) => run_match(re, c),
            Err(Stop::Refused(why)) => Given::Refused(why.clone()),
            Err(e) => panic!("a compile that stops with {e:?}"),
        };
        let failure = |line: &str| {
            line.trim_start()
                .strip_prefix("false ")
                .map(|m| String::from_utf8(unescape(m)).unwrap())
        };
        let match_failure = match &c.answer {
            Answer::False(m) => Some(m.clone()),
            _ => None,
        };
        tallies[0].1.add(
            &label,
            matched,
            &c.answer,
            php_refuses(c, match_failure.as_deref()),
        );
        let questions: [(&str, Given<String>); 3] = [
            (&c.replace, on(&|re| run_replace(re, c))),
            (
                &c.split,
                on(&|re| {
                    run_split(
                        re,
                        c,
                        -1,
                        Cut {
                            no_empty: false,
                            delim: true,
                        },
                    )
                }),
            ),
            (
                &c.splitn,
                on(&|re| {
                    run_split(
                        re,
                        c,
                        3,
                        Cut {
                            no_empty: true,
                            delim: true,
                        },
                    )
                }),
            ),
        ];
        for (i, (php, given)) in questions.into_iter().enumerate() {
            let refuses = php_refuses(c, failure(php).as_deref());
            tallies[i + 1]
                .1
                .add(&label, given, &php.to_string(), refuses);
        }
        // The quoted subject is a pattern of its own, whatever the case's pattern is; PHP may
        // not compile it.
        let refuses = c.quote.starts_with("false ").then_some("compile");
        tallies[4].1.add(&label, run_quote(c), &c.quote, refuses);
    }
    println!(
        "census: {} cases over {} features",
        cases.len(),
        features.len()
    );
    for (f, n) in &features {
        println!("  {n:3} {f}");
    }
    let mut differ = 0;
    for (name, t) in &tallies {
        println!(
            "{name}: {} SAME, {} refused as PHP refuses, {} refused, {} not SAME",
            t.same,
            t.refused_alike,
            t.refused.len(),
            t.differ.len()
        );
        for r in &t.refused {
            println!("  refused {r}");
        }
        for d in &t.differ {
            println!("  NOT SAME {d}");
        }
        differ += t.differ.len();
    }
    assert!(differ == 0, "{differ} answers not SAME");
}

#[test]
fn tables_and_census_read_one_oracle() {
    let census = include_str!("../../../tests/pcre/ORACLE");
    assert_eq!(census.trim_end(), super::tables::ORACLE);
}

#[test]
fn crc32_is_php_s() {
    assert_eq!(
        crc32(b"The quick brown fox jumped over the lazy dog."),
        2191738434
    );
}
