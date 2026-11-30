// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The random extension's classes that hold state: its four engines and `Random\Randomizer`, each
//! over `crate::random`. A randomizer draws from the engine its `engine` property holds, the same
//! object a page may hold and draw from too.

use crate::Refusal;
use crate::plugin::{
    Answer, Args, Call, Class, Data, Key, Method, Object, Param, Property, ReturnType, Scalar,
    Stop, Throw, Type,
};
use crate::random::{
    self as r, Boundary, Failure, FloatRefusal, LEGACY, Mt19937, PcgOneseq128XslRr64, Refused,
    Xoshiro256StarStar,
};

const MT: &str = "Random\\Engine\\Mt19937";
const PCG: &str = "Random\\Engine\\PcgOneseq128XslRr64";
const XOSHIRO: &str = "Random\\Engine\\Xoshiro256StarStar";
const SECURE: &str = "Random\\Engine\\Secure";
const RANDOMIZER: &str = "Random\\Randomizer";
const ENGINE: &str = "Random\\Engine";
const BOUNDARY: &str = "Random\\IntervalBoundary";

/// The answer of a method of one of the classes.
type Ran = Result<Answer, Stop>;

/// The `ValueError` PHP throws with `message`.
fn value_error(message: String) -> Stop {
    Throw::new("ValueError", message).into()
}

/// What PHP throws where `__unserialize` is given what `__serialize` does not write.
fn invalid(class: &str) -> Stop {
    Throw::new(
        "Exception",
        format!("Invalid serialization data for {class} object"),
    )
    .into()
}

/// What whp refuses an engine's draw as where it gives none.
fn failed(f: Failure) -> Stop {
    let what = match f {
        Failure::Os => "a draw the operating system gave no randomness for",
        Failure::Empty | Failure::Rejected => "a draw its engine could not make",
    };
    Refusal::at(what, 0).into()
}

/// The state's words `__serialize` writes as an array: each a string, but an int where it is one.
fn words(words: Vec<String>) -> Vec<Data> {
    words
        .into_iter()
        .map(|w| Data::bytes(w.into_bytes()))
        .collect()
}

/// `__serialize()`'s array: no properties, then the state's words.
fn serialized(state: Vec<Data>) -> Answer {
    Data::List(vec![Data::List(Vec::new()), Data::List(state)]).into()
}

/// `__debugInfo()`'s array: the state's words as `__states`.
fn debugged(state: Vec<Data>) -> Answer {
    Data::Map(vec![(Key::Bytes(b"__states".to_vec()), Data::List(state))]).into()
}

/// The state's words `__unserialize($data)` is given, by place, where `$data` is as `__serialize`
/// writes it: two parts, by keys 0 and 1, the first an empty array, the second an array of
/// `n` words keyed from 0.
fn read_back<'a>(data: &'a [(Key, Data)], n: usize, class: &str) -> Result<Vec<&'a Data>, Stop> {
    let at = |m: &'a [(Key, Data)], i: usize| {
        m.iter()
            .find(|(k, _)| *k == Key::Int(i as i64))
            .map(|(_, d)| d)
    };
    if data.len() != 2 {
        return Err(invalid(class));
    }
    let (Some(Data::Map(props)), Some(Data::Map(state))) = (at(data, 0), at(data, 1)) else {
        return Err(invalid(class));
    };
    if !props.is_empty() || state.len() != n {
        return Err(invalid(class));
    }
    (0..n)
        .map(|i| at(state, i).ok_or_else(|| invalid(class)))
        .collect()
}

/// The strings among the words read back, or what PHP throws where one is not a string.
fn strings<'a>(words: &[&'a Data], class: &str) -> Result<Vec<&'a [u8]>, Stop> {
    words
        .iter()
        .map(|d| d.as_bytes().ok_or_else(|| invalid(class)))
        .collect()
}

/// An engine's `generate()`: its next output's bytes.
fn generated(e: &mut dyn r::Engine) -> Ran {
    let out = e.generate().map_err(failed)?;
    Ok(Data::bytes(out.bytes()).into())
}

/// The `$seed` of an engine seeded with an int or a string of `len` bytes, read as `class`'s
/// constructor reads it: `Ok(None)` where it is none.
fn seed_of<'a>(
    args: &'a Args,
    class: &str,
    len: usize,
) -> Result<Option<Result<i64, &'a [u8]>>, Stop> {
    match args.get(0) {
        Data::Null => Ok(None),
        Data::Int(i) => Ok(Some(Ok(*i))),
        Data::Bytes(b) if b.len() == len => Ok(Some(Err(b))),
        _ => Err(value_error(format!(
            "{class}::__construct(): Argument #1 ($seed) must be a {len} byte ({} bit) string",
            len * 8
        ))),
    }
}

// ---------------------------------------------------------------------------------------------
// The engines

/// `Random\Engine\Mt19937`.
pub(crate) struct Mt(Mt19937);

impl Mt {
    fn generate(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        generated(&mut self.0)
    }

    fn state(&self) -> Vec<Data> {
        let (w, count, mode) = self.0.serialize();
        let mut out = words(w);
        out.push(Data::Int(count));
        out.push(Data::Int(mode));
        out
    }

    fn serialize(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        Ok(serialized(self.state()))
    }

    fn unserialize(&mut self, args: &Args, _: &mut Call<'_>) -> Ran {
        let w = read_back(args.array(0), 626, MT)?;
        let state = strings(&w[..624], MT)?;
        let (Some(count), Some(mode)) = (w[624].as_int(), w[625].as_int()) else {
            return Err(invalid(MT));
        };
        match Mt19937::unserialize(&state, count, mode) {
            Ok(e) => self.0 = e,
            Err(Refused::Invalid) => return Err(invalid(MT)),
            Err(Refused::Legacy) => return Err(Refusal::at(LEGACY, 0).into()),
        }
        Ok(Data::Null.into())
    }

    fn debug_info(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        Ok(debugged(self.state()))
    }
}

impl Class for Mt {
    const NAME: &'static str = MT;
    const INTERFACES: &'static [&'static str] = &[ENGINE];
    const FINAL: bool = true;
    const CLONES: bool = true;
    const CONSTRUCTOR: &'static [Param] = &[
        Param::int("seed").nullable().or(Scalar::Null),
        Param::int("mode").or_named("MT_RAND_MT19937", Scalar::Int(0)),
    ];
    const METHODS: &'static [Method<Self>] = &[
        Method::new("generate", &[], Mt::generate).returns(ReturnType::real("string")),
        Method::new("__serialize", &[], Mt::serialize).returns(ReturnType::real("array")),
        Method::new("__unserialize", &[Param::array("data")], Mt::unserialize)
            .returns(ReturnType::real("void")),
        Method::new("__debugInfo", &[], Mt::debug_info).returns(ReturnType::real("array")),
    ];

    fn construct(args: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        let mode = args.int(1);
        let made = match args.get(0) {
            Data::Int(seed) => Mt19937::seeded(*seed, mode).map(Some),
            _ => r::check_mode(mode).map(|()| None),
        };
        match made {
            Ok(Some(e)) => Ok(Mt(e)),
            Ok(None) => Mt19937::random().map(Mt).map_err(failed),
            Err(Refused::Legacy) => Err(Refusal::at(LEGACY, 0).into()),
            Err(Refused::Invalid) => Err(value_error(format!(
                "{MT}::__construct(): Argument #2 ($mode) must be either MT_RAND_MT19937 or MT_RAND_PHP"
            ))),
        }
    }

    fn copy(&self) -> Result<Self, Stop> {
        Ok(Mt(self.0.clone()))
    }
}

/// `Random\Engine\PcgOneseq128XslRr64`.
pub(crate) struct Pcg(PcgOneseq128XslRr64);

impl Pcg {
    fn generate(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        generated(&mut self.0)
    }

    fn jump(&mut self, args: &Args, _: &mut Call<'_>) -> Ran {
        let advance = args.int(0);
        if advance < 0 {
            return Err(value_error(format!(
                "{PCG}::jump(): Argument #1 ($advance) must be greater than or equal to 0"
            )));
        }
        self.0.jump(advance as u64);
        Ok(Data::Null.into())
    }

    fn serialize(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        Ok(serialized(words(self.0.serialize())))
    }

    fn unserialize(&mut self, args: &Args, _: &mut Call<'_>) -> Ran {
        let w = read_back(args.array(0), 2, PCG)?;
        let state = strings(&w, PCG)?;
        self.0 = PcgOneseq128XslRr64::unserialize(&state).ok_or_else(|| invalid(PCG))?;
        Ok(Data::Null.into())
    }

    fn debug_info(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        Ok(debugged(words(self.0.serialize())))
    }
}

impl Class for Pcg {
    const NAME: &'static str = PCG;
    const INTERFACES: &'static [&'static str] = &[ENGINE];
    const FINAL: bool = true;
    const CLONES: bool = true;
    const CONSTRUCTOR: &'static [Param] = &[Param::union("seed", &[Type::String, Type::Int])
        .nullable()
        .or(Scalar::Null)];
    const METHODS: &'static [Method<Self>] = &[
        Method::new("generate", &[], Pcg::generate).returns(ReturnType::real("string")),
        Method::new("jump", &[Param::int("advance")], Pcg::jump).returns(ReturnType::real("void")),
        Method::new("__serialize", &[], Pcg::serialize).returns(ReturnType::real("array")),
        Method::new("__unserialize", &[Param::array("data")], Pcg::unserialize)
            .returns(ReturnType::real("void")),
        Method::new("__debugInfo", &[], Pcg::debug_info).returns(ReturnType::real("array")),
    ];

    fn construct(args: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Pcg(match seed_of(args, PCG, 16)? {
            None => PcgOneseq128XslRr64::random().map_err(failed)?,
            Some(Ok(i)) => PcgOneseq128XslRr64::from_int(i),
            Some(Err(b)) => PcgOneseq128XslRr64::from_bytes(b.try_into().expect("16 bytes")),
        }))
    }

    fn copy(&self) -> Result<Self, Stop> {
        Ok(Pcg(self.0.clone()))
    }
}

/// `Random\Engine\Xoshiro256StarStar`.
pub(crate) struct Xoshiro(Xoshiro256StarStar);

impl Xoshiro {
    fn generate(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        generated(&mut self.0)
    }

    fn jump(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        self.0.jump();
        Ok(Data::Null.into())
    }

    fn jump_long(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        self.0.jump_long();
        Ok(Data::Null.into())
    }

    fn serialize(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        Ok(serialized(words(self.0.serialize())))
    }

    fn unserialize(&mut self, args: &Args, _: &mut Call<'_>) -> Ran {
        let w = read_back(args.array(0), 4, XOSHIRO)?;
        let state = strings(&w, XOSHIRO)?;
        self.0 = Xoshiro256StarStar::unserialize(&state).ok_or_else(|| invalid(XOSHIRO))?;
        Ok(Data::Null.into())
    }

    fn debug_info(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        Ok(debugged(words(self.0.serialize())))
    }
}

impl Class for Xoshiro {
    const NAME: &'static str = XOSHIRO;
    const INTERFACES: &'static [&'static str] = &[ENGINE];
    const FINAL: bool = true;
    const CLONES: bool = true;
    const CONSTRUCTOR: &'static [Param] = &[Param::union("seed", &[Type::String, Type::Int])
        .nullable()
        .or(Scalar::Null)];
    const METHODS: &'static [Method<Self>] = &[
        Method::new("generate", &[], Xoshiro::generate).returns(ReturnType::real("string")),
        Method::new("jump", &[], Xoshiro::jump).returns(ReturnType::real("void")),
        Method::new("jumpLong", &[], Xoshiro::jump_long).returns(ReturnType::real("void")),
        Method::new("__serialize", &[], Xoshiro::serialize).returns(ReturnType::real("array")),
        Method::new(
            "__unserialize",
            &[Param::array("data")],
            Xoshiro::unserialize,
        )
        .returns(ReturnType::real("void")),
        Method::new("__debugInfo", &[], Xoshiro::debug_info).returns(ReturnType::real("array")),
    ];

    fn construct(args: &Args, _: &mut Call<'_>) -> Result<Self, Stop> {
        Ok(Xoshiro(match seed_of(args, XOSHIRO, 32)? {
            None => Xoshiro256StarStar::random().map_err(failed)?,
            Some(Ok(i)) => Xoshiro256StarStar::from_int(i),
            Some(Err(b)) => Xoshiro256StarStar::from_bytes(b.try_into().expect("32 bytes"))
                .ok_or_else(|| {
                    value_error(format!(
                        "{XOSHIRO}::__construct(): Argument #1 ($seed) must not consist entirely of NUL bytes"
                    ))
                })?,
        }))
    }

    fn copy(&self) -> Result<Self, Stop> {
        Ok(Xoshiro(self.0.clone()))
    }
}

/// `Random\Engine\Secure`: the operating system's randomness, which `clone` cannot copy.
pub(crate) struct Secure(r::Secure);

impl Secure {
    fn generate(&mut self, _: &Args, _: &mut Call<'_>) -> Ran {
        generated(&mut self.0)
    }
}

impl Class for Secure {
    const NAME: &'static str = SECURE;
    const INTERFACES: &'static [&'static str] = &["Random\\CryptoSafeEngine"];
    const FINAL: bool = true;
    const CONSTRUCTS: bool = false;
    const METHODS: &'static [Method<Self>] =
        &[Method::new("generate", &[], Secure::generate).returns(ReturnType::real("string"))];

    fn unmade() -> Option<Self> {
        Some(Secure(r::Secure))
    }
}

// ---------------------------------------------------------------------------------------------
// Random\Randomizer

/// `Random\Randomizer`: its state is none of its own, its engine being its `engine` property.
pub(crate) struct Randomizer;

/// What a randomizer's call over a page's engine answers while it waits on the engine's next
/// `generate()`, an answer the machine sets aside.
const GENERATING: &str = "a Random\\Randomizer's draw waiting on its engine's generate()";

/// `Random\Randomizer::$name`, as PHP's messages write it.
fn method(name: &str) -> String {
    format!("{RANDOMIZER}::{name}")
}

/// What PHP throws where a page's engine breaks a draw.
fn broken(f: Failure) -> Stop {
    let message = match f {
        Failure::Empty => "A random engine must return a non-empty string",
        _ => "Failed to generate an acceptable random number in 50 attempts",
    };
    Throw::new("Random\\BrokenRandomEngineError", message).into()
}

/// What the randomizer's engine gives the draw `ask`. A page's engine is drawn from by its own
/// `generate()`, called as PHP calls it each time the draw needs one more string, the draw waiting
/// where it stands on each; once the draw is done, the call runs again and is given what it drew.
/// A call draws once.
fn draw(call: &mut Call<'_>, ask: r::Ask) -> Result<r::Drawn, Stop> {
    let Data::Given(g) = call.property(None, "engine")? else {
        return Err(Refusal::at("a Random\\Randomizer whose engine is no object", 0).into());
    };
    let secure = g.class().eq_ignore_ascii_case(SECURE);
    let mut ask = Some(ask);
    let drawn = call.with_state(&g, |state| {
        let mut os = r::Secure;
        let engine: &mut dyn r::Engine = match state {
            Some(s) if s.is::<Mt>() => &mut s.downcast_mut::<Mt>().expect("an Mt19937").0,
            Some(s) if s.is::<Pcg>() => &mut s.downcast_mut::<Pcg>().expect("a Pcg").0,
            Some(s) if s.is::<Xoshiro>() => &mut s.downcast_mut::<Xoshiro>().expect("a Xoshiro").0,
            Some(s) if s.is::<Secure>() => &mut os,
            None if secure => &mut os,
            _ => return None,
        };
        let ask = ask.take().expect("one draw");
        Some(r::Randomizer { engine }.ask(ask))
    })?;
    if let Some(d) = drawn {
        return d.map_err(failed);
    }
    if let Some(d) = call.drawn()? {
        return d.map_err(broken);
    }
    let mut pending = r::Pending::new(ask.take().expect("a draw not made"));
    match pending.step() {
        Some(d) => d.map_err(broken),
        None => {
            call.generate_next(&g, pending)?;
            Err(Refusal::at(GENERATING, 0).into())
        }
    }
}

/// PHP's name for the type of `d`, as its `TypeError`s write it.
fn given_type(d: &Data) -> String {
    match d {
        Data::Null => "null".into(),
        Data::Bool(true) => "true".into(),
        Data::Bool(false) => "false".into(),
        Data::Int(_) => "int".into(),
        Data::Float(_) => "float".into(),
        Data::Bytes(_) => "string".into(),
        Data::Given(g) => g.class().to_string(),
        _ => "array".into(),
    }
}

impl Randomizer {
    fn next_int(&mut self, _: &Args, call: &mut Call<'_>) -> Ran {
        Ok(Data::Int(draw(call, r::Ask::NextInt)?.int()).into())
    }

    fn next_float(&mut self, _: &Args, call: &mut Call<'_>) -> Ran {
        Ok(Data::Float(draw(call, r::Ask::NextFloat)?.float()).into())
    }

    fn get_float(&mut self, args: &Args, call: &mut Call<'_>) -> Ran {
        let (min, max) = (args.float(0), args.float(1));
        let boundary = match (args.given() > 2).then(|| args.get(2)) {
            None => Boundary::ClosedOpen,
            Some(Data::Given(g)) if g.class().eq_ignore_ascii_case(BOUNDARY) => {
                let name = call.property(Some(g), "name")?;
                match name.as_bytes() {
                    Some(b"ClosedOpen") => Boundary::ClosedOpen,
                    Some(b"ClosedClosed") => Boundary::ClosedClosed,
                    Some(b"OpenClosed") => Boundary::OpenClosed,
                    Some(b"OpenOpen") => Boundary::OpenOpen,
                    _ => return Err(Refusal::at("a Random\\IntervalBoundary of no case", 0).into()),
                }
            }
            Some(d) => {
                let m = format!(
                    "{}(): Argument #3 ($boundary) must be of type {BOUNDARY}, {} given",
                    method("getFloat"),
                    given_type(d)
                );
                return Err(Throw::new("TypeError", m).into());
            }
        };
        let m = method("getFloat");
        match draw(call, r::Ask::GetFloat(min, max, boundary))?.interval() {
            Ok(x) => Ok(Data::Float(x).into()),
            Err(refusal) => Err(value_error(match refusal {
                FloatRefusal::MinNotFinite => format!("{m}(): Argument #1 ($min) must be finite"),
                FloatRefusal::MaxNotFinite => format!("{m}(): Argument #2 ($max) must be finite"),
                FloatRefusal::Order { closed: true } => format!(
                    "{m}(): Argument #2 ($max) must be greater than or equal to argument #1 ($min)"
                ),
                FloatRefusal::Order { closed: false } => {
                    format!("{m}(): Argument #2 ($max) must be greater than argument #1 ($min)")
                }
                FloatRefusal::Empty => "The given interval is empty, there are no floats between \
                                        argument #1 ($min) and argument #2 ($max)"
                    .to_string(),
            })),
        }
    }

    fn get_int(&mut self, args: &Args, call: &mut Call<'_>) -> Ran {
        let (min, max) = (args.int(0), args.int(1));
        if max < min {
            return Err(value_error(format!(
                "{}(): Argument #2 ($max) must be greater than or equal to argument #1 ($min)",
                method("getInt")
            )));
        }
        Ok(Data::Int(draw(call, r::Ask::GetInt(min, max))?.int()).into())
    }

    fn get_bytes(&mut self, args: &Args, call: &mut Call<'_>) -> Ran {
        let length = args.int(0);
        if length < 1 {
            return Err(value_error(format!(
                "{}(): Argument #1 ($length) must be greater than 0",
                method("getBytes")
            )));
        }
        Ok(Data::bytes(draw(call, r::Ask::GetBytes(length as usize))?.bytes()).into())
    }

    fn get_bytes_from_string(&mut self, args: &Args, call: &mut Call<'_>) -> Ran {
        let (string, length) = (args.bytes(0), args.int(1));
        if string.is_empty() {
            return Err(value_error(format!(
                "{}(): Argument #1 ($string) must not be empty",
                method("getBytesFromString")
            )));
        }
        if length < 1 {
            return Err(value_error(format!(
                "{}(): Argument #2 ($length) must be greater than 0",
                method("getBytesFromString")
            )));
        }
        let ask = r::Ask::GetBytesFromString(string.to_vec(), length as usize);
        Ok(Data::bytes(draw(call, ask)?.bytes()).into())
    }

    fn shuffle_array(&mut self, args: &Args, call: &mut Call<'_>) -> Ran {
        let array = args.array(0);
        let places = draw(call, r::Ask::Shuffle(array.len()))?.places();
        let values = places
            .into_iter()
            .map(|i| array[i].1.copied().expect("an argument's element"))
            .collect();
        Ok(Data::List(values).into())
    }

    fn shuffle_bytes(&mut self, args: &Args, call: &mut Call<'_>) -> Ran {
        let bytes = args.bytes(0);
        let places = draw(call, r::Ask::Shuffle(bytes.len()))?.places();
        let shuffled: Vec<u8> = places.into_iter().map(|i| bytes[i]).collect();
        Ok(Data::bytes(shuffled).into())
    }

    fn pick_array_keys(&mut self, args: &Args, call: &mut Call<'_>) -> Ran {
        let (array, num) = (args.array(0), args.int(1));
        let m = method("pickArrayKeys");
        if array.is_empty() {
            return Err(value_error(format!(
                "{m}(): Argument #1 ($array) must not be empty"
            )));
        }
        if num < 1 || num as u64 > array.len() as u64 {
            return Err(value_error(format!(
                "{m}(): Argument #2 ($num) must be between 1 and the number of elements in argument #1 ($array)"
            )));
        }
        // One key is drawn over the places PHP holds the elements in, the empty ones among them.
        let places = match num == 1 && call.removed(0)? {
            true => call.places(0)?.ok_or_else(|| {
                Refusal::at(
                    "Random\\Randomizer::pickArrayKeys() of one key from an array an element was \
                     removed from, whose empty places whp does not hold as PHP does",
                    0,
                )
            })?,
            false => vec![true; array.len()],
        };
        let picked = draw(call, r::Ask::PickKeys(places, num as usize))?.places();
        let keys = picked
            .into_iter()
            .map(|i| match &array[i].0 {
                Key::Int(k) => Data::Int(*k),
                Key::Bytes(b) => Data::bytes(b.clone()),
            })
            .collect();
        Ok(Data::List(keys).into())
    }

    fn serialize(&mut self, _: &Args, call: &mut Call<'_>) -> Ran {
        let engine = call.property(None, "engine")?;
        let props = Data::Map(vec![(Key::Bytes(b"engine".to_vec()), engine)]);
        Ok(Data::List(vec![props]).into())
    }

    /// `__unserialize($data)`, on a randomizer whose engine is set, as every one a page holds is:
    /// `$data` one array keyed 0, its properties set in order, the first failing over the
    /// exception PHP throws.
    fn unserialize(&mut self, args: &Args, _: &mut Call<'_>) -> Ran {
        let first = match args.array(0) {
            [(Key::Int(0), Data::Map(props))] => props.first().map(|(k, _)| k.clone()),
            [(Key::Int(0), Data::List(props))] => (!props.is_empty()).then_some(Key::Int(0)),
            _ => return Err(invalid(RANDOMIZER)),
        };
        let mut set = b"Cannot create dynamic property Random\\Randomizer::$".to_vec();
        match first {
            None => return Ok(Data::Null.into()),
            Some(Key::Bytes(name)) if name == b"engine" => {
                set = b"Cannot modify readonly property Random\\Randomizer::$engine".to_vec();
            }
            Some(Key::Bytes(name)) => set.extend(name),
            Some(Key::Int(n)) => set.extend(n.to_string().into_bytes()),
        }
        Err(Throw::new(
            "Exception",
            format!("Invalid serialization data for {RANDOMIZER} object"),
        )
        .after(Throw::new("Error", set))
        .into())
    }
}

impl Class for Randomizer {
    const NAME: &'static str = RANDOMIZER;
    const FINAL: bool = true;
    const PROPERTIES: &'static [Property] =
        &[Property::new("engine", Type::Object(ENGINE)).readonly()];
    const CONSTRUCTOR: &'static [Param] =
        &[Param::object("engine", ENGINE).nullable().or(Scalar::Null)];
    const METHODS: &'static [Method<Self>] = &[
        Method::new("nextInt", &[], Randomizer::next_int).returns(ReturnType::real("int")),
        Method::new("nextFloat", &[], Randomizer::next_float).returns(ReturnType::real("float")),
        Method::new(
            "getFloat",
            &[
                Param::float("min"),
                Param::float("max"),
                Param::mixed("boundary").or(Scalar::Null),
            ],
            Randomizer::get_float,
        )
        .returns(ReturnType::real("float")),
        Method::new(
            "getInt",
            &[Param::int("min"), Param::int("max")],
            Randomizer::get_int,
        )
        .returns(ReturnType::real("int")),
        Method::new("getBytes", &[Param::int("length")], Randomizer::get_bytes)
            .returns(ReturnType::real("string")),
        Method::new(
            "getBytesFromString",
            &[Param::string("string"), Param::int("length")],
            Randomizer::get_bytes_from_string,
        )
        .returns(ReturnType::real("string")),
        Method::new(
            "shuffleArray",
            &[Param::array("array")],
            Randomizer::shuffle_array,
        )
        .returns(ReturnType::real("array")),
        Method::new(
            "shuffleBytes",
            &[Param::string("bytes")],
            Randomizer::shuffle_bytes,
        )
        .returns(ReturnType::real("string")),
        Method::new(
            "pickArrayKeys",
            &[Param::array("array"), Param::int("num")],
            Randomizer::pick_array_keys,
        )
        .returns(ReturnType::real("array")),
        Method::new("__serialize", &[], Randomizer::serialize).returns(ReturnType::real("array")),
        Method::new(
            "__unserialize",
            &[Param::array("data")],
            Randomizer::unserialize,
        )
        .returns(ReturnType::real("void")),
    ];

    /// `new Random\Randomizer($engine)`: the randomizer over `$engine`, or over a new
    /// `Random\Engine\Secure` where it is none.
    fn construct_object(args: &Args, _: &mut Call<'_>) -> Result<Object, Stop> {
        let engine = match args.get(0) {
            Data::Null => Data::Object(Object::new(Secure(r::Secure))),
            d => d.copied().expect("an engine passed in"),
        };
        Ok(Object::new(Randomizer).with("engine", engine))
    }
}
