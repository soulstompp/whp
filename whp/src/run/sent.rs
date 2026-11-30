// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What PHP does with a call's spreads and named arguments: each argument goes to a parameter by
//! its position or by its name, one no parameter takes collected by name where a variadic or
//! `__call` collects it, and what PHP throws where none does; then, before the call is made, its
//! arguments are laid out by position, a built-in's parameter passed nothing taking its default.

use super::*;
use crate::builtins::Left;
use crate::compile::NAMED;
use crate::plugin::Target;
use crate::types;

/// What a spread meets that would pass an argument to a parameter taken by reference: PHP passes
/// it the element itself.
const SPREAD_BY_REF: &str = "a spread passing an argument to a parameter taken by reference";

/// What a variadic taken by reference meets, given an argument by a name no parameter has.
const EXTRA_BY_REF: &str = "a named argument a variadic parameter taken by reference collects";

/// What a named argument to one of an enum's own methods meets.
const ENUM_NAMED: &str = "a named argument to one of an enum's own methods";

/// What a named argument to a plugin's function or method meets.
const PLUGIN_NAMED: &str = "a named argument to a plugin's function or method";

/// What a named argument to a built-in whose signature whp does not hold meets.
const UNHELD_NAMED: &str = "a named argument to a built-in whose parameters whp does not name";

/// What a built-in's parameter passed nothing meets where its default is one whp does not hold.
const UNHELD_DEFAULT: &str =
    "a built-in's parameter passed nothing whose default whp does not hold";

/// What a built-in taking any number of arguments meets, given one by a name it does not have,
/// which PHP throws for inside the call once its other arguments are checked.
const UNKNOWN_TO_BUILTIN: &str =
    "a named argument a built-in taking any number of arguments does not have (PHP throws)";

/// Where an argument a call was sent goes: to the parameter at a position, or, by its name, to a
/// variadic or `__call`.
#[derive(Clone, Copy)]
pub(super) enum Dest {
    At(u32),
    Extra(Str),
}

/// Where a parameter's name sends an argument, in a call of what was found.
enum Goes {
    At(u32),
    Extra,
    /// No parameter has the name, and nothing collects it.
    Unknown,
    /// A built-in that takes any number of arguments, which collects a name it does not have
    /// to throw for it once its other arguments are checked.
    NoUnknown,
    Unheld(&'static str),
}

/// What a call given spreads or named arguments has been sent so far: where its arguments begin
/// on the stack and where each goes, how many it has by position (one past the last position
/// given), where the named argument being sent goes or what PHP throws for it, and, once laid
/// out, what the call is given.
pub(super) struct Sent {
    base: usize,
    dest: Vec<Dest>,
    count: u32,
    now: Option<Result<Dest, Refusal>>,
    /// Whether the walk of a Traversable object spread has passed one by name.
    walk_named: bool,
    pub(super) settled: Option<Settled>,
}

/// A call's arguments laid out: how many by position, those positions none was given for, and
/// the names of those collected by name, which lie on the stack after the others.
pub(super) struct Settled {
    pub(super) argc: u32,
    pub(super) gaps: Vec<u32>,
    pub(super) extras: Vec<Str>,
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// What the innermost call found has been sent, begun where it is not yet, after its `plain`
    /// arguments by position, which are on top of the stack.
    fn sent(&mut self, plain: u32) -> &mut Sent {
        let base = self.stack.len() - plain as usize;
        let p = self.pending.last_mut().expect("a found call");
        p.sent.get_or_insert_with(|| {
            Box::new(Sent {
                base,
                dest: (0..plain).map(Dest::At).collect(),
                count: plain,
                now: None,
                walk_named: false,
                settled: None,
            })
        })
    }

    /// The position an argument instruction names: the parameter's the named argument being
    /// sent goes to, for [`NAMED`].
    pub(super) fn at_of(&self, n: u32) -> Option<u32> {
        if n != NAMED {
            return Some(n);
        }
        let s = self.pending.last()?.sent.as_ref()?;
        match s.now {
            Some(Ok(Dest::At(p))) => Some(p),
            _ => None,
        }
    }

    /// How many arguments the call found last is given: as written, or as laid out.
    pub(super) fn argc_now(&self, written: u32) -> usize {
        match self
            .pending
            .last()
            .and_then(|p| p.sent.as_ref())
            .and_then(|s| s.settled.as_ref())
        {
            Some(s) => s.argc as usize + s.extras.len(),
            None => written as usize,
        }
    }

    /// The positions the call found last was laid out with none given, and whether it collects
    /// any argument by name.
    pub(super) fn laid_out(&self) -> (&[u32], bool) {
        match self
            .pending
            .last()
            .and_then(|p| p.sent.as_ref())
            .and_then(|s| s.settled.as_ref())
        {
            Some(s) => (&s.gaps, !s.extras.is_empty()),
            None => (&[], false),
        }
    }

    /// Where the name `name` sends an argument in a call of what the innermost call found.
    fn goes(&self, name: &[u8]) -> Goes {
        let p = self.pending.last().expect("a found call");
        match p.callee {
            Callee::Own(page, func)
            | Callee::Method(page, func)
            | Callee::Static { page, func, .. }
            | Callee::Closure(page, func, _) => {
                let last = func.params.len().wrapping_sub(1);
                match func
                    .params
                    .iter()
                    .position(|&i| &*page.names[i as usize] == name)
                {
                    Some(k) if !(func.variadic && k == last) => Goes::At(k as u32),
                    _ if func.variadic && func.by_ref.last() == Some(&true) => {
                        Goes::Unheld(EXTRA_BY_REF)
                    }
                    _ if func.variadic => Goes::Extra,
                    _ => Goes::Unknown,
                }
            }
            Callee::Hooked { .. } => Goes::Extra,
            Callee::NoCtor => Goes::Unknown,
            Callee::Enum(..) => Goes::Unheld(ENUM_NAMED),
            Callee::Plugin(n) => self.plugin_goes(Target::Function(n), name),
            Callee::Added(addition, method) => {
                self.plugin_goes(Target::Added { addition, method }, name)
            }
            Callee::PluginMethod => match self.plugin_method_target() {
                Some(t) => self.plugin_goes(t, name),
                None => Goes::Unheld(PLUGIN_NAMED),
            },
            // An old name takes its arguments as the built-in it gives way to does.
            Callee::Whp(w) => match w.builtin().map(|b| builtins::named(b, name)) {
                Some(Some(Ok(n))) => Goes::At(n as u32),
                Some(Some(Err(true))) => Goes::NoUnknown,
                Some(Some(Err(false))) => Goes::Unknown,
                Some(None) => Goes::Unheld(UNHELD_NAMED),
                None => Goes::Unheld(super::lazy::NAMED),
            },
            Callee::WhpApply(_) => Goes::Unheld(super::lazy::NAMED),
            _ => match builtins::named(p.name, name) {
                Some(Ok(n)) => Goes::At(n as u32),
                Some(Err(true)) => Goes::NoUnknown,
                Some(Err(false)) => Goes::Unknown,
                None => Goes::Unheld(UNHELD_NAMED),
            },
        }
    }

    /// Where an argument passed by the name `name` goes, or what PHP throws for it: a name no
    /// parameter has, or one given an argument already.
    fn send_named(&self, name: Str, line: u32) -> Result<Dest, Refusal> {
        let bytes = self.blocks.bytes(name);
        let s = self
            .pending
            .last()
            .and_then(|p| p.sent.as_ref())
            .expect("a call sent by name");
        let overwrites = || {
            let m = format!(
                "Named parameter ${} overwrites previous argument",
                String::from_utf8_lossy(bytes)
            );
            Err(Refusal::throws(ERROR, m, line))
        };
        match self.goes(bytes) {
            Goes::At(p) if s.dest.iter().any(|d| matches!(d, Dest::At(q) if *q == p)) => {
                overwrites()
            }
            Goes::At(p) => Ok(Dest::At(p)),
            Goes::Extra | Goes::NoUnknown
                if s.dest
                    .iter()
                    .any(|d| matches!(d, Dest::Extra(k) if self.blocks.bytes(*k) == bytes)) =>
            {
                overwrites()
            }
            Goes::Extra | Goes::NoUnknown => Ok(Dest::Extra(name)),
            Goes::Unknown => {
                let m = format!(
                    "Unknown named parameter ${}",
                    String::from_utf8_lossy(bytes)
                );
                Err(Refusal::throws(ERROR, m, line))
            }
            Goes::Unheld(what) => Err(Refusal::at(what, line)),
        }
    }

    /// `NameArg`: where the argument about to be passed by the name `name` goes.
    pub(super) fn name_arg(&mut self, name: &'static [u8], plain: u32, line: u32) {
        self.sent(plain);
        let r = self.send_named(Str::Page(name), line);
        let s = self.pending.last_mut().and_then(|p| p.sent.as_mut());
        s.expect("a call sent by name").now = Some(r);
    }

    /// `PassNamed`: the argument passed by name, on top of the stack, goes where its name sends
    /// it, or PHP throws for it.
    pub(super) fn pass_named(&mut self) -> Result<(), Refusal> {
        let s = self.pending.last_mut().and_then(|p| p.sent.as_mut());
        let s = s.expect("a call sent by name");
        let d = s.now.take().expect("a name found")?;
        s.dest.push(d);
        if let Dest::At(p) = d {
            s.count = s.count.max(p + 1);
        }
        Ok(())
    }

    /// `Spread`: the value on top of the stack, spread over the call's parameters after its
    /// `plain` arguments: an array's elements under whole numbers by position, those under
    /// strings by name.
    pub(super) fn spread(&mut self, plain: u32, line: u32) -> Result<(), Refusal> {
        let v = self.pop();
        // A Traversable object is walked first, its holder going with the walk.
        if self.own_object(v, b"traversable").is_some() {
            return self.spread_walk(v, plain, line);
        }
        let r = match v {
            Value::Array(a) => {
                let entries = self.blocks.entries(a);
                self.spread_entries(entries.into_iter().map(|(k, x)| (Some(k), x)), plain, line)
            }
            _ => {
                let m = format!(
                    "Only arrays and Traversables can be unpacked, {} given",
                    String::from_utf8_lossy(&types::given(&self.blocks, v))
                );
                Err(Refusal::throws(TYPE_ERROR, m, line))
            }
        };
        self.blocks.release_temp(v);
        r
    }

    /// One key and value a walk of a Traversable object spread gave: where it goes found, or
    /// what PHP throws for it, at once, and the value kept in `values`, the list the walk makes,
    /// to be passed once the walk ends.
    pub(super) fn spread_one(
        &mut self,
        k: Value,
        x: Value,
        values: ArrayRef,
        line: u32,
    ) -> Result<(), Refusal> {
        // A string written as a whole decimal int goes by position, as an array's key would.
        let key = match k {
            Value::Int(i) => Some(Key::Int(i)),
            Value::Str(s) => Some(match crate::value::int_key(self.blocks.bytes(s)) {
                Some(i) => Key::Int(i),
                None => Key::Str(s),
            }),
            _ => None,
        };
        let s = self.pending.last().and_then(|p| p.sent.as_ref());
        let mut named = s.expect("a call spread over").walk_named;
        let d = self.dest_of(key, &mut named, line);
        let s = self.pending.last_mut().and_then(|p| p.sent.as_mut());
        s.expect("a call spread over").walk_named = named;
        match d {
            Ok(d) => {
                self.blocks.push(values, x, line)?;
                self.record(d);
                Ok(())
            }
            Err(r) => {
                self.blocks.release_temp(x);
                Err(r)
            }
        }
    }

    /// The values a walk of a Traversable object spread gave, in `values`, passed where
    /// [`Machine::spread_one`] found each goes.
    pub(super) fn spread_walked(&mut self, values: ArrayRef) {
        for (_, x) in self.blocks.entries(values) {
            self.blocks.share(x);
            self.stack.push(x);
        }
    }

    /// The walk of a Traversable object spread begins after the call's `plain` arguments.
    pub(super) fn spread_begins(&mut self, plain: u32) {
        self.sent(plain).walk_named = false;
    }

    /// What a spread holds passed after the call's `plain` arguments, in order.
    fn spread_entries(
        &mut self,
        entries: impl Iterator<Item = (Option<Key>, Value)>,
        plain: u32,
        line: u32,
    ) -> Result<(), Refusal> {
        self.sent(plain);
        let mut named = false;
        for (k, x) in entries {
            let d = self.dest_of(k, &mut named, line)?;
            self.blocks.share(x);
            self.stack.push(x);
            self.record(d);
        }
        Ok(())
    }

    /// Where an element of a spread under key `k` goes: under a whole number by position, under
    /// a string by its name, `named` set once one has gone by name; one under a key of another
    /// kind (none) PHP throws for, as for one by position after one by name.
    fn dest_of(&self, k: Option<Key>, named: &mut bool, line: u32) -> Result<Dest, Refusal> {
        let d = match k {
            None => {
                return Err(Refusal::throws(
                    ERROR,
                    "Keys must be of type int|string during argument unpacking",
                    line,
                ));
            }
            Some(Key::Int(_)) if *named => {
                return Err(Refusal::throws(
                    ERROR,
                    "Cannot use positional argument after named argument during unpacking",
                    line,
                ));
            }
            Some(Key::Int(_)) => {
                let s = self.pending.last().and_then(|p| p.sent.as_ref());
                Dest::At(s.expect("a call spread over").count)
            }
            Some(Key::Str(name)) => {
                *named = true;
                self.send_named(name, line)?
            }
        };
        if let Dest::At(p) = d
            && self.takes_ref(p)
        {
            return Err(Refusal::at(SPREAD_BY_REF, line));
        }
        Ok(d)
    }

    /// An argument sent where `d` says it goes, its value on the stack.
    fn record(&mut self, d: Dest) {
        let s = self.pending.last_mut().and_then(|p| p.sent.as_mut());
        let s = s.expect("a call spread over");
        s.dest.push(d);
        if let Dest::At(p) = d {
            s.count = s.count.max(p + 1);
        }
    }

    /// `Settle`: the arguments of the call found last laid out by position, then those collected
    /// by name. A built-in's parameter passed nothing takes its default, or PHP throws inside the
    /// call; any other's stands empty, for the callee's default.
    pub(super) fn settle(&mut self, line: u32) -> Result<(), Refusal> {
        let p = self.pending.last_mut().expect("a found call");
        let mut s = p.sent.take().expect("a call sent by position or by name");
        p.cells.sort_by_key(|&(n, _)| n);
        let (callee, key) = (p.callee, p.name);
        // An old name's arguments take the defaults of the built-in it gives way to.
        let key = match callee {
            Callee::Whp(w) => w.builtin().unwrap_or(key),
            _ => key,
        };
        let region = self.stack.split_off(s.base);
        let mut slots: Vec<Option<Value>> = vec![None; s.count as usize];
        let (mut extras, mut extra_values) = (Vec::new(), Vec::new());
        for (v, d) in region.into_iter().zip(&s.dest) {
            match *d {
                Dest::At(at) => slots[at as usize] = Some(v),
                Dest::Extra(k) => {
                    extras.push(k);
                    extra_values.push(v);
                }
            }
        }
        let gaps: Vec<u32> = (0..s.count)
            .filter(|&n| slots[n as usize].is_none())
            .collect();
        let shown: Vec<Value> = slots.iter().map(|v| v.unwrap_or(Value::Null)).collect();
        let own = matches!(
            callee,
            Callee::Own(..)
                | Callee::Method(..)
                | Callee::Static { .. }
                | Callee::Closure(..)
                | Callee::Hooked { .. }
                | Callee::NoCtor
                | Callee::Enum(..)
        );
        let mut laid = shown.clone();
        // A plugin's parameter passed nothing takes its default, or PHP throws inside the call.
        let plugin = match callee {
            Callee::Plugin(n) => Some(Target::Function(n)),
            Callee::PluginMethod => self.plugin_method_target(),
            Callee::Added(addition, method) => Some(Target::Added { addition, method }),
            _ => None,
        };
        if let Some(target) = plugin {
            let host = self.plugins.expect("a host with plugins");
            let (_, shown_name, params) = host.about(target);
            let mut missing = None;
            for &g in &gaps {
                match params.get(g as usize).and_then(|p| p.default) {
                    Some(d) => laid[g as usize] = super::plugins::scalar_value(d),
                    None => {
                        missing = Some(g);
                        break;
                    }
                }
            }
            if let Some(g) = missing {
                let param = params.get(g as usize).map_or("", |p| p.name);
                let m = format!("{shown_name}(): Argument #{} (${param}) not passed", g + 1);
                let r = Refusal::throws(b"ArgumentCountError", m, line);
                let name = match target {
                    Target::Function(n) => host.function_name(n),
                    _ => b"",
                };
                let inside = self.plugin_inside(target, name, &shown[..]);
                self.throw_named(r, inside, line)?;
                let p = self.pending.pop().expect("a found call");
                for (_, c) in p.cells {
                    self.blocks.release_cell_temp(c);
                }
                for v in shown.into_iter().chain(extra_values) {
                    self.blocks.release_temp(v);
                }
                return Ok(());
            }
            self.stack.extend(laid);
            self.stack.extend(extra_values);
            s.settled = Some(Settled {
                argc: s.count,
                gaps: Vec::new(),
                extras,
            });
            let p = self.pending.last_mut().expect("a found call");
            p.sent = Some(s);
            return Ok(());
        }
        if !own {
            for &g in &gaps {
                let n = g as usize;
                let param = builtins::param_name(key, n).unwrap_or("");
                let why = match builtins::left(key, n) {
                    _ if builtins::required(key, n) => "not passed",
                    Left::Unknown => {
                        "must be passed explicitly, because the default value is not known"
                    }
                    Left::Unheld => {
                        self.stack.extend(shown.iter().copied().chain(extra_values));
                        return Err(Refusal::at(UNHELD_DEFAULT, line));
                    }
                    Left::Null => {
                        laid[n] = Value::Null;
                        continue;
                    }
                    Left::Bool(b) => {
                        laid[n] = Value::Bool(b);
                        continue;
                    }
                    Left::Int(i) => {
                        laid[n] = Value::Int(i);
                        continue;
                    }
                    Left::Str(b) => {
                        laid[n] = Value::Str(Str::Page(b));
                        continue;
                    }
                };
                let m = format!(
                    "{}(): Argument #{} (${param}) {why}",
                    String::from_utf8_lossy(key),
                    n + 1
                );
                // The twin passes the call on to the built-in, which throws inside the twin.
                if matches!(callee, Callee::Whp(_)) {
                    self.stack.extend(shown.iter().copied().chain(extra_values));
                    return Err(Refusal::at(super::lazy::MADE_INSIDE, line));
                }
                let r = Refusal::throws(b"ArgumentCountError", m, line);
                self.throw_named(r, Some((None, key, &shown)), line)?;
                let p = self.pending.pop().expect("a found call");
                for (_, c) in p.cells {
                    self.blocks.release_cell_temp(c);
                }
                for v in shown.into_iter().chain(extra_values) {
                    self.blocks.release_temp(v);
                }
                return Ok(());
            }
        }
        if !own && !extras.is_empty() {
            self.stack.extend(laid.into_iter().chain(extra_values));
            return Err(Refusal::at(UNKNOWN_TO_BUILTIN, line));
        }
        self.stack.extend(laid);
        self.stack.extend(extra_values);
        s.settled = Some(Settled {
            argc: s.count,
            gaps: if own { gaps } else { Vec::new() },
            extras,
        });
        let p = self.pending.last_mut().expect("a found call");
        p.sent = Some(s);
        Ok(())
    }
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Where the name `name` sends an argument in a call of a plugin's function or method: to
    /// the parameter of that name, which the plugin declares, or nowhere.
    fn plugin_goes(&self, target: Target, name: &[u8]) -> Goes {
        let host = self.plugins.expect("a host with plugins");
        let (_, _, params) = host.about(target);
        match params.iter().position(|p| p.name.as_bytes() == name) {
            Some(k) => Goes::At(k as u32),
            None => Goes::Unknown,
        }
    }
}
