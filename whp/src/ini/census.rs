// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The census: every case of `tests/ini/cases.txt` as PHP took it (`census.out`, written from
//! the oracle by `docs/plans/whp/settings.nu census`), against whp's reader and order on the same
//! files, flags and environment: the file loaded, the files scanned, every base setting's value
//! (stored only where it is not the table's default),
//! what `get_cfg_var` gives for every name the case can set, and stderr. A case PHP takes and whp
//! must refuse says so, and whp refuses it by those words. And `ini_parse_quantity` over
//! `quantities.txt`, against [`quantity`].

use std::collections::{HashMap, HashSet};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use super::{Cfg, Files, Host, Key, Way, quantity, settings, start};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/ini")
}

/// `path` with `.`, `..` and repeated slashes taken out.
fn normal(path: &[u8]) -> Vec<u8> {
    let mut parts: Vec<&[u8]> = Vec::new();
    for part in path.split(|c| *c == b'/') {
        match part {
            b"" | b"." => {}
            b".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    let mut out = Vec::new();
    for p in parts {
        out.push(b'/');
        out.extend_from_slice(p);
    }
    out
}

/// tests/ini, as the oracle sees it mounted at /w: no links.
struct Memory {
    files: HashMap<Vec<u8>, Vec<u8>>,
    dirs: HashSet<Vec<u8>>,
}

impl Memory {
    fn load() -> Memory {
        let mut m = Memory {
            files: HashMap::new(),
            dirs: HashSet::new(),
        };
        m.dirs.insert(b"/w".to_vec());
        let mut todo = vec![(dir(), b"/w".to_vec())];
        while let Some((real, virt)) = todo.pop() {
            for entry in std::fs::read_dir(&real).unwrap() {
                let entry = entry.unwrap();
                let mut v = virt.clone();
                v.push(b'/');
                v.extend_from_slice(entry.file_name().as_bytes());
                let kind = entry.file_type().unwrap();
                if kind.is_dir() {
                    m.dirs.insert(v.clone());
                    todo.push((entry.path(), v));
                } else if kind.is_file() {
                    m.files.insert(v, std::fs::read(entry.path()).unwrap());
                }
            }
        }
        m
    }
}

impl Files for Memory {
    fn read(&self, path: &[u8]) -> Option<Vec<u8>> {
        self.files.get(&normal(path)).cloned()
    }

    fn is_dir(&self, path: &[u8]) -> bool {
        self.dirs.contains(&normal(path))
    }

    fn files_in(&self, dir: &[u8]) -> Vec<Vec<u8>> {
        let d = normal(dir);
        self.files
            .keys()
            .filter_map(|p| {
                let slash = p.iter().rposition(|c| *c == b'/')?;
                (p[..slash] == d[..]).then(|| p[slash + 1..].to_vec())
            })
            .collect()
    }

    fn real(&self, path: &[u8]) -> Option<Vec<u8>> {
        let n = normal(path);
        (self.files.contains_key(&n) || self.dirs.contains(&n)).then_some(n)
    }
}

/// A value of cases.txt: `\n`, `\t` and `\\` unescaped.
fn case_value(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut b = s.bytes();
    while let Some(c) = b.next() {
        if c != b'\\' {
            out.push(c);
            continue;
        }
        match b.next() {
            Some(b'n') => out.push(b'\n'),
            Some(b't') => out.push(b'\t'),
            Some(o) => out.push(o),
            None => out.push(b'\\'),
        }
    }
    out
}

/// A value of census.out: `\\` and `\xHH` unescaped; `\N` for none.
fn out_value(s: &str) -> Option<Vec<u8>> {
    if s == "\\N" {
        return None;
    }
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && b.get(i + 1) == Some(&b'x') {
            let hex = std::str::from_utf8(&b[i + 2..i + 4]).unwrap();
            out.push(u8::from_str_radix(hex, 16).unwrap());
            i += 4;
        } else if b[i] == b'\\' && b.get(i + 1) == Some(&b'\\') {
            out.push(b'\\');
            i += 2;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    Some(out)
}

#[derive(Default)]
struct Case {
    name: String,
    serve: bool,
    env: Vec<Vec<u8>>,
    args: Vec<Vec<u8>>,
    refuse: Option<String>,
}

fn cases() -> Vec<Case> {
    let text = std::fs::read_to_string(dir().join("cases.txt")).unwrap();
    let mut out = Vec::new();
    let mut at = Case::default();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (k, v) = line.split_once(' ').unwrap_or((line, ""));
        match k {
            "case" => {
                at = Case {
                    name: v.to_string(),
                    ..Case::default()
                }
            }
            "way" => at.serve = v == "serve",
            "env" => at.env.push(case_value(v)),
            "arg" => at.args.push(case_value(v)),
            "refuse" => at.refuse = Some(v.to_string()),
            "end" => out.push(std::mem::take(&mut at)),
            other => panic!("cases.txt: {other}"),
        }
    }
    out
}

/// What PHP took in one case.
#[derive(Default)]
struct Took {
    whole: bool,
    loaded: Option<Vec<u8>>,
    scanned: Vec<Vec<u8>>,
    ini: HashMap<String, Option<Vec<u8>>>,
    cfg: HashMap<Vec<u8>, Cfg>,
    err: Vec<String>,
}

fn census() -> HashMap<String, Took> {
    let text = std::fs::read_to_string(dir().join("census.out")).unwrap();
    let mut out = HashMap::new();
    let mut name = String::new();
    let mut at = Took::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "case" => {
                name = f[1].to_string();
                at = Took::default();
            }
            "done" => {
                out.insert(std::mem::take(&mut name), std::mem::take(&mut at));
            }
            "end" => at.whole = true,
            "loaded" => at.loaded = out_value(f[1]),
            "scanned" => at.scanned.push(out_value(f[1]).unwrap()),
            "ini" => {
                at.ini.insert(f[1].to_string(), out_value(f[2]));
            }
            "cfg" => {
                at.cfg.insert(
                    out_value(f[1]).unwrap(),
                    Cfg::Value(out_value(f[2]).unwrap()),
                );
            }
            "item" => {
                let key = if let Some(n) = f[2].strip_prefix('i') {
                    Key::Int(n.parse().unwrap())
                } else {
                    Key::Str(out_value(&f[2][1..]).unwrap())
                };
                let entry = at
                    .cfg
                    .entry(out_value(f[1]).unwrap())
                    .or_insert_with(|| Cfg::Array(Vec::new()));
                if let Cfg::Array(items) = entry {
                    items.push((key, out_value(f[3]).unwrap()));
                }
            }
            "err" => at.err.push(f[1..].join("\t")),
            _ => {}
        }
    }
    out
}

fn show(v: &Option<Vec<u8>>) -> String {
    match v {
        None => "(none)".into(),
        Some(v) => format!("{:?}", String::from_utf8_lossy(v)),
    }
}

/// How whp's start differs from what PHP took; empty where it is the same.
fn differences(case: &Case, took: &Took, files: &Memory, asked: &HashSet<Vec<u8>>) -> Vec<String> {
    let mut env: HashMap<Vec<u8>, Vec<u8>> = HashMap::new();
    for e in [
        &b"HOME=/home/x"[..],
        b"E=env",
        b"EE=env2",
        b"EMPTY=",
        b"PHP_INI_SCAN_DIR=",
    ]
    .iter()
    .map(|e| e.to_vec())
    .chain(case.env.iter().cloned())
    {
        let eq = e.iter().position(|c| *c == b'=').unwrap();
        env.insert(e[..eq].to_vec(), e[eq + 1..].to_vec());
    }
    let lookup = |n: &[u8]| env.get(n).cloned();
    let (mut c, mut n, mut d) = (None, false, Vec::new());
    let mut args = case.args.iter();
    while let Some(a) = args.next() {
        match a.as_slice() {
            b"-n" => n = true,
            b"-c" => c = args.next().cloned(),
            b"-d" => d.push(args.next().unwrap().clone()),
            other => panic!(
                "{}: argument {:?}",
                case.name,
                String::from_utf8_lossy(other)
            ),
        }
    }
    let host = Host {
        way: if case.serve { Way::Serve } else { Way::Run },
        cwd: b"/w",
        c: c.as_deref(),
        n,
        d: &d,
        env: &lookup,
    };
    let started = start(&host, files);
    let mut diffs = Vec::new();
    let s = match (started, &case.refuse) {
        (Err(r), Some(words)) if r.what.contains(words.as_str()) => return diffs,
        (Err(r), _) => return vec![format!("whp refuses: {}", r.what)],
        (Ok(_), Some(words)) => return vec![format!("whp takes what it must refuse ({words})")],
        (Ok(s), None) => s,
    };
    if !took.whole {
        diffs.push("the oracle's page did not end".into());
    }
    if s.loaded != took.loaded {
        diffs.push(format!(
            "loaded {} for {}",
            show(&s.loaded),
            show(&took.loaded)
        ));
    }
    if s.scanned != took.scanned {
        diffs.push(format!("scanned {:?} for {:?}", s.scanned, took.scanned));
    }
    for (setting, value) in &s.settings {
        let t = match took.ini.get(setting.name()) {
            Some(t) => t.clone(),
            None => setting.default().map(<[u8]>::to_vec),
        };
        if t != *value {
            diffs.push(format!(
                "{} = {} for {}",
                setting.name(),
                show(value),
                show(&t)
            ));
        }
    }
    for name in took.ini.keys() {
        if super::setting(name.as_bytes()).is_none() {
            diffs.push(format!("census.out holds {name}, which is no base setting"));
        }
    }
    for name in asked {
        let mine = s.config.get(name);
        if mine != took.cfg.get(name) {
            diffs.push(format!(
                "get_cfg_var({:?}) = {:?} for {:?}",
                String::from_utf8_lossy(name),
                mine,
                took.cfg.get(name)
            ));
        }
    }
    for name in s.config.names() {
        if !asked.contains(name) {
            diffs.push(format!(
                "names.txt lacks {:?}",
                String::from_utf8_lossy(name)
            ));
        }
    }
    if s.stderr != took.err {
        diffs.push(format!("stderr {:?} for {:?}", s.stderr, took.err));
    }
    diffs
}

#[test]
fn census_of_settings() {
    let files = Memory::load();
    let took = census();
    let asked: HashSet<Vec<u8>> = std::fs::read_to_string(dir().join("names.txt"))
        .unwrap()
        .lines()
        .map(|l| l.as_bytes().to_vec())
        .collect();
    assert_eq!(settings().len(), 174);
    let mut counts: HashMap<&str, [u32; 3]> = HashMap::new();
    let mut wrong = Vec::new();
    let cases = cases();
    for case in &cases {
        let t = took
            .get(&case.name)
            .unwrap_or_else(|| panic!("census.out lacks {}", case.name));
        let kind = case.name.split('_').next().unwrap();
        let diffs = differences(case, t, &files, &asked);
        let c = counts.entry(kind).or_default();
        if diffs.is_empty() {
            c[if case.refuse.is_some() { 1 } else { 0 }] += 1;
        } else {
            c[2] += 1;
            wrong.push(format!("{}: {}", case.name, diffs.join("; ")));
        }
    }
    let mut kinds: Vec<_> = counts.into_iter().collect();
    kinds.sort();
    for (kind, [same, refused, not]) in &kinds {
        eprintln!("census {kind}: {same} SAME, {refused} refused as listed, {not} not SAME");
    }
    assert!(
        wrong.is_empty(),
        "{} of {} cases not SAME:\n{}",
        wrong.len(),
        cases.len(),
        wrong.join("\n")
    );
}

#[test]
fn census_of_quantities() {
    let text = std::fs::read_to_string(dir().join("quantities.out")).unwrap();
    let mut wrong = Vec::new();
    let mut n = 0;
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let input = case_value(f[1]);
        let want = if f[3] == "warns" {
            None
        } else {
            Some(f[2].parse::<i64>().unwrap())
        };
        n += 1;
        if quantity(&input) != want {
            wrong.push(format!("{:?}: {:?} for {:?}", f[1], quantity(&input), want));
        }
    }
    assert!(n > 0);
    assert!(
        wrong.is_empty(),
        "quantities not SAME:\n{}",
        wrong.join("\n")
    );
}
