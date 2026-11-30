// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The hash functions, `crc32`, `md5` and `sha1`, the incremental `HashContext`, and the password
//! functions with `crypt`, each over the algorithms of `crate::hash` and `crate::password`, its
//! arguments already taken into their parameters' types by the signature table.

use super::*;
use crate::hash::{self, Algo, Failure, Hasher, Hmac};
use crate::password;
use crate::plugin;

/// The lowercased name of PHP's class of incremental hashes.
const HASH_CONTEXT: &[u8] = b"hashcontext";

/// `HASH_HMAC`, the flag of `hash_init` that keys its hash.
const HASH_HMAC: i64 = 1;

/// What an algorithm whp does not hold yet meets.
fn unbuilt(a: Algo, line: u32) -> Refusal {
    Refusal::at(
        format!(
            "the hash algorithm {}, which whp does not hold yet",
            a.name()
        ),
        line,
    )
}

/// The bytes as lowercase hexadecimal.
fn hex(raw: &[u8]) -> Vec<u8> {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = Vec::with_capacity(raw.len() * 2);
    for &c in raw {
        out.push(DIGITS[(c >> 4) as usize]);
        out.push(DIGITS[(c & 15) as usize]);
    }
    out
}

/// A digest as the functions give it back: raw where `binary`, else in hexadecimal.
fn digest_out(b: &mut Blocks, raw: Vec<u8>, binary: bool) -> Value {
    made(b, if binary { raw } else { hex(&raw) })
}

/// An optional bool parameter, false where it is not given.
fn binary_arg(b: &Blocks, v: Option<&Value>, name: &str, line: u32) -> Result<bool, Refusal> {
    match v {
        None => Ok(false),
        Some(&v) => bool_arg(b, v, name, line),
    }
}

/// The algorithm a string names, or the `ValueError` PHP throws for its first argument: for a
/// function that takes only the cryptographic ones where `crypto`.
fn algo_arg(b: &Blocks, v: Value, name: &str, crypto: bool, line: u32) -> Result<Algo, Refusal> {
    let given = string_arg(b, v, line)?;
    let found = Algo::find(&given).filter(|a| !crypto || a.cryptographic());
    let Some(a) = found else {
        let kind = if crypto {
            "valid cryptographic"
        } else {
            "valid"
        };
        return Err(Refusal::throws(
            VALUE_ERROR,
            format!("{name}(): Argument #1 ($algo) must be a {kind} hashing algorithm"),
            line,
        ));
    };
    if !a.built() {
        return Err(unbuilt(a, line));
    }
    Ok(a)
}

/// What a start or a run of an algorithm that failed meets.
fn failed(f: Failure, line: u32) -> Refusal {
    match f {
        Failure::Unbuilt(a) => unbuilt(a, line),
        Failure::NotCryptographic(a) => Refusal::at(
            format!("HMAC over {}, which is not cryptographic", a.name()),
            line,
        ),
        Failure::Thrown(m) => Refusal::throws(b"Error", m, line),
        Failure::NeverEnds => Refusal::at(
            "hash() over more than 256 bytes with options that throw, where PHP never ends",
            line,
        ),
    }
}

/// The options `hash()` and `hash_init()` read: `seed` for the seeded algorithms, `secret` for
/// `xxh3` and `xxh128`. One of another type than PHP takes it as is a deprecation PHP prints.
fn hash_options(
    b: &Blocks,
    a: Algo,
    v: Option<&Value>,
    name: &str,
    line: u32,
) -> Result<hash::Options, Refusal> {
    let mut o = hash::Options::default();
    let Some(&Value::Array(opts)) = v else {
        return Ok(o);
    };
    let seeded = matches!(
        a,
        Algo::Murmur3a
            | Algo::Murmur3c
            | Algo::Murmur3f
            | Algo::Xxh32
            | Algo::Xxh64
            | Algo::Xxh3
            | Algo::Xxh128
    );
    if !seeded {
        return Ok(o);
    }
    match b.get(opts, Key::Str(Str::Page(b"seed"))) {
        None => {}
        Some(Value::Int(i)) => o.seed = Some(i),
        Some(_) => {
            return Err(Refusal::at(
                format!("{name}()'s seed of a type other than int, a deprecation PHP prints"),
                line,
            ));
        }
    }
    if matches!(a, Algo::Xxh3 | Algo::Xxh128) {
        match b.get(opts, Key::Str(Str::Page(b"secret"))) {
            None => {}
            Some(Value::Str(s)) => o.secret = Some(b.bytes(s).to_vec()),
            Some(_) => {
                return Err(Refusal::at(
                    format!(
                        "{name}()'s secret of a type other than string, a deprecation PHP prints"
                    ),
                    line,
                ));
            }
        }
    }
    Ok(o)
}

/// What a warning PHP prints as it starts an algorithm meets.
fn warned(w: hash::Warning, name: &str, line: u32) -> Refusal {
    Refusal::at(format!("{name}(): {}, a warning PHP prints", w.0), line)
}

/// `hash($algo, $data, $binary, $options)`.
pub(super) fn hash(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let a = algo_arg(b, args[0], "hash", false, line)?;
    let data = string_arg(b, args[1], line)?.into_owned();
    let binary = binary_arg(b, args.get(2), "hash", line)?;
    let options = hash_options(b, a, args.get(3), "hash", line)?;
    let (raw, warning) = hash::digest(a, &data, &options).map_err(|f| failed(f, line))?;
    if let Some(w) = warning {
        return Err(warned(w, "hash", line));
    }
    Ok(digest_out(b, raw, binary))
}

/// `md5($string, $binary)`.
pub(super) fn md5(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    one_algo(b, args, Algo::Md5, "md5", line)
}

/// `sha1($string, $binary)`.
pub(super) fn sha1(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    one_algo(b, args, Algo::Sha1, "sha1", line)
}

fn one_algo(
    b: &mut Blocks,
    args: &[Value],
    a: Algo,
    name: &str,
    line: u32,
) -> Result<Value, Refusal> {
    let data = string_arg(b, args[0], line)?.into_owned();
    let binary = binary_arg(b, args.get(1), name, line)?;
    let (raw, _) =
        hash::digest(a, &data, &hash::Options::default()).map_err(|f| failed(f, line))?;
    Ok(digest_out(b, raw, binary))
}

/// `crc32($string)`: the `crc32b` checksum as an int.
pub(super) fn crc32(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let data = string_arg(b, args[0], line)?.into_owned();
    let (raw, _) = hash::digest(Algo::Crc32b, &data, &hash::Options::default())
        .map_err(|f| failed(f, line))?;
    let n = raw.iter().fold(0u32, |n, &c| (n << 8) | u32::from(c));
    Ok(Value::Int(i64::from(n)))
}

/// A list of algorithms' names, in `hash_algos()`' order.
fn names(b: &mut Blocks, which: impl Fn(Algo) -> bool, line: u32) -> Result<Value, Refusal> {
    let list = b.new_array(b.current_block());
    for a in Algo::ALL.into_iter().filter(|&a| which(a)) {
        b.push(list, Value::Str(Str::Page(a.name().as_bytes())), line)?;
    }
    Ok(Value::Array(list))
}

/// `hash_algos()`: every algorithm, Snefru's two among them.
pub(super) fn hash_algos(
    b: &mut Blocks,
    _: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    names(b, |_| true, line)
}

/// `hash_hmac_algos()`: the cryptographic algorithms.
pub(super) fn hash_hmac_algos(
    b: &mut Blocks,
    _: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    names(b, Algo::cryptographic, line)
}

/// `hash_equals($known_string, $user_string)`.
pub(super) fn hash_equals(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let known = string_arg(b, args[0], line)?.into_owned();
    let user = string_arg(b, args[1], line)?;
    let same = known.len() == user.len()
        && known
            .iter()
            .zip(user.iter())
            .fold(0, |acc, (x, y)| acc | (x ^ y))
            == 0;
    Ok(Value::Bool(same))
}

/// `hash_hmac($algo, $data, $key, $binary)`.
pub(super) fn hash_hmac(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let a = algo_arg(b, args[0], "hash_hmac", true, line)?;
    let data = string_arg(b, args[1], line)?.into_owned();
    let key = string_arg(b, args[2], line)?.into_owned();
    let binary = binary_arg(b, args.get(3), "hash_hmac", line)?;
    let raw = hash::hmac(a, &key, &data).map_err(|f| failed(f, line))?;
    Ok(digest_out(b, raw, binary))
}

fn value_error(m: String, line: u32) -> Refusal {
    Refusal::throws(VALUE_ERROR, m, line)
}

/// `hash_hkdf($algo, $key, $length, $info, $salt)` (RFC 5869), its output raw.
pub(super) fn hash_hkdf(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let a = algo_arg(b, args[0], "hash_hkdf", true, line)?;
    let key = string_arg(b, args[1], line)?.into_owned();
    let length = match args.get(2) {
        None => 0,
        Some(&v) => int_arg(b, v, line)?,
    };
    let info = match args.get(3) {
        None => Vec::new(),
        Some(&v) => string_arg(b, v, line)?.into_owned(),
    };
    let salt = match args.get(4) {
        None => Vec::new(),
        Some(&v) => string_arg(b, v, line)?.into_owned(),
    };
    if key.is_empty() {
        return Err(value_error(
            "hash_hkdf(): Argument #2 ($key) must not be empty".into(),
            line,
        ));
    }
    let size = a.digest_len();
    if length < 0 {
        return Err(value_error(
            "hash_hkdf(): Argument #3 ($length) must be greater than or equal to 0".into(),
            line,
        ));
    }
    if length > 255 * size as i64 {
        return Err(value_error(
            format!(
                "hash_hkdf(): Argument #3 ($length) must be less than or equal to {}",
                255 * size
            ),
            line,
        ));
    }
    let length = if length == 0 { size } else { length as usize };
    let salt = if salt.is_empty() { vec![0; size] } else { salt };
    let prk = hash::hmac(a, &salt, &key).map_err(|f| failed(f, line))?;
    let mut out = Vec::with_capacity(length + size);
    let mut t: Vec<u8> = Vec::new();
    let mut n: u8 = 1;
    while out.len() < length {
        let mut h = Hmac::new(a, &prk).map_err(|f| failed(f, line))?;
        h.update(&t);
        h.update(&info);
        h.update(&[n]);
        t = h.finish();
        out.extend_from_slice(&t);
        n = n.wrapping_add(1);
    }
    out.truncate(length);
    Ok(made(b, out))
}

/// `hash_pbkdf2($algo, $password, $salt, $iterations, $length, $binary, $options)` (RFC 8018):
/// `$length` counts the bytes where `$binary`, else the hexadecimal digits, the digest's whole
/// where it is 0.
pub(super) fn hash_pbkdf2(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let a = algo_arg(b, args[0], "hash_pbkdf2", true, line)?;
    let password = string_arg(b, args[1], line)?.into_owned();
    let salt = string_arg(b, args[2], line)?.into_owned();
    let iterations = int_arg(b, args[3], line)?;
    let length = match args.get(4) {
        None => 0,
        Some(&v) => int_arg(b, v, line)?,
    };
    let binary = binary_arg(b, args.get(5), "hash_pbkdf2", line)?;
    if iterations <= 0 {
        return Err(value_error(
            "hash_pbkdf2(): Argument #4 ($iterations) must be greater than 0".into(),
            line,
        ));
    }
    if length < 0 {
        return Err(value_error(
            "hash_pbkdf2(): Argument #5 ($length) must be greater than or equal to 0".into(),
            line,
        ));
    }
    let size = a.digest_len();
    let want = match (length as usize, binary) {
        (0, true) => size,
        (0, false) => size * 2,
        (n, _) => n,
    };
    b.string_fits(want, line)?;
    let bytes = if binary { want } else { want.div_ceil(2) };
    let keyed = Hmac::new(a, &password).map_err(|f| failed(f, line))?;
    let mut out = Vec::with_capacity(bytes + size);
    let mut block: u32 = 1;
    while out.len() < bytes {
        let mut h = keyed.clone();
        h.update(&salt);
        h.update(&block.to_be_bytes());
        let mut u = h.finish();
        let mut t = u.clone();
        for _ in 1..iterations {
            let mut h = keyed.clone();
            h.update(&u);
            u = h.finish();
            t.iter_mut().zip(&u).for_each(|(x, y)| *x ^= y);
        }
        out.extend_from_slice(&t);
        block = block.wrapping_add(1);
    }
    out.truncate(bytes);
    let mut out = if binary { out } else { hex(&out) };
    out.truncate(want);
    Ok(made(b, out))
}

// ---------------------------------------------------------------------------------------------
// HashContext

/// The state of a `HashContext`: its algorithm, and its hash under way, none once finalized.
#[derive(Clone)]
pub struct HashState {
    algo: Algo,
    running: Option<Running>,
    /// `hash_init()`'s `$flags`, as given.
    flags: i64,
}

#[derive(Clone)]
enum Running {
    Plain(Hasher),
    Keyed(Hmac),
}

/// The class `HashContext`, one of the base's.
fn context_class() -> &'static Class {
    crate::plugin::base_class(HASH_CONTEXT).expect("HashContext")
}

/// The `Exception` PHP throws from `HashContext`'s `__serialize()` or `__unserialize()`.
fn context_exception(message: impl Into<String>) -> plugin::Stop {
    plugin::Throw::new("Exception", message.into()).into()
}

/// What whp refuses where a state read back sets properties, which PHP creates with a
/// deprecation.
const CONTEXT_MEMBERS: &str =
    "HashContext::__unserialize() given properties, which PHP creates with a deprecation";

/// An element of an array argument, by its int key.
fn element(data: &plugin::Data, i: usize) -> Option<&plugin::Data> {
    match data {
        plugin::Data::Map(m) => m
            .iter()
            .find(|(k, _)| *k == plugin::Key::Int(i as i64))
            .map(|(_, d)| d),
        plugin::Data::List(l) => l.get(i),
        _ => None,
    }
}

impl HashState {
    /// `__serialize()`: the algorithm, the flags, the state's fields, its magic number, and the
    /// properties (none).
    fn serialize(
        &mut self,
        _: &plugin::Args,
        _: &mut plugin::Call<'_>,
    ) -> Result<plugin::Answer, plugin::Stop> {
        if self.flags & HASH_HMAC != 0 {
            return Err(context_exception(
                "HashContext with HASH_HMAC option cannot be serialized",
            ));
        }
        let saved = match &self.running {
            Some(Running::Plain(h)) => h.save(),
            _ => None,
        };
        let (Some(fields), Some(magic)) = (saved, hash::magic(self.algo)) else {
            return Err(context_exception(format!(
                "HashContext for algorithm \"{}\" cannot be serialized",
                self.algo.name()
            )));
        };
        let state = fields
            .into_iter()
            .map(|f| match f {
                hash::Field::Int(i) => plugin::Data::Int(i),
                hash::Field::Bytes(b) => plugin::Data::Bytes(b),
            })
            .collect();
        Ok(plugin::Data::List(vec![
            plugin::Data::bytes(self.algo.name()),
            plugin::Data::Int(self.flags),
            plugin::Data::List(state),
            plugin::Data::Int(magic),
            plugin::Data::List(Vec::new()),
        ])
        .into())
    }

    /// `__unserialize($data)`: only into a context `hash_final()` has finished, and only what
    /// `__serialize()` writes, checked as PHP checks it.
    fn unserialize(
        &mut self,
        args: &plugin::Args,
        _: &mut plugin::Call<'_>,
    ) -> Result<plugin::Answer, plugin::Stop> {
        if self.running.is_some() {
            return Err(context_exception(
                "HashContext::__unserialize called on initialized object",
            ));
        }
        let data = args.get(0);
        let ill = || context_exception("Incomplete or ill-formed serialization data");
        let (
            Some(plugin::Data::Bytes(name)),
            Some(plugin::Data::Int(flags)),
            Some(state),
            Some(plugin::Data::Int(magic)),
            Some(members @ (plugin::Data::Map(_) | plugin::Data::List(_))),
        ) = (
            element(data, 0),
            element(data, 1),
            element(data, 2),
            element(data, 3),
            element(data, 4),
        )
        else {
            return Err(ill());
        };
        if flags & HASH_HMAC != 0 {
            return Err(context_exception(
                "HashContext with HASH_HMAC option cannot be serialized",
            ));
        }
        let Some(algo) = Algo::find(name) else {
            return Err(context_exception("Unknown hash algorithm"));
        };
        let coded = |code: i64| {
            context_exception(format!(
                "Incomplete or ill-formed serialization data (\"{}\" code {code})",
                algo.name()
            ))
        };
        if hash::magic(algo) != Some(*magic)
            || !matches!(state, plugin::Data::Map(_) | plugin::Data::List(_))
        {
            return Err(coded(-1));
        }
        let at = |i: usize| {
            element(state, i).map(|d| match d {
                plugin::Data::Int(v) => hash::Given::Int(*v),
                plugin::Data::Bytes(b) => hash::Given::Bytes(b),
                _ => hash::Given::Other,
            })
        };
        let h = match Hasher::restore(algo, &at) {
            Ok(h) => h,
            Err(hash::Unread::Code(code)) => return Err(coded(code)),
            Err(hash::Unread::Refused(what)) => return Err(Refusal::at(what, 0).into()),
        };
        let has_members = match members {
            plugin::Data::Map(m) => !m.is_empty(),
            plugin::Data::List(l) => !l.is_empty(),
            _ => false,
        };
        if has_members {
            return Err(Refusal::at(CONTEXT_MEMBERS, 0).into());
        }
        self.algo = algo;
        self.flags = *flags;
        self.running = Some(Running::Plain(h));
        Ok(plugin::Data::Null.into())
    }

    fn debug_info(
        &mut self,
        _: &plugin::Args,
        _: &mut plugin::Call<'_>,
    ) -> Result<plugin::Answer, plugin::Stop> {
        let algo = plugin::Data::bytes(self.algo.name());
        Ok(plugin::Data::Map(vec![(plugin::Key::Bytes(b"algo".to_vec()), algo)]).into())
    }
}

/// `HashContext`, as the base declares it: made only by `hash_init()` and `hash_copy()`, and
/// copied by `clone` unless it is finalized.
impl plugin::Class for HashState {
    const NAME: &'static str = "HashContext";
    const FINAL: bool = true;
    const CONSTRUCTS: bool = false;
    const PRIVATE_CONSTRUCTOR: bool = true;
    const CLONES: bool = true;
    const METHODS: &'static [plugin::Method<Self>] = &[
        plugin::Method::new("__serialize", &[], HashState::serialize)
            .returns(plugin::ReturnType::real("array")),
        plugin::Method::new(
            "__unserialize",
            &[plugin::Param::array("data")],
            HashState::unserialize,
        )
        .returns(plugin::ReturnType::real("void")),
        plugin::Method::new("__debugInfo", &[], HashState::debug_info)
            .returns(plugin::ReturnType::real("array")),
    ];

    fn copy(&self) -> Result<Self, plugin::Stop> {
        match self.running {
            Some(_) => Ok(self.clone()),
            None => {
                Err(plugin::Throw::new("ValueError", "Cannot clone a finalized HashContext").into())
            }
        }
    }
}

/// A new `HashContext` holding `state`.
fn new_context(b: &mut Blocks, state: HashState) -> Value {
    let o = b.new_object(context_class(), Vec::new(), b.current_block());
    b.set_state(o, Box::new(state));
    Value::Object(o)
}

/// The state of the `HashContext` argument, taken out to run on, or the `TypeError` PHP throws
/// for one finalized.
fn context_arg(
    b: &mut Blocks,
    v: Value,
    name: &str,
    line: u32,
) -> Result<(ObjRef, Box<HashState>), Refusal> {
    let Value::Object(o) = v else {
        unreachable!("a HashContext, as the signature checks")
    };
    let state = b.take_state(o).map(|s| s.downcast::<HashState>());
    match state {
        Some(Ok(h)) if h.running.is_some() => Ok((o, h)),
        Some(Ok(h)) => {
            b.set_state(o, h);
            Err(Refusal::throws(
                TYPE_ERROR,
                format!(
                    "{name}(): Argument #1 ($context) must be a valid, non-finalized HashContext"
                ),
                line,
            ))
        }
        Some(Err(s)) => {
            b.set_state(o, s);
            unreachable!("a HashContext's state")
        }
        None => unreachable!("a HashContext's state"),
    }
}

/// `hash_init($algo, $flags, $key, $options)`.
pub(super) fn hash_init(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let a = algo_arg(b, args[0], "hash_init", false, line)?;
    let flags = match args.get(1) {
        None => 0,
        Some(&v) => int_arg(b, v, line)?,
    };
    let key = match args.get(2) {
        None => Vec::new(),
        Some(&v) => string_arg(b, v, line)?.into_owned(),
    };
    let running = if flags & HASH_HMAC != 0 {
        if !a.cryptographic() {
            return Err(value_error(
                "hash_init(): Argument #1 ($algo) must be a cryptographic hashing algorithm if HMAC is requested".into(),
                line,
            ));
        }
        if key.is_empty() {
            return Err(value_error(
                "hash_init(): Argument #3 ($key) must not be empty when HMAC is requested".into(),
                line,
            ));
        }
        Running::Keyed(Hmac::new(a, &key).map_err(|f| failed(f, line))?)
    } else {
        let options = hash_options(b, a, args.get(3), "hash_init", line)?;
        let (h, warning) = Hasher::new(a, &options).map_err(|f| failed(f, line))?;
        if let Some(w) = warning {
            return Err(warned(w, "hash_init", line));
        }
        Running::Plain(h)
    };
    Ok(new_context(
        b,
        HashState {
            algo: a,
            running: Some(running),
            flags,
        },
    ))
}

/// `hash_update($context, $data)`.
pub(super) fn hash_update(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let (o, mut h) = context_arg(b, args[0], "hash_update", line)?;
    let data = string_arg(b, args[1], line);
    if let Ok(data) = &data {
        match h.running.as_mut() {
            Some(Running::Plain(r)) => r.update(data),
            Some(Running::Keyed(r)) => r.update(data),
            None => {}
        }
    }
    let ok = data.map(|_| ());
    b.set_state(o, h);
    ok?;
    Ok(Value::Bool(true))
}

/// `hash_final($context, $binary)`: the digest, the context finalized.
pub(super) fn hash_final(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let binary = binary_arg(b, args.get(1), "hash_final", line)?;
    let (o, mut h) = context_arg(b, args[0], "hash_final", line)?;
    let raw = match h.running.take() {
        Some(Running::Plain(r)) => r.finish(),
        Some(Running::Keyed(r)) => r.finish(),
        None => unreachable!("a context not finalized"),
    };
    b.set_state(o, h);
    Ok(digest_out(b, raw, binary))
}

/// `hash_copy($context)`: a new context with the same state.
pub(super) fn hash_copy(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let (o, h) = context_arg(b, args[0], "hash_copy", line)?;
    let copy = (*h).clone();
    b.set_state(o, h);
    Ok(new_context(b, copy))
}

// ---------------------------------------------------------------------------------------------
// Passwords and crypt()

/// `crypt($string, $salt)`.
pub(super) fn crypt(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let s = string_arg(b, args[0], line)?.into_owned();
    let salt = string_arg(b, args[1], line)?.into_owned();
    let out = password::crypt(&s, &salt);
    Ok(made(b, out))
}

/// `password_algos()`.
pub(super) fn password_algos(
    b: &mut Blocks,
    _: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let list = b.new_array(b.current_block());
    for a in password::Algo::ALL {
        b.push(list, Value::Str(Str::Page(a.name().as_bytes())), line)?;
    }
    Ok(Value::Array(list))
}

/// The algorithm `$algo` names: null for the default, an int by the constants' old values, a
/// string by its identifier; none where PHP knows none.
fn password_algo(b: &Blocks, v: Value) -> Option<password::Algo> {
    match v {
        Value::Null => Some(password::Algo::DEFAULT),
        Value::Int(n) => password::Algo::from_int(n),
        Value::Str(s) => password::Algo::from_name(b.bytes(s)),
        _ => None,
    }
}

/// The options `password_hash` and `password_needs_rehash` read, each as PHP reads it, as
/// `(int)` casts it. With `salt` given, `password_hash` prints a warning.
fn password_options(
    b: &Blocks,
    v: Option<&Value>,
    name: &str,
    line: u32,
) -> Result<password::Options, Refusal> {
    let mut o = password::Options::default();
    let Some(&Value::Array(opts)) = v else {
        return Ok(o);
    };
    let read = |k: &'static [u8]| -> Result<Option<i64>, Refusal> {
        match b.get(opts, Key::Str(Str::Page(k))) {
            None => Ok(None),
            Some(Value::Object(_)) => Err(Refusal::at(
                format!(
                    "{name}()'s option {} given an object, which PHP reads as an int",
                    String::from_utf8_lossy(k)
                ),
                line,
            )),
            Some(v) => to_int(b, v, line).map(Some),
        }
    };
    o.cost = read(b"cost")?;
    o.memory_cost = read(b"memory_cost")?;
    o.time_cost = read(b"time_cost")?;
    o.threads = read(b"threads")?;
    if name == "password_hash" && b.get(opts, Key::Str(Str::Page(b"salt"))).is_some() {
        return Err(Refusal::at(
            format!(
                "password_hash()'s salt option: \"{}\", a warning PHP prints",
                password::SALT_IGNORED
            ),
            line,
        ));
    }
    Ok(o)
}

/// The most memory, in KiB, an Argon2 hash may ask for under `whp serve`: the request's
/// `memory_limit`, or the server's own guard where it is -1.
fn argon2_served_memory(b: &Blocks) -> i64 {
    (b.memory_limit().unwrap_or(crate::block::GUARD) / 1024) as i64
}

/// `password_hash($password, $algo, $options)`, its salt drawn from the operating system.
pub(super) fn password_hash(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let pw = string_arg(b, args[0], line)?.into_owned();
    let Some(algo) = password_algo(b, args[1]) else {
        return Err(value_error(
            format!("password_hash(): {}", password::UNKNOWN_ALGO),
            line,
        ));
    };
    let options = password_options(b, args.get(2), "password_hash", line)?;
    if b.served()
        && algo != password::Algo::Bcrypt
        && options
            .memory_cost
            .unwrap_or(password::ARGON2_DEFAULT_MEMORY_COST)
            > argon2_served_memory(b)
    {
        return Err(Refusal::at(
            "password_hash() with an Argon2 memory_cost past whp serve's ceiling",
            line,
        ));
    }
    match password::hash_drawn(&pw, algo, &options) {
        Ok(h) => Ok(made(b, h)),
        Err(password::HashError::Value(m)) => Err(value_error(m, line)),
        Err(password::HashError::Memory) => Err(Refusal::at(
            "password_hash() with an Argon2 memory_cost the host could not give",
            line,
        )),
        Err(password::HashError::Random(e)) => Err(Refusal::at(
            format!("password_hash() with no randomness from the operating system: {e}"),
            line,
        )),
    }
}

/// `password_verify($password, $hash)`.
pub(super) fn password_verify(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let pw = string_arg(b, args[0], line)?.into_owned();
    let hash = string_arg(b, args[1], line)?;
    Ok(Value::Bool(password::verify(&pw, &hash)))
}

/// `password_get_info($hash)`.
pub(super) fn password_get_info(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let found = password::info(&string_arg(b, args[0], line)?);
    let d = b.current_block();
    let out = b.new_array(d);
    let options = b.new_array(d);
    let key = |k: &'static [u8]| Key::Str(Str::Page(k));
    let (algo, long) = match found.algo() {
        Some(a) => (
            Value::Str(Str::Page(a.name().as_bytes())),
            Value::Str(Str::Page(a.long_name().as_bytes())),
        ),
        None => (Value::Null, Value::Str(Str::Page(b"unknown"))),
    };
    match found {
        password::Info::Unknown => {}
        password::Info::Bcrypt { cost } => b.set(options, key(b"cost"), Value::Int(cost), line)?,
        password::Info::Argon2 {
            memory_cost,
            time_cost,
            threads,
            ..
        } => {
            b.set(options, key(b"memory_cost"), Value::Int(memory_cost), line)?;
            b.set(options, key(b"time_cost"), Value::Int(time_cost), line)?;
            b.set(options, key(b"threads"), Value::Int(threads), line)?;
        }
    }
    b.set(out, key(b"algo"), algo, line)?;
    b.set(out, key(b"algoName"), long, line)?;
    b.set(out, key(b"options"), Value::Array(options), line)?;
    Ok(Value::Array(out))
}

/// `password_needs_rehash($hash, $algo, $options)`.
pub(super) fn password_needs_rehash(
    b: &mut Blocks,
    args: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    let hash = string_arg(b, args[0], line)?.into_owned();
    let algo = password_algo(b, args[1]);
    let options = password_options(b, args.get(2), "password_needs_rehash", line)?;
    Ok(Value::Bool(password::needs_rehash(&hash, algo, &options)))
}

// ---------------------------------------------------------------------------------------------
// What is refused whole

/// The `mhash*` functions, which PHP deprecates since 8.1: a deprecation PHP prints, refused by
/// name until the warnings.
pub(super) fn mhash(
    _: &mut Blocks,
    _: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    Err(Refusal::at(
        "mhash(), deprecated since PHP 8.1, a deprecation PHP prints",
        line,
    ))
}

pub(super) fn mhash_count(
    _: &mut Blocks,
    _: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    Err(Refusal::at(
        "mhash_count(), deprecated since PHP 8.1, a deprecation PHP prints",
        line,
    ))
}

pub(super) fn mhash_get_block_size(
    _: &mut Blocks,
    _: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    Err(Refusal::at(
        "mhash_get_block_size(), deprecated since PHP 8.1, a deprecation PHP prints",
        line,
    ))
}

pub(super) fn mhash_get_hash_name(
    _: &mut Blocks,
    _: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    Err(Refusal::at(
        "mhash_get_hash_name(), deprecated since PHP 8.1, a deprecation PHP prints",
        line,
    ))
}

pub(super) fn mhash_keygen_s2k(
    _: &mut Blocks,
    _: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    Err(Refusal::at(
        "mhash_keygen_s2k(), deprecated since PHP 8.1, a deprecation PHP prints",
        line,
    ))
}

/// `hash_update_stream($context, $stream, $length)`: a stream, which whp's requests do not yet
/// open.
pub(super) fn hash_update_stream(
    _: &mut Blocks,
    _: &[Value],
    _: &mut Vec<u8>,
    line: u32,
) -> Result<Value, Refusal> {
    Err(Refusal::at(
        "hash_update_stream(), which reads a stream, which whp does not open yet",
        line,
    ))
}
