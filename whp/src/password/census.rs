// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The census: PHP's answers kept in `tests/password/`, each compared with whp's
//! (`cargo test --release password`).

use std::collections::BTreeSet;

use super::{
    Algo, HashError, Info, Options, argon, crypt, draw_salt, hash, info, needs_rehash, verify,
};

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[derive(Default)]
struct Tally {
    same: usize,
    apart: Vec<String>,
    by: std::collections::BTreeMap<String, (usize, usize)>,
}

impl Tally {
    fn check(&mut self, kind: &str, what: &str, want: &str, got: &str) {
        let e = self.by.entry(kind.to_string()).or_default();
        if want == got {
            self.same += 1;
            e.0 += 1;
        } else {
            e.1 += 1;
            self.apart
                .push(format!("{kind} {what}: PHP {want:?}, whp {got:?}"));
        }
    }

    fn finish(self, page: &str) {
        for (k, (s, a)) in &self.by {
            eprintln!("{page} {k}: {s} SAME, {a} not");
        }
        let mut shown: Vec<&String> = Vec::new();
        for k in self.by.keys() {
            shown.extend(
                self.apart
                    .iter()
                    .filter(|a| a.starts_with(&format!("{k} ")))
                    .take(6),
            );
        }
        assert!(
            self.apart.is_empty(),
            "{page}: {} SAME, {} apart:\n{shown:#?}",
            self.same,
            self.apart.len()
        );
    }
}

/// `k=v,…` as the pages write options, `-` for none.
fn options(s: &str) -> Options {
    let mut o = Options::default();
    if s == "-" {
        return o;
    }
    for kv in s.split(',') {
        let (k, v) = kv.split_once('=').unwrap();
        let v: i64 = v.parse().unwrap();
        match k {
            "cost" => o.cost = Some(v),
            "memory_cost" => o.memory_cost = Some(v),
            "time_cost" => o.time_cost = Some(v),
            "threads" => o.threads = Some(v),
            _ => panic!("option {k}"),
        }
    }
    o
}

fn info_text(i: Info) -> String {
    match i {
        Info::Unknown => "- unknown -".into(),
        Info::Bcrypt { cost } => format!("2y bcrypt cost={cost}"),
        Info::Argon2 {
            algo,
            memory_cost,
            time_cost,
            threads,
        } => format!(
            "{} {} memory_cost={memory_cost},time_cost={time_cost},threads={threads}",
            algo.name(),
            algo.long_name()
        ),
    }
}

fn read(page: &str) -> String {
    let path = format!("{}/../tests/password/{page}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(text.ends_with("\nend\n"), "{page} does not end whole");
    text
}

#[test]
fn crypt_census() {
    let text = read("crypt.out");
    let mut t = Tally::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split(' ').collect();
        match f[0] {
            "crypt" => {
                let (p, s) = (unhex(f[1]), unhex(f[2]));
                let scheme = scheme(&s);
                t.check(
                    scheme,
                    &format!("{} {}", f[1], f[2]),
                    f[3],
                    &hex(&crypt(&p, &s)),
                );
            }
            "verify" => {
                let (p, h) = (unhex(f[1]), unhex(f[2]));
                let got = if verify(&p, &h) { "1" } else { "0" };
                t.check(
                    &format!("verify {}", scheme(&h)),
                    &format!("{} {}", f[1], f[2]),
                    f[3],
                    got,
                );
            }
            "info" => {
                let h = unhex(f[1]);
                t.check("info", f[1], &f[2..].join(" "), &info_text(info(&h)));
            }
            "rehash" => {
                let h = unhex(f[1]);
                let algo = match f[2] {
                    "null" => Some(Algo::DEFAULT),
                    a if a.starts_with('i') => Algo::from_int(a[1..].parse().unwrap()),
                    a => Algo::from_name(&unhex(&a[1..])),
                };
                let got = if needs_rehash(&h, algo, &options(f[3])) {
                    "1"
                } else {
                    "0"
                };
                t.check("rehash", &f[1..4].join(" "), f[4], got);
            }
            "end" => {}
            tag => panic!("crypt.out: a line tagged {tag}"),
        }
    }
    t.finish("crypt.out");
}

/// Which scheme a salt or a stored hash is, for the tally.
fn scheme(s: &[u8]) -> &'static str {
    if s.starts_with(b"$1$") {
        "md5"
    } else if s.starts_with(b"$2") {
        "blowfish"
    } else if s.starts_with(b"$5$") {
        "sha256"
    } else if s.starts_with(b"$6$") {
        "sha512"
    } else if s.starts_with(b"$argon2") {
        "argon2"
    } else if s.starts_with(b"_") {
        "extended des"
    } else {
        "standard des"
    }
}

#[test]
fn hash_census() {
    let text = read("hash.out");
    let mut t = Tally::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split(' ').collect();
        match f[0] {
            "hash" => {
                let algo = Algo::from_name(f[1].as_bytes()).unwrap();
                let o = options(f[2]);
                let p = unhex(f[3]);
                let what = format!("{} {} {}", f[1], f[2], f[3]);
                if let Some(msg) = f[4].strip_prefix('E') {
                    let got = match hash(&p, algo, &o, b"abcdefghijklmnopqrstuv") {
                        Err(HashError::Value(m)) => hex(m.as_bytes()),
                        other => format!("{other:?}"),
                    };
                    t.check(&format!("hash {} refused", f[1]), &what, msg, &got);
                    continue;
                }
                let stored = unhex(f[4]);
                let salt = if algo == Algo::Bcrypt {
                    stored[7..29].to_vec()
                } else {
                    let parts: Vec<&[u8]> = stored.split(|&c| c == b'$').collect();
                    decode_b64(parts[4])
                };
                let got = match hash(&p, algo, &o, &salt) {
                    Ok(h) => hex(&h),
                    Err(e) => format!("{e:?}"),
                };
                t.check(&format!("hash {}", f[1]), &what, f[4], &got);
            }
            "verify" => {
                let (p, h) = (unhex(f[1]), unhex(f[2]));
                let got = if verify(&p, &h) { "1" } else { "0" };
                t.check(
                    &format!("verify {}", scheme(&h)),
                    &format!("{} {}", f[1], f[2]),
                    f[3],
                    got,
                );
            }
            "saltlen" => {
                let got = draw_salt(Algo::Argon2i).unwrap().len().to_string();
                t.check("salt", line, f[2], &got);
            }
            "saltchars" => {
                let algo = Algo::from_name(f[1].as_bytes()).unwrap();
                let mut seen = BTreeSet::new();
                for _ in 0..2000 {
                    let s = draw_salt(algo).unwrap();
                    let s = if algo == Algo::Bcrypt {
                        &s[..21]
                    } else {
                        &s[..]
                    };
                    seen.extend(s.iter().copied());
                }
                let want: BTreeSet<u8> = unhex(f[2]).into_iter().collect();
                t.check(
                    "salt",
                    line,
                    &hex(&want.into_iter().collect::<Vec<_>>()),
                    &hex(&seen.into_iter().collect::<Vec<_>>()),
                );
            }
            "end" => {}
            tag => panic!("hash.out: a line tagged {tag}"),
        }
    }
    t.finish("hash.out");
}

/// Unpadded standard base-64, for reading a census salt back.
fn decode_b64(s: &[u8]) -> Vec<u8> {
    const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    for chunk in s.chunks(4) {
        let vals: Vec<u32> = chunk
            .iter()
            .map(|&c| B64.iter().position(|&a| a == c).unwrap() as u32)
            .collect();
        let w = vals
            .iter()
            .enumerate()
            .fold(0u32, |w, (k, v)| w | v << (18 - 6 * k));
        out.extend((0..vals.len() - 1).map(|i| (w >> (16 - 8 * i)) as u8));
    }
    out
}

/// Writes the Argon2 forms `tests/password/crypt.php` asks PHP to verify: hashes whp makes
/// that PHP never does (version 16, other lengths of salt and hash), each with its password.
/// Run by hand: `cargo test --release password::census::argon_forms -- --ignored --nocapture`.
#[test]
#[ignore]
fn argon_forms() {
    use argon2::Version;
    /// A password, the algorithm, version, memory, time and threads, the salt, the hash's length.
    type Case = (
        &'static [u8],
        Algo,
        Version,
        u32,
        u32,
        u32,
        &'static [u8],
        usize,
    );
    let cases: &[Case] = &[
        (
            b"x",
            Algo::Argon2i,
            Version::V0x10,
            8,
            1,
            1,
            b"saltsalt",
            32,
        ),
        (
            b"x",
            Algo::Argon2id,
            Version::V0x10,
            16,
            2,
            2,
            b"0123456789abcdef",
            32,
        ),
        (b"", Algo::Argon2id, Version::V0x13, 8, 1, 1, b"saltsalt", 4),
        (
            b"pw",
            Algo::Argon2i,
            Version::V0x13,
            8,
            1,
            1,
            b"saltsalt",
            64,
        ),
        (
            b"pw",
            Algo::Argon2id,
            Version::V0x13,
            9,
            1,
            1,
            b"a much longer salt than PHP draws",
            17,
        ),
        (
            b"a\0b",
            Algo::Argon2id,
            Version::V0x13,
            33,
            3,
            4,
            b"\x00\xff\x80binary",
            32,
        ),
    ];
    for &(p, algo, version, m, t, threads, salt, len) in cases {
        let setting = argon::Setting {
            algo,
            version,
            memory: m,
            time: t,
            threads,
        };
        let h = argon::raw(p, salt, &setting, len).unwrap();
        let v = if version == Version::V0x10 { 16 } else { 19 };
        let mut out = format!("${}$v={v}$m={m},t={t},p={threads}$", algo.name()).into_bytes();
        argon::encode(&mut out, salt);
        out.push(b'$');
        argon::encode(&mut out, &h);
        println!("{} {}", hex(p), hex(&out));
        if version == Version::V0x10 {
            let mut bare = format!("${}$m={m},t={t},p={threads}$", algo.name()).into_bytes();
            argon::encode(&mut bare, salt);
            bare.push(b'$');
            argon::encode(&mut bare, &h);
            println!("{} {}", hex(p), hex(&bare));
        }
    }
}
