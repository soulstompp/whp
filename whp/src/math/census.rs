// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The math census: every line of `tests/math/census.out`, PHP's own answers, against the module,
//! every float compared by its bits; and `tests/math/built.php`, the built-ins' own math, run on
//! whp against `tests/math/built.out`.

use std::collections::BTreeMap;

use super::*;
use crate::value::Num;

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex"))
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn float(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).expect("a float's bits"))
}

fn int(s: &str) -> i64 {
    s.strip_prefix('i')
        .expect("an int")
        .parse()
        .expect("an int")
}

fn string(s: &str) -> Vec<u8> {
    unhex(s.strip_prefix('s').expect("a string"))
}

/// A number as the census writes it: an int, or a float's bits.
fn number(s: &str) -> Num {
    match s.strip_prefix('i') {
        Some(i) => Num::Int(i.parse().expect("an int")),
        None => Num::Float(float(s)),
    }
}

fn enc_float(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn enc_num(n: Num) -> String {
    match n {
        Num::Int(i) => format!("i{i}"),
        Num::Float(x) => enc_float(x),
    }
}

fn enc_bool(b: bool) -> String {
    format!("b{}", u8::from(b))
}

fn enc_thrown(t: &Thrown) -> String {
    format!(
        "T{}:{}",
        String::from_utf8_lossy(t.class),
        hex(t.message.as_bytes())
    )
}

/// An answer and its notes as one line's tail writes them.
fn noted(value: String, deprecated: Option<&str>) -> String {
    match deprecated {
        Some(d) => format!("{value} d{}", hex(d.as_bytes())),
        None => value,
    }
}

/// whp's answer to one call of the census, written as the census writes PHP's.
fn answer(f: &str, args: &[&str]) -> String {
    let unary = |g: fn(f64) -> f64| enc_float(g(float(args[0])));
    let binary = |g: fn(f64, f64) -> f64| enc_float(g(float(args[0]), float(args[1])));
    match (f, args.len()) {
        ("sin", 1) => unary(sin),
        ("cos", 1) => unary(cos),
        ("tan", 1) => unary(tan),
        ("asin", 1) => unary(asin),
        ("acos", 1) => unary(acos),
        ("atan", 1) => unary(atan),
        ("sinh", 1) => unary(sinh),
        ("cosh", 1) => unary(cosh),
        ("tanh", 1) => unary(tanh),
        ("asinh", 1) => unary(asinh),
        ("acosh", 1) => unary(acosh),
        ("atanh", 1) => unary(atanh),
        ("exp", 1) => unary(exp),
        ("expm1", 1) => unary(expm1),
        ("log10", 1) => unary(log10),
        ("log1p", 1) => unary(log1p),
        ("deg2rad", 1) => unary(deg2rad),
        ("rad2deg", 1) => unary(rad2deg),
        ("is_nan", 1) => enc_bool(is_nan(float(args[0]))),
        ("is_infinite", 1) => enc_bool(is_infinite(float(args[0]))),
        ("atan2", 2) => binary(atan2),
        ("hypot", 2) => binary(hypot),
        ("fpow", 2) => binary(fpow),
        ("log", 1 | 2) => match log(float(args[0]), args.get(1).map(|b| float(b))) {
            Ok(x) => enc_float(x),
            Err(t) => enc_thrown(&t),
        },
        ("pow", 2) => {
            let n = pow(number(args[0]), number(args[1]));
            noted(enc_num(n.value), n.deprecated)
        }
        ("bindec" | "hexdec" | "octdec", 1) => {
            let s = string(args[0]);
            let n = match f {
                "bindec" => bindec(&s),
                "hexdec" => hexdec(&s),
                _ => octdec(&s),
            };
            noted(enc_num(n.value), n.deprecated)
        }
        ("decbin" | "dechex" | "decoct", 1) => {
            let n = int(args[0]);
            let s = match f {
                "decbin" => decbin(n),
                "dechex" => dechex(n),
                _ => decoct(n),
            };
            format!("s{}", hex(&s))
        }
        ("base_convert", 3) => {
            let n = base_convert(&string(args[0]), int(args[1]), int(args[2]));
            let value = match &n.value {
                Ok(s) => format!("s{}", hex(s)),
                Err(t) => enc_thrown(t),
            };
            noted(value, n.deprecated)
        }
        _ => panic!("a call the census does not know: {f}/{}", args.len()),
    }
}

/// How many arguments each function's lines carry before the answer, `log` aside.
fn arity(f: &str) -> usize {
    match f {
        "atan2" | "hypot" | "fpow" | "pow" => 2,
        "base_convert" => 3,
        _ => 1,
    }
}

#[derive(Default)]
struct Tally {
    same: BTreeMap<String, usize>,
    apart: BTreeMap<String, Vec<String>>,
}

#[test]
fn census() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/math/census.out");
    let text = std::fs::read_to_string(path).expect("tests/math/census.out");
    let mut tally = Tally::default();
    let mut ended = false;
    for line in text.lines() {
        if line == "end" {
            ended = true;
            continue;
        }
        let fields: Vec<&str> = line.split(' ').collect();
        let f = fields[0];
        // The answer and notes follow the arguments; a note starts with `d` and is never a
        // float's bits, which are 16 digits.
        let rest = &fields[1..];
        let notes_from = rest
            .iter()
            .rposition(|s| !(s.starts_with('d') && s.len() != 16))
            .map_or(0, |i| i + 1);
        // `log` takes one argument or two, and raises nothing.
        let n = if f == "log" { notes_from - 1 } else { arity(f) };
        let args = &rest[..n];
        let want = rest[n..].join(" ");
        let got = answer(f, args);
        if got == want {
            *tally.same.entry(f.to_string()).or_default() += 1;
        } else {
            tally
                .apart
                .entry(f.to_string())
                .or_default()
                .push(format!("{f}({}): PHP {want}, whp {got}", args.join(", ")));
        }
    }
    assert!(ended, "the census ends whole");
    let all: std::collections::BTreeSet<&String> =
        tally.same.keys().chain(tally.apart.keys()).collect();
    for f in all {
        let apart = tally.apart.get(f).map_or(0, Vec::len);
        eprintln!(
            "{f}: {} SAME, {apart} apart",
            tally.same.get(f).copied().unwrap_or(0)
        );
    }
    for (f, lines) in &tally.apart {
        for l in lines.iter().take(10) {
            eprintln!("  {l}");
        }
        if lines.len() > 10 {
            eprintln!("  … {} more of {f}", lines.len() - 10);
        }
    }
    let apart: usize = tally.apart.values().map(Vec::len).sum();
    assert_eq!(apart, 0, "lines apart from PHP");
}

/// A store holding the one page the built-ins' census runs.
struct One(&'static crate::Page);

impl crate::Store for One {
    fn kept(&self, _: &[u8], _: &[u8], _: &[u8]) -> Option<&'static crate::Page> {
        Some(self.0)
    }

    fn load(&self, _: &[u8], _: &[u8], _: &[u8]) -> Result<&'static crate::Page, crate::Refusal> {
        Ok(self.0)
    }
}

#[test]
fn built() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/math/");
    let path = format!("{dir}built.php");
    let source = std::fs::read(&path).expect("tests/math/built.php");
    let want = std::fs::read(format!("{dir}built.out")).expect("tests/math/built.out");
    let page: &'static crate::Page = Box::leak(Box::new(
        crate::compile_page(path.as_bytes(), &source).expect("built.php compiles"),
    ));
    let mut out = Vec::new();
    crate::run(&One(page), page, &mut out).expect("built.php runs");
    assert!(want.ends_with(b"\nend\n"), "built.out ends whole");
    let apart: Vec<String> = String::from_utf8_lossy(&want)
        .lines()
        .zip(String::from_utf8_lossy(&out).lines())
        .filter(|(p, w)| p != w)
        .take(10)
        .map(|(p, w)| format!("PHP {p}\n whp {w}"))
        .collect();
    assert!(
        apart.is_empty() && out == want,
        "built.php apart from PHP:\n{}",
        apart.join("\n")
    );
}
