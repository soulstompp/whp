// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! whp's own test plugin, the extension `whp_test`: every part of the plugin interface once, so
//! each page that calls it can be held to the same page with the plugin written in plain PHP,
//! run on PHP's own binary.
//!
//! In the namespace `WhpTest`:
//! - `greet(string $name, int $times = 1): string`, from the setting `whp_test.greeting`;
//! - `shout(string $text): int`, which writes to the page;
//! - `kinds(int $i, float $f, bool $b, ?string $s = null): array`, the arguments as read;
//! - `tally(array $words): array`, the count of each word;
//! - `fail(string $message): never`, a `RuntimeException` with code 7;
//! - `nap(int $ms, ?string $fail = null): int`, a wait on the host's timer;
//! - `live(): int`, the `Counter` states alive in the process;
//! - `warn(string $message): bool`, a call PHP would warn in;
//! - the class `Counter`, holding an int in Rust, with `add`, `value`, `split` and a destructor;
//! - the constants `ANSWER` and `VERSION`.

#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use whp::plugin::{
    Answer, Args, Call, Class, Constant, Data, Function, Key, Later, Method, Object, Param, Scalar,
    Setting, Stop, Throw,
};

/// The `Counter` states alive in the process.
static LIVE: AtomicI64 = AtomicI64::new(0);

/// One `Counter` state alive, counted while it lives.
struct Live;

impl Live {
    fn new() -> Self {
        LIVE.fetch_add(1, Ordering::Relaxed);
        Live
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        LIVE.fetch_sub(1, Ordering::Relaxed);
    }
}

/// `WhpTest\Counter`: an int, kept in Rust.
pub struct Counter {
    n: i64,
    _live: Live,
}

impl Counter {
    fn new(n: i64) -> Self {
        Counter {
            n,
            _live: Live::new(),
        }
    }

    fn add(&mut self, args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        self.n = self.n.wrapping_add(args.int(0));
        Ok(Data::Int(self.n).into())
    }

    fn value(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Int(self.n).into())
    }

    fn split(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Object(Object::new(Counter::new(self.n))).into())
    }
}

impl Class for Counter {
    const NAME: &'static str = "WhpTest\\Counter";
    const CONSTRUCTOR: &'static [Param] = &[Param::int("start").or(Scalar::Int(0))];
    const METHODS: &'static [Method<Self>] = &[
        Method::new("add", &[Param::int("by").or(Scalar::Int(1))], Counter::add),
        Method::new("value", &[], Counter::value),
        Method::new("split", &[], Counter::split),
    ];
    const DESTRUCTS: bool = true;

    fn construct(args: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Counter::new(args.int(0)))
    }

    fn destruct(&mut self, call: &mut Call<'_>) -> Result<(), Stop> {
        call.echo(format!("Counter at {} goes\n", self.n).as_bytes());
        Ok(())
    }
}

fn greet(args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
    let times = args.int(1);
    if times < 1 {
        let m = "WhpTest\\greet(): Argument #2 ($times) must be greater than 0";
        return Err(Throw::new("ValueError", m).into());
    }
    let greeting = call
        .settings()
        .get("whp_test.greeting")
        .unwrap_or_default()
        .to_vec();
    let mut out = Vec::new();
    for i in 0..times {
        if i > 0 {
            out.push(b' ');
        }
        out.extend_from_slice(&greeting);
        out.extend_from_slice(b", ");
        out.extend_from_slice(args.bytes(0));
        out.push(b'!');
    }
    Ok(Data::Bytes(out).into())
}

fn shout(args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
    let text = args.bytes(0);
    call.echo(&text.to_ascii_uppercase());
    Ok(Data::Int(text.len() as i64).into())
}

fn kinds(args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
    let s = match args.get(3) {
        Data::Bytes(b) => Data::Bytes(b.clone()),
        _ => Data::Null,
    };
    Ok(Data::List(vec![
        Data::Int(args.int(0)),
        Data::Float(args.float(1)),
        Data::Bool(args.bool(2)),
        s,
    ])
    .into())
}

fn tally(args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
    let mut counts: Vec<(Key, i64)> = Vec::new();
    for (_, word) in args.array(0) {
        let key = match word {
            Data::Bytes(b) => Key::Bytes(b.clone()),
            Data::Int(i) => Key::Int(*i),
            _ => {
                let m = "WhpTest\\tally(): Argument #1 ($words) must hold only strings and ints";
                return Err(Throw::new("ValueError", m).into());
            }
        };
        match counts.iter_mut().find(|(k, _)| *k == key) {
            Some((_, n)) => *n += 1,
            None => counts.push((key, 1)),
        }
    }
    Ok(Data::Map(counts.into_iter().map(|(k, n)| (k, Data::Int(n))).collect()).into())
}

fn fail(args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
    Err(Throw::new("RuntimeException", args.bytes(0)).code(7).into())
}

fn nap(args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
    let ms = args.int(0);
    let Ok(wait) = u64::try_from(ms) else {
        let m = "WhpTest\\nap(): Argument #1 ($ms) must be greater than or equal to 0";
        return Err(Throw::new("ValueError", m).into());
    };
    let fail = args.get(1).as_bytes().map(<[u8]>::to_vec);
    Ok(Answer::Later(Later::new(async move {
        tokio::time::sleep(Duration::from_millis(wait)).await;
        match fail {
            Some(m) => Err(Throw::new("RuntimeException", m)),
            None => Ok(Data::Int(ms)),
        }
    })))
}

fn live(_: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
    Ok(Data::Int(LIVE.load(Ordering::Relaxed)).into())
}

fn warn(args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
    let message = String::from_utf8_lossy(args.bytes(0));
    Err(call.warning(&format!("WhpTest\\warn(): {message}")).into())
}

whp::extension! {
    /// The extension `whp_test`.
    pub struct Test;
    name: "whp_test",
    version: "0.1.0",
    requires: ["standard"],
    settings: [Setting::new("whp_test.greeting", "Hello")],
    constants: [
        Constant::new("WhpTest\\ANSWER", Scalar::Int(42)),
        Constant::new("WhpTest\\VERSION", Scalar::Str("0.1.0")),
    ],
    functions: [
        Function::new(
            "WhpTest\\greet",
            &[Param::string("name"), Param::int("times").or(Scalar::Int(1))],
            greet,
        ),
        Function::new("WhpTest\\shout", &[Param::string("text")], shout),
        Function::new(
            "WhpTest\\kinds",
            &[
                Param::int("i"),
                Param::float("f"),
                Param::bool("b"),
                Param::string("s").nullable().or(Scalar::Null),
            ],
            kinds,
        ),
        Function::new("WhpTest\\tally", &[Param::array("words")], tally),
        Function::new("WhpTest\\fail", &[Param::string("message")], fail),
        Function::new(
            "WhpTest\\nap",
            &[Param::int("ms"), Param::string("fail").nullable().or(Scalar::Null)],
            nap,
        ),
        Function::new("WhpTest\\live", &[], live),
        Function::new("WhpTest\\warn", &[Param::string("message")], warn),
    ],
    classes: [Counter],
}
