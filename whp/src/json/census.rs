// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The census of `json_encode`, `json_decode` and `json_validate`: every case of
//! `tests/json/census.out`, PHP's own answers, against the module. Each case is written back in
//! the census's own lines from the module's answer and compared whole.

use std::collections::{BTreeMap, HashMap};

use super::decode::{decode, validate};
use super::encode::{Failed, Supply, encode};
use super::{
    Answer, Error, Key, Outcome, Tree, as_arrays, decode_args, decoded, encoded, message,
    validate_args, validated,
};

/// The size from which whp refuses a string.
const CEILING: usize = 134_217_728;

/// What `json_last_error` gives before each case.
const SENTINEL: i64 = 10;

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

/// A text as the census writes it: a backslash and every byte outside printable ASCII as `\xHH`.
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

/// An array or object being read from the census's tokens.
enum Building {
    List(Vec<Tree>, usize),
    Map(Vec<(Key, Tree)>, usize, Option<Key>),
    Object(Vec<(Vec<u8>, Tree)>, usize, Option<Vec<u8>>),
    Opaque(usize),
}

fn key(token: &str) -> Key {
    match token.split_at(1) {
        ("i", v) => Key::Int(v.parse().unwrap()),
        ("s", v) => Key::Bytes(unhex(v)),
        _ => panic!("a key {token:?}"),
    }
}

/// A tree from the census's tokens; each opaque part's tree goes into `parts`.
fn read_tree(tokens: &[&str], parts: &mut HashMap<usize, Tree>) -> Tree {
    let mut it = tokens.iter();
    let mut stack: Vec<Building> = Vec::new();
    let mut done: Option<Tree> = None;
    loop {
        if let Some(t) = done.take() {
            match stack.last_mut() {
                None => {
                    assert!(it.next().is_none(), "tokens after a tree");
                    return t;
                }
                Some(Building::List(v, _)) => v.push(t),
                Some(Building::Map(v, _, k)) => v.push((k.take().unwrap(), t)),
                Some(Building::Object(v, _, k)) => v.push((k.take().unwrap(), t)),
                Some(Building::Opaque(id)) => {
                    let id = *id;
                    stack.pop();
                    parts.insert(id, t);
                    done = Some(Tree::Opaque(id));
                    continue;
                }
            }
        }
        let full = match stack.last_mut() {
            Some(Building::List(v, n)) => v.len() == *n,
            Some(Building::Map(v, n, k)) => {
                if v.len() < *n && k.is_none() {
                    *k = Some(key(it.next().unwrap()));
                }
                v.len() == *n
            }
            Some(Building::Object(v, n, k)) => {
                if v.len() < *n && k.is_none() {
                    *k = Some(unhex(&it.next().unwrap()[1..]));
                }
                v.len() == *n
            }
            _ => false,
        };
        if full {
            done = Some(match stack.pop().unwrap() {
                Building::List(v, _) => Tree::List(v),
                Building::Map(v, _, _) => Tree::Map(v),
                Building::Object(v, _, _) => Tree::Object(v),
                Building::Opaque(_) => unreachable!(),
            });
            continue;
        }
        let token = it.next().unwrap();
        let (tag, rest) = token.split_at(1);
        let count = || rest.parse::<usize>().unwrap();
        match tag {
            "n" => done = Some(Tree::Null),
            "t" => done = Some(Tree::Bool(true)),
            "f" => done = Some(Tree::Bool(false)),
            "i" => done = Some(Tree::Int(rest.parse().unwrap())),
            "d" => {
                let b: [u8; 8] = unhex(rest).try_into().unwrap();
                done = Some(Tree::Float(f64::from_be_bytes(b)));
            }
            "s" => done = Some(Tree::Bytes(unhex(rest))),
            "L" => stack.push(Building::List(Vec::new(), count())),
            "M" => stack.push(Building::Map(Vec::new(), count(), None)),
            "O" => stack.push(Building::Object(Vec::new(), count(), None)),
            "J" => stack.push(Building::Opaque(count())),
            "R" => done = Some(Tree::Recursion),
            "U" => done = Some(Tree::Unsupported),
            "E" => done = Some(Tree::NonBackedEnum),
            _ => panic!("a token {token:?}"),
        }
    }
}

/// An open array or object being written.
enum Writing<'a> {
    List(std::slice::Iter<'a, Tree>),
    /// A map whose keys run 0, 1, 2 … in order, written as a list.
    Values(std::slice::Iter<'a, (Key, Tree)>),
    Map(std::slice::Iter<'a, (Key, Tree)>),
    /// An object's properties as PHP keeps them: a name set again in its first place, with its
    /// last value.
    Object(std::vec::IntoIter<(&'a [u8], &'a Tree)>),
}

/// A decoded tree in the census's tokens, as PHP's values give it: an array whose keys run 0, 1,
/// 2 … in order is a list.
fn write_tree(t: &Tree) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<Writing> = Vec::new();
    let mut next = Some(t);
    loop {
        if let Some(t) = next.take() {
            match t {
                Tree::Null => out.push("n".into()),
                Tree::Bool(b) => out.push(if *b { "t" } else { "f" }.into()),
                Tree::Int(i) => out.push(format!("i{i}")),
                Tree::Float(x) => out.push(format!("d{}", hex(&x.to_be_bytes()))),
                Tree::Bytes(b) => out.push(format!("s{}", hex(b))),
                Tree::List(v) => {
                    out.push(format!("L{}", v.len()));
                    stack.push(Writing::List(v.iter()));
                }
                Tree::Map(v) => {
                    let list = v
                        .iter()
                        .enumerate()
                        .all(|(i, (k, _))| *k == Key::Int(i as i64));
                    if list {
                        out.push(format!("L{}", v.len()));
                        stack.push(Writing::Values(v.iter()));
                    } else {
                        out.push(format!("M{}", v.len()));
                        stack.push(Writing::Map(v.iter()));
                    }
                }
                Tree::Object(v) => {
                    let mut kept: Vec<(&[u8], &Tree)> = Vec::new();
                    for (k, t) in v {
                        match kept.iter_mut().find(|(n, _)| *n == &k[..]) {
                            Some(e) => e.1 = t,
                            None => kept.push((k, t)),
                        }
                    }
                    out.push(format!("O{}", kept.len()));
                    stack.push(Writing::Object(kept.into_iter()));
                }
                other => panic!("decoded {other:?}"),
            }
        }
        let Some(top) = stack.last_mut() else { break };
        let item = match top {
            Writing::List(it) => it.next().map(|t| (None, t)),
            Writing::Values(it) => it.next().map(|(_, t)| (None, t)),
            Writing::Map(it) => it.next().map(|(k, t)| {
                let k = match k {
                    Key::Int(i) => format!("i{i}"),
                    Key::Bytes(b) => format!("s{}", hex(b)),
                };
                (Some(k), t)
            }),
            Writing::Object(it) => it.next().map(|(k, t)| (Some(format!("s{}", hex(k))), t)),
        };
        match item {
            Some((k, t)) => {
                out.extend(k);
                next = Some(t);
            }
            None => {
                stack.pop();
            }
        }
    }
    out.join(" ")
}

/// The census's opaque parts, each given once, and the order they were asked for.
struct Parts {
    trees: HashMap<usize, Tree>,
    called: Vec<usize>,
}

impl Supply for Parts {
    type Stop = ();
    fn expand(&mut self, id: usize) -> Result<Tree, ()> {
        self.called.push(id);
        Ok(self.trees.remove(&id).expect("a part asked for once"))
    }
}

fn last<T>(o: &Outcome<T>) -> String {
    let code = o.last.unwrap_or(SENTINEL);
    format!("last {code} {}", esc(message(code)))
}

fn throw(e: Error) -> String {
    format!("throw {} {}", e.code(), esc(e.message()))
}

fn encode_case(fields: &[&str]) -> Vec<String> {
    let flags: i64 = fields[0].parse().unwrap();
    let depth: i64 = fields[1].parse().unwrap();
    let mut parts = Parts {
        trees: HashMap::new(),
        called: Vec::new(),
    };
    let tree = read_tree(&fields[2..], &mut parts.trees);
    let e = match encode(tree, flags, depth, &mut parts, CEILING) {
        Ok(e) => e,
        Err(Failed::TooLong(n)) => return vec![format!("refused: {n} bytes")],
        Err(Failed::Stopped(())) => unreachable!(),
    };
    let mut lines = Vec::new();
    if !parts.called.is_empty() {
        let ids: Vec<String> = parts.called.iter().map(usize::to_string).collect();
        lines.push(format!("called {}", ids.join(",")));
    }
    let o = encoded(flags, e);
    lines.push(match &o.answer {
        Answer::Value(Some(text)) => format!("text x{}", hex(text)),
        Answer::Value(None) => "false".into(),
        Answer::Throw(e) => throw(*e),
    });
    lines.push(last(&o));
    lines
}

fn decode_case(fields: &[&str]) -> Vec<String> {
    let associative = match fields[0] {
        "t" => Some(true),
        "f" => Some(false),
        _ => None,
    };
    let depth: i64 = fields[1].parse().unwrap();
    let flags: i64 = fields[2].parse().unwrap();
    let text = unhex(&fields[3][1..]);
    let o = decoded(
        flags,
        decode(&text, as_arrays(associative, flags), depth, flags),
    );
    let answer = match &o.answer {
        Answer::Value(t) => format!("value {}", write_tree(t)),
        Answer::Throw(e) => throw(*e),
    };
    vec![answer, last(&o)]
}

fn validate_case(fields: &[&str]) -> Vec<String> {
    let depth: i64 = fields[0].parse().unwrap();
    let flags: i64 = fields[1].parse().unwrap();
    let text = unhex(&fields[2][1..]);
    let o = validated(validate(&text, depth, flags));
    let answer = match o.answer {
        Answer::Value(b) => format!("bool {}", if b { 't' } else { 'f' }),
        Answer::Throw(_) => unreachable!(),
    };
    vec![answer, last(&o)]
}

fn args_case(fields: &[&str]) -> Vec<String> {
    let depth: i64 = fields[1].parse().unwrap();
    let flags: i64 = fields[2].parse().unwrap();
    let r = match fields[0] {
        "decode" => decode_args(depth),
        _ => validate_args(depth, flags),
    };
    vec![match r {
        Ok(()) => "ok".into(),
        Err(m) => format!("valueerror {}", esc(&m)),
    }]
}

const KINDS: [&str; 4] = ["encode", "decode", "validate", "args"];

fn starts_case(line: &str) -> bool {
    KINDS.contains(&line.split(' ').next().unwrap_or("")) || line.starts_with("cases ")
}

#[test]
fn census() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/json/census.out");
    let text = std::fs::read_to_string(path).expect("tests/json/census.out");
    let mut lines = text.lines().peekable();
    let mut groups: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut apart = Vec::new();
    let mut cases = 0;
    let mut said = None;
    while let Some(line) = lines.next() {
        if line == "end" {
            break;
        }
        if let Some(n) = line.strip_prefix("cases ") {
            said = Some(n.parse::<usize>().unwrap());
            continue;
        }
        let fields: Vec<&str> = line.split(' ').collect();
        let mut want = Vec::new();
        while let Some(next) = lines.peek() {
            if starts_case(next) || *next == "end" {
                break;
            }
            want.push(lines.next().unwrap().to_string());
        }
        let got = match fields[0] {
            "encode" => encode_case(&fields[2..]),
            "decode" => decode_case(&fields[2..]),
            "validate" => validate_case(&fields[2..]),
            "args" => args_case(&fields[1..]),
            _ => panic!("a line that starts no case: {line:?}"),
        };
        cases += 1;
        let group = groups
            .entry(format!("{} {}", fields[0], fields[1]))
            .or_default();
        if got == want {
            group.0 += 1;
        } else {
            group.1 += 1;
            let shown: String = line.chars().take(300).collect();
            let cut = |v: &[String]| -> String {
                let v: Vec<String> = v
                    .iter()
                    .map(|l| match l.strip_prefix("text x") {
                        Some(h) => format!("text {}", esc(&unhex(h))),
                        None => l.clone(),
                    })
                    .collect();
                format!("{v:?}").chars().take(400).collect()
            };
            apart.push(format!(
                "{shown}\n  PHP {}\n  whp {}",
                cut(&want),
                cut(&got)
            ));
        }
    }
    assert_eq!(said, Some(cases), "the census's own count");
    for (g, (same, not)) in &groups {
        println!("{g}: {same} SAME, {not} not");
    }
    let shown: Vec<&String> = apart.iter().take(20).collect();
    assert!(
        apart.is_empty(),
        "{} of {cases} cases apart:\n{shown:#?}",
        apart.len()
    );
}

/// The ceiling, and a tree deeper than the thread's stack could walk, written and let go of.
#[test]
fn ceiling_and_depth() {
    let mut parts = Parts {
        trees: HashMap::new(),
        called: Vec::new(),
    };
    let long = Tree::List(vec![Tree::Bytes(vec![b'a'; 20])]);
    assert_eq!(
        encode(long, 0, 512, &mut parts, 10),
        Err(Failed::TooLong(23))
    );
    let deep = (0..1_000_000).fold(Tree::Null, |t, _| Tree::List(vec![t]));
    let e = encode(deep, 0, 2_000_000, &mut parts, CEILING).unwrap();
    assert_eq!(e.deepest, 1_000_000);
    assert_eq!(e.text.len(), 2_000_004);
    let text = [vec![b'['; 4000], vec![b']'; 4000]].concat();
    let t = decode(&text, true, 5000, 0).unwrap();
    drop(t);
}

/// An array is a list where its keys run 0, 1, 2 … in order, and a map otherwise.
#[test]
fn arrays() {
    let entries = |keys: &[i64]| keys.iter().map(|&k| (Key::Int(k), Tree::Int(k))).collect();
    assert!(matches!(Tree::array(entries(&[0, 1, 2])), Tree::List(_)));
    assert!(matches!(Tree::array(Vec::new()), Tree::List(_)));
    assert!(matches!(Tree::array(entries(&[1, 2])), Tree::Map(_)));
    assert!(matches!(Tree::array(entries(&[1, 0])), Tree::Map(_)));
    let named = vec![(Key::Bytes(b"0".to_vec()), Tree::Null)];
    assert!(matches!(Tree::array(named), Tree::Map(_)));
}
