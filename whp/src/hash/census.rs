// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The hash census: every line of `tests/hash/census.out`, PHP's own digests, against the module.
//! Lines of an algorithm whp does not yet hold are counted apart, and must be only those.

use super::{Algo, Failure, Hasher, Hmac, ONE_SHOT_MAX, Options, Warning, digest, hmac};

/// A prefix of the census's input stream for `seed`, as `census.php` makes it.
fn bytes(seed: i64, len: usize) -> Vec<u8> {
    let mut x = seed as u64 & 0xFFFF_FFFF;
    (0..len)
        .map(|_| {
            x = (x.wrapping_mul(1_103_515_245).wrapping_add(12345)) & 0xFFFF_FFFF;
            ((x >> 16) & 0xFF) as u8
        })
        .collect()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn sizes(s: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for t in s.split(',') {
        match t.split_once('*') {
            Some((n, c)) => {
                let n: usize = n.parse().unwrap();
                out.extend(std::iter::repeat_n(n, c.parse().unwrap()));
            }
            None => out.push(t.parse().unwrap()),
        }
    }
    out
}

fn options(opt: &str) -> Options {
    let mut o = Options::default();
    if opt == "-" {
        return o;
    }
    let (k, v) = opt.split_once('=').unwrap();
    let p: Vec<i64> = v.split(':').map(|x| x.parse().unwrap()).collect();
    match k {
        "seed" => o.seed = Some(p[0]),
        "secret" => o.secret = Some(bytes(p[0], p[1] as usize)),
        _ => {
            o.seed = Some(p[0]);
            o.secret = Some(bytes(p[1], p[2] as usize));
        }
    }
    o
}

/// The census's `<result>` for a digest and its warning, or a failure.
fn written(r: Result<(Vec<u8>, Option<Warning>), Failure>) -> Result<String, Algo> {
    match r {
        Ok((d, warning)) => {
            let digest = hex(&d);
            Ok(match warning {
                Some(w) => format!("{digest} warning {}", w.0),
                None => digest,
            })
        }
        Err(Failure::Thrown(m)) => Ok(format!("error {m}")),
        Err(Failure::Unbuilt(a)) => Err(a),
        Err(f) => panic!("{f:?}"),
    }
}

/// The census's `<result>` for a started algorithm fed `pieces`.
fn result(algo: Algo, opt: &str, pieces: &[&[u8]]) -> Result<String, Algo> {
    written(Hasher::new(algo, &options(opt)).map(|(mut h, warning)| {
        for p in pieces {
            h.update(p);
        }
        (h.finish(), warning)
    }))
}

fn split<'a>(data: &'a [u8], sizes: &[usize]) -> Vec<&'a [u8]> {
    let mut at = 0;
    sizes
        .iter()
        .map(|&n| {
            let p = &data[at..at + n];
            at += n;
            p
        })
        .collect()
}

fn algo(name: &str) -> Algo {
    Algo::find(name.as_bytes()).unwrap_or_else(|| panic!("{name}: no such algorithm"))
}

#[test]
fn census() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/hash/census.out");
    let text = std::fs::read_to_string(path).expect("tests/hash/census.out");
    assert!(text.ends_with("\nend\n"), "census.out ends whole");
    let mut same = 0usize;
    let mut owed: Vec<Algo> = Vec::new();
    let mut owed_lines = 0usize;
    let mut apart: Vec<String> = Vec::new();
    let mut kinds = std::collections::BTreeMap::<&str, usize>::new();
    for line in text.lines() {
        if line == "end" {
            break;
        }
        let f: Vec<&str> = line.splitn(2, ' ').collect();
        let (kind, rest) = (f[0], f[1]);
        let got: Result<String, Algo>;
        let want: String;
        match kind {
            "algos" | "hmac-algos" => {
                let names: Vec<&str> = Algo::ALL
                    .iter()
                    .filter(|a| kind == "algos" || a.cryptographic())
                    .map(|a| a.name())
                    .collect();
                got = Ok(names.join(" "));
                want = rest.to_string();
            }
            "hash" => {
                let f: Vec<&str> = rest.splitn(5, ' ').collect();
                let a = algo(f[0]);
                let data = bytes(f[1].parse().unwrap(), f[2].parse().unwrap());
                got = written(digest(a, &data, &options(f[3])));
                want = f[4].to_string();
            }
            "parts" => {
                let f: Vec<&str> = rest.splitn(5, ' ').collect();
                let a = algo(f[0]);
                let sz = sizes(f[2]);
                let data = bytes(f[1].parse().unwrap(), sz.iter().sum());
                got = result(a, f[3], &split(&data, &sz));
                want = f[4].to_string();
            }
            "hmac" => {
                let f: Vec<&str> = rest.split(' ').collect();
                let a = algo(f[0]);
                let data = bytes(f[1].parse().unwrap(), f[2].parse().unwrap());
                let key = bytes(f[3].parse().unwrap(), f[4].parse().unwrap());
                got = match hmac(a, &key, &data) {
                    Ok(d) => Ok(hex(&d)),
                    Err(_) => Err(a),
                };
                want = f[5].to_string();
            }
            "hmacparts" => {
                let f: Vec<&str> = rest.split(' ').collect();
                let a = algo(f[0]);
                let sz = sizes(f[2]);
                let data = bytes(f[1].parse().unwrap(), sz.iter().sum());
                let key = bytes(f[3].parse().unwrap(), f[4].parse().unwrap());
                got = match Hmac::new(a, &key) {
                    Ok(mut h) => {
                        for p in split(&data, &sz) {
                            h.update(p);
                        }
                        Ok(hex(&h.finish()))
                    }
                    Err(_) => Err(a),
                };
                want = f[5].to_string();
            }
            _ => panic!("census.out: a line of no kind: {line}"),
        }
        *kinds.entry(kind).or_default() += 1;
        match got {
            Ok(g) if g == want => same += 1,
            Ok(g) => apart.push(format!("{line}\n    whp {g}")),
            Err(a) => {
                owed_lines += 1;
                if !owed.contains(&a) {
                    owed.push(a);
                }
            }
        }
    }
    eprintln!(
        "hash census: {same} SAME, {} apart, {owed_lines} owed ({}); {kinds:?}",
        apart.len(),
        owed.iter().map(|a| a.name()).collect::<Vec<_>>().join(", ")
    );
    for a in apart.iter().take(40) {
        eprintln!("{a}");
    }
    assert!(apart.is_empty(), "{} census lines apart", apart.len());
    let unbuilt: Vec<Algo> = Algo::ALL.into_iter().filter(|a| !a.built()).collect();
    assert_eq!(
        owed, unbuilt,
        "the lines owed are the unbuilt algorithms' only"
    );
}

/// PHP's one-shot `hash()` throws what its options throw on up to 256 bytes, and on more never
/// ends; `hash_init()` throws at any length.
#[test]
fn never_ends() {
    let short = Options {
        seed: None,
        secret: Some(vec![b'y'; 135]),
    };
    let both = Options {
        seed: Some(0),
        secret: Some(vec![b'y'; 300]),
    };
    for o in [&short, &both] {
        for a in [Algo::Xxh3, Algo::Xxh128] {
            assert!(matches!(
                digest(a, &[b'a'; ONE_SHOT_MAX], o),
                Err(Failure::Thrown(_))
            ));
            assert_eq!(
                digest(a, &[b'a'; ONE_SHOT_MAX + 1], o).err(),
                Some(Failure::NeverEnds)
            );
            assert!(matches!(Hasher::new(a, o), Err(Failure::Thrown(_))));
        }
    }
}
