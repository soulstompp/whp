// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! How `Random\Randomizer` draws from its engine. A draw is written once, over a source of
//! outputs that may make it wait: an engine of PHP's gives each at once, and a page's engine gives
//! each when its `generate()` returns, the draw waiting where it stands until then.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use super::{Engine, Failure, Output, user_output};

/// How many times in a row a draw may be rejected before the engine is taken as broken.
const RETRIES: usize = 50;

/// `Random\IntervalBoundary`: which ends of `getFloat`'s interval may be returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary {
    ClosedOpen,
    ClosedClosed,
    OpenClosed,
    OpenOpen,
}

/// Why `getFloat` gives no float, each PHP's `ValueError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloatRefusal {
    MinNotFinite,
    MaxNotFinite,
    /// `$max` is below `$min` (or not above it, for an interval open at either end).
    Order {
        closed: bool,
    },
    /// No float lies strictly between them.
    Empty,
}

/// Where a draw takes its engine's outputs from, one at a time.
pub trait Source {
    /// The next output, once it is given.
    fn generate(&mut self) -> impl Future<Output = Result<Output, Failure>> + Send;
}

/// An engine of PHP's, as a source: each output given at once.
struct Given<'a>(&'a mut dyn Engine);

impl Source for Given<'_> {
    fn generate(&mut self) -> impl Future<Output = Result<Output, Failure>> + Send {
        std::future::ready(self.0.generate())
    }
}

/// A page's engine, as a source: the string its `generate()` returned, given to the draw waiting
/// on it.
#[derive(Clone, Default)]
struct Feed(Arc<Mutex<Option<Result<Output, Failure>>>>);

impl Feed {
    fn slot(&self) -> std::sync::MutexGuard<'_, Option<Result<Output, Failure>>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Source for Feed {
    fn generate(&mut self) -> impl Future<Output = Result<Output, Failure>> + Send {
        let feed = self.clone();
        std::future::poll_fn(move |_| match feed.slot().take() {
            Some(out) => Poll::Ready(out),
            None => Poll::Pending,
        })
    }
}

/// What `f` gives, `f` being a draw over a source that never makes it wait.
fn now<T>(f: impl Future<Output = T>) -> T {
    let mut f = std::pin::pin!(f);
    match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(t) => t,
        Poll::Pending => unreachable!("an engine of PHP's gives its output at once"),
    }
}

/// One of `Random\Randomizer`'s draws, as a call asks it.
#[derive(Clone, Debug)]
pub enum Ask {
    NextInt,
    NextFloat,
    GetFloat(f64, f64, Boundary),
    GetInt(i64, i64),
    GetBytes(usize),
    GetBytesFromString(Vec<u8>, usize),
    /// The order a shuffle puts this many items in, as their places before it.
    Shuffle(usize),
    /// `pick_keys` over an array's places, each holding an element (`true`) or empty.
    PickKeys(Vec<bool>, usize),
}

/// What a draw gives.
#[derive(Clone, Debug)]
pub enum Drawn {
    Int(i64),
    Float(f64),
    Interval(Result<f64, FloatRefusal>),
    Bytes(Vec<u8>),
    Places(Vec<usize>),
}

impl Drawn {
    /// The whole number drawn.
    pub fn int(self) -> i64 {
        match self {
            Drawn::Int(n) => n,
            _ => unreachable!("a draw of a whole number"),
        }
    }

    /// The float drawn.
    pub fn float(self) -> f64 {
        match self {
            Drawn::Float(x) => x,
            _ => unreachable!("a draw of a float"),
        }
    }

    /// The float drawn from an interval, or why PHP refuses the interval.
    pub fn interval(self) -> Result<f64, FloatRefusal> {
        match self {
            Drawn::Interval(x) => x,
            _ => unreachable!("a draw from an interval"),
        }
    }

    /// The bytes drawn.
    pub fn bytes(self) -> Vec<u8> {
        match self {
            Drawn::Bytes(b) => b,
            _ => unreachable!("a draw of bytes"),
        }
    }

    /// The places drawn.
    pub fn places(self) -> Vec<usize> {
        match self {
            Drawn::Places(p) => p,
            _ => unreachable!("a draw of places"),
        }
    }
}

/// A draw from a page's engine under way: it stands where it waits on the engine's next
/// `generate()`, and goes on from there with the string that call returns.
pub struct Pending {
    feed: Feed,
    draw: Pin<Box<dyn Future<Output = Result<Drawn, Failure>> + Send>>,
}

impl Pending {
    /// The draw `ask` begun, not yet run.
    pub fn new(ask: Ask) -> Self {
        let feed = Feed::default();
        let mut draws = Draws {
            source: feed.clone(),
        };
        Pending {
            feed,
            draw: Box::pin(async move { draws.ask(ask).await }),
        }
    }

    /// Runs the draw on as far as it goes: what it gives, or none where it waits on the
    /// engine's next `generate()`.
    pub fn step(&mut self) -> Option<Result<Drawn, Failure>> {
        match self
            .draw
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(d) => Some(d),
            Poll::Pending => None,
        }
    }

    /// The string the engine's `generate()` returned, given to the draw waiting on it.
    pub fn give(&mut self, bytes: &[u8]) {
        *self.feed.slot() = Some(user_output(bytes));
    }
}

/// A randomizer's draws, over the source it holds.
struct Draws<S> {
    source: S,
}

impl<S: Source> Draws<S> {
    /// At least `size` bytes of output, low first: one output, or as many as it takes.
    async fn bits(&mut self, size: u8) -> Result<u64, Failure> {
        let mut value = 0u64;
        let mut have = 0u8;
        while have < size {
            let out = self.source.generate().await?;
            if have == 0 {
                value = out.value;
            } else {
                value |= out.value << (8 * u32::from(have));
            }
            have += out.size;
        }
        Ok(value)
    }

    /// A number from 0 to `umax`, both included, drawn from 32-bit outputs.
    async fn range32(&mut self, umax: u32) -> Result<u32, Failure> {
        let mut result = self.bits(4).await? as u32;
        if umax == u32::MAX {
            return Ok(result);
        }
        let n = umax + 1;
        if n & umax == 0 {
            return Ok(result & umax);
        }
        let limit = u32::MAX - (u32::MAX % n) - 1;
        let mut tries = 0;
        while result > limit {
            tries += 1;
            if tries > RETRIES {
                return Err(Failure::Rejected);
            }
            result = self.bits(4).await? as u32;
        }
        Ok(result % n)
    }

    /// A number from 0 to `umax`, both included, drawn from 64-bit outputs.
    async fn range64(&mut self, umax: u64) -> Result<u64, Failure> {
        let mut result = self.bits(8).await?;
        if umax == u64::MAX {
            return Ok(result);
        }
        let n = umax + 1;
        if n & umax == 0 {
            return Ok(result & umax);
        }
        let limit = u64::MAX - (u64::MAX % n) - 1;
        let mut tries = 0;
        while result > limit {
            tries += 1;
            if tries > RETRIES {
                return Err(Failure::Rejected);
            }
            result = self.bits(8).await?;
        }
        Ok(result % n)
    }

    /// A number from 0 to `umax`, both included.
    async fn range(&mut self, umax: u64) -> Result<u64, Failure> {
        if umax > u64::from(u32::MAX) {
            self.range64(umax).await
        } else {
            self.range32(umax as u32).await.map(u64::from)
        }
    }

    /// `getInt($min, $max)`, once `$min <= $max`.
    async fn get_int(&mut self, min: i64, max: i64) -> Result<i64, Failure> {
        let umax = max.wrapping_sub(min) as u64;
        Ok(min.wrapping_add(self.range(umax).await? as i64))
    }

    /// `nextInt()`.
    async fn next_int(&mut self) -> Result<i64, Failure> {
        let out = self.source.generate().await?;
        Ok((out.value >> 1) as i64)
    }

    /// `getBytes($length)`, once `$length >= 1`.
    async fn get_bytes(&mut self, length: usize) -> Result<Vec<u8>, Failure> {
        let mut bytes = Vec::with_capacity(length + 8);
        while bytes.len() < length {
            bytes.extend(self.source.generate().await?.bytes());
        }
        bytes.truncate(length);
        Ok(bytes)
    }

    /// `getBytesFromString($string, $length)`, once both are at least 1.
    async fn get_bytes_from_string(
        &mut self,
        string: &[u8],
        length: usize,
    ) -> Result<Vec<u8>, Failure> {
        let mut bytes = Vec::with_capacity(length);
        let max_offset = string.len() - 1;
        if max_offset > 0xff {
            for _ in 0..length {
                bytes.push(string[self.range(max_offset as u64).await? as usize]);
            }
            return Ok(bytes);
        }
        let mask = if max_offset == 0 {
            0
        } else {
            usize::MAX >> max_offset.leading_zeros()
        };
        let mut rejected = 0;
        while bytes.len() < length {
            let out = self.source.generate().await?;
            for b in out.bytes() {
                let offset = usize::from(b) & mask;
                if offset > max_offset {
                    rejected += 1;
                    if rejected > RETRIES {
                        return Err(Failure::Rejected);
                    }
                    continue;
                }
                rejected = 0;
                bytes.push(string[offset]);
                if bytes.len() == length {
                    break;
                }
            }
        }
        Ok(bytes)
    }

    /// The order `shuffleArray`, `shuffleBytes`, `shuffle` and `str_shuffle` put `items` in.
    async fn shuffle<T>(&mut self, items: &mut [T]) -> Result<(), Failure> {
        for i in (1..items.len()).rev() {
            let j = self.range(i as u64).await? as usize;
            items.swap(i, j);
        }
        Ok(())
    }

    /// The elements `pickArrayKeys($array, $num)` and `array_rand` take, by their place in the
    /// array's order, ascending, once `1 <= $num <= count`. `slots` is the array's storage: an
    /// element (`true`) or a hole left by a removal (`false`).
    async fn pick_keys(&mut self, slots: &[bool], num: usize) -> Result<Vec<usize>, Failure> {
        let n = slots.iter().filter(|s| **s).count();
        if num == 1 {
            // Where fewer than half the places hold an element, the draw counts the elements;
            // otherwise it draws a place until one holds one.
            let used = slots.len();
            if used == n || n < used - used / 2 {
                return Ok(vec![self.range((n - 1) as u64).await? as usize]);
            }
            loop {
                let i = self.range((slots.len() - 1) as u64).await? as usize;
                if slots[i] {
                    return Ok(vec![slots[..i].iter().filter(|s| **s).count()]);
                }
            }
        }
        let negative = num > n / 2;
        let wanted = if negative { n - num } else { num };
        let mut chosen = vec![false; n];
        let mut picked = 0;
        let mut again = 0;
        while picked < wanted {
            let i = self.range((n - 1) as u64).await? as usize;
            if chosen[i] {
                again += 1;
                if again > RETRIES {
                    return Err(Failure::Rejected);
                }
            } else {
                chosen[i] = true;
                picked += 1;
                again = 0;
            }
        }
        Ok((0..n).filter(|i| chosen[*i] != negative).collect())
    }

    /// `nextFloat()`.
    async fn next_float(&mut self) -> Result<f64, Failure> {
        let r = self.bits(8).await?;
        Ok((r >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0))
    }

    /// `getFloat($min, $max, $boundary)`: the float, or why PHP refuses the interval. The draw is
    /// Goualard's γ-section ("Drawing Random Floating-point Numbers from an Interval", ACM TOMACS
    /// 32:3, 2022, Section 5, Tables 3 and 4), one form for each boundary.
    async fn get_float(
        &mut self,
        a: f64,
        b: f64,
        boundary: Boundary,
    ) -> Result<Result<f64, FloatRefusal>, Failure> {
        if !a.is_finite() {
            return Ok(Err(FloatRefusal::MinNotFinite));
        }
        if !b.is_finite() {
            return Ok(Err(FloatRefusal::MaxNotFinite));
        }
        let closed = boundary == Boundary::ClosedClosed;
        if if closed { b < a } else { b <= a } {
            return Ok(Err(FloatRefusal::Order { closed }));
        }
        let g = gamma(a, b);
        let hi = ceilint(a, b, g);
        let (lo, top) = match boundary {
            Boundary::ClosedClosed => (0, hi),
            Boundary::ClosedOpen => (1, hi),
            Boundary::OpenClosed => (0, hi - 1),
            Boundary::OpenOpen if hi < 2 => return Ok(Err(FloatRefusal::Empty)),
            Boundary::OpenOpen => (1, hi - 1),
        };
        let k = lo + self.range64(top - lo).await?;
        let (k1, k2) = splitint64(k);
        let down = || 4.0 * (b / 4.0 - k1 * g) - k2 * g;
        let up = |k2: f64| 4.0 * (a / 4.0 + k1 * g) + k2 * g;
        Ok(Ok(if a.abs() <= b.abs() {
            match boundary {
                Boundary::ClosedClosed | Boundary::ClosedOpen if k == hi => a,
                _ => down(),
            }
        } else {
            match boundary {
                Boundary::ClosedClosed if k == hi => b,
                Boundary::ClosedClosed | Boundary::OpenOpen => up(k2),
                Boundary::ClosedOpen => up(k2 - 1.0),
                Boundary::OpenClosed if k == hi - 1 => b,
                Boundary::OpenClosed => up(k2 + 1.0),
            }
        }))
    }

    /// The draw `ask`.
    async fn ask(&mut self, ask: Ask) -> Result<Drawn, Failure> {
        Ok(match ask {
            Ask::NextInt => Drawn::Int(self.next_int().await?),
            Ask::NextFloat => Drawn::Float(self.next_float().await?),
            Ask::GetFloat(a, b, boundary) => Drawn::Interval(self.get_float(a, b, boundary).await?),
            Ask::GetInt(min, max) => Drawn::Int(self.get_int(min, max).await?),
            Ask::GetBytes(length) => Drawn::Bytes(self.get_bytes(length).await?),
            Ask::GetBytesFromString(string, length) => {
                Drawn::Bytes(self.get_bytes_from_string(&string, length).await?)
            }
            Ask::Shuffle(n) => {
                let mut places: Vec<usize> = (0..n).collect();
                self.shuffle(&mut places).await?;
                Drawn::Places(places)
            }
            Ask::PickKeys(places, num) => Drawn::Places(self.pick_keys(&places, num).await?),
        })
    }
}

/// A randomizer's draws, over an engine of PHP's it holds.
pub struct Randomizer<'a> {
    pub engine: &'a mut dyn Engine,
}

impl Randomizer<'_> {
    fn draws(&mut self) -> Draws<Given<'_>> {
        Draws {
            source: Given(&mut *self.engine),
        }
    }

    /// `getInt($min, $max)`, once `$min <= $max`.
    pub fn get_int(&mut self, min: i64, max: i64) -> Result<i64, Failure> {
        now(self.draws().get_int(min, max))
    }

    /// `nextInt()`.
    #[cfg(test)]
    pub fn next_int(&mut self) -> Result<i64, Failure> {
        now(self.draws().next_int())
    }

    /// `getBytes($length)`, once `$length >= 1`.
    pub fn get_bytes(&mut self, length: usize) -> Result<Vec<u8>, Failure> {
        now(self.draws().get_bytes(length))
    }

    /// `getBytesFromString($string, $length)`, once both are at least 1.
    #[cfg(test)]
    pub fn get_bytes_from_string(
        &mut self,
        string: &[u8],
        length: usize,
    ) -> Result<Vec<u8>, Failure> {
        now(self.draws().get_bytes_from_string(string, length))
    }

    /// The order `shuffleArray`, `shuffleBytes`, `shuffle` and `str_shuffle` put `items` in.
    pub fn shuffle<T>(&mut self, items: &mut [T]) -> Result<(), Failure> {
        now(self.draws().shuffle(items))
    }

    /// The elements `pickArrayKeys($array, $num)` and `array_rand` take, as
    /// [`Draws::pick_keys`] gives them.
    pub fn pick_keys(&mut self, slots: &[bool], num: usize) -> Result<Vec<usize>, Failure> {
        now(self.draws().pick_keys(slots, num))
    }

    /// `nextFloat()`.
    #[cfg(test)]
    pub fn next_float(&mut self) -> Result<f64, Failure> {
        now(self.draws().next_float())
    }

    /// `getFloat($min, $max, $boundary)`, as [`Draws::get_float`] gives it.
    #[cfg(test)]
    pub fn get_float(
        &mut self,
        a: f64,
        b: f64,
        boundary: Boundary,
    ) -> Result<Result<f64, FloatRefusal>, Failure> {
        now(self.draws().get_float(a, b, boundary))
    }

    /// The draw `ask`.
    pub fn ask(&mut self, ask: Ask) -> Result<Drawn, Failure> {
        now(self.draws().ask(ask))
    }
}

/// γ(a, b): the larger of the distance from `a` to the float after it and from `b` to the float
/// before it.
fn gamma(a: f64, b: f64) -> f64 {
    (a.next_up() - a).max(b - b.next_down())
}

/// ⌈b/g − a/g⌉, counted exactly (the paper's Table 3).
fn ceilint(a: f64, b: f64, g: f64) -> u64 {
    let s = b / g - a / g;
    let e = if a.abs() <= b.abs() {
        -a / g - (s - b / g)
    } else {
        b / g - (s + a / g)
    };
    let si = s.ceil();
    if s != si {
        si as u64
    } else {
        si as u64 + u64::from(e > 0.0)
    }
}

/// `k` as the two floats `k >> 2` and `k & 3` (the paper's `splitint64`).
fn splitint64(k: u64) -> (f64, f64) {
    ((k >> 2) as f64, (k & 3) as f64)
}
