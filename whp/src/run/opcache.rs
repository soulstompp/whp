// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A request `whp serve` serves refuses what PHP's server answers otherwise than its command
//! line. PHP's server runs a file through OPcache (`opcache.enable` on) once the file is two
//! seconds old (`opcache.file_update_protection`), each page and each page it includes by its
//! own file; its command line never does (`opcache.enable_cli` off), and neither does `whp run`.

use std::time::{Duration, SystemTime};

use hashbrown::{HashMap, HashSet};

use super::{Frame, Machine};
use crate::Refusal;
use crate::block::Home;
use crate::compile::{Class, ClassSpec, Page};
use crate::opcache::{EARLY_CLASS, RELEASE_ORDER, SHARED_CONST_LOOKUP, SHARED_LOOKUP, TRAIT_CALL};
use crate::store::Store;
use crate::value::Value;

/// `opcache.enable`, as PHP has it: whether its server runs pages through OPcache.
pub(super) const ENABLE: bool = true;

/// `opcache.enable_cli`, as PHP has it: whether its command line runs pages through OPcache.
pub(super) const ENABLE_CLI: bool = false;

/// `opcache.file_update_protection`, as PHP has it: how long after its file was last modified
/// a page is first run through OPcache.
const PROTECTED: Duration = Duration::from_secs(2);

/// What OPcache does to a request in PHP's server, as far as the request has run.
#[derive(Default)]
pub(super) struct Opcache {
    /// Whether the request is served, where PHP's server runs pages through OPcache.
    pub on: bool,
    /// Each page the request has run, by its place, and whether OPcache runs it.
    pages: HashMap<usize, bool>,
    /// The classes OPcache declared with their pages that the request has not declared yet, by
    /// lowercased name.
    pending: HashSet<Box<[u8]>>,
    /// Whether OPcache declared a class with its page that PHP's command line declares at its
    /// statement: the order of the classes declared differs from then on.
    early: bool,
    /// The request's variables only code OPcache removes names, in pages run in its own scope.
    unnamed: Vec<Box<[u8]>>,
}

impl Opcache {
    /// What OPcache does to a request, on where `on`.
    pub(super) fn new(on: bool) -> Self {
        Opcache {
            on,
            ..Default::default()
        }
    }
}

/// Whether OPcache runs `page`, whose file a request reads now: once the file is old enough.
/// A page whose host gave no time is taken as old.
fn old(page: &Page) -> bool {
    page.modified.is_none_or(|m| {
        SystemTime::now()
            .duration_since(m)
            .is_ok_and(|age| age >= PROTECTED)
    })
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Whether PHP's server runs `page` through OPcache in this request.
    pub(super) fn cached(&self, page: &Page) -> bool {
        self.opcache.on
            && self
                .opcache
                .pages
                .get(&(std::ptr::from_ref(page) as usize))
                .copied()
                .unwrap_or(false)
    }

    /// A call in `page` of an unqualified function name in a namespace, which found the
    /// namespace's function `key`: refused where PHP's server runs the page through OPcache and a
    /// call of that name fell back to the global function before, since PHP's server looks the
    /// name up once for every call of it in a body.
    pub(super) fn shared_lookup(&self, page: &Page, key: &[u8], line: u32) -> Result<(), Refusal> {
        if self.cached(page) && self.fell_back.contains(key) {
            return Err(Refusal::at(SHARED_LOOKUP, line));
        }
        Ok(())
    }

    /// A read in `page` of an unqualified constant name in a namespace, which found the
    /// namespace's constant `key`: refused as [`Machine::shared_lookup`] refuses a call.
    pub(super) fn shared_const_lookup(
        &self,
        page: &Page,
        key: &[u8],
        line: u32,
    ) -> Result<(), Refusal> {
        if self.cached(page) && self.const_fell_back.contains(key) {
            return Err(Refusal::at(SHARED_CONST_LOOKUP, line));
        }
        Ok(())
    }

    /// Whether PHP's server runs any page the request has run through OPcache.
    pub(super) fn any_cached(&self) -> bool {
        self.opcache.on && self.opcache.pages.values().any(|&c| c)
    }

    /// A run of `page` begins, the request's entry page where `entry`: whether OPcache runs it is
    /// settled the first time, and what OPcache meets in the whole page is refused.
    pub(super) fn opcache_begins(
        &mut self,
        page: &'static Page,
        entry: bool,
    ) -> Result<(), Refusal> {
        if !self.opcache.on {
            return Ok(());
        }
        let cached = *self
            .opcache
            .pages
            .entry(std::ptr::from_ref(page) as usize)
            .or_insert_with(|| old(page));
        if !cached {
            return Ok(());
        }
        if let Some((what, line)) = page.whole {
            return Err(Refusal::at(what, line).in_file(&page.path));
        }
        for c in page.classes.iter().filter(|c| c.early) {
            if !self.classes.contains_key(&*c.key) {
                self.opcache.pending.insert(c.key.clone());
            }
            self.opcache.early = true;
        }
        if entry {
            let names = page
                .main
                .unnamed
                .iter()
                .map(|&n| page.names[n as usize].clone());
            self.opcache.unnamed.extend(names);
        }
        Ok(())
    }

    /// A run of the included `page` in the request's own scope ends, `listed` the request's
    /// variables it listed first: one only code OPcache removes names that it left set keeps, in
    /// PHP's command line, the place the include listed it at.
    pub(super) fn opcache_include_ends(&mut self, page: &'static Page, listed: &[Box<[u8]>]) {
        if !self.cached(page) || page.main.unnamed.is_empty() {
            return;
        }
        for n in listed {
            let unnamed = page
                .main
                .unnamed
                .iter()
                .any(|&u| page.names[u as usize] == *n);
            if unnamed && self.blocks.var_set(Home::REQUEST, n) {
                self.opcache.unnamed.push(n.clone());
            }
        }
    }

    /// The variables of frame `f`'s scope are about to be let go: where one only code OPcache
    /// removes names holds a value, PHP's server lets them go in another order.
    pub(super) fn opcache_lets_go(&self, f: &Frame, line: u32) -> Result<(), Refusal> {
        if !self.cached(f.page) {
            return Ok(());
        }
        for &n in &f.code.unnamed {
            if self.blocks.var_set(f.scope, &f.page.names[n as usize]) {
                return Err(Refusal::at(RELEASE_ORDER, line));
            }
        }
        Ok(())
    }

    /// The request's variables are about to be let go at its end, as [`Self::opcache_lets_go`]
    /// lets a call's go.
    pub(super) fn opcache_request_ends(&self, line: u32) -> Result<(), Refusal> {
        match self
            .opcache
            .unnamed
            .iter()
            .any(|n| self.blocks.var_set(Home::REQUEST, n))
        {
            true => Err(Refusal::at(RELEASE_ORDER, line)),
            false => Ok(()),
        }
    }

    /// A lookup of the class lowercased `key` found none: PHP's server finds the one OPcache
    /// declared with its page.
    pub(super) fn opcache_missed(&self, key: &[u8], line: u32) -> Result<(), Refusal> {
        match self.opcache.pending.contains(key) {
            true => Err(Refusal::at(EARLY_CLASS, line)),
            false => Ok(()),
        }
    }

    /// The statement of class `c` runs: a parent, interface or trait not found is PHP's command
    /// line's alone where OPcache declared the class, or its parent, with its page. One that
    /// fails as it is linked here OPcache did not link as it compiled the page, and PHP's server
    /// links it at its statement too.
    pub(super) fn opcache_declaring(
        &self,
        c: &Class,
        missing: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let pending = |k: &[u8]| self.opcache.pending.contains(k);
        match missing && (pending(&c.key) || c.parent.as_ref().is_some_and(|p| pending(&p.key))) {
            true => Err(Refusal::at(EARLY_CLASS, line)),
            false => Ok(()),
        }
    }

    /// Class `c` is declared.
    pub(super) fn opcache_declared(&mut self, c: &Class) {
        if !self.opcache.pending.is_empty() {
            self.opcache.pending.remove(&*c.key);
        }
    }

    /// A built-in that asks about classes, `name`, runs with `args`: where it lists the classes
    /// declared after OPcache declared one with its page, or asks by name about one OPcache
    /// declared and the request has not, PHP's server answers otherwise.
    pub(super) fn opcache_asks(
        &self,
        name: &[u8],
        args: &[Value],
        line: u32,
    ) -> Result<(), Refusal> {
        if name == b"get_declared_classes" && self.opcache.early {
            return Err(Refusal::at(EARLY_CLASS, line));
        }
        if self.opcache.pending.is_empty() {
            return Ok(());
        }
        for a in args {
            if let Value::Str(s) = *a {
                let asked = self.blocks.bytes(s);
                let asked = asked
                    .strip_prefix(b"\\")
                    .unwrap_or(asked)
                    .to_ascii_lowercase();
                if self.opcache.pending.contains(&*asked) {
                    return Err(Refusal::at(EARLY_CLASS, line));
                }
            }
        }
        Ok(())
    }

    /// What a static call on the trait `class` from frame `f`, naming it as `spec`, is refused
    /// as: PHP's server calls one on a trait its own page declares at its top level without the
    /// deprecation.
    pub(super) fn trait_call_refused(
        &self,
        f: &Frame,
        spec: ClassSpec,
        class: &'static Class,
    ) -> &'static str {
        if self.cached(f.page)
            && matches!(spec, ClassSpec::Named(..))
            && class.hoisted
            && std::ptr::eq(self.page_of(class), f.page)
        {
            return TRAIT_CALL;
        }
        "a static method called on its trait, a deprecation PHP prints"
    }
}
