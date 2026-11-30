// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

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
//! - `oops(string $message, ?string $code = null): never`, an `Oops`;
//! - the class `Counter`, holding an int in Rust, with `add`, `value`, `split` and a destructor,
//!   which a page's class may extend;
//! - the class `Bag`, a list of strings: `IteratorAggregate` and `Countable`, with the constants
//!   `LIMIT` and `KIND`, the read-only property `$name` and the property `$note`, the static
//!   method `of`, and `__toString`;
//! - the final class `BagIterator`, an `Iterator` over a bag's strings;
//! - the throwable class `Oops`, a `RuntimeException` with the property `$detail`;
//! - the class `Shelf`, a list of strings, with the static method `open` giving an object of the
//!   class it was called on, the static properties `$made`, `$label` and `$note`, the methods
//!   `put`, `items` and `kind` with their signatures, the constant `WIDE` and the deprecated
//!   `OLD`; and `TallShelf`, extending it, which `Shelf::open('tall')` gives, as `PDO::connect`
//!   gives its driver's class;
//! - the class `Holder`, which takes variables by reference and writes them back within a call,
//!   keeps one past the call and reads, writes and lets go of it at later calls, and has a
//!   variadic parameter of a union type, a default written as a constant, an object parameter
//!   whose state is lent to the call, the static methods `tally`, which reads and writes the
//!   static property `$made` from Rust, and `make`, which gives a new object of a page's class
//!   with its constructor run;
//! - the class `Slow`, whose constructor waits on the host's timer;
//! - the class `Ticks`, iterated as PHP's own classes are, through `InternalIterator`;
//! - the constants `ANSWER` and `VERSION`.
//!
//! And the extension `whp_test_more`, requiring `whp_test`, which adds to `Shelf` the constants
//! `TALL_LIMIT` and the deprecated `OLD_LIMIT`, and the methods `countItems` and the deprecated
//! `oldPut`, as `pdo_sqlite` adds to `PDO`; with the deprecated constant `WhpTest\OLD_ANSWER`
//! and function `WhpTest\old_live()`.

#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use whp::plugin::{
    Addition, Answer, Args, Call, Class, Constant, Data, Deprecated, Function, Instance, Kept, Key,
    Later, Method, Object, Param, Property, ReturnType, Scalar, Setting, Stop, Throw, Type,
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

    fn uninitialized(class: &str) -> Stop {
        Throw::new("Error", format!("{class} object is uninitialized")).into()
    }
}

/// How many strings a `Bag` holds at most.
const LIMIT: i64 = 3;

/// `WhpTest\Bag`: a list of strings, kept in Rust.
pub struct Bag {
    items: Vec<Vec<u8>>,
}

/// What a bag full meets: an `Oops` with code `FULL` and, as its detail, the limit and the
/// string that did not fit.
fn full(item: &[u8]) -> Stop {
    Throw::new("WhpTest\\Oops", "the bag is full")
        .with("code", Data::bytes("FULL"))
        .with(
            "detail",
            Data::List(vec![Data::Int(LIMIT), Data::bytes(item.to_vec())]),
        )
        .into()
}

impl Bag {
    fn add(&mut self, args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        if self.items.len() as i64 >= LIMIT {
            return Err(full(args.bytes(0)));
        }
        self.items.push(args.bytes(0).to_vec());
        Ok(Data::Int(self.items.len() as i64).into())
    }

    fn iterator(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let it = BagIterator {
            items: self.items.clone(),
            at: 0,
        };
        Ok(Data::Object(Object::new(it)).into())
    }

    fn count(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Int(self.items.len() as i64).into())
    }

    fn text(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::bytes(format!("bag({})", self.items.len())).into())
    }

    /// `Bag::of(string $name, ?array $items = null): Bag`.
    fn of(args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let mut items = Vec::new();
        if let Data::Map(given) = args.get(1) {
            for (_, v) in given {
                let Some(b) = v.as_bytes() else {
                    let m = "WhpTest\\Bag::of(): Argument #2 ($items) must hold only strings";
                    return Err(Throw::new("ValueError", m).into());
                };
                if items.len() as i64 >= LIMIT {
                    return Err(full(b));
                }
                items.push(b.to_vec());
            }
        }
        let bag = Object::new(Bag { items }).with("name", Data::bytes(args.bytes(0).to_vec()));
        Ok(Data::Object(bag).into())
    }
}

impl Class for Bag {
    const NAME: &'static str = "WhpTest\\Bag";
    const INTERFACES: &'static [&'static str] = &["IteratorAggregate", "Countable"];
    const CONSTANTS: &'static [Constant] = &[
        Constant::new("LIMIT", Scalar::Int(LIMIT)),
        Constant::new("KIND", Scalar::Str("bag")),
    ];
    const PROPERTIES: &'static [Property] = &[
        Property::new("name", Type::String).readonly(),
        Property::new("note", Type::String)
            .nullable()
            .or(Scalar::Null),
    ];
    const METHODS: &'static [Method<Self>] = &[
        Method::new("add", &[Param::string("item")], Bag::add),
        Method::new("getIterator", &[], Bag::iterator),
        Method::new("count", &[], Bag::count),
        Method::new("__toString", &[], Bag::text),
    ];
    const STATIC_METHODS: &'static [Function] = &[Function::new(
        "of",
        &[
            Param::string("name"),
            Param::array("items").nullable().or(Scalar::Null),
        ],
        Bag::of,
    )];

    fn construct(_: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Bag { items: Vec::new() })
    }
}

/// `WhpTest\BagIterator`: a bag's strings as they were when it was made, and where it stands.
pub struct BagIterator {
    items: Vec<Vec<u8>>,
    at: usize,
}

impl BagIterator {
    fn current(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(match self.items.get(self.at) {
            Some(b) => Data::bytes(b.clone()),
            None => Data::Null,
        }
        .into())
    }

    fn key(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(match self.at < self.items.len() {
            true => Data::Int(self.at as i64),
            false => Data::Null,
        }
        .into())
    }

    fn next(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        self.at += 1;
        Ok(Data::Null.into())
    }

    fn valid(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Bool(self.at < self.items.len()).into())
    }

    fn rewind(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        self.at = 0;
        Ok(Data::Null.into())
    }
}

impl Class for BagIterator {
    const NAME: &'static str = "WhpTest\\BagIterator";
    const INTERFACES: &'static [&'static str] = &["Iterator"];
    const FINAL: bool = true;
    const CONSTRUCTS: bool = false;
    const METHODS: &'static [Method<Self>] = &[
        Method::new("current", &[], BagIterator::current),
        Method::new("key", &[], BagIterator::key),
        Method::new("next", &[], BagIterator::next),
        Method::new("valid", &[], BagIterator::valid),
        Method::new("rewind", &[], BagIterator::rewind),
    ];
}

/// `WhpTest\Oops`: the test plugin's own throwable, a `RuntimeException`.
pub struct Oops;

impl Class for Oops {
    const NAME: &'static str = "WhpTest\\Oops";
    const PARENT: Option<&'static str> = Some("RuntimeException");
    const CONSTRUCTS: bool = false;
    const PROPERTIES: &'static [Property] = &[Property::new("detail", Type::Array)
        .nullable()
        .or(Scalar::Null)];
}

/// `WhpTest\Shelf`: a list of strings, kept in Rust.
pub struct Shelf {
    items: Vec<Vec<u8>>,
}

impl Shelf {
    fn put(&mut self, args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        self.items.push(args.bytes(0).to_vec());
        Ok(Data::Int(self.items.len() as i64).into())
    }

    fn items(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::List(self.items.iter().map(|i| Data::bytes(i.clone())).collect()).into())
    }

    fn kind(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::bytes("shelf").into())
    }

    fn count_items(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Int(self.items.len() as i64).into())
    }

    /// `Shelf::open(string $kind): static`: an object of the class it was called on, as
    /// `PDO::connect` gives one; a tall shelf, opened on `Shelf` itself, is a `TallShelf`, and on
    /// a class extending `Shelf` and not `TallShelf` cannot be opened.
    fn open(args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let kind = args.bytes(0);
        let called = call.called().unwrap_or(Shelf::NAME).to_string();
        let tall = kind == b"tall";
        let state = Shelf { items: Vec::new() };
        let object = if call.called_is(TallShelf::NAME) {
            if !tall {
                let m = format!("{called}::open() opens only tall shelves");
                return Err(Throw::new("RuntimeException", m).into());
            }
            Object::new(TallShelf { shelf: state }).as_class(&called)
        } else if tall && called.eq_ignore_ascii_case(Shelf::NAME) {
            Object::new(TallShelf { shelf: state })
        } else if tall {
            let m = format!(
                "{called}::open() cannot open a tall shelf, either call WhpTest\\TallShelf::open() \
                 or WhpTest\\Shelf::open() instead"
            );
            return Err(Throw::new("RuntimeException", m).into());
        } else {
            Object::new(state).as_class(&called)
        };
        Ok(Data::Object(object).into())
    }
}

/// `Shelf::OLD`, which PHP deprecates.
const OLD: Deprecated = Deprecated::new("0.1", "use WhpTest\\Shelf::WIDE instead");

impl Class for Shelf {
    const NAME: &'static str = "WhpTest\\Shelf";
    const CONSTANTS: &'static [Constant] = &[
        Constant::new("WIDE", Scalar::Int(2)),
        Constant::new("OLD", Scalar::Int(1)).deprecated(OLD),
    ];
    const STATIC_PROPERTIES: &'static [Property] = &[
        Property::new("made", Type::Int).or(Scalar::Int(0)),
        Property::new("label", Type::String)
            .nullable()
            .or(Scalar::Null),
        Property::untyped("note"),
    ];
    const METHODS: &'static [Method<Self>] = &[
        Method::new("put", &[Param::string("item")], Shelf::put).returns(ReturnType::real("int")),
        Method::new("items", &[], Shelf::items).returns(ReturnType::tentative("array")),
        Method::new("kind", &[], Shelf::kind),
    ];
    const STATIC_METHODS: &'static [Function] =
        &[Function::new("open", &[Param::string("kind")], Shelf::open)
            .returns(ReturnType::real("static"))];

    fn construct(_: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Shelf { items: Vec::new() })
    }

    fn uninitialized(class: &str) -> Stop {
        Throw::new("Error", format!("{class} object is uninitialized")).into()
    }
}

/// `WhpTest\TallShelf`: a shelf, as `Shelf::open('tall')` gives it.
pub struct TallShelf {
    shelf: Shelf,
}

impl TallShelf {
    fn height(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Int(self.shelf.items.len() as i64 + 1).into())
    }
}

impl Class for TallShelf {
    const NAME: &'static str = "WhpTest\\TallShelf";
    const PARENT: Option<&'static str> = Some("WhpTest\\Shelf");
    const METHODS: &'static [Method<Self>] =
        &[Method::new("height", &[], TallShelf::height).returns(ReturnType::tentative("int"))];

    fn construct(_: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(TallShelf {
            shelf: Shelf { items: Vec::new() },
        })
    }

    fn uninitialized(class: &str) -> Stop {
        Throw::new("Error", format!("{class} object is uninitialized")).into()
    }

    fn parent_state(&mut self) -> Option<&mut (dyn std::any::Any + Send)> {
        Some(&mut self.shelf)
    }
}

/// What a `Holder` pads a label to where the call gives no width.
const PAD: i64 = 3;

/// `WhpTest\Holder`: a page's variable it keeps by reference, where it keeps one.
pub struct Holder {
    kept: Option<Kept>,
}

impl Holder {
    /// `swap(&$a, &$b)`: each variable given the other's value, at once.
    fn swap(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let (a, b) = (args.get(0).copied(), args.get(1).copied());
        call.write_back(0, b.unwrap_or(Data::Null))?;
        call.write_back(1, a.unwrap_or(Data::Null))?;
        Ok(Data::Bool(true).into())
    }

    /// `sum(int|float ...$n)`: the numbers added, an int while each is one.
    fn sum(&mut self, args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let mut int: i64 = 0;
        let mut float: Option<f64> = None;
        for d in args.rest(0) {
            match (d, float) {
                (Data::Int(i), None) => int = int.wrapping_add(*i),
                (Data::Int(i), Some(f)) => float = Some(f + *i as f64),
                (Data::Float(x), None) => float = Some(int as f64 + x),
                (Data::Float(x), Some(f)) => float = Some(f + x),
                _ => {}
            }
        }
        Ok(float.map_or(Data::Int(int), Data::Float).into())
    }

    /// `label(string|int $x, int $width = Holder::PAD)`: the value's type and its text, padded
    /// with dots to the width.
    fn label(&mut self, args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let (kind, mut text) = match args.get(0) {
            Data::Int(i) => ("int", i.to_string().into_bytes()),
            Data::Bytes(b) => ("string", b.clone()),
            _ => ("other", Vec::new()),
        };
        while (text.len() as i64) < args.int(1) {
            text.push(b'.');
        }
        let mut out = format!("{kind} ").into_bytes();
        out.extend_from_slice(&text);
        Ok(Data::Bytes(out).into())
    }

    /// `take(Counter $c)`: the counter's class, and its value, read of the state it lends the
    /// call.
    fn take(&mut self, args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let Some(g) = args.object(0) else {
            return Ok(Data::Null.into());
        };
        let n = g.state::<Counter>().map_or(Data::Null, |c| Data::Int(c.n));
        Ok(Data::List(vec![Data::bytes(g.class().to_string()), n]).into())
    }

    /// `watch(&$var)`: the variable kept, in place of the one kept before.
    fn watch(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        if let Some(k) = self.kept.take() {
            call.let_go(k)?;
        }
        self.kept = Some(call.keep_ref(0)?);
        Ok(Data::Bool(true).into())
    }

    /// `read()`: the variable kept, as it is now; null where none is kept.
    fn read(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        match self.kept {
            Some(k) => call.kept(k).map(Answer::Data),
            None => Ok(Data::Null.into()),
        }
    }

    /// `write(mixed $value)`: the variable kept given the value; false where none is kept.
    fn write(&mut self, args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let Some(k) = self.kept else {
            return Ok(Data::Bool(false).into());
        };
        let v = args.get(0).copied().unwrap_or(Data::Null);
        call.set_kept(k, v)?;
        Ok(Data::Bool(true).into())
    }

    /// `forget()`: the variable kept let go.
    fn forget(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        if let Some(k) = self.kept.take() {
            call.let_go(k)?;
        }
        Ok(Data::Null.into())
    }

    /// `Holder::tally(int $by = 1)`: the static property `$made` of the class it was called on
    /// read, added to and written.
    fn tally(args: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let class = call.called().unwrap_or(Holder::NAME).to_string();
        let made = call.static_property(&class, "made")?.as_int().unwrap_or(0);
        let made = made.wrapping_add(args.int(0));
        call.set_static_property(&class, "made", Data::Int(made))?;
        Ok(Data::Int(made).into())
    }

    /// `Holder::make(string $class, array $args = [], array $props = [], bool $late = false)`: a
    /// new object of the page's class, its properties given their values and its constructor run
    /// with the arguments, after them, or before them where `$late`.
    fn make(args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        let class = String::from_utf8_lossy(args.bytes(0)).into_owned();
        let mut o = Instance::new(&class);
        for (k, v) in args.array(2) {
            o = o.with(k.clone(), v.copied().unwrap_or(Data::Null));
        }
        let ctor: Vec<Data> = args
            .array(1)
            .iter()
            .filter_map(|(_, v)| v.copied())
            .collect();
        o = o.constructed(ctor);
        if args.bool(3) {
            o = o.late();
        }
        Ok(Data::Instance(o).into())
    }
}

impl Class for Holder {
    const NAME: &'static str = "WhpTest\\Holder";
    const CONSTANTS: &'static [Constant] = &[Constant::new("PAD", Scalar::Int(PAD))];
    const STATIC_PROPERTIES: &'static [Property] =
        &[Property::new("made", Type::Int).or(Scalar::Int(0))];
    const METHODS: &'static [Method<Self>] = &[
        Method::new(
            "swap",
            &[Param::mixed("a").by_ref(), Param::mixed("b").by_ref()],
            Holder::swap,
        ),
        Method::new(
            "sum",
            &[Param::union("n", &[Type::Int, Type::Float]).variadic()],
            Holder::sum,
        ),
        Method::new(
            "label",
            &[
                Param::union("x", &[Type::String, Type::Int]),
                Param::int("width").or_named("WhpTest\\Holder::PAD", Scalar::Int(PAD)),
            ],
            Holder::label,
        ),
        Method::new(
            "take",
            &[Param::object("c", "WhpTest\\Counter")],
            Holder::take,
        ),
        Method::new("watch", &[Param::mixed("var").by_ref()], Holder::watch),
        Method::new("read", &[], Holder::read),
        Method::new("write", &[Param::mixed("value")], Holder::write),
        Method::new("forget", &[], Holder::forget),
    ];
    const STATIC_METHODS: &'static [Function] = &[
        Function::new(
            "tally",
            &[Param::int("by").or(Scalar::Int(1))],
            Holder::tally,
        ),
        Function::new(
            "make",
            &[
                Param::string("class"),
                Param::array("args").or(Scalar::EmptyArray),
                Param::array("props").or(Scalar::EmptyArray),
                Param::bool("late").or(Scalar::Bool(false)),
            ],
            Holder::make,
        ),
    ];

    fn construct(_: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Holder { kept: None })
    }
}

/// `WhpTest\Slow`: a class whose constructor waits on the host's timer before it makes its
/// state, as a connection is opened.
pub struct Slow {
    ms: i64,
}

impl Slow {
    fn waited(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Int(self.ms).into())
    }
}

impl Class for Slow {
    const NAME: &'static str = "WhpTest\\Slow";
    const CONSTRUCTOR: &'static [Param] = &[Param::int("ms")];
    const CONSTRUCT_WAITS: bool = true;
    const METHODS: &'static [Method<Self>] = &[Method::new("waited", &[], Slow::waited)];

    fn construct_waiting(args: &Args, _: &mut Call<'_>) -> Result<Later, Stop> {
        let ms = args.int(0);
        let Ok(wait) = u64::try_from(ms) else {
            let m = "WhpTest\\Slow::__construct(): Argument #1 ($ms) must be greater than or equal to 0";
            return Err(Throw::new("ValueError", m).into());
        };
        Ok(Later::new(async move {
            tokio::time::sleep(Duration::from_millis(wait)).await;
            Ok::<Data, Stop>(Data::Object(Object::new(Slow { ms })))
        }))
    }

    fn uninitialized(class: &str) -> Stop {
        Throw::new("Error", format!("{class} object is uninitialized")).into()
    }
}

/// `WhpTest\Ticks`: the multiples of ten below ten times its count, iterated as PHP's own
/// classes are, through `InternalIterator`.
pub struct Ticks {
    n: i64,
    at: i64,
}

impl Ticks {
    fn next_tick(&mut self) -> Option<Data> {
        (self.at < self.n).then(|| {
            self.at += 1;
            Data::Int((self.at - 1) * 10)
        })
    }

    fn iterator(&mut self, _: &Args, call: &mut Call<'_>) -> Result<Answer, Stop> {
        let first = self.next_tick();
        Ok(call.iterator(first)?.into())
    }

    fn left(&mut self, _: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
        Ok(Data::Int(self.n - self.at).into())
    }
}

impl Class for Ticks {
    const NAME: &'static str = "WhpTest\\Ticks";
    const INTERFACES: &'static [&'static str] = &["IteratorAggregate"];
    const CONSTRUCTOR: &'static [Param] = &[Param::int("n")];
    const METHODS: &'static [Method<Self>] = &[
        Method::new("getIterator", &[], Ticks::iterator).returns(ReturnType::real("Iterator")),
        Method::new("left", &[], Ticks::left),
    ];
    const ITERATES: bool = true;

    fn construct(args: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Ticks {
            n: args.int(0),
            at: 0,
        })
    }

    fn step(&mut self, _: &mut Call<'_>) -> Result<Option<Data>, Stop> {
        Ok(self.next_tick())
    }
}

fn oops(args: &Args, _: &mut Call<'_>) -> Result<Answer, Stop> {
    let mut t = Throw::new("WhpTest\\Oops", args.bytes(0));
    if let Some(code) = args.get(1).as_bytes() {
        t = t.with("code", Data::bytes(code.to_vec()));
    }
    Err(t.into())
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
        Function::new(
            "WhpTest\\oops",
            &[Param::string("message"), Param::string("code").nullable().or(Scalar::Null)],
            oops,
        ),
    ],
    classes: [Counter, Bag, BagIterator, Oops, Shelf, TallShelf, Holder, Slow, Ticks],
}

/// What `whp_test_more` adds to `Shelf`'s methods.
const SHELF_METHODS: &[Method<Shelf>] = &[
    Method::new("countItems", &[], Shelf::count_items).returns(ReturnType::tentative("int")),
    Method::new("oldPut", &[Param::string("item")], Shelf::put)
        .deprecated(Deprecated::new("0.1", "use WhpTest\\Shelf::put() instead")),
];

/// What `whp_test_more` adds to `Shelf`'s constants.
const SHELF_CONSTANTS: &[Constant] = &[
    Constant::new("TALL_LIMIT", Scalar::Int(9)),
    Constant::new("OLD_LIMIT", Scalar::Int(4)).deprecated(Deprecated::new(
        "0.1",
        "use WhpTest\\Shelf::TALL_LIMIT instead",
    )),
];

whp::extension! {
    /// The extension `whp_test_more`, adding to `whp_test`'s `Shelf`.
    pub struct More;
    name: "whp_test_more",
    version: "0.1.0",
    requires: ["whp_test"],
    settings: [],
    constants: [Constant::new("WhpTest\\OLD_ANSWER", Scalar::Int(41))
        .deprecated(Deprecated::new("0.1", "use WhpTest\\ANSWER instead"))],
    functions: [Function::new("WhpTest\\old_live", &[], live)
        .deprecated(Deprecated::new("", "use WhpTest\\live() instead"))],
    classes: [],
    adds: [Addition::to::<Shelf>(SHELF_CONSTANTS, SHELF_METHODS)],
}
