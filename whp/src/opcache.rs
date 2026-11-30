// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What PHP's server makes of a page otherwise than its command line, where it runs the page
//! through OPcache: the code of each kind, found as the page compiles, so that a request
//! `whp serve` serves refuses it by name where it shows. PHP's server runs a file through OPcache
//! once the file is two seconds old; its command line, and `whp run`, never do.
//!
//! The kinds found here: a `new` whose object OPcache never makes, a variable only code OPcache
//! removes names, a `max()` or `min()` OPcache works out while it compiles, an array written as
//! text beside other text OPcache joins while it compiles, and code OPcache cannot compile as
//! deep as the command line does. Classes OPcache declares with their page are found as the page
//! links its classes.

use std::collections::{HashMap, HashSet};

use crate::compile::{Konst, Lit, constant, konst};
use crate::parse::{
    AsValue, BinOp, ClassKind, ClassRef, Expr, Member, MemberName, Pattern, Stmt, StmtKind, Target,
    UnOp,
};
use crate::tree::expr_parts;

/// What an object id is refused as under `whp serve` where PHP's server, never making an object
/// OPcache leaves out, gives another id.
pub const OBJECT_ID: &str = "an object id PHP's server gives in OPcache's order";

/// What the end of a scope is refused as under `whp serve` where a variable only removed code
/// names holds a value: PHP's server lets the scope's variables go in another order.
pub const RELEASE_ORDER: &str =
    "a variable PHP's server lets go in OPcache's order, which only code OPcache removes names";

/// What a `max()` or `min()` is refused as under `whp serve` where OPcache, working it out while
/// it compiles, keeps another of its arguments.
pub const FOLDED: &str = "a max() or min() PHP's server works out by OPcache's rule";

/// What a page is refused as under `whp serve` where it writes a constant array as text beside
/// other constant text, which PHP's server warns of as OPcache compiles the page.
pub const ECHO_ARRAY: &str = "an array written as text beside other text, which PHP's server warns of as OPcache compiles the page";

/// What a page is refused as under `whp serve` where OPcache cannot compile it as deep as PHP's
/// command line compiles it.
pub const TOO_DEEP: &str = "code nested deeper than PHP's server compiles with OPcache";

/// What a static call on a trait is refused as under `whp serve`, where PHP's server calls it
/// without the deprecation its command line prints.
pub const TRAIT_CALL: &str =
    "a static method called on its trait, which PHP's server calls without its deprecation";

/// What a lookup of a class is refused as under `whp serve` where PHP's server, through
/// OPcache, declared the class with its page and its command line declares it at its statement.
pub const EARLY_CLASS: &str = "a class PHP's server declares as OPcache compiles its page";

/// What `gc_status()` and a cycle collection PHP runs on its own are refused as under
/// `whp serve` once an array the page writes out whole has entered PHP's buffer of possible
/// cycles, which OPcache keeps out of it.
pub const GC_COUNTS: &str =
    "the cycle collector's counts, which PHP's server keeps without OPcache's arrays";

/// What a call of an unqualified function name in a namespace is refused as under `whp serve`
/// where it finds the namespace's function after a call of that name fell back to the global
/// one: PHP's server looks the name up once for every call of it in a body.
pub const SHARED_LOOKUP: &str =
    "an unqualified function PHP's server looks up once for every call of its name in a body";

/// What a read of an unqualified constant name in a namespace is refused as under `whp serve`
/// where it finds the namespace's constant after a read of that name fell back to the global
/// one: PHP's server looks the name up once for every read of it in a body.
pub const SHARED_CONST_LOOKUP: &str =
    "an unqualified constant PHP's server looks up once for every read of its name in a body";

/// How sure whp is that OPcache never makes the object a `new` makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dropped {
    Sure,
    /// It may or may not: every id shown after it runs is refused.
    Unsure,
}

/// Whether OPcache leaves out a `new` of a class whose object nothing reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plain {
    Yes,
    Unsure,
}

/// The classes a page declares at its top level whose `new` OPcache leaves out where nothing
/// reads the object, by lowercased name: `stdClass`, and one with no parent, interface or trait,
/// constructor, destructor, `__get`, `__set` or `__toString`.
pub fn plain_classes(stmts: &[Stmt<'_>]) -> HashMap<Box<[u8]>, Plain> {
    let mut top = Vec::new();
    let mut lists = vec![stmts];
    while let Some(list) = lists.pop() {
        for s in list {
            match &s.kind {
                StmtKind::Class(c) => top.push(c),
                StmtKind::Block(b) => lists.push(b),
                _ => {}
            }
        }
    }
    let mut seen: HashMap<Box<[u8]>, u32> = HashMap::new();
    for c in &top {
        *seen.entry(c.name.to_ascii_lowercase().into()).or_default() += 1;
    }
    let mut out = HashMap::new();
    out.insert(b"stdclass"[..].into(), Plain::Yes);
    for c in top {
        let key: Box<[u8]> = c.name.to_ascii_lowercase().into();
        if seen[&key] > 1
            || c.kind != ClassKind::Class
            || c.modifiers.is_abstract
            || !c.extends.is_empty()
            || !c.implements.is_empty()
        {
            continue;
        }
        let mut plain = Some(Plain::Yes);
        if c.attributes
            .iter()
            .any(|a| !a.name.eq_ignore_ascii_case(b"AllowDynamicProperties"))
        {
            plain = Some(Plain::Unsure);
        }
        for m in &c.members {
            match m {
                Member::Use(_) => plain = None,
                Member::Method(m) => {
                    let name = m.name.to_ascii_lowercase();
                    match &name[..] {
                        b"__construct" | b"__destruct" | b"__get" | b"__set" | b"__tostring" => {
                            plain = None
                        }
                        b"__call" | b"__callstatic" => {}
                        n if n.starts_with(b"__") && plain.is_some() => plain = Some(Plain::Unsure),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        if let Some(p) = plain {
            out.insert(key, p);
        }
    }
    out
}

/// What OPcache does otherwise in one body: a function's, a method's or a page's top level.
#[derive(Default)]
pub struct BodyMarks<'s> {
    /// Each `new` OPcache may never make, by the place of its expression.
    pub news: HashMap<usize, Dropped>,
    /// Each `max()` and `min()` call OPcache may work out while it compiles, by the place of its
    /// arguments.
    pub folds: HashSet<usize>,
    /// The variables only removed code names.
    pub unnamed: Vec<&'s [u8]>,
}

/// A condition's value, as OPcache knows it while it compiles.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cond {
    /// Known only as the page runs.
    Runtime,
    Known(bool),
    /// Made of constants whp does not work out: either way.
    Unknown,
}

fn truthy(k: &Konst) -> Option<bool> {
    Some(match k {
        Konst::Lit(Lit::Null) => false,
        Konst::Lit(Lit::Bool(b)) => *b,
        Konst::Lit(Lit::Int(i)) => *i != 0,
        Konst::Lit(Lit::Float(bits)) => f64::from_bits(*bits) != 0.0,
        Konst::Lit(Lit::Str(s)) => !(s.is_empty() || &**s == b"0"),
        Konst::Array(items) => !items.is_empty(),
        _ => return None,
    })
}

fn cond(x: &Expr<'_>) -> Cond {
    if let Some(k) = konst(x) {
        return truthy(&k).map_or(Cond::Unknown, Cond::Known);
    }
    match x {
        Expr::Unary(UnOp::Not, a, _) => match cond(a) {
            Cond::Known(b) => Cond::Known(!b),
            c => c,
        },
        Expr::Bin(op @ (BinOp::And | BinOp::Or), a, b, _) => match (cond(a), cond(b), op) {
            (Cond::Known(false), _, BinOp::And) => Cond::Known(false),
            (Cond::Known(true), _, BinOp::Or) => Cond::Known(true),
            (Cond::Known(_), Cond::Known(y), _) => Cond::Known(y),
            (Cond::Runtime, _, _) | (_, Cond::Runtime, _) => Cond::Runtime,
            _ => Cond::Unknown,
        },
        _ if constant(x) => Cond::Unknown,
        Expr::ClassConst {
            class: ClassRef::Named(_) | ClassRef::SelfClass | ClassRef::Parent,
            name: MemberName::Named(_),
            ..
        } => Cond::Unknown,
        _ => Cond::Runtime,
    }
}

/// Whether a statement leaves its list: what follows it in the list OPcache removes.
fn jumps(s: &Stmt<'_>) -> bool {
    matches!(
        &s.kind,
        StmtKind::Return(..)
            | StmtKind::Break(_)
            | StmtKind::Continue(..)
            | StmtKind::Expr(Expr::Throw(..))
    )
}

/// The bodies a statement holds that OPcache keeps, nested functions' and classes' left out.
fn live_bodies<'a, 's>(s: &'a Stmt<'s>, out: &mut Vec<&'a [Stmt<'s>]>) {
    match &s.kind {
        StmtKind::If { arms, otherwise } => {
            for (c, b) in arms {
                match cond(c) {
                    Cond::Known(false) => {}
                    Cond::Known(true) => {
                        out.push(b);
                        return;
                    }
                    // Either this arm or those after it are removed.
                    Cond::Unknown => return,
                    Cond::Runtime => out.push(b),
                }
            }
            if let Some(b) = otherwise {
                out.push(b);
            }
        }
        StmtKind::While { cond: c, body } => {
            if cond(c) != Cond::Known(false) && cond(c) != Cond::Unknown {
                out.push(body);
            }
        }
        StmtKind::DoWhile { body: b, .. }
        | StmtKind::For { body: b, .. }
        | StmtKind::Foreach { body: b, .. }
        | StmtKind::Block(b) => out.push(b),
        StmtKind::Switch { subject, cases } => {
            if cond(subject) == Cond::Runtime {
                cases.iter().for_each(|(_, b)| out.push(b));
            }
        }
        StmtKind::Try {
            body,
            catches,
            finally,
        } => {
            out.push(body);
            catches.iter().for_each(|c| out.push(&c.body));
            if let Some(b) = finally {
                out.push(b);
            }
        }
        _ => {}
    }
}

/// The expressions a statement holds that OPcache keeps, outside the statements it holds.
fn live_exprs<'a, 's>(s: &'a Stmt<'s>, out: &mut Vec<&'a Expr<'s>>) {
    match &s.kind {
        StmtKind::Echo(xs) | StmtKind::Unset(xs) | StmtKind::Global(xs) => out.extend(xs),
        StmtKind::Expr(x) => out.push(x),
        StmtKind::Return(x, _) => out.extend(x.as_ref()),
        StmtKind::If { arms, .. } => {
            for (c, _) in arms {
                out.push(c);
                if cond(c) == Cond::Known(true) {
                    break;
                }
            }
        }
        StmtKind::While { cond, .. } | StmtKind::DoWhile { cond, .. } => out.push(cond),
        StmtKind::For {
            init, cond, step, ..
        } => out.extend(init.iter().chain(cond).chain(step)),
        StmtKind::Foreach {
            subject,
            key,
            value,
            ..
        } => {
            out.push(subject);
            for t in key.iter().chain([value]) {
                match t {
                    AsValue::Var(_) => {}
                    AsValue::Named(x) | AsValue::Place(x) => out.push(x),
                    AsValue::List(p) => pattern_exprs(p, out),
                }
            }
        }
        StmtKind::Switch { subject, cases } => {
            out.push(subject);
            if cond(subject) == Cond::Runtime {
                out.extend(cases.iter().flat_map(|(c, _)| c));
            }
        }
        StmtKind::Static(decls) => out.extend(decls.iter().flat_map(|(_, x)| x)),
        _ => {}
    }
}

fn pattern_exprs<'a, 's>(p: &'a Pattern<'s>, out: &mut Vec<&'a Expr<'s>>) {
    let mut lists = vec![p];
    while let Some(p) = lists.pop() {
        for place in p.places.iter().flatten() {
            out.extend(place.key.as_ref());
            match &place.target {
                Target::Place(x) => out.push(x),
                Target::List(inner) => lists.push(inner),
            }
        }
    }
}

/// The parts of an expression OPcache keeps: a constant condition's other arm and a constant
/// `match`'s arms that cannot match are removed.
fn live_parts<'a, 's>(x: &'a Expr<'s>, out: &mut Vec<&'a Expr<'s>>) {
    match x {
        Expr::Ternary(c, t, o) => {
            out.push(c);
            match (cond(c), t) {
                (Cond::Known(true), Some(t)) => out.push(t),
                (Cond::Known(true), None) => {}
                (Cond::Known(false), _) => out.push(o),
                (Cond::Unknown, _) => {}
                (Cond::Runtime, t) => {
                    out.extend(t.as_deref());
                    out.push(o);
                }
            }
        }
        Expr::Match { subject, arms, .. } => {
            out.push(subject);
            let Some(s) = konst(subject) else {
                if cond(subject) == Cond::Runtime {
                    for (conds, value) in arms {
                        out.extend(conds.iter().flatten());
                        out.push(value);
                    }
                }
                return;
            };
            for (conds, value) in arms {
                match conds {
                    None => out.push(value),
                    Some(cs) => {
                        let known: Option<Vec<Konst>> = cs.iter().map(konst).collect();
                        match known {
                            None => {
                                out.extend(cs);
                                out.push(value);
                            }
                            Some(ks) if ks.iter().any(|k| same(k, &s)) => {
                                out.push(value);
                                return;
                            }
                            Some(_) => {}
                        }
                    }
                }
            }
        }
        _ => expr_parts(x, &mut |p| out.push(p)),
    }
}

/// Whether two constants are `===`.
fn same(a: &Konst, b: &Konst) -> bool {
    match (a, b) {
        (Konst::Lit(x), Konst::Lit(y)) => x == y,
        (Konst::Array(x), Konst::Array(y)) => {
            x.len() == y.len()
                && x.iter()
                    .zip(y)
                    .all(|((kx, vx), (ky, vy))| kx == ky && same(vx, vy))
        }
        _ => false,
    }
}

/// Every expression inside `x` that OPcache keeps, `x` among them.
fn live_tree<'a, 's>(x: &'a Expr<'s>) -> Vec<&'a Expr<'s>> {
    let mut out = Vec::new();
    let mut left = vec![x];
    while let Some(x) = left.pop() {
        out.push(x);
        live_parts(x, &mut left);
    }
    out
}

/// The variables code OPcache keeps names, nested functions and classes left out.
fn live_names<'s>(list: &[Stmt<'s>], out: &mut HashSet<&'s [u8]>) {
    let mut exprs = Vec::new();
    let mut bodies = Vec::new();
    for s in list {
        live_exprs(s, &mut exprs);
        match &s.kind {
            StmtKind::Foreach { key, value, .. } => {
                for t in key.iter().chain([value]) {
                    if let AsValue::Var(n) = t {
                        out.insert(n);
                    }
                }
            }
            StmtKind::Static(decls) => out.extend(decls.iter().map(|(n, _)| *n)),
            StmtKind::Try { catches, .. } => out.extend(catches.iter().filter_map(|c| c.var)),
            _ => {}
        }
        for x in exprs.drain(..) {
            for y in live_tree(x) {
                match y {
                    Expr::Var(n, _) => {
                        out.insert(n);
                    }
                    // A closure made names, where it is made, each variable it takes.
                    Expr::Closure(c) => {
                        out.extend(crate::compile::captured(c).into_iter().map(|(n, _)| n));
                    }
                    _ => {}
                }
            }
        }
        live_bodies(s, &mut bodies);
        for b in bodies.drain(..) {
            live_names(b, out);
        }
        if jumps(s) {
            break;
        }
    }
}

/// What a body does that ends whp's reading of its variables: names made as it runs, a page
/// included into it, or a `try`.
#[derive(Default)]
struct Facts<'s> {
    by_name: bool,
    has_try: bool,
    /// The variables taken by reference, `global`, `static`, or as a parameter.
    pinned: HashSet<&'s [u8]>,
}

fn facts<'s>(list: &[Stmt<'s>], f: &mut Facts<'s>) {
    for s in list {
        let mut exprs = Vec::new();
        stmt_exprs(s, &mut exprs);
        match &s.kind {
            StmtKind::Try { .. } => f.has_try = true,
            StmtKind::Static(decls) => f.pinned.extend(decls.iter().map(|(n, _)| *n)),
            StmtKind::Global(xs) => {
                for x in xs {
                    match x {
                        Expr::Var(n, _) => {
                            f.pinned.insert(n);
                        }
                        _ => f.by_name = true,
                    }
                }
            }
            StmtKind::Foreach {
                value: AsValue::Var(n),
                by_ref: Some(_),
                ..
            } => {
                f.pinned.insert(n);
            }
            StmtKind::Foreach {
                value: AsValue::Named(_),
                ..
            } => f.by_name = true,
            _ => {}
        }
        for x in exprs {
            let mut left = vec![x];
            while let Some(x) = left.pop() {
                match x {
                    Expr::VarVar(..) | Expr::Include(..) => f.by_name = true,
                    Expr::Call { name, .. }
                        if [
                            &b"compact"[..],
                            b"extract",
                            b"get_defined_vars",
                            b"eval",
                            b"parse_str",
                        ]
                        .iter()
                        .any(|n| name.eq_ignore_ascii_case(n)) =>
                    {
                        f.by_name = true
                    }
                    Expr::AssignRef(a, b, _) => {
                        for side in [a, b] {
                            if let Expr::Var(n, _) = &**side {
                                f.pinned.insert(n);
                            }
                        }
                    }
                    Expr::Array(items, _, _) => {
                        for i in items {
                            if i.by_ref.is_some()
                                && let Expr::Var(n, _) = &i.value
                            {
                                f.pinned.insert(n);
                            }
                        }
                    }
                    Expr::Destructure(p, _, _) if p.has_ref() => f.by_name = true,
                    _ => {}
                }
                expr_parts(x, &mut |p| left.push(p));
            }
        }
        let mut bodies = Vec::new();
        all_bodies(s, &mut bodies);
        for b in bodies {
            facts(b, f);
        }
    }
}

/// Every expression a statement holds outside the statements it holds.
fn stmt_exprs<'a, 's>(s: &'a Stmt<'s>, out: &mut Vec<&'a Expr<'s>>) {
    match &s.kind {
        StmtKind::Echo(xs) | StmtKind::Unset(xs) | StmtKind::Global(xs) => out.extend(xs),
        StmtKind::Expr(x) => out.push(x),
        StmtKind::Return(x, _) => out.extend(x.as_ref()),
        StmtKind::If { arms, .. } => out.extend(arms.iter().map(|(c, _)| c)),
        StmtKind::While { cond, .. } | StmtKind::DoWhile { cond, .. } => out.push(cond),
        StmtKind::For {
            init, cond, step, ..
        } => out.extend(init.iter().chain(cond).chain(step)),
        StmtKind::Foreach {
            subject,
            key,
            value,
            ..
        } => {
            out.push(subject);
            for t in key.iter().chain([value]) {
                match t {
                    AsValue::Var(_) => {}
                    AsValue::Named(x) | AsValue::Place(x) => out.push(x),
                    AsValue::List(p) => pattern_exprs(p, out),
                }
            }
        }
        StmtKind::Switch { subject, cases } => {
            out.push(subject);
            out.extend(cases.iter().flat_map(|(c, _)| c));
        }
        StmtKind::Static(decls) => out.extend(decls.iter().flat_map(|(_, x)| x)),
        _ => {}
    }
}

/// Every body a statement holds, nested functions' and classes' left out.
fn all_bodies<'a, 's>(s: &'a Stmt<'s>, out: &mut Vec<&'a [Stmt<'s>]>) {
    match &s.kind {
        StmtKind::If { arms, otherwise } => {
            arms.iter().for_each(|(_, b)| out.push(b));
            out.extend(otherwise.as_deref());
        }
        StmtKind::While { body: b, .. }
        | StmtKind::DoWhile { body: b, .. }
        | StmtKind::For { body: b, .. }
        | StmtKind::Foreach { body: b, .. }
        | StmtKind::Block(b) => out.push(b),
        StmtKind::Switch { cases, .. } => cases.iter().for_each(|(_, b)| out.push(b)),
        StmtKind::Try {
            body,
            catches,
            finally,
        } => {
            out.push(body);
            catches.iter().for_each(|c| out.push(&c.body));
            out.extend(finally.as_deref());
        }
        _ => {}
    }
}

/// What reading a variable after a `new` was stored in it finds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate {
    /// Nothing reads it: OPcache never makes the object.
    Dead,
    /// Something may read it.
    Read,
    Unsure,
}

/// How a statement after the store meets the variable `v`.
fn meets(s: &Stmt<'_>, v: &[u8]) -> Option<Fate> {
    let is_v = |x: &Expr<'_>| matches!(x, Expr::Var(n, _) if *n == v);
    let mut exprs = Vec::new();
    live_exprs(s, &mut exprs);
    let mut bodies = Vec::new();
    live_bodies(s, &mut bodies);
    // A plain overwrite lets the stored value go unread; an `unset` reads it, as OPcache sees it.
    match &s.kind {
        StmtKind::Expr(Expr::Assign(lhs, rhs, _)) if is_v(lhs) && !mentions(rhs, v) => {
            return Some(match news_in(rhs) {
                true => Fate::Unsure,
                false => Fate::Dead,
            });
        }
        // A declared property written with a constant leaves the object unread; one written
        // with anything else reads it.
        StmtKind::Expr(Expr::Assign(lhs, value, _))
            if matches!(&**lhs, Expr::Prop { base, nullsafe: false, name: MemberName::Named(_), .. } if is_v(base))
                && !mentions(value, v) =>
        {
            return match konst(value) {
                Some(_) => None,
                None => Some(Fate::Read),
            };
        }
        _ => {}
    }
    let mut reads = false;
    let mut writes = false;
    for x in exprs {
        for y in live_tree(x) {
            match y {
                Expr::Assign(lhs, _, _)
                | Expr::AssignRef(lhs, _, _)
                | Expr::AssignOp(_, lhs, _, _)
                | Expr::AssignCoalesce(lhs, _, _)
                    if is_v(lhs) =>
                {
                    writes = true
                }
                Expr::IncDec { place, .. } if is_v(place) => writes = true,
                Expr::Var(n, _) if *n == v => reads = true,
                _ => {}
            }
        }
    }
    if matches!(&s.kind, StmtKind::Unset(_)) && reads {
        return Some(Fate::Read);
    }
    let mut inner = None;
    for b in bodies {
        for t in b {
            match meets(t, v) {
                None => {}
                Some(Fate::Read) if inner.is_none() => inner = Some(Fate::Read),
                Some(Fate::Read) => {}
                Some(_) => inner = Some(Fate::Unsure),
            }
            if jumps(t) {
                break;
            }
        }
    }
    if writes {
        return Some(Fate::Unsure);
    }
    match (reads, inner) {
        (_, Some(Fate::Unsure)) => Some(Fate::Unsure),
        (true, _) | (_, Some(Fate::Read)) => Some(Fate::Read),
        (false, _) => None,
    }
}

/// Whether OPcache keeps code in `x` that names `v`.
fn mentions(x: &Expr<'_>, v: &[u8]) -> bool {
    live_tree(x)
        .into_iter()
        .any(|y| matches!(y, Expr::Var(n, _) if *n == v))
}

/// Whether `x` makes an object with `new`.
fn news_in(x: &Expr<'_>) -> bool {
    live_tree(x)
        .into_iter()
        .any(|y| matches!(y, Expr::New { .. }))
}

/// Where a statement list stands among those of a body: inside a loop, or a `switch`.
#[derive(Clone, Copy, Default)]
struct Ctx {
    in_loop: bool,
    in_switch: bool,
}

struct Reader<'p, 'a, 's> {
    plain: &'p HashMap<Box<[u8]>, Plain>,
    facts: Facts<'s>,
    marks: BodyMarks<'s>,
    /// The lists around the one being read, each with the place of the statement holding it.
    up: Vec<(&'a [Stmt<'s>], usize)>,
    /// The statements whp reads after the body's stores, at most.
    reads: u32,
}

impl<'a, 's> Reader<'_, 'a, 's> {
    fn plain_new(&self, x: &Expr<'_>) -> Option<Plain> {
        match x {
            Expr::New {
                class: ClassRef::Named(n),
                ..
            } => self.plain.get(&*n.to_ascii_lowercase()).copied(),
            Expr::New {
                class: ClassRef::SelfClass | ClassRef::Static,
                ..
            } => Some(Plain::Unsure),
            _ => None,
        }
    }

    /// A list's statements, those OPcache removes left out, the stores of a `new` into a variable
    /// among them read.
    fn list(&mut self, list: &'a [Stmt<'s>], ctx: Ctx) {
        for (i, s) in list.iter().enumerate() {
            self.stmt(list, i, s, ctx);
            if jumps(s) {
                break;
            }
        }
    }

    fn stmt(&mut self, list: &'a [Stmt<'s>], i: usize, s: &'a Stmt<'s>, ctx: Ctx) {
        let mut exprs = Vec::new();
        live_exprs(s, &mut exprs);
        let store = match &s.kind {
            StmtKind::Expr(Expr::Assign(lhs, rhs, _)) => match &**lhs {
                Expr::Var(v, _) if *v != b"this" && !self.facts.pinned.contains(v) => {
                    Some((*v, &**rhs))
                }
                _ => None,
            },
            _ => None,
        };
        if let Some((v, rhs)) = store {
            let mut direct = Vec::new();
            let mut unsure = false;
            self.direct_news(rhs, &mut direct, &mut unsure);
            if (!direct.is_empty() || unsure) && !ctx.in_loop {
                let fate = match self.after(list, i, v) {
                    Fate::Read => None,
                    _ if unsure || ctx.in_switch => Some(Dropped::Unsure),
                    Fate::Dead => Some(Dropped::Sure),
                    Fate::Unsure => Some(Dropped::Unsure),
                };
                if let Some(d) = fate {
                    for n in &direct {
                        let d = match self.plain_new(n) {
                            Some(Plain::Yes) => d,
                            _ => Dropped::Unsure,
                        };
                        self.marks.news.insert(std::ptr::from_ref(*n) as usize, d);
                    }
                    if unsure {
                        self.mark_unsure(rhs);
                    }
                }
            }
        }
        // A variable written inside an expression with an object OPcache may leave unread.
        let top = match (&s.kind, store) {
            (StmtKind::Expr(x), Some(_)) => Some(x),
            _ => None,
        };
        for x in &exprs {
            self.inner_stores(x, top);
        }
        let mut bodies = Vec::new();
        live_bodies(s, &mut bodies);
        for b in bodies {
            let mut inner = ctx;
            match &s.kind {
                // A `do … while` whose condition is false runs its body once, as a block.
                StmtKind::DoWhile { cond: c, .. } if cond(c) == Cond::Known(false) => {}
                StmtKind::While { .. }
                | StmtKind::DoWhile { .. }
                | StmtKind::For { .. }
                | StmtKind::Foreach { .. } => inner.in_loop = true,
                StmtKind::Switch { .. } => inner.in_switch = true,
                _ => {}
            }
            self.up.push((list, i));
            self.list(b, inner);
            self.up.pop();
        }
    }

    /// The `new`s whose objects go straight into the stored value, through array literals and
    /// the arms of conditions; `unsure` where the value holds what else OPcache may let go of
    /// sooner.
    fn direct_news(&self, rhs: &'a Expr<'s>, out: &mut Vec<&'a Expr<'s>>, unsure: &mut bool) {
        let mut left = vec![(rhs, false)];
        while let Some((x, in_array)) = left.pop() {
            match x {
                Expr::New { args, .. } if self.plain_new(x).is_some() => {
                    out.push(x);
                    if args.iter().any(news_in) {
                        *unsure = true;
                    }
                }
                Expr::New { .. } if in_array => *unsure = true,
                // Its constructor takes it: OPcache makes it.
                Expr::New { .. } => {}
                // A call takes what it is given: OPcache makes it.
                Expr::Call { .. } | Expr::MethodCall { .. } | Expr::StaticCall { .. }
                    if !in_array => {}
                Expr::Array(items, _, _) => {
                    for i in items {
                        if let Some(k) = &i.key
                            && news_in(k)
                        {
                            *unsure = true;
                        }
                        left.push((&i.value, true));
                    }
                }
                Expr::Ternary(c, t, o) => {
                    match t {
                        Some(t) => left.push((t, in_array)),
                        None => left.push((c, in_array)),
                    }
                    left.push((o, in_array));
                }
                _ if konst(x).is_some() => {}
                _ if in_array && calls_in(x) => *unsure = true,
                // A value that may be the object itself, by a way whp has not read.
                Expr::Coalesce(..)
                | Expr::Assign(..)
                | Expr::AssignCoalesce(..)
                | Expr::Match { .. }
                    if news_in(x) =>
                {
                    *unsure = true
                }
                _ => {}
            }
        }
    }

    /// Marks every `new` of a plain class in `x`, and every array literal, unsure: OPcache may
    /// let go of what they hold sooner.
    fn mark_unsure(&mut self, x: &'a Expr<'s>) {
        for y in live_tree(x) {
            if self.plain_new(y).is_some() || matches!(y, Expr::Array(..)) {
                self.marks
                    .news
                    .entry(std::ptr::from_ref(y) as usize)
                    .or_insert(Dropped::Unsure);
            }
        }
    }

    /// The variables an expression writes inside it, other than the statement's own store `top`:
    /// one written with an object OPcache may leave unread is unsure.
    fn inner_stores(&mut self, x: &'a Expr<'s>, top: Option<&'a Expr<'s>>) {
        for y in live_tree(x) {
            if let Expr::Assign(lhs, rhs, _) = y
                && let Expr::Var(v, _) = &**lhs
                && *v != b"this"
                && !self.facts.pinned.contains(v)
                && !top.is_some_and(|t| std::ptr::eq(t, y))
            {
                let mut direct = Vec::new();
                let mut unsure = false;
                self.direct_news(rhs, &mut direct, &mut unsure);
                for n in direct {
                    self.marks
                        .news
                        .entry(std::ptr::from_ref(n) as usize)
                        .or_insert(Dropped::Unsure);
                }
            }
        }
    }

    /// What reads the variable `v` after the store at `list[i]`: the statements after it, then
    /// those after each statement holding its list.
    fn after(&mut self, list: &'a [Stmt<'s>], i: usize, v: &[u8]) -> Fate {
        let mut levels = vec![(list, i)];
        levels.extend(self.up.iter().rev().copied());
        for (list, i) in levels {
            for s in &list[i + 1..] {
                // A body too long to read store by store leaves whp unsure.
                if self.reads == 0 {
                    return Fate::Unsure;
                }
                self.reads -= 1;
                match meets(s, v) {
                    None => {}
                    Some(f) => return f,
                }
                if jumps(s) {
                    return Fate::Dead;
                }
            }
        }
        Fate::Dead
    }
}

fn calls_in(x: &Expr<'_>) -> bool {
    live_tree(x).into_iter().any(|y| {
        matches!(
            y,
            Expr::Call { .. }
                | Expr::MethodCall { .. }
                | Expr::StaticCall { .. }
                | Expr::New { .. }
        )
    })
}

/// What OPcache does otherwise in a body: `function` for a function's or a method's, whose
/// parameters are `params`; otherwise a page's top level. `plain` holds the page's classes whose
/// unread `new` OPcache leaves out.
pub fn body_marks<'s>(
    body: &[Stmt<'s>],
    params: &[&'s [u8]],
    function: bool,
    plain: &HashMap<Box<[u8]>, Plain>,
) -> BodyMarks<'s> {
    let mut f = Facts::default();
    facts(body, &mut f);
    f.pinned.extend(params.iter().copied());
    let mut r = Reader {
        plain,
        facts: f,
        marks: BodyMarks::default(),
        up: Vec::new(),
        reads: 1_000_000,
    };
    // OPcache leaves no `new` out of a body with a `try`.
    if function && !r.facts.by_name && !r.facts.has_try {
        r.list(body, Ctx::default());
    }
    // The calls of `max()` and `min()` whose arguments OPcache knows while it compiles.
    if !r.facts.has_try {
        let mut lists = vec![body];
        while let Some(list) = lists.pop() {
            for s in list {
                let mut exprs = Vec::new();
                live_exprs(s, &mut exprs);
                for x in exprs {
                    for y in live_tree(x) {
                        if let Expr::Call { name, args, .. } = y
                            && args.len() >= 2
                            && (name.eq_ignore_ascii_case(b"max")
                                || name.eq_ignore_ascii_case(b"min"))
                            && args.iter().all(|a| known(a, function, &r.facts.pinned))
                        {
                            r.marks.folds.insert(args.as_ptr() as usize);
                        }
                    }
                }
                let mut bodies = Vec::new();
                live_bodies(s, &mut bodies);
                lists.extend(bodies);
                if jumps(s) {
                    break;
                }
            }
        }
    }
    let mut live = HashSet::new();
    live_names(body, &mut live);
    let mut all = Vec::new();
    crate::compile::named_vars(body, &mut all);
    r.marks.unnamed = all
        .into_iter()
        .filter(|n| !live.contains(n) && !params.contains(n) && *n != b"this")
        .collect();
    r.marks
}

/// Whether OPcache knows an argument while it compiles: a constant, a class's constant, or in a
/// function a variable of its own.
fn known(x: &Expr<'_>, function: bool, pinned: &HashSet<&[u8]>) -> bool {
    constant(x)
        || matches!(
            x,
            Expr::ClassConst {
                class: ClassRef::Named(_) | ClassRef::SelfClass,
                name: MemberName::Named(_),
                ..
            }
        )
        || (function && matches!(x, Expr::Var(n, _) if *n != b"this" && !pinned.contains(n)))
}

/// One piece of a list's output, as OPcache joins it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Piece {
    /// A constant array written as text.
    Array(u32),
    /// Other constant text.
    Text,
    /// Anything else, which ends a run of constant text.
    Break,
}

/// The line of the first constant array a page writes as text beside other constant text, in
/// code OPcache keeps: its top level, its functions and its methods, run or not.
pub fn echo_array(stmts: &[Stmt<'_>]) -> Option<u32> {
    // The class constants that may hold an array, by lowercased name: those whose value is an
    // array, or is made of one or of another such constant.
    let mut inits: Vec<(Box<[u8]>, &Expr<'_>)> = Vec::new();
    let mut lists = vec![stmts];
    while let Some(list) = lists.pop() {
        for s in list {
            if let StmtKind::Class(c) = &s.kind
                && c.kind != ClassKind::Enum
            {
                for m in &c.members {
                    if let Member::Const(k) = m {
                        for (n, x) in &k.items {
                            inits.push((n.to_ascii_lowercase().into(), x));
                        }
                    }
                }
            }
            let mut b = Vec::new();
            every_body(s, &mut b);
            lists.extend(b);
        }
    }
    let mut arrays: HashSet<Box<[u8]>> = HashSet::new();
    loop {
        let before = arrays.len();
        for (n, x) in &inits {
            if !arrays.contains(n) && may_be_array(x, &arrays) {
                arrays.insert(n.clone());
            }
        }
        if arrays.len() == before {
            break;
        }
    }
    let piece = |x: &Expr<'_>| -> Piece {
        match x {
            Expr::Array(..) if konst(x).is_some() => Piece::Array(0),
            Expr::ClassConst {
                class: ClassRef::Named(_) | ClassRef::SelfClass,
                name: MemberName::Named(n),
                ..
            } if arrays.contains(&*n.to_ascii_lowercase()) => Piece::Array(0),
            Expr::ClassConst {
                class: ClassRef::Named(_) | ClassRef::SelfClass,
                name: MemberName::Named(_),
                ..
            } => Piece::Text,
            _ if konst(x).is_some() => Piece::Text,
            _ => Piece::Break,
        }
    };
    let mut first: Option<u32> = None;
    let mut lists = vec![stmts];
    while let Some(list) = lists.pop() {
        let mut run: Vec<Piece> = Vec::new();
        let mut flat = Vec::new();
        straight(list, &mut flat);
        for s in flat {
            let mut at = |p: Piece| {
                run.push(match p {
                    Piece::Array(_) => Piece::Array(s.line),
                    p => p,
                })
            };
            match &s.kind {
                StmtKind::Html(_) => at(Piece::Text),
                StmtKind::Echo(xs) => xs.iter().for_each(|x| at(piece(x))),
                StmtKind::Expr(x) => {
                    let printed = live_tree(x).into_iter().find_map(|y| match y {
                        Expr::Print(a, _) => Some(&**a),
                        _ => None,
                    });
                    match printed {
                        Some(a) => {
                            at(piece(a));
                            if !matches!(x, Expr::Print(..)) {
                                at(Piece::Break);
                            }
                        }
                        None => at(Piece::Break),
                    }
                }
                StmtKind::Function(f) => lists.push(&f.body),
                StmtKind::Class(c) => {
                    for m in &c.members {
                        if let Member::Method(m) = m
                            && let Some(body) = &m.body
                        {
                            lists.push(body);
                        }
                    }
                }
                _ => {
                    at(Piece::Break);
                    let mut b = Vec::new();
                    live_bodies(s, &mut b);
                    lists.extend(b);
                }
            }
        }
        for (n, p) in run.iter().enumerate() {
            let Piece::Array(line) = *p else { continue };
            let beside = |m: Option<&Piece>| matches!(m, Some(Piece::Text | Piece::Array(_)));
            if beside(n.checked_sub(1).and_then(|m| run.get(m))) || beside(run.get(n + 1)) {
                first = Some(first.map_or(line, |f| f.min(line)));
            }
        }
    }
    first
}

/// The statements a list runs one after another, as OPcache leaves them: a block's and a
/// constant condition's kept arm's in its place, those after a statement that leaves the list
/// removed.
fn straight<'a, 's>(list: &'a [Stmt<'s>], out: &mut Vec<&'a Stmt<'s>>) -> bool {
    for s in list {
        match &s.kind {
            StmtKind::Block(b) => {
                if straight(b, out) {
                    return true;
                }
                continue;
            }
            StmtKind::If { arms, otherwise }
                if arms.iter().all(|(c, _)| cond(c) != Cond::Runtime) =>
            {
                let mut kept = None;
                for (c, b) in arms {
                    match cond(c) {
                        Cond::Known(true) => {
                            kept = Some(&b[..]);
                            break;
                        }
                        Cond::Known(false) => {}
                        _ => {
                            kept = Some(&[][..]);
                            break;
                        }
                    }
                }
                if let Some(b) = kept.or(otherwise.as_deref())
                    && straight(b, out)
                {
                    return true;
                }
                continue;
            }
            _ => out.push(s),
        }
        if jumps(s) {
            return true;
        }
    }
    false
}

/// Every body a statement holds, nested functions' and classes' methods among them.
fn every_body<'a, 's>(s: &'a Stmt<'s>, out: &mut Vec<&'a [Stmt<'s>]>) {
    all_bodies(s, out);
    match &s.kind {
        StmtKind::Function(f) => out.push(&f.body),
        StmtKind::Class(c) => {
            for m in &c.members {
                if let Member::Method(m) = m
                    && let Some(b) = &m.body
                {
                    out.push(b);
                }
            }
        }
        _ => {}
    }
}

/// Whether a constant expression may be an array: an array, an array added to something, either
/// arm of a condition, or a class constant `arrays` names.
fn may_be_array(x: &Expr<'_>, arrays: &HashSet<Box<[u8]>>) -> bool {
    let mut left = vec![x];
    while let Some(x) = left.pop() {
        match x {
            Expr::Array(..) => return true,
            Expr::Bin(BinOp::Add, a, b, _) | Expr::Coalesce(a, b) => {
                left.push(a);
                left.push(b);
            }
            Expr::Ternary(c, t, o) => {
                left.push(t.as_deref().unwrap_or(c));
                left.push(o);
            }
            Expr::ClassConst {
                name: MemberName::Named(n),
                ..
            } if arrays.contains(&*n.to_ascii_lowercase()) => return true,
            _ => {}
        }
    }
    false
}
