// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The census of the string functions: every line of `tests/strings/census.out`, PHP's own
//! answers, against the module. Its form is in `tests/strings/census.php`.

use std::collections::BTreeMap;

use super::*;

/// A value as the census writes it.
#[derive(Clone, Debug, PartialEq)]
enum V {
    S(Vec<u8>),
    I(i64),
    B(bool),
    N,
    F(f64),
    A(Vec<(V, V)>),
}

fn unhex(s: &[u8]) -> Vec<u8> {
    s.chunks(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

/// One value read from the start of `s`, and what is left.
fn parse(s: &[u8]) -> (V, &[u8]) {
    let run = |s: &[u8]| s.iter().take_while(|c| c.is_ascii_hexdigit()).count();
    match s[0] {
        b's' => {
            let n = run(&s[1..]);
            (V::S(unhex(&s[1..1 + n])), &s[1 + n..])
        }
        b'i' => {
            let n = s[1..]
                .iter()
                .take_while(|c| c.is_ascii_digit() || **c == b'-')
                .count();
            let v = std::str::from_utf8(&s[1..1 + n]).unwrap().parse().unwrap();
            (V::I(v), &s[1 + n..])
        }
        b'b' => (V::B(s[1] == b'1'), &s[2..]),
        b'n' => (V::N, &s[1..]),
        b'f' => {
            let bits = u64::from_str_radix(std::str::from_utf8(&s[1..17]).unwrap(), 16).unwrap();
            (V::F(f64::from_bits(bits)), &s[17..])
        }
        b'r' => {
            let colon = s.iter().position(|&c| c == b':').unwrap();
            let count: usize = std::str::from_utf8(&s[1..colon]).unwrap().parse().unwrap();
            let n = run(&s[colon + 1..]);
            (
                V::S(unhex(&s[colon + 1..colon + 1 + n]).repeat(count)),
                &s[colon + 1 + n..],
            )
        }
        b'c' => {
            let mut rest = &s[2..];
            let mut joined = Vec::new();
            while rest[0] != b']' {
                let (v, r) = parse(rest);
                let V::S(b) = v else {
                    panic!("a part that is no string")
                };
                joined.extend_from_slice(&b);
                rest = if r[0] == b',' { &r[1..] } else { r };
            }
            (V::S(joined), &rest[1..])
        }
        b'a' => {
            let mut rest = &s[2..];
            let mut items = Vec::new();
            while rest[0] != b']' {
                let (k, r) = parse(rest);
                let (v, r) = parse(&r[1..]);
                items.push((k, v));
                rest = if r[0] == b',' { &r[1..] } else { r };
            }
            (V::A(items), &rest[1..])
        }
        c => panic!("a value the census does not write: {}", c as char),
    }
}

/// A value written as the census writes it.
fn enc(v: &V) -> String {
    match v {
        V::S(s) => format!("s{}", hex(s)),
        V::I(i) => format!("i{i}"),
        V::B(b) => format!("b{}", u8::from(*b)),
        V::N => "n".into(),
        V::F(f) => format!("f{:016x}", f.to_bits()),
        V::A(items) => {
            let parts: Vec<String> = items
                .iter()
                .map(|(k, v)| format!("{}:{}", enc(k), enc(v)))
                .collect();
            format!("a[{}]", parts.join(","))
        }
    }
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// An array key as PHP keeps it: a string that is an int's own decimal form is that int.
fn key(s: &[u8]) -> V {
    if let Ok(t) = std::str::from_utf8(s)
        && let Ok(i) = t.parse::<i64>()
        && i.to_string() == t
    {
        return V::I(i);
    }
    V::S(s.to_vec())
}

fn key_bytes(v: &V) -> Vec<u8> {
    match v {
        V::S(s) => s.clone(),
        V::I(i) => i.to_string().into_bytes(),
        other => panic!("a key the census does not write: {other:?}"),
    }
}

fn s(v: &V) -> &[u8] {
    match v {
        V::S(s) => s,
        other => panic!("an argument that is no string: {other:?}"),
    }
}

fn i(v: &V) -> i64 {
    match v {
        V::I(i) => *i,
        other => panic!("an argument that is no int: {other:?}"),
    }
}

fn b(v: &V) -> bool {
    match v {
        V::B(b) => *b,
        other => panic!("an argument that is no bool: {other:?}"),
    }
}

/// What whp gives for one call: a value, or what PHP does instead.
enum Got {
    Value(V),
    Fault(Fault),
}

fn text(r: Result<Vec<u8>, Fault>) -> Got {
    match r {
        Ok(v) => Got::Value(V::S(v)),
        Err(f) => Got::Fault(f),
    }
}

fn call(f: &str, a: &[V]) -> Got {
    let cs = |v: &V, name: &str| charset(s(v), name);
    match f {
        "htmlentities" => text(htmlentities(s(&a[0]), i(&a[1]), s(&a[2]), b(&a[3]))),
        "htmlspecialchars" => text(htmlspecialchars(s(&a[0]), i(&a[1]), s(&a[2]), b(&a[3]))),
        "html_entity_decode" => text(html_entity_decode(s(&a[0]), i(&a[1]), s(&a[2]))),
        "get_html_translation_table" => match cs(&a[2], f) {
            Ok(c) => Got::Value(V::A(
                translation_table(Table::from_int(i(&a[0])), i(&a[1]), c)
                    .into_iter()
                    .map(|(k, v)| (key(&k), V::S(v)))
                    .collect(),
            )),
            Err(e) => Got::Fault(e),
        },
        "levenshtein" => {
            let costs = if a.len() > 2 {
                (i(&a[2]), i(&a[3]), i(&a[4]))
            } else {
                (1, 1, 1)
            };
            Got::Value(V::I(levenshtein(
                s(&a[0]),
                s(&a[1]),
                costs.0,
                costs.1,
                costs.2,
            )))
        }
        "similar_text" => {
            let (n, p) = similar_text(s(&a[0]), s(&a[1]));
            Got::Value(V::A(vec![(V::I(0), V::I(n)), (V::I(1), V::F(p))]))
        }
        "soundex" => Got::Value(V::S(soundex(s(&a[0])))),
        "metaphone" => text(metaphone(s(&a[0]), i(&a[1]))),
        "quoted_printable_encode" => Got::Value(V::S(quoted_printable_encode(s(&a[0])))),
        "quoted_printable_decode" => Got::Value(V::S(quoted_printable_decode(s(&a[0])))),
        "convert_uuencode" => Got::Value(V::S(convert_uuencode(s(&a[0])))),
        "convert_uudecode" => text(convert_uudecode(s(&a[0]))),
        "nl2br" => Got::Value(V::S(nl2br(s(&a[0]), b(&a[1])))),
        "wordwrap" => text(wordwrap(s(&a[0]), i(&a[1]), s(&a[2]), b(&a[3]))),
        "chunk_split" => text(chunk_split(s(&a[0]), i(&a[1]), s(&a[2]))),
        "strtr" => match &a[1] {
            V::A(items) => {
                let pairs: Vec<(Vec<u8>, Vec<u8>)> = items
                    .iter()
                    .map(|(k, v)| (key_bytes(k), s(v).to_vec()))
                    .collect();
                text(strtr_pairs(s(&a[0]), &pairs))
            }
            from => Got::Value(V::S(strtr_string(s(&a[0]), s(from), s(&a[2])))),
        },
        "str_word_count" => {
            let chars = match &a[2] {
                V::N => None,
                v => Some(s(v)),
            };
            match str_word_count(s(&a[0]), i(&a[1]), chars) {
                Ok(Words::Count(n)) => Got::Value(V::I(n)),
                Ok(Words::List(ws)) => Got::Value(V::A(
                    ws.into_iter()
                        .enumerate()
                        .map(|(k, w)| (V::I(k as i64), V::S(w)))
                        .collect(),
                )),
                Ok(Words::Offsets(ws)) => Got::Value(V::A(
                    ws.into_iter().map(|(k, w)| (V::I(k), V::S(w))).collect(),
                )),
                Err(e) => Got::Fault(e),
            }
        }
        "ucwords" => text(ucwords(s(&a[0]), s(&a[1]))),
        "count_chars" => match count_chars(s(&a[0]), i(&a[1])) {
            Ok(CountChars::Counts(c)) => Got::Value(V::A(
                c.into_iter()
                    .map(|(k, n)| (V::I(i64::from(k)), V::I(n)))
                    .collect(),
            )),
            Ok(CountChars::Bytes(b)) => Got::Value(V::S(b)),
            Err(e) => Got::Fault(e),
        },
        "strip_tags" => {
            let allowed = match &a[1] {
                V::N => Allowed::none(),
                V::S(t) => Allowed::from_string(t),
                V::A(items) => Allowed::from_names(
                    &items.iter().map(|(_, v)| key_bytes(v)).collect::<Vec<_>>(),
                ),
                other => panic!("allowed tags the census does not write: {other:?}"),
            };
            Got::Value(V::S(strip_tags(s(&a[0]), &allowed)))
        }
        "addcslashes" => text(addcslashes(s(&a[0]), s(&a[1]))),
        "stripcslashes" => Got::Value(V::S(stripcslashes(s(&a[0])))),
        "quotemeta" => Got::Value(V::S(quotemeta(s(&a[0])))),
        "strrev" => Got::Value(V::S(strrev(s(&a[0])))),
        other => panic!("a function the census does not hold: {other}"),
    }
}

#[derive(Default)]
struct Tally {
    same: usize,
    refused: usize,
    apart: Vec<String>,
}

#[test]
fn census() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/strings/census.out");
    let text = std::fs::read(path).expect("tests/strings/census.out");
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    let mut ended = false;
    for line in text.split(|&c| c == b'\n') {
        if line.is_empty() {
            continue;
        }
        if line == b"end" {
            ended = true;
            continue;
        }
        let sp = line.iter().position(|&c| c == b' ').unwrap();
        let f = std::str::from_utf8(&line[..sp]).unwrap().to_string();
        let mut rest = &line[sp + 1..];
        let mut args = Vec::new();
        while rest[0] != b'=' && rest[0] != b'~' {
            let (v, r) = parse(rest);
            args.push(v);
            rest = &r[1..];
        }
        let digest = rest[0] == b'~';
        let want = std::str::from_utf8(&rest[2..]).unwrap();
        let tally = tallies.entry(f.clone()).or_default();
        let got = match call(&f, &args) {
            Got::Fault(Fault::Refused(_)) => {
                tally.refused += 1;
                continue;
            }
            Got::Fault(Fault::Warns(_)) => "w".to_string(),
            Got::Fault(Fault::Value(m)) => format!("!ValueError:{}", hex(m.as_bytes())),
            Got::Value(v) => {
                let written = match &v {
                    V::S(s) => s.clone(),
                    other => enc(other).into_bytes(),
                };
                if digest {
                    format!("{}:{:08x}", written.len(), crc32(&written))
                } else {
                    enc(&v)
                }
            }
        };
        if got == want {
            tally.same += 1;
        } else {
            let mut args_text: String = args.iter().map(enc).collect::<Vec<_>>().join(" ");
            if args_text.len() > 300 {
                args_text.truncate(300);
            }
            tally
                .apart
                .push(format!("{f} {args_text}: PHP {want}, whp {got}"));
        }
    }
    assert!(ended, "census.out does not end whole");
    let mut report = String::new();
    let mut apart = 0;
    for (f, t) in &tallies {
        report.push_str(&format!(
            "{f}: {} SAME, {} refused, {} apart\n",
            t.same,
            t.refused,
            t.apart.len()
        ));
        for a in t.apart.iter().take(200) {
            report.push_str(&format!("  {a}\n"));
        }
        apart += t.apart.len();
    }
    eprintln!("{report}");
    assert_eq!(apart, 0, "the census apart from PHP:\n{report}");
}
