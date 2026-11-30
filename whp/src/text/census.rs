// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The census of the functions that format and parse text: every case of
//! `tests/text/census.out`, PHP's own answers, against the module. Each case's answer is written
//! back in the census's own form from the module's and compared whole.

use std::collections::BTreeMap;

use super::format::{Given, format};
use super::scan::{Scanned, scan};
use super::{Arg, Failed, codes, csv, natural, version};

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

fn x(b: &[u8]) -> String {
    format!("x{}", hex(b))
}

/// A text with every byte outside printable ASCII as `\xHH`, to show a case.
fn esc(b: &[u8]) -> String {
    b.iter()
        .map(|&c| {
            if (0x20..0x7f).contains(&c) && c != b'\\' {
                char::from(c).to_string()
            } else {
                format!("\\x{c:02x}")
            }
        })
        .collect()
}

fn bytes(token: &str) -> Vec<u8> {
    unhex(token.strip_prefix('x').expect("hex bytes"))
}

/// An argument and the bytes of its string, which the argument borrows.
enum Token {
    Arg(Arg<'static>),
    Str(Vec<u8>),
}

fn token(t: &str) -> Token {
    Token::Arg(match t.split_at(1) {
        ("n", "") => Arg::Null,
        ("t", "") => Arg::Bool(true),
        ("f", "") => Arg::Bool(false),
        ("i", v) => Arg::Int(v.parse().unwrap()),
        ("d", v) => Arg::Float(
            f64::from_bits(u64::from_str_radix(v, 16).unwrap()),
            crate::print::PRECISION,
        ),
        ("s", v) => return Token::Str(unhex(v)),
        ("A", "0") => Arg::Array { empty: true },
        ("A", "1") => Arg::Array { empty: false },
        _ => panic!("an argument {t:?}"),
    })
}

fn args(tokens: &[Token]) -> Vec<Arg<'_>> {
    tokens
        .iter()
        .map(|t| match t {
            Token::Arg(a) => *a,
            Token::Str(s) => Arg::Str(s),
        })
        .collect()
}

/// A failure in the census's form: the throwable, or the warning with the function's name.
fn failed(f: Failed, name: &str) -> String {
    match f {
        Failed::Throws(class, message) => {
            format!("throw {} {}", String::from_utf8_lossy(class), x(&message))
        }
        Failed::Raises {
            level,
            message,
            named,
        } => {
            let mut text = if named {
                format!("{name}(): ").into_bytes()
            } else {
                Vec::new()
            };
            text.extend_from_slice(&message);
            format!("warn {level} {}", x(&text))
        }
        Failed::Refused(what) => format!("refused {what}"),
    }
}

fn text(r: Result<Vec<u8>, Failed>, name: &str) -> String {
    match r {
        Ok(t) => format!("text {}", x(&t)),
        Err(f) => failed(f, name),
    }
}

fn scanned(v: &Option<Scanned>, unset: &str) -> String {
    match v {
        None => unset.to_string(),
        Some(Scanned::Int(n)) => format!("i{n}"),
        Some(Scanned::Float(f)) => format!("d{:016x}", f.to_bits()),
        Some(Scanned::Str(s)) => format!("s{}", hex(s)),
    }
}

/// The module's answer to one case, in the census's form.
fn answer(case: &str) -> String {
    let f: Vec<&str> = case.split(' ').collect();
    match f[0] {
        "fmt" => {
            let (given, name) = match f[1] {
                "s" => (Given::Listed { before: 1 }, "sprintf"),
                "v" => (Given::Array, "vsprintf"),
                _ => (Given::Listed { before: 2 }, "fprintf"),
            };
            let tokens: Vec<Token> = f[3..].iter().map(|t| token(t)).collect();
            text(format(&bytes(f[2]), &args(&tokens), given), name)
        }
        "scan" => {
            let vars: i64 = f[3].parse().unwrap();
            let vars = (vars >= 0).then_some(vars as usize);
            match scan(&bytes(f[1]), &bytes(f[2]), vars) {
                Err(e) => failed(e, "sscanf"),
                Ok(s) => match vars {
                    None if s.ended => "null".to_string(),
                    None => {
                        let v: Vec<String> = s.values.iter().map(|v| scanned(v, "n")).collect();
                        format!("array {}", v.join(" ")).trim_end().to_string()
                    }
                    Some(_) => {
                        let made = if s.ended { -1 } else { s.made };
                        let v: Vec<String> = s
                            .values
                            .iter()
                            .map(|v| {
                                if s.ended {
                                    "u".to_string()
                                } else {
                                    scanned(v, "u")
                                }
                            })
                            .collect();
                        format!("count i{made} {}", v.join(" "))
                            .trim_end()
                            .to_string()
                    }
                },
            }
        }
        "csv" => match csv::dialect("str_getcsv", 2, &bytes(f[2]), &bytes(f[3]), &bytes(f[4])) {
            Err(e) => failed(e, "str_getcsv"),
            Ok(d) => {
                let v: Vec<String> = csv::parse(&bytes(f[1]), d)
                    .iter()
                    .map(|v| match v {
                        None => "n".to_string(),
                        Some(s) => format!("s{}", hex(s)),
                    })
                    .collect();
                format!("fields {}", v.join(" "))
            }
        },
        "put" => match csv::dialect("fputcsv", 3, &bytes(f[1]), &bytes(f[2]), &bytes(f[3])) {
            Err(e) => failed(e, "fputcsv"),
            Ok(d) => {
                let tokens: Vec<Token> = f[5..].iter().map(|t| token(t)).collect();
                text(csv::line(&args(&tokens), d, &bytes(f[4])), "fputcsv")
            }
        },
        "vc" => match version::compare(&bytes(f[1]), &bytes(f[2])) {
            Ok(n) => format!("int {n}"),
            Err(e) => failed(e, "version_compare"),
        },
        "vco" => match version::compare_with(&bytes(f[1]), &bytes(f[2]), &bytes(f[3])) {
            Ok(b) => format!("bool {}", if b { 't' } else { 'f' }),
            Err(e) => failed(e, "version_compare"),
        },
        "nat" => {
            let (a, b) = (bytes(f[1]), bytes(f[2]));
            format!(
                "cmp {} {}",
                natural::compare(&a, &b, false),
                natural::compare(&a, &b, true)
            )
        }
        "b64e" => text(codes::base64_encode(&bytes(f[1])), "base64_encode"),
        "b64d" => {
            let s = bytes(f[1]);
            let one = |strict| match codes::base64_decode(&s, strict) {
                None => "false".to_string(),
                Some(t) => format!("text {}", x(&t)),
            };
            format!("{} | {}", one(false), one(true))
        }
        "bin2hex" => text(codes::bin2hex(&bytes(f[1])), "bin2hex"),
        "hex2bin" => text(codes::hex2bin(&bytes(f[1])), "hex2bin"),
        "rot13" => text(Ok(codes::rot13(&bytes(f[1]))), "str_rot13"),
        k => panic!("a case of kind {k}"),
    }
}

/// A case or an answer shown with its bytes as text.
fn shown(line: &str) -> String {
    let hex = |h: &str| {
        !h.is_empty() && h.len().is_multiple_of(2) && h.bytes().all(|c| c.is_ascii_hexdigit())
    };
    line.split(' ')
        .map(|t| match (t.strip_prefix('x'), t.strip_prefix('s')) {
            (Some(h), _) if hex(h) => format!("\"{}\"", esc(&unhex(h))),
            (_, Some(h)) if hex(h) => format!("s\"{}\"", esc(&unhex(h))),
            _ => t.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn census() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/text/census.out");
    let text = std::fs::read_to_string(path).expect("tests/text/census.out");
    let mut lines = text.lines();
    let mut groups: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    let mut apart = Vec::new();
    let mut refused: BTreeMap<String, usize> = BTreeMap::new();
    let mut cases = 0;
    let mut said = None;
    while let Some(case) = lines.next() {
        if let Some(n) = case.strip_prefix("cases ") {
            said = Some(n.parse::<usize>().unwrap());
            continue;
        }
        if case == "end" {
            break;
        }
        let want = lines
            .next()
            .and_then(|l| l.strip_prefix("= "))
            .expect("an answer");
        cases += 1;
        let got = answer(case);
        let kind = case.split(' ').next().unwrap();
        let group = groups.entry(kind.to_string()).or_default();
        if got == want {
            group[0] += 1;
        } else if let Some(what) = got.strip_prefix("refused ") {
            group[1] += 1;
            *refused.entry(what.to_string()).or_default() += 1;
        } else {
            group[2] += 1;
            apart.push(format!(
                "{}\n  PHP {}\n  whp {}",
                shown(case),
                shown(want),
                shown(&got)
            ));
        }
    }
    assert_eq!(said, Some(cases), "the census's own count");
    for (g, [same, refused, not]) in &groups {
        println!("{g}: {same} SAME, {refused} refused, {not} not");
    }
    for (what, n) in &refused {
        println!("refused {n}: {what}");
    }
    let mut per: BTreeMap<String, usize> = BTreeMap::new();
    let shown: Vec<&String> = apart
        .iter()
        .filter(|a| {
            let k = a.split(' ').next().unwrap_or("").to_string();
            let n = per.entry(k).or_default();
            *n += 1;
            *n <= 12
        })
        .collect();
    assert!(
        apart.is_empty(),
        "{} of {cases} cases apart:\n{}",
        apart.len(),
        shown
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
}
