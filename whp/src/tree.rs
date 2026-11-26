// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! Walks over a page's whole tree that keep their place on a stack of their own, never on the
//! thread's: letting an expression go, and how deep PHP's compiler would go into the page.

use crate::parse::{
    AsValue, BinOp, ClassRef, Expr, Item, Member, MemberName, Part, Pattern, Stmt, StmtKind, Target,
};

/// What a page is refused as when PHP's compiler would go deeper into its code than it can.
pub const TOO_DEEP_TO_COMPILE: &str = "code nested deeper than PHP compiles";

/// How deep PHP's compiler goes, in the units the weights below are counted in.
const BUDGET: u64 = 1_000_000_000_000;

/// The longest chains of each kind PHP compiled in every run on the oracle, each written as
/// `$x = <chain>;`: a statement and an assignment, then the chain. PHP's limit moves a little
/// between runs, and whp takes the longest every run took.
mod longest {
    /// `1 + 1 + …`, and every other operator but `.`, `&&` and `||`.
    pub const BIN: u64 = 51_960;
    /// `$a . $a . …`.
    pub const CONCAT: u64 = 51_950;
    /// `$a && $a && …`, and `||`.
    pub const AND: u64 = 57_730;
    /// `$a ?: $a ?: …`, counted in ternaries.
    pub const TERNARY: u64 = 39_961;
    /// `$o->p->p…`: 30,560 inside `if (false) { … }`, PHP 8.5.13, and one more as a statement of
    /// its own.
    pub const PROP: u64 = 30_561;
    /// `$s[0][0]…`.
    pub const DIM: u64 = 43_300;
    /// `$o->m()->m()…`: 9,610 inside `if (false) { … }`, PHP 8.5.13, and one more as a statement
    /// of its own.
    pub const METHOD: u64 = 9_611;
}

/// A statement, an operator or any other part with parts of its own, where no kind of its own was
/// measured: as deep as an operator.
const PART: u64 = BUDGET / (longest::BIN + 2);

/// The depth one node of a kind adds, so that the longest chain of its kind PHP compiled is the
/// longest whp takes.
const fn weight(longest: u64) -> u64 {
    (BUDGET - 2 * PART) / longest
}

/// A part of the tree.
#[derive(Clone, Copy)]
enum Node<'a, 's> {
    Expr(&'a Expr<'s>),
    Stmt(&'a Stmt<'s>),
}

/// The depth a node adds.
fn node_weight(n: Node<'_, '_>, and: u64) -> u64 {
    let Node::Expr(x) = n else {
        return PART;
    };
    match x {
        Expr::Null
        | Expr::Bool(_)
        | Expr::Int(_)
        | Expr::Float(_)
        | Expr::Str(_)
        | Expr::Var(..)
        | Expr::Dir
        | Expr::File
        | Expr::Line(_)
        | Expr::Refused { .. }
        | Expr::Constant(..)
        | Expr::Undefined(..)
        | Expr::Magic(..) => 0,
        Expr::Bin(BinOp::And | BinOp::Or, ..) => and,
        Expr::Bin(BinOp::Concat, ..) => weight(longest::CONCAT),
        Expr::Bin(..) => weight(longest::BIN),
        Expr::Ternary(..) => weight(longest::TERNARY),
        Expr::Prop { .. } => weight(longest::PROP),
        Expr::Dim(..) => weight(longest::DIM),
        Expr::MethodCall { .. } => weight(longest::METHOD),
        _ => PART,
    }
}

/// The line of the first statement PHP's compiler could not go into as deep as it would have to:
/// the page's deepest parts, each part as deep as the parts it is in plus its own weight.
pub fn too_deep_to_compile(stmts: &[Stmt<'_>]) -> Option<u32> {
    deeper_than(stmts, BUDGET, weight(longest::AND))
}

/// The line of the first statement PHP's server could not compile through OPcache: its stack
/// holds less of the page's depth, and a chain of `&&` or `||` longer than [`OPCACHE_AND`] it is
/// still compiling a minute on.
pub fn too_deep_for_opcache(stmts: &[Stmt<'_>]) -> Option<u32> {
    deeper_than(stmts, OPCACHE_BUDGET, weight(OPCACHE_AND))
}

/// How deep PHP's compiler goes through OPcache, in the units of [`BUDGET`].
const OPCACHE_BUDGET: u64 = BUDGET - BUDGET / 2500;

/// The longest chain of `&&` or `||` PHP's server compiled through OPcache in a minute on the
/// oracle, inside `if (false) { … }`.
const OPCACHE_AND: u64 = 11_000;

/// The line of the first statement deeper than `budget`, a `&&` or `||` weighing `and`.
fn deeper_than(stmts: &[Stmt<'_>], budget: u64, and: u64) -> Option<u32> {
    let mut stack: Vec<(Node<'_, '_>, u64, u32)> =
        stmts.iter().rev().map(|s| (Node::Stmt(s), 0, s.line)).collect();
    let mut parts = Vec::new();
    while let Some((n, above, line)) = stack.pop() {
        let depth = above + node_weight(n, and);
        if depth > budget {
            return Some(line);
        }
        let line = match n {
            Node::Stmt(s) => s.line,
            Node::Expr(_) => line,
        };
        children(n, &mut parts);
        stack.extend(parts.drain(..).map(|c| (c, depth, line)));
    }
    None
}

/// Every class, interface, trait and enum a page declares, wherever it stands, in the order the
/// page writes them.
pub fn classes<'a, 's>(stmts: &'a [Stmt<'s>]) -> Vec<&'a crate::parse::Class<'s>> {
    let mut out = Vec::new();
    let mut stack: Vec<&'a Stmt<'s>> = stmts.iter().rev().collect();
    let mut inner = Vec::new();
    while let Some(s) = stack.pop() {
        if let StmtKind::Class(c) = &s.kind {
            out.push(c);
        }
        stmt_bodies(s, &mut |b| inner.push(b));
        stack.extend(inner.drain(..).rev());
    }
    out
}

/// The parts of a node with parts of their own, in no order.
fn children<'a, 's>(n: Node<'a, 's>, out: &mut Vec<Node<'a, 's>>) {
    match n {
        Node::Expr(e) => expr_parts(e, &mut |c| out.push(Node::Expr(c))),
        Node::Stmt(s) => {
            stmt_parts(s, &mut |c| out.push(Node::Expr(c)));
            stmt_bodies(s, &mut |c| out.push(Node::Stmt(c)));
        }
    }
}

/// Each expression an expression holds directly.
pub(crate) fn expr_parts<'a, 's>(x: &'a Expr<'s>, f: &mut impl FnMut(&'a Expr<'s>)) {
    fn class<'a, 's>(c: &'a ClassRef<'s>, f: &mut impl FnMut(&'a Expr<'s>)) {
        if let ClassRef::Dynamic(e) = c {
            f(e)
        }
    }
    fn member<'a, 's>(m: &'a MemberName<'s>, f: &mut impl FnMut(&'a Expr<'s>)) {
        if let MemberName::Dynamic(e) = m {
            f(e)
        }
    }
    match x {
        Expr::Null
        | Expr::Bool(_)
        | Expr::Int(_)
        | Expr::Float(_)
        | Expr::Str(_)
        | Expr::Var(..)
        | Expr::Dir
        | Expr::File
        | Expr::Line(_)
        | Expr::Refused { .. }
        | Expr::Constant(..)
        | Expr::Undefined(..)
        | Expr::Magic(..) => {}
        Expr::Interp(parts, _) => {
            for p in parts {
                if let Part::Expr(e) = p {
                    f(e);
                }
            }
        }
        Expr::VarVar(a, _)
        | Expr::Unary(_, a, _)
        | Expr::Cast(_, a, _)
        | Expr::Empty(a)
        | Expr::Include(_, a, _)
        | Expr::Print(a, _)
        | Expr::Throw(a, _)
        | Expr::ObjectCast(a, _)
        | Expr::IncDec { place: a, .. } => f(a),
        Expr::Dim(a, b, _) => {
            f(a);
            if let Some(b) = b {
                f(b);
            }
        }
        Expr::Call { args, .. } | Expr::Isset(args) => args.iter().for_each(&mut *f),
        Expr::Bin(_, a, b, _)
        | Expr::Coalesce(a, b)
        | Expr::Assign(a, b, _)
        | Expr::AssignRef(a, b, _)
        | Expr::AssignOp(_, a, b, _)
        | Expr::AssignCoalesce(a, b, _) => {
            f(a);
            f(b);
        }
        Expr::Ternary(c, t, o) => {
            f(c);
            if let Some(t) = t {
                f(t);
            }
            f(o);
        }
        Expr::Array(items, _, _) => items.iter().for_each(|i| item_parts(i, f)),
        Expr::List(items, _, _) => items.iter().flatten().for_each(|i| item_parts(i, f)),
        Expr::Destructure(pattern, value, _) => {
            f(value);
            pattern_parts(pattern, f);
        }
        Expr::Match { subject, arms, .. } => {
            f(subject);
            for (conds, value) in arms {
                conds.iter().flatten().for_each(&mut *f);
                f(value);
            }
        }
        Expr::New { class: c, args, .. } => {
            class(c, f);
            args.iter().for_each(&mut *f);
        }
        Expr::Prop { base, name, .. } => {
            f(base);
            member(name, f);
        }
        Expr::MethodCall {
            base, name, args, ..
        } => {
            f(base);
            member(name, f);
            args.iter().for_each(&mut *f);
        }
        Expr::StaticProp { class: c, name, .. } | Expr::ClassConst { class: c, name, .. } => {
            class(c, f);
            member(name, f);
        }
        Expr::StaticCall {
            class: c,
            name,
            args,
            ..
        } => {
            class(c, f);
            member(name, f);
            args.iter().for_each(&mut *f);
        }
        Expr::ClassName(c, _) => class(c, f),
        Expr::InstanceOf(a, c, _) => {
            f(a);
            class(c, f);
        }
        Expr::Clone { subject, with, .. } => {
            f(subject);
            if let Some(w) = with {
                f(w);
            }
        }
    }
}

fn item_parts<'a, 's>(i: &'a Item<'s>, f: &mut impl FnMut(&'a Expr<'s>)) {
    if let Some(k) = &i.key {
        f(k);
    }
    f(&i.value);
}

/// The keys and places of a list, the lists inside it among them.
fn pattern_parts<'a, 's>(p: &'a Pattern<'s>, f: &mut impl FnMut(&'a Expr<'s>)) {
    let mut lists = vec![p];
    while let Some(p) = lists.pop() {
        for place in p.places.iter().flatten() {
            if let Some(k) = &place.key {
                f(k);
            }
            match &place.target {
                Target::Place(x) => f(x),
                Target::List(inner) => lists.push(inner),
            }
        }
    }
}

fn target_parts<'a, 's>(t: &'a AsValue<'s>, f: &mut impl FnMut(&'a Expr<'s>)) {
    match t {
        AsValue::Var(_) => {}
        AsValue::Named(x) | AsValue::Place(x) => f(x),
        AsValue::List(p) => pattern_parts(p, f),
    }
}

/// Each expression a statement holds directly, outside the statements it holds.
fn stmt_parts<'a, 's>(s: &'a Stmt<'s>, f: &mut impl FnMut(&'a Expr<'s>)) {
    match &s.kind {
        StmtKind::Html(_) | StmtKind::Break(_) | StmtKind::Continue(_) | StmtKind::Block(_) => {}
        StmtKind::Echo(xs) | StmtKind::Unset(xs) | StmtKind::Global(xs) => {
            xs.iter().for_each(&mut *f)
        }
        StmtKind::Expr(x) => f(x),
        StmtKind::Return(x) => x.iter().for_each(&mut *f),
        StmtKind::If { arms, .. } => arms.iter().for_each(|(c, _)| f(c)),
        StmtKind::While { cond, .. } | StmtKind::DoWhile { cond, .. } => f(cond),
        StmtKind::For {
            init, cond, step, ..
        } => init.iter().chain(cond).chain(step).for_each(&mut *f),
        StmtKind::Foreach {
            subject,
            key,
            value,
            ..
        } => {
            f(subject);
            if let Some(k) = key {
                target_parts(k, f);
            }
            target_parts(value, f);
        }
        StmtKind::Function(func) => func.params.iter().flat_map(|p| &p.default).for_each(f),
        StmtKind::Switch { subject, cases } => {
            f(subject);
            cases.iter().flat_map(|(c, _)| c).for_each(f);
        }
        StmtKind::Static(decls) => decls.iter().flat_map(|(_, x)| x).for_each(f),
        StmtKind::Class(c) => {
            for a in &c.attributes {
                a.args.iter().for_each(&mut *f);
            }
            for m in &c.members {
                match m {
                    Member::Property(p) => {
                        p.attributes.iter().flat_map(|a| &a.args).for_each(&mut *f);
                        p.items.iter().flat_map(|(_, x)| x).for_each(&mut *f);
                    }
                    Member::Const(k) => {
                        k.attributes.iter().flat_map(|a| &a.args).for_each(&mut *f);
                        k.items.iter().for_each(|(_, x)| f(x));
                    }
                    Member::Method(m) => {
                        m.attributes.iter().flat_map(|a| &a.args).for_each(&mut *f);
                        for p in &m.params {
                            p.attributes.iter().flat_map(|a| &a.args).for_each(&mut *f);
                            p.param.default.iter().for_each(&mut *f);
                        }
                    }
                    Member::Use(_) => {}
                    Member::Case { value, .. } => value.iter().for_each(&mut *f),
                }
            }
        }
        StmtKind::Try { .. } => {}
    }
}

/// Each statement a statement holds directly.
fn stmt_bodies<'a, 's>(s: &'a Stmt<'s>, f: &mut impl FnMut(&'a Stmt<'s>)) {
    let mut body = |b: &'a [Stmt<'s>]| b.iter().for_each(&mut *f);
    match &s.kind {
        StmtKind::If { arms, otherwise } => {
            arms.iter().for_each(|(_, b)| body(b));
            if let Some(b) = otherwise {
                body(b);
            }
        }
        StmtKind::While { body: b, .. }
        | StmtKind::DoWhile { body: b, .. }
        | StmtKind::For { body: b, .. }
        | StmtKind::Foreach { body: b, .. }
        | StmtKind::Block(b) => body(b),
        StmtKind::Function(func) => body(&func.body),
        StmtKind::Switch { cases, .. } => cases.iter().for_each(|(_, b)| body(b)),
        StmtKind::Class(c) => {
            for m in &c.members {
                if let Member::Method(m) = m
                    && let Some(b) = &m.body
                {
                    body(b);
                }
            }
        }
        StmtKind::Try {
            body: b,
            catches,
            finally,
        } => {
            body(b);
            catches.iter().for_each(|c| body(&c.body));
            if let Some(b) = finally {
                body(b);
            }
        }
        StmtKind::Html(_)
        | StmtKind::Echo(_)
        | StmtKind::Expr(_)
        | StmtKind::Break(_)
        | StmtKind::Continue(_)
        | StmtKind::Return(_)
        | StmtKind::Unset(_)
        | StmtKind::Static(_)
        | StmtKind::Global(_) => {}
    }
}

// ---------------------------------------------------------------------------------------------
// Letting an expression go

impl Drop for Expr<'_> {
    /// Takes the expressions this one holds out of it, and theirs out of them, onto a stack, so
    /// that each is let go holding nothing.
    fn drop(&mut self) {
        let mut held = Vec::new();
        take_parts(self, &mut held);
        while let Some(mut x) = held.pop() {
            take_parts(&mut x, &mut held);
        }
    }
}

/// Moves each expression `x` holds directly onto `out`, leaving null or nothing in its place.
fn take_parts<'s>(x: &mut Expr<'s>, out: &mut Vec<Expr<'s>>) {
    fn take<'s>(b: &mut Expr<'s>, out: &mut Vec<Expr<'s>>) {
        out.push(std::mem::replace(b, Expr::Null));
    }
    fn class<'s>(c: &mut ClassRef<'s>, out: &mut Vec<Expr<'s>>) {
        if let ClassRef::Dynamic(e) = c {
            take(e, out);
        }
    }
    fn member<'s>(m: &mut MemberName<'s>, out: &mut Vec<Expr<'s>>) {
        if let MemberName::Dynamic(e) = m {
            take(e, out);
        }
    }
    fn items<'s>(items: impl Iterator<Item = Item<'s>>, out: &mut Vec<Expr<'s>>) {
        for it in items {
            out.extend(it.key);
            out.push(it.value);
        }
    }
    match x {
        Expr::Null
        | Expr::Bool(_)
        | Expr::Int(_)
        | Expr::Float(_)
        | Expr::Str(_)
        | Expr::Var(..)
        | Expr::Dir
        | Expr::File
        | Expr::Line(_)
        | Expr::Refused { .. }
        | Expr::Constant(..)
        | Expr::Undefined(..)
        | Expr::Magic(..) => {}
        Expr::Interp(parts, _) => {
            for p in parts.drain(..) {
                if let Part::Expr(e) = p {
                    out.push(e);
                }
            }
        }
        Expr::VarVar(a, _)
        | Expr::Unary(_, a, _)
        | Expr::Cast(_, a, _)
        | Expr::Empty(a)
        | Expr::Include(_, a, _)
        | Expr::Print(a, _)
        | Expr::Throw(a, _)
        | Expr::ObjectCast(a, _)
        | Expr::IncDec { place: a, .. } => take(a, out),
        Expr::Dim(a, b, _) => {
            take(a, out);
            if let Some(b) = b {
                take(b, out);
            }
        }
        Expr::Call { args, .. } | Expr::Isset(args) => out.append(args),
        Expr::Bin(_, a, b, _)
        | Expr::Coalesce(a, b)
        | Expr::Assign(a, b, _)
        | Expr::AssignRef(a, b, _)
        | Expr::AssignOp(_, a, b, _)
        | Expr::AssignCoalesce(a, b, _) => {
            take(a, out);
            take(b, out);
        }
        Expr::Ternary(c, t, o) => {
            take(c, out);
            if let Some(t) = t {
                take(t, out);
            }
            take(o, out);
        }
        Expr::Array(list, _, _) => items(list.drain(..), out),
        Expr::List(list, _, _) => items(list.drain(..).flatten(), out),
        Expr::Destructure(pattern, value, _) => {
            take(value, out);
            let mut lists = vec![std::mem::take(&mut pattern.places)];
            while let Some(places) = lists.pop() {
                for place in places.into_iter().flatten() {
                    out.extend(place.key);
                    match place.target {
                        Target::Place(x) => out.push(x),
                        Target::List(inner) => lists.push(inner.places),
                    }
                }
            }
        }
        Expr::Match { subject, arms, .. } => {
            take(subject, out);
            for (conds, value) in arms.drain(..) {
                out.extend(conds.into_iter().flatten());
                out.push(value);
            }
        }
        Expr::New { class: c, args, .. } => {
            class(c, out);
            out.append(args);
        }
        Expr::Prop { base, name, .. } => {
            take(base, out);
            member(name, out);
        }
        Expr::MethodCall {
            base, name, args, ..
        } => {
            take(base, out);
            member(name, out);
            out.append(args);
        }
        Expr::StaticProp { class: c, name, .. } | Expr::ClassConst { class: c, name, .. } => {
            class(c, out);
            member(name, out);
        }
        Expr::StaticCall {
            class: c,
            name,
            args,
            ..
        } => {
            class(c, out);
            member(name, out);
            out.append(args);
        }
        Expr::ClassName(c, _) => class(c, out),
        Expr::InstanceOf(a, c, _) => {
            take(a, out);
            class(c, out);
        }
        Expr::Clone { subject, with, .. } => {
            take(subject, out);
            if let Some(w) = with {
                take(w, out);
            }
        }
    }
}
