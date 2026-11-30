// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The census: every line of `tests/random/*.out`, PHP's own answers, against the module. A text
//! PHP wrote as its length and CRC-32 is compared the same way.

use super::*;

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

/// A text as the pages write it: whole up to 300 bytes, past that its length and CRC-32.
fn digest(s: &str) -> String {
    if s.len() > 300 {
        format!("crc {} {:08x}", s.len(), crc32(s.as_bytes()))
    } else {
        s.to_string()
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn fbits(f: f64) -> String {
    format!("{:016x}", f.to_bits())
}

fn read(name: &str) -> String {
    let path = format!("{}/../tests/random/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("tests/random/{name}"));
    assert!(text.ends_with("\nend\n"), "{name} does not end whole");
    text
}

#[derive(Default)]
struct Tally {
    same: usize,
    refused: usize,
    apart: Vec<String>,
}

impl Tally {
    fn check(&mut self, what: &str, want: &str, got: &str) {
        if want == got {
            self.same += 1;
        } else {
            self.apart
                .push(format!("{what}: PHP {want:?}, whp {got:?}"));
        }
    }

    /// A case whp refuses by name, `MT_RAND_PHP`'s: counted, never compared with PHP's value.
    fn refused(&mut self, what: &str, refused: bool) {
        if refused {
            self.refused += 1;
        } else {
            self.apart
                .push(format!("{what}: not refused as MT_RAND_PHP"));
        }
    }

    fn finish(self, name: &str) {
        let n = self.apart.len();
        for a in &self.apart {
            eprintln!("{a}");
        }
        eprintln!(
            "{name}: {} SAME, {} refused, {n} not SAME",
            self.same, self.refused
        );
        assert_eq!(n, 0, "{name}: {n} not SAME");
    }
}

/// The engines the pages use, built as each page builds them.
enum Built {
    Mt(Box<Mt19937>),
    Pcg(PcgOneseq128XslRr64),
    Xoshiro(Xoshiro256StarStar),
    /// The pages' `Cut`: the first `k` bytes of each Xoshiro256StarStar output, its bytes twice.
    Cut {
        e: Xoshiro256StarStar,
        k: usize,
        calls: usize,
    },
    /// The pages' `Seq`: the outputs its name lists, in turn and over again.
    Seq {
        outs: Vec<Vec<u8>>,
        calls: usize,
    },
}

fn mt(e: Mt19937) -> Built {
    Built::Mt(Box::new(e))
}

impl Built {
    fn new(name: &str, seed: i64) -> Built {
        match name {
            "mt" => mt(Mt19937::new(seed)),
            "pcg" => Built::Pcg(PcgOneseq128XslRr64::from_int(seed)),
            "xoshiro" => Built::Xoshiro(Xoshiro256StarStar::from_int(seed)),
            seq if seq.starts_with("seq:") => {
                let mut outs = Vec::new();
                for item in seq[4..].split(',') {
                    let (h, n) = item.split_once('*').unwrap_or((item, "1"));
                    for _ in 0..n.parse::<usize>().unwrap() {
                        outs.push(unhex(h));
                    }
                }
                Built::Seq { outs, calls: 0 }
            }
            cut => Built::Cut {
                e: Xoshiro256StarStar::from_int(seed),
                k: cut[3..].parse().unwrap(),
                calls: 0,
            },
        }
    }

    /// The state as `__serialize` gives it, its words and numbers as the pages write them.
    fn words(&self) -> String {
        match self {
            Built::Mt(e) => {
                let (words, count, mode) = e.serialize();
                format!("{} #{count} #{mode}", words.join(" "))
            }
            Built::Pcg(e) => e.serialize().join(" "),
            Built::Xoshiro(e) => e.serialize().join(" "),
            _ => unreachable!(),
        }
    }

    /// The state as `draws.php` writes it after a case.
    fn state(&self) -> String {
        match self {
            Built::Mt(e) => format!("{} at {}", digest(&self.words()), e.serialize().1),
            Built::Cut { calls, .. } | Built::Seq { calls, .. } => format!("calls {calls}"),
            _ => digest(&self.words()),
        }
    }
}

impl Engine for Built {
    fn generate(&mut self) -> Result<Output, Failure> {
        match self {
            Built::Mt(e) => e.generate(),
            Built::Pcg(e) => e.generate(),
            Built::Xoshiro(e) => e.generate(),
            Built::Cut { e, k, calls } => {
                *calls += 1;
                let mut bytes = e.next_u64().to_le_bytes().to_vec();
                bytes.extend_from_within(..);
                bytes.truncate(*k);
                user_output(&bytes)
            }
            Built::Seq { outs, calls } => {
                *calls += 1;
                user_output(&outs[(*calls - 1) % outs.len()])
            }
        }
    }
}

fn outputs(e: &mut Built, n: usize) -> String {
    (0..n)
        .map(|_| hex(&e.generate().unwrap().bytes()))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn engines() {
    let text = read("engines.out");
    let mut t = Tally::default();
    let mut lines = text.lines().peekable();
    let mut jumped: Option<(String, Built)> = None;
    while let Some(line) = lines.next() {
        let w: Vec<&str> = line.split(' ').collect();
        match w[0] {
            "engine" => {
                let seed = |s: &str| -> i64 { s.parse().unwrap() };
                if w[1] == "mt-php" {
                    t.refused(line, Mt19937::seeded(seed(w[3]), 1) == Err(Refused::Legacy));
                    while lines
                        .next_if(|l| !l.starts_with("engine ") && !l.starts_with("jump "))
                        .is_some()
                    {}
                    continue;
                }
                let mut e: Built = match (w[1], w[2]) {
                    (name, "int") => Built::new(name, seed(w[3])),
                    ("pcg", "string") => Built::Pcg(PcgOneseq128XslRr64::from_bytes(
                        &unhex(w[3]).try_into().unwrap(),
                    )),
                    ("xoshiro", "string") => Built::Xoshiro(
                        Xoshiro256StarStar::from_bytes(&unhex(w[3]).try_into().unwrap()).unwrap(),
                    ),
                    _ => panic!("{line}"),
                };
                let mut block = String::new();
                for i in 0..10_000 {
                    let h = hex(&e.generate().unwrap().bytes());
                    if i < 32 {
                        t.check(
                            &format!("{line}: output {i}"),
                            lines.next().unwrap(),
                            &format!("out {h}"),
                        );
                        continue;
                    }
                    block.push_str(&h);
                    block.push('\n');
                    if block.len() == 1000 * (h.len() + 1) || i == 9999 {
                        let got = format!(
                            "block {} {:08x}",
                            block.len() / (h.len() + 1),
                            crc32(block.as_bytes())
                        );
                        t.check(
                            &format!("{line}: the block to output {i}"),
                            lines.next().unwrap(),
                            &got,
                        );
                        block.clear();
                    }
                }
                let state = lines.next().unwrap();
                t.check(
                    &format!("{line}: the state"),
                    state,
                    &format!("state {}", e.words()),
                );
                // The state read back gives the outputs that follow it.
                let words: Vec<&[u8]> = state.split(' ').skip(1).map(str::as_bytes).collect();
                let mut back = match &e {
                    Built::Mt(_) => {
                        let n = |w: &[u8]| {
                            std::str::from_utf8(&w[1..])
                                .unwrap()
                                .parse::<i64>()
                                .unwrap()
                        };
                        mt(
                            Mt19937::unserialize(&words[..624], n(words[624]), n(words[625]))
                                .unwrap(),
                        )
                    }
                    Built::Pcg(_) => Built::Pcg(PcgOneseq128XslRr64::unserialize(&words).unwrap()),
                    Built::Xoshiro(_) => {
                        Built::Xoshiro(Xoshiro256StarStar::unserialize(&words).unwrap())
                    }
                    _ => unreachable!(),
                };
                let next = lines.next().unwrap();
                t.check(
                    &format!("{line}: next"),
                    next,
                    &format!("next {}", outputs(&mut e, 4)),
                );
                t.check(
                    &format!("{line}: next, from the state read back"),
                    next,
                    &format!("next {}", outputs(&mut back, 4)),
                );
            }
            "jump" => {
                // A jump continues the engine of the line before it when that has the same seed.
                let key = format!("{} {}", w[1], w[2]);
                if jumped.as_ref().is_none_or(|(k, _)| *k != key) {
                    jumped = Some((key.clone(), Built::new(w[1], w[2].parse().unwrap())));
                }
                let e = &mut jumped.as_mut().unwrap().1;
                match e {
                    Built::Pcg(p) => p.jump(w[3].parse::<i64>().unwrap() as u64),
                    Built::Xoshiro(x) if w[3] == "jump" => x.jump(),
                    Built::Xoshiro(x) => x.jump_long(),
                    _ => unreachable!(),
                }
                let words = e.words();
                let got = format!("jump {key} {} {words} {}", w[3], outputs(e, 2));
                t.check(line, line, &got);
            }
            "back" if w[1] == "mt-php" => {
                t.refused(line, Mt19937::seeded(1, 1) == Err(Refused::Legacy));
            }
            "back" if w[2] == "mode" && w[3] == "1" => {
                t.refused(line, read_back(w[1], "mode 1") == "refused by name");
            }
            "back" => {
                let got = read_back(
                    w[1],
                    &w[2..w.len() - if w[w.len() - 2] == "ok" { 2 } else { 1 }].join(" "),
                );
                let want = if w[w.len() - 2] == "ok" {
                    format!("ok {}", w[w.len() - 1])
                } else {
                    "refused".to_string()
                };
                t.check(line, &want, &got);
            }
            "end" => {}
            _ => panic!("{line}"),
        }
    }
    t.finish("engines");
}

/// A key as the pages write it.
#[derive(Clone, Debug, PartialEq)]
enum Key {
    Int(i64),
    Str(String),
}

fn key_text(k: &Key) -> String {
    match k {
        Key::Int(i) => i.to_string(),
        Key::Str(s) => format!("\"{s}\""),
    }
}

/// The pages' `make_array`: its storage, each slot an element's key or the hole a removal left.
fn make_array(kind: &str, n: i64) -> Vec<Option<Key>> {
    let mut slots: Vec<Option<Key>> = (0..n)
        .map(|i| {
            Some(match kind {
                "packed" | "holes" => Key::Int(i),
                "strings" => Key::Str(format!("k{i}")),
                _ if i % 2 == 1 => Key::Str(format!("s{i}")),
                _ => Key::Int(3 * n - i),
            })
        })
        .collect();
    if kind == "holes" {
        for s in &mut slots {
            if matches!(s, Some(Key::Int(i)) if *i % 3 == 1) {
                *s = None;
            }
        }
    }
    while matches!(slots.last(), Some(None)) {
        slots.pop();
    }
    slots
}

fn boundary(name: &str) -> Boundary {
    match name {
        "ClosedOpen" => Boundary::ClosedOpen,
        "ClosedClosed" => Boundary::ClosedClosed,
        "OpenClosed" => Boundary::OpenClosed,
        "OpenOpen" => Boundary::OpenOpen,
        _ => panic!("{name}"),
    }
}

fn thrown(class: &str, message: &str) -> String {
    format!("! {class}: {message}")
}

fn failure(f: Failure) -> String {
    match f {
        Failure::Empty => thrown(
            "Random\\BrokenRandomEngineError",
            "A random engine must return a non-empty string",
        ),
        Failure::Rejected => thrown(
            "Random\\BrokenRandomEngineError",
            "Failed to generate an acceptable random number in 50 attempts",
        ),
        Failure::Os => panic!("the operating system gave no randomness"),
    }
}

fn many(n: usize, mut f: impl FnMut() -> Result<String, Failure>) -> Result<String, Failure> {
    let mut v = Vec::new();
    for _ in 0..n {
        v.push(f()?);
    }
    Ok(v.join(" "))
}

/// The keys `pickArrayKeys` or `array_rand` gives, or PHP's refusal of `$num`.
fn picked(
    r: &mut Randomizer,
    kind: &str,
    n: i64,
    num: i64,
    prefix: &str,
) -> Result<Result<Vec<Key>, String>, Failure> {
    let slots = make_array(kind, n);
    let keys: Vec<Key> = slots.iter().flatten().cloned().collect();
    if num < 1 || num as usize > keys.len() {
        return Ok(Err(thrown(
            "ValueError",
            &format!(
                "{prefix}(): Argument #2 ($num) must be between 1 and the number of elements in argument #1 ($array)"
            ),
        )));
    }
    let present: Vec<bool> = slots.iter().map(Option::is_some).collect();
    Ok(Ok(r
        .pick_keys(&present, num as usize)?
        .into_iter()
        .map(|i| keys[i].clone())
        .collect()))
}

/// One case of `draws.out`: what whp gives for it.
fn draw_case(r: &mut Randomizer, method: &str, a: &[&str]) -> Result<String, Failure> {
    let int = |s: &str| -> i64 { s.parse().unwrap() };
    let m = |s: &str| format!("Random\\Randomizer::{s}");
    Ok(match method {
        "getInt" => {
            let (lo, hi) = (int(a[0]), int(a[1]));
            if hi < lo {
                let text = format!(
                    "{}(): Argument #2 ($max) must be greater than or equal to argument #1 ($min)",
                    m(method)
                );
                return Ok(thrown("ValueError", &text));
            }
            many(16, || Ok(r.get_int(lo, hi)?.to_string()))?
        }
        "nextInt" => many(16, || Ok(r.next_int()?.to_string()))?,
        "getBytes" => {
            let n = int(a[0]);
            if n < 1 {
                return Ok(thrown(
                    "ValueError",
                    &format!(
                        "{}(): Argument #1 ($length) must be greater than 0",
                        m(method)
                    ),
                ));
            }
            hex(&r.get_bytes(n as usize)?)
        }
        "getBytesFromString" => {
            let (s, n) = if a.len() == 2 {
                (unhex(a[0]), int(a[1]))
            } else {
                (Vec::new(), int(a[0]))
            };
            if s.is_empty() {
                return Ok(thrown(
                    "ValueError",
                    &format!("{}(): Argument #1 ($string) must not be empty", m(method)),
                ));
            }
            hex(&r.get_bytes_from_string(&s, n as usize)?)
        }
        "shuffleBytes" => {
            let mut s = if a.is_empty() {
                Vec::new()
            } else {
                unhex(a[0])
            };
            r.shuffle(&mut s)?;
            hex(&s)
        }
        "shuffleArray" => {
            let mut v: Vec<i64> = (0..int(a[0])).collect();
            r.shuffle(&mut v)?;
            v.iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        }
        "pickArrayKeys" => match picked(r, a[0], int(a[1]), int(a[2]), &m(method))? {
            Ok(keys) => keys.iter().map(key_text).collect::<Vec<_>>().join(" "),
            Err(refused) => refused,
        },
        "nextFloat" => many(16, || Ok(fbits(r.next_float()?)))?,
        "getFloat" => {
            let lo = f64::from_bits(u64::from_str_radix(a[0], 16).unwrap());
            let hi = f64::from_bits(u64::from_str_radix(a[1], 16).unwrap());
            let mut v = Vec::new();
            for _ in 0..16 {
                match r.get_float(lo, hi, boundary(a[2]))? {
                    Ok(f) => v.push(fbits(f)),
                    Err(refusal) => {
                        let text = match refusal {
                            FloatRefusal::MinNotFinite => format!("{}(): Argument #1 ($min) must be finite", m(method)),
                            FloatRefusal::MaxNotFinite => format!("{}(): Argument #2 ($max) must be finite", m(method)),
                            FloatRefusal::Order { closed: true } => format!(
                                "{}(): Argument #2 ($max) must be greater than or equal to argument #1 ($min)",
                                m(method)
                            ),
                            FloatRefusal::Order { closed: false } => {
                                format!("{}(): Argument #2 ($max) must be greater than argument #1 ($min)", m(method))
                            }
                            FloatRefusal::Empty => {
                                "The given interval is empty, there are no floats between argument #1 ($min) and argument #2 ($max)"
                                    .to_string()
                            }
                        };
                        return Ok(thrown("ValueError", &text));
                    }
                }
            }
            v.join(" ")
        }
        _ => panic!("{method}"),
    })
}

#[test]
fn draws() {
    let text = read("draws.out");
    let mut t = Tally::default();
    for line in text.lines().filter(|l| *l != "end") {
        let (head, rest) = line.split_once(" = ").unwrap();
        let (want, want_state) = rest.rsplit_once(" ~ ").unwrap();
        let w: Vec<&str> = head.split(' ').collect();
        if w[0] == "mt-php" {
            let seeded = Mt19937::seeded(w[1].parse().unwrap(), 1);
            t.refused(head, seeded == Err(Refused::Legacy));
            continue;
        }
        let mut e = Built::new(w[0], w[1].parse().unwrap());
        let got = match draw_case(&mut Randomizer { engine: &mut e }, w[2], &w[3..]) {
            Ok(s) => digest(&s),
            Err(f) => failure(f),
        };
        t.check(head, want, &got);
        t.check(&format!("{head}: the state after"), want_state, &e.state());
    }
    t.finish("draws");
}

/// One case of `global.out`: what whp gives for it.
fn global_case(g: &mut Global, what: &[&str]) -> Result<String, Failure> {
    let int = |s: &str| -> i64 { s.parse().unwrap() };
    Ok(match what[0] {
        "mt_rand" | "rand" if what.len() == 1 => many(32, || Ok(g.mt_rand()?.to_string()))?,
        "mt_rand" | "rand" => {
            let (lo, hi) = (int(what[1]), int(what[2]));
            if what[0] == "mt_rand" && hi < lo {
                let text = "mt_rand(): Argument #2 ($max) must be greater than or equal to argument #1 ($min)";
                return Ok(thrown("ValueError", text));
            }
            many(16, || {
                Ok(if what[0] == "rand" {
                    g.rand_range(lo, hi)?
                } else {
                    g.mt_rand_range(lo, hi)?
                }
                .to_string())
            })?
        }
        "str_shuffle" => {
            let mut s = if what.len() > 1 {
                unhex(what[1])
            } else {
                Vec::new()
            };
            g.shuffle(&mut s)?;
            hex(&s)
        }
        "shuffle" => {
            let slots = make_array(what[1], int(what[2]));
            let mut values: Vec<i64> = (0..int(what[2]))
                .filter(|i| slots.get(*i as usize).is_some_and(Option::is_some))
                .collect();
            g.shuffle(&mut values)?;
            format!(
                "[{}]",
                values
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
        "array_rand" => {
            let slots = make_array(what[1], int(what[2]));
            let keys: Vec<Key> = slots.iter().flatten().cloned().collect();
            let num = int(what[3]);
            if keys.is_empty() {
                return Ok(thrown(
                    "ValueError",
                    "array_rand(): Argument #1 ($array) must not be empty",
                ));
            }
            if num < 1 || num as usize > keys.len() {
                let text = "array_rand(): Argument #2 ($num) must be between 1 and the number of elements in argument #1 ($array)";
                return Ok(thrown("ValueError", text));
            }
            let present: Vec<bool> = slots.iter().map(Option::is_some).collect();
            let picked: Vec<String> = g
                .pick_keys(&present, num as usize)?
                .into_iter()
                .map(|i| key_text(&keys[i]))
                .collect();
            if num == 1 {
                picked[0].clone()
            } else {
                format!("[{}]", picked.join(","))
            }
        }
        _ => panic!("{what:?}"),
    })
}

#[test]
fn global() {
    let text = read("global.out");
    let mut t = Tally::default();
    for line in text.lines().filter(|l| *l != "end") {
        if let Some(max) = line.strip_prefix("max ") {
            t.check(line, max, &format!("{RAND_MAX} {RAND_MAX}"));
            continue;
        }
        let (head, rest) = line.split_once(" = ").unwrap();
        let (want, want_after) = rest.rsplit_once(" ~ ").unwrap();
        let w: Vec<&str> = head.split(' ').collect();
        let mut g = Global::default();
        let seeded = g.seed(Some(w[1].parse().unwrap()), w[2].parse().unwrap());
        if w[2] == "1" {
            t.refused(head, seeded == Ok(Err(Refused::Legacy)));
            continue;
        }
        seeded.unwrap().unwrap();
        let got = match global_case(&mut g, &w[3..]) {
            Ok(s) => digest(&s),
            Err(f) => failure(f),
        };
        t.check(head, want, &got);
        let after = format!("{} {}", g.mt_rand().unwrap(), g.mt_rand().unwrap());
        t.check(&format!("{head}: the two draws after"), want_after, &after);
    }
    t.finish("global");
}

/// One `shape` line of `shape.out`, as whp's own values give it.
fn shape_line(w: &[&str]) -> String {
    let int = |s: &str| -> i64 { s.parse().unwrap() };
    let count = |n: usize, mut f: Box<dyn FnMut() -> bool + '_>| (0..n).filter(|_| f()).count();
    let mut secure = Secure;
    let ok = match w[1] {
        "lcg_value" => {
            let mut lcg = Lcg::new().unwrap();
            count(
                10_000,
                Box::new(move || {
                    let v = lcg.value();
                    v > 0.0 && v < 1.0
                }),
            )
        }
        "generate" => count(
            1000,
            Box::new(|| secure.generate().unwrap().bytes().len() == 8),
        ),
        "getInt" => {
            let (lo, hi) = (int(w[2]), int(w[3]));
            let mut r = Randomizer {
                engine: &mut secure,
            };
            count(
                1000,
                Box::new(move || {
                    let v = r.get_int(lo, hi).unwrap();
                    v >= lo && v <= hi
                }),
            )
        }
        "getBytes" => Randomizer {
            engine: &mut secure,
        }
        .get_bytes(int(w[2]) as usize)
        .unwrap()
        .len(),
        "nextFloat" => {
            let mut r = Randomizer {
                engine: &mut secure,
            };
            count(
                1000,
                Box::new(move || (0.0..1.0).contains(&r.next_float().unwrap())),
            )
        }
        "getFloat" => {
            let mut r = Randomizer {
                engine: &mut secure,
            };
            count(
                1000,
                Box::new(move || {
                    let v = r.get_float(-1.5, 2.5, Boundary::OpenOpen).unwrap().unwrap();
                    v > -1.5 && v < 2.5
                }),
            )
        }
        "mt_rand" => {
            let mut g = Global::default();
            count(
                1000,
                Box::new(move || (0..=RAND_MAX).contains(&g.mt_rand().unwrap())),
            )
        }
        _ => panic!("{w:?}"),
    };
    let head = w[..w.len() - 1].join(" ");
    format!("{head} {ok}")
}

#[test]
fn shape() {
    let text = read("shape.out");
    let mut t = Tally::default();
    for line in text.lines().filter(|l| *l != "end") {
        let w: Vec<&str> = line.split(' ').collect();
        match w[0] {
            "shape" => t.check(line, line, &shape_line(&w)),
            "unseeded" => {
                let (state, next) = line.split_once(" | ").unwrap();
                let words: Vec<&[u8]> = state.split(' ').skip(2).map(str::as_bytes).collect();
                if w[1] == "mt-php" {
                    // A state PHP made in MT_RAND_PHP reads back to the refusal.
                    let n = |w: &[u8]| {
                        std::str::from_utf8(&w[1..])
                            .unwrap()
                            .parse::<i64>()
                            .unwrap()
                    };
                    let back = Mt19937::unserialize(&words[..624], n(words[624]), n(words[625]));
                    t.refused(line, back == Err(Refused::Legacy));
                    continue;
                }
                let mut e = match w[1] {
                    "mt" => {
                        let n = |w: &[u8]| {
                            std::str::from_utf8(&w[1..])
                                .unwrap()
                                .parse::<i64>()
                                .unwrap()
                        };
                        mt(
                            Mt19937::unserialize(&words[..624], n(words[624]), n(words[625]))
                                .unwrap(),
                        )
                    }
                    "pcg" => Built::Pcg(PcgOneseq128XslRr64::unserialize(&words).unwrap()),
                    _ => Built::Xoshiro(Xoshiro256StarStar::unserialize(&words).unwrap()),
                };
                t.check(&format!("unseeded {}", w[1]), next, &outputs(&mut e, 4));
            }
            _ => panic!("{line}"),
        }
    }
    // whp's own engines made with no seed give states that read back to themselves.
    let mut mine: Vec<Built> = vec![
        mt(Mt19937::random().unwrap()),
        Built::Pcg(PcgOneseq128XslRr64::random().unwrap()),
        Built::Xoshiro(Xoshiro256StarStar::random().unwrap()),
    ];
    for e in &mut mine {
        let words = e.words();
        let w: Vec<&[u8]> = words.split(' ').map(str::as_bytes).collect();
        let mut back = match e {
            Built::Mt(_) => {
                let n = |w: &[u8]| {
                    std::str::from_utf8(&w[1..])
                        .unwrap()
                        .parse::<i64>()
                        .unwrap()
                };
                mt(Mt19937::unserialize(&w[..624], n(w[624]), n(w[625])).unwrap())
            }
            Built::Pcg(_) => Built::Pcg(PcgOneseq128XslRr64::unserialize(&w).unwrap()),
            _ => Built::Xoshiro(Xoshiro256StarStar::unserialize(&w).unwrap()),
        };
        t.check(
            "an engine made with no seed, read back",
            &outputs(e, 4),
            &outputs(&mut back, 4),
        );
    }
    t.finish("shape");
}

/// A `back` line of `engines.out`: the engine seeded with 1 after one output, its state changed as
/// `change` names, read back.
fn read_back(name: &str, change: &str) -> String {
    let mut e = Built::new(name, 1);
    e.generate().unwrap();
    let (mut words, mut count, mut mode) = match &e {
        Built::Mt(m) => m.serialize(),
        Built::Pcg(p) => (p.serialize(), 0, 0),
        Built::Xoshiro(x) => (x.serialize(), 0, 0),
        _ => unreachable!(),
    };
    let w = change.split(' ').collect::<Vec<_>>();
    match w[0] {
        "same" => {}
        "upper" => words[1] = words[1].to_uppercase(),
        "plus" => words[1] = format!("+{}", &words[1][1..]),
        "space" => words[1] = format!(" {}", &words[1][1..]),
        "short" => words[1] = words[1][1..].to_string(),
        "long" => words[1].push('0'),
        "fewer" => {
            words.remove(1);
        }
        "zeros" => words.iter_mut().for_each(|x| *x = "0".repeat(x.len())),
        "count" => count = w[1].parse().unwrap(),
        "mode" => mode = w[1].parse().unwrap(),
        _ => panic!("{change}"),
    }
    let bytes: Vec<&[u8]> = words.iter().map(|x| x.as_bytes()).collect();
    let back = match &e {
        Built::Mt(_) => Mt19937::unserialize(&bytes, count, mode).map(mt),
        Built::Pcg(_) => PcgOneseq128XslRr64::unserialize(&bytes)
            .map(Built::Pcg)
            .ok_or(Refused::Invalid),
        _ => Xoshiro256StarStar::unserialize(&bytes)
            .map(Built::Xoshiro)
            .ok_or(Refused::Invalid),
    };
    match back {
        Ok(mut b) => format!("ok {}", outputs(&mut b, 1)),
        Err(Refused::Invalid) => "refused".to_string(),
        Err(Refused::Legacy) => "refused by name".to_string(),
    }
}
