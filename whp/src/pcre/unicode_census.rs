// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The census of the engine's Unicode tables: every line of `tests/pcre/unicode.in` run on the
//! engine and compared with PHP's answer to it, the same line of `tests/pcre/unicode.out`. Its
//! kinds of line are told at the head of `tests/pcre/unicode.php`.

use super::preg::match_all;
use super::{Regex, Stop};

fn unescape(v: &str) -> Vec<u8> {
    let b = v.strip_prefix('=').expect("a value after =").as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && b.get(i + 1) == Some(&b'x') {
            let h = std::str::from_utf8(&b[i + 2..i + 4]).unwrap();
            out.push(u8::from_str_radix(h, 16).unwrap());
            i += 4;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

fn hex(x: &str) -> u32 {
    u32::from_str_radix(x, 16).expect("a code point in hex")
}

fn utf8(c: u32) -> Vec<u8> {
    let mut buf = [0u8; 4];
    char::from_u32(c)
        .expect("a code point a subject may hold")
        .encode_utf8(&mut buf)
        .as_bytes()
        .to_vec()
}

/// How whp answered one item.
enum Given {
    Answer(String),
    Refused(String),
}

/// Whether a refusal is of a pattern PHP does not compile.
fn not_compiled(why: &str) -> bool {
    why.starts_with("a pattern PHP does not compile")
}

/// One subject matched once, as `preg_match`: 1 or 0.
fn one(re: &Regex, s: &[u8]) -> Given {
    if let Err(Stop::Refused(why)) = re.check(s, 0) {
        return Given::Refused(why);
    }
    match re.find_at(s, 0, Default::default()) {
        Ok(Some(_)) => Given::Answer("1".into()),
        Ok(None) => Given::Answer("0".into()),
        Err(Stop::Refused(why)) => Given::Refused(why),
        Err(e) => Given::Answer(format!("{e:?}")),
    }
}

/// One subject of code points (bytes where not `utf`) matched as `preg_match_all` from its
/// `from`-th, each match's span in code points; `lengths` gives the length of each instead.
fn spans(re: &Regex, cps: &[u32], utf: bool, from: usize, lengths: bool) -> Given {
    let mut s = Vec::new();
    let mut index = vec![(0usize, 0usize)];
    for (i, &c) in cps.iter().enumerate() {
        if utf {
            s.extend(utf8(c));
        } else {
            s.push(c as u8);
        }
        index.push((s.len(), i + 1));
    }
    let at = |b: usize| index.iter().find(|e| e.0 == b).map_or(usize::MAX, |e| e.1);
    let start = index.iter().find(|e| e.1 == from).map_or(0, |e| e.0);
    if let Err(Stop::Refused(why)) = re.check(&s, start) {
        return Given::Refused(why);
    }
    match match_all(re, &s, start, usize::MAX, &|n| n.to_string()) {
        Ok(all) if all.is_empty() => Given::Answer("-".into()),
        Ok(all) => {
            let spans = all.iter().map(|m| m.groups[0].unwrap());
            Given::Answer(if lengths {
                spans.map(|(a, b)| (at(b) - at(a)).to_string()).collect()
            } else {
                spans
                    .map(|(a, b)| format!("{}-{}", at(a), at(b)))
                    .collect::<Vec<_>>()
                    .join(",")
            })
        }
        Err(Stop::Refused(why)) => Given::Refused(why),
        Err(e) => Given::Answer(format!("{e:?}")),
    }
}

#[derive(Default)]
struct Tally {
    same: usize,
    refused: usize,
    differ: usize,
}

#[test]
fn unicode() {
    let read = |name: &str| {
        let path = format!("{}/../tests/pcre/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{path}"))
    };
    let (asked, answered) = (read("unicode.in"), read("unicode.out"));
    let (asked, answered): (Vec<&str>, Vec<&str>) =
        (asked.lines().collect(), answered.lines().collect());
    assert_eq!(
        asked.len(),
        answered.len(),
        "unicode.out answers each line of unicode.in"
    );
    assert_eq!(asked.last(), Some(&"end"));
    let mut tallies: Vec<(String, Tally)> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut pool: Vec<u32> = Vec::new();
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    for (line, answer) in asked.iter().zip(&answered) {
        let f: Vec<&str> = line.split(' ').collect();
        if f[0] == "pool" {
            pool = f[1..].iter().map(|x| hex(x)).collect();
            continue;
        }
        if f[0] == "end" {
            continue;
        }
        let cat = f[1].to_string();
        // Each item whp answers, beside PHP's answer to it.
        let mut items: Vec<(String, Given, String)> = Vec::new();
        let compiled = |p: &str| Regex::new(&unescape(p));
        match f[0] {
            "c" | "b" | "B" => {
                let subjects: Vec<u32> = if f[0] == "B" {
                    (0..256).collect()
                } else {
                    f[3..].iter().map(|x| hex(x)).collect()
                };
                let php: Vec<String> = answer.chars().map(String::from).collect();
                assert_eq!(php.len(), subjects.len(), "{line}");
                match compiled(f[2]) {
                    Ok(re) => {
                        for (c, p) in subjects.iter().zip(php) {
                            let s = if f[0] == "c" {
                                utf8(*c)
                            } else {
                                vec![*c as u8]
                            };
                            items.push((format!("{} {c:x}", f[2]), one(&re, &s), p));
                        }
                    }
                    Err(Stop::Refused(why)) => {
                        for (c, p) in subjects.iter().zip(php) {
                            let given = if not_compiled(&why) {
                                Given::Answer("F".into())
                            } else {
                                Given::Refused(why.clone())
                            };
                            items.push((format!("{} {c:x}", f[2]), given, p));
                        }
                    }
                    Err(e) => panic!("{line}: {e:?}"),
                }
            }
            "s" | "t" => {
                let php: Vec<&str> = answer.split(' ').collect();
                let subjects = &f[3..];
                assert_eq!(php.len(), subjects.len(), "{line}");
                let re = compiled(f[2]);
                for (subj, p) in subjects.iter().zip(php) {
                    let cps: Vec<u32> = subj.split('.').map(hex).collect();
                    let given = match &re {
                        Ok(re) => spans(re, &cps, f[0] == "s", 0, false),
                        Err(Stop::Refused(why)) if not_compiled(why) => Given::Answer("F".into()),
                        Err(Stop::Refused(why)) => Given::Refused(why.clone()),
                        Err(e) => panic!("{line}: {e:?}"),
                    };
                    items.push((format!("{} {subj}", f[2]), given, p.to_string()));
                }
            }
            "x" => {
                let php: Vec<&str> = answer.split(' ').collect();
                let seqs = &f[2..];
                assert_eq!(php.len(), seqs.len(), "{line}");
                let re = Regex::new(b"/\\X/u").expect("\\X compiles");
                for (seq, p) in seqs.iter().zip(php) {
                    let (from, body) = match seq.split_once(':') {
                        Some((n, b)) => (n.parse().unwrap(), b),
                        None => (0, *seq),
                    };
                    let cps: Vec<u32> = body
                        .bytes()
                        .map(|d| pool[digits.iter().position(|&x| x == d).unwrap()])
                        .collect();
                    let listed = cps
                        .iter()
                        .map(|c| format!("{c:x}"))
                        .collect::<Vec<_>>()
                        .join(".");
                    items.push((
                        format!("\\X from {from} over {listed}"),
                        spans(&re, &cps, true, from, true),
                        p.to_string(),
                    ));
                }
            }
            "k" => {
                let given = match compiled(f[2]) {
                    Ok(_) => Given::Answer("1".into()),
                    Err(Stop::Refused(why)) if not_compiled(&why) => Given::Answer("0".into()),
                    // Refused by name where PHP does not compile it either.
                    Err(Stop::Refused(_)) if *answer == "0" => Given::Answer("0".into()),
                    Err(Stop::Refused(why)) => Given::Refused(why),
                    Err(e) => panic!("{line}: {e:?}"),
                };
                items.push((f[2].to_string(), given, answer.to_string()));
            }
            "g" => {
                let php: Vec<char> = answer.chars().collect();
                assert_eq!(php.len(), 2 * (f.len() - 2), "{line}");
                for (k, x) in f[2..].iter().enumerate() {
                    let ch = utf8(hex(x));
                    for (j, (before, after)) in [(&ch[..], &b"x"[..]), (&b"x"[..], &ch[..])]
                        .into_iter()
                        .enumerate()
                    {
                        let mut p = b"/(?<".to_vec();
                        p.extend_from_slice(before);
                        p.extend_from_slice(after);
                        p.extend_from_slice(b">a)/u");
                        let given = match Regex::new(&p) {
                            Ok(_) => Given::Answer("1".into()),
                            Err(Stop::Refused(why)) if not_compiled(&why) => {
                                Given::Answer("0".into())
                            }
                            Err(Stop::Refused(why)) => Given::Refused(why),
                            Err(e) => panic!("{line}: {e:?}"),
                        };
                        let place = if j == 0 { "starting" } else { "continuing" };
                        items.push((
                            format!("{x} {place} a name"),
                            given,
                            php[2 * k + j].to_string(),
                        ));
                    }
                }
            }
            k => panic!("a line of an unknown kind {k}"),
        }
        let t = match tallies.iter_mut().position(|(c, _)| *c == cat) {
            Some(i) => &mut tallies[i].1,
            None => {
                tallies.push((cat.clone(), Tally::default()));
                &mut tallies.last_mut().unwrap().1
            }
        };
        for (what, given, php) in items {
            match given {
                Given::Answer(a) if a == php => t.same += 1,
                Given::Answer(a) => {
                    t.differ += 1;
                    notes.push(format!("NOT SAME {cat}: {what}: PHP {php}, whp {a}"));
                }
                Given::Refused(why) => {
                    t.refused += 1;
                    notes.push(format!("refused {cat}: {what}: {why}"));
                }
            }
        }
    }
    let total = |f: fn(&Tally) -> usize| tallies.iter().map(|(_, t)| f(t)).sum::<usize>();
    println!(
        "unicode census: {} SAME, {} refused, {} not SAME",
        total(|t| t.same),
        total(|t| t.refused),
        total(|t| t.differ)
    );
    for (cat, t) in &tallies {
        println!(
            "  {cat}: {} SAME, {} refused, {} not SAME",
            t.same, t.refused, t.differ
        );
    }
    for n in notes.iter().take(60) {
        println!("{n}");
    }
    assert_eq!(total(|t| t.differ), 0, "items not SAME");
}
