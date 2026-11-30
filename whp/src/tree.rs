// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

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
        | Expr::ConstName { .. }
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
    let mut stack: Vec<(Node<'_, '_>, u64, u32)> = stmts
        .iter()
        .rev()
        .map(|s| (Node::Stmt(s), 0, s.line))
        .collect();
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

/// Every statement a page holds, wherever it stands, in the order the page writes them.
pub fn statements<'a, 's>(stmts: &'a [Stmt<'s>]) -> Vec<&'a Stmt<'s>> {
    let mut out = Vec::new();
    let mut stack: Vec<&'a Stmt<'s>> = stmts.iter().rev().collect();
    let mut inner = Vec::new();
    while let Some(s) = stack.pop() {
        out.push(s);
        stmt_bodies(s, &mut |b| inner.push(b));
        stack.extend(inner.drain(..).rev());
    }
    out
}

/// Whether a function's body yields: a `yield` or a `yield from` in it, outside the functions,
/// classes and closures it declares.
pub fn yields(stmts: &[Stmt<'_>]) -> bool {
    let mut stack: Vec<&Stmt<'_>> = stmts.iter().collect();
    let mut exprs: Vec<&Expr<'_>> = Vec::new();
    while let Some(s) = stack.pop() {
        if matches!(s.kind, StmtKind::Function(_) | StmtKind::Class(_)) {
            continue;
        }
        stmt_parts(s, &mut |x| exprs.push(x));
        stmt_bodies(s, &mut |b| stack.push(b));
        while let Some(x) = exprs.pop() {
            if matches!(x, Expr::Yield { .. } | Expr::YieldFrom(..)) {
                return true;
            }
            expr_parts(x, &mut |y| exprs.push(y));
        }
    }
    false
}

/// The closures and arrow functions a function's body holds, in no order, outside the functions
/// and classes it declares and outside the closures it holds themselves.
pub(crate) fn closures<'a, 's>(stmts: &'a [Stmt<'s>]) -> Vec<&'a crate::parse::Closure<'s>> {
    let mut stack: Vec<&Stmt<'_>> = stmts.iter().collect();
    let mut exprs: Vec<&Expr<'_>> = Vec::new();
    let mut out = Vec::new();
    while let Some(s) = stack.pop() {
        if matches!(s.kind, StmtKind::Function(_) | StmtKind::Class(_)) {
            continue;
        }
        stmt_parts(s, &mut |x| exprs.push(x));
        stmt_bodies(s, &mut |b| stack.push(b));
        while let Some(x) = exprs.pop() {
            if let Expr::Closure(c) = x {
                out.push(&**c);
            }
            expr_parts(x, &mut |y| exprs.push(y));
        }
    }
    out
}

/// The parts of a node with parts of their own, in no order.
fn children<'a, 's>(n: Node<'a, 's>, out: &mut Vec<Node<'a, 's>>) {
    match n {
        Node::Expr(e) => {
            expr_parts(e, &mut |c| out.push(Node::Expr(c)));
            if let Expr::Closure(c) = e {
                out.extend(c.body.iter().map(Node::Stmt));
            }
        }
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
        | Expr::ConstName { .. }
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
        | Expr::Spread(a, _)
        | Expr::Named { value: a, .. }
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
        // A closure's body is statements of its own, outside the expression's parts.
        Expr::Closure(c) => c.params.iter().flat_map(|p| &p.default).for_each(f),
        Expr::CallValue { callee, args, .. } => {
            f(callee);
            args.iter().for_each(&mut *f);
        }
        Expr::Fcc(_) => {}
        Expr::Yield { key, value, .. } => {
            if let Some(k) = key {
                f(k);
            }
            if let Some(v) = value {
                f(v);
            }
        }
        Expr::YieldFrom(a, _) => f(a),
        Expr::Pipe { value, call, .. } => {
            f(value);
            f(call);
        }
        Expr::Piped { .. } => {}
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
pub(crate) fn stmt_parts<'a, 's>(s: &'a Stmt<'s>, f: &mut impl FnMut(&'a Expr<'s>)) {
    match &s.kind {
        StmtKind::Html(_)
        | StmtKind::Break(_)
        | StmtKind::Continue(..)
        | StmtKind::Block(_)
        | StmtKind::Namespace { .. }
        | StmtKind::NamespaceEnd
        | StmtKind::Use(_) => {}
        StmtKind::Echo(xs) | StmtKind::Unset(xs) | StmtKind::Global(xs) => {
            xs.iter().for_each(&mut *f)
        }
        StmtKind::Expr(x) => f(x),
        StmtKind::Return(x, _) => x.iter().for_each(&mut *f),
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
        StmtKind::Const(items) => items.iter().for_each(|(_, x, _)| f(x)),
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
        StmtKind::Declare { directives, .. } => directives.iter().for_each(|d| f(&d.value)),
    }
}

/// Each statement a statement holds directly.
pub(crate) fn stmt_bodies<'a, 's>(s: &'a Stmt<'s>, f: &mut impl FnMut(&'a Stmt<'s>)) {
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
        | StmtKind::Block(b)
        | StmtKind::Declare { block: Some(b), .. } => body(b),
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
        | StmtKind::Continue(..)
        | StmtKind::Return(..)
        | StmtKind::Unset(_)
        | StmtKind::Static(_)
        | StmtKind::Global(_)
        | StmtKind::Const(_)
        | StmtKind::Namespace { .. }
        | StmtKind::NamespaceEnd
        | StmtKind::Use(_)
        | StmtKind::Declare { block: None, .. } => {}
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
        | Expr::ConstName { .. }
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
        | Expr::Spread(a, _)
        | Expr::Named { value: a, .. }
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
        Expr::Closure(_) | Expr::Fcc(_) => {}
        Expr::CallValue { callee, args, .. } => {
            take(callee, out);
            out.append(args);
        }
        Expr::Yield { key, value, .. } => {
            if let Some(k) = key {
                take(k, out);
            }
            if let Some(v) = value {
                take(v, out);
            }
        }
        Expr::YieldFrom(a, _) => take(a, out),
        Expr::Pipe { value, call, .. } => {
            take(value, out);
            take(call, out);
        }
        Expr::Piped { .. } => {}
    }
}

// ---------------------------------------------------------------------------------------------
// Superglobals

/// `$GLOBALS['name']`, at `line`: the request's variable a superglobal `$name` is.
pub fn superglobal<'s>(name: &'s [u8], line: u32) -> Expr<'s> {
    Expr::Dim(
        Box::new(Expr::Var(crate::compile::GLOBALS, line)),
        Some(Box::new(Expr::Str(name.to_vec()))),
        line,
    )
}

fn is_superglobal(name: &[u8]) -> bool {
    crate::compile::SUPERGLOBALS.contains(&name)
}

/// Writes every superglobal a page names as the request's variable it is, `$GLOBALS['name']`,
/// wherever it stands. A `global` of one binds nothing, and is left out; a `static` of one's name
/// is a local, a `catch` of one is written where it is compiled, and a parameter of one is
/// refused there.
pub fn superglobals_as_globals(stmts: &mut [Stmt<'_>]) {
    let mut bodies: Vec<&mut Stmt<'_>> = stmts.iter_mut().collect();
    let mut exprs = Vec::new();
    while let Some(s) = bodies.pop() {
        let line = s.line;
        match &mut s.kind {
            StmtKind::Global(xs) => {
                xs.retain(|x| !matches!(x, Expr::Var(name, _) if is_superglobal(name)));
            }
            StmtKind::Foreach { key, value, .. } => {
                for t in key.iter_mut().chain(std::iter::once(value)) {
                    if let AsValue::Var(name) = *t
                        && is_superglobal(name)
                    {
                        *t = AsValue::Place(superglobal(name, line));
                    }
                }
            }
            _ => {}
        }
        stmt_parts_mut(s, &mut exprs, &mut bodies);
        while let Some(x) = exprs.pop() {
            if let Expr::Var(name, line) = *x
                && is_superglobal(name)
            {
                *x = superglobal(name, line);
            }
            expr_parts_mut(x, &mut exprs, &mut bodies);
        }
    }
}

/// A statement or an expression, as [`each_mut`] gives it.
pub(crate) enum NodeMut<'a, 's> {
    Stmt(&'a mut Stmt<'s>),
    Expr(&'a mut Expr<'s>),
}

/// Each statement of `stmts`, wherever it stands, and each expression in them, given to `f`
/// before its parts: always in the same order.
pub(crate) fn each_mut<'s>(stmts: &mut [Stmt<'s>], f: &mut impl FnMut(NodeMut<'_, 's>)) {
    let mut bodies: Vec<&mut Stmt<'s>> = stmts.iter_mut().rev().collect();
    let mut exprs = Vec::new();
    while let Some(s) = bodies.pop() {
        f(NodeMut::Stmt(&mut *s));
        stmt_parts_mut(s, &mut exprs, &mut bodies);
        while let Some(x) = exprs.pop() {
            f(NodeMut::Expr(&mut *x));
            expr_parts_mut(x, &mut exprs, &mut bodies);
        }
    }
}

/// The expressions a `foreach`'s target holds, onto `out`.
fn target_mut<'a, 's>(t: &'a mut AsValue<'s>, out: &mut Vec<&'a mut Expr<'s>>) {
    match t {
        AsValue::Var(_) => {}
        AsValue::Named(x) | AsValue::Place(x) => out.push(x),
        AsValue::List(p) => pattern_parts_mut(p, out),
    }
}

/// Each expression a statement holds directly onto `out`, and each statement onto `bodies`.
fn stmt_parts_mut<'a, 's>(
    s: &'a mut Stmt<'s>,
    out: &mut Vec<&'a mut Expr<'s>>,
    bodies: &mut Vec<&'a mut Stmt<'s>>,
) {
    match &mut s.kind {
        StmtKind::Html(_)
        | StmtKind::Break(_)
        | StmtKind::Continue(..)
        | StmtKind::Namespace { .. }
        | StmtKind::NamespaceEnd
        | StmtKind::Use(_) => {}
        StmtKind::Echo(xs) | StmtKind::Unset(xs) | StmtKind::Global(xs) => {
            out.extend(xs.iter_mut())
        }
        StmtKind::Expr(x) => out.push(x),
        StmtKind::Return(x, _) => out.extend(x.iter_mut()),
        StmtKind::If { arms, otherwise } => {
            for (c, b) in arms {
                out.push(c);
                bodies.extend(b.iter_mut());
            }
            if let Some(b) = otherwise {
                bodies.extend(b.iter_mut());
            }
        }
        StmtKind::While { cond, body } | StmtKind::DoWhile { body, cond } => {
            out.push(cond);
            bodies.extend(body.iter_mut());
        }
        StmtKind::For {
            init,
            cond,
            step,
            body,
        } => {
            out.extend(
                init.iter_mut()
                    .chain(cond.iter_mut())
                    .chain(step.iter_mut()),
            );
            bodies.extend(body.iter_mut());
        }
        StmtKind::Foreach {
            subject,
            key,
            value,
            body,
            ..
        } => {
            out.push(subject);
            if let Some(k) = key {
                target_mut(k, out);
            }
            target_mut(value, out);
            bodies.extend(body.iter_mut());
        }
        StmtKind::Function(f) => {
            out.extend(f.params.iter_mut().filter_map(|p| p.default.as_mut()));
            bodies.extend(f.body.iter_mut());
        }
        StmtKind::Block(b) => bodies.extend(b.iter_mut()),
        StmtKind::Declare {
            directives, block, ..
        } => {
            out.extend(directives.iter_mut().map(|d| &mut d.value));
            bodies.extend(block.iter_mut().flatten());
        }
        StmtKind::Switch { subject, cases } => {
            out.push(subject);
            for (c, b) in cases {
                out.extend(c.iter_mut());
                bodies.extend(b.iter_mut());
            }
        }
        StmtKind::Static(decls) => out.extend(decls.iter_mut().filter_map(|(_, x)| x.as_mut())),
        StmtKind::Const(items) => out.extend(items.iter_mut().map(|(_, x, _)| x)),
        StmtKind::Class(c) => {
            for a in &mut c.attributes {
                out.extend(a.args.iter_mut());
            }
            for m in &mut c.members {
                match m {
                    Member::Property(p) => {
                        for a in &mut p.attributes {
                            out.extend(a.args.iter_mut());
                        }
                        out.extend(p.items.iter_mut().filter_map(|(_, x)| x.as_mut()));
                    }
                    Member::Const(k) => {
                        for a in &mut k.attributes {
                            out.extend(a.args.iter_mut());
                        }
                        out.extend(k.items.iter_mut().map(|(_, x)| x));
                    }
                    Member::Method(m) => {
                        for a in &mut m.attributes {
                            out.extend(a.args.iter_mut());
                        }
                        for p in &mut m.params {
                            for a in &mut p.attributes {
                                out.extend(a.args.iter_mut());
                            }
                            out.extend(p.param.default.as_mut());
                        }
                        if let Some(b) = &mut m.body {
                            bodies.extend(b.iter_mut());
                        }
                    }
                    Member::Use(_) => {}
                    Member::Case { value, .. } => out.extend(value.as_mut()),
                }
            }
        }
        StmtKind::Try {
            body,
            catches,
            finally,
        } => {
            bodies.extend(body.iter_mut());
            for c in catches {
                bodies.extend(c.body.iter_mut());
            }
            if let Some(b) = finally {
                bodies.extend(b.iter_mut());
            }
        }
    }
}

/// The keys and places of a list, the lists inside it among them, onto `out`.
fn pattern_parts_mut<'a, 's>(p: &'a mut Pattern<'s>, out: &mut Vec<&'a mut Expr<'s>>) {
    let mut lists = vec![p];
    while let Some(p) = lists.pop() {
        for place in p.places.iter_mut().flatten() {
            out.extend(place.key.as_mut());
            match &mut place.target {
                Target::Place(x) => out.push(x),
                Target::List(inner) => lists.push(inner),
            }
        }
    }
}

/// Each expression an expression holds directly, onto `out`, and the statements of a closure's
/// body onto `bodies`.
fn expr_parts_mut<'a, 's>(
    x: &'a mut Expr<'s>,
    out: &mut Vec<&'a mut Expr<'s>>,
    bodies: &mut Vec<&'a mut Stmt<'s>>,
) {
    fn class<'a, 's>(c: &'a mut ClassRef<'s>, out: &mut Vec<&'a mut Expr<'s>>) {
        if let ClassRef::Dynamic(e) = c {
            out.push(e)
        }
    }
    fn member<'a, 's>(m: &'a mut MemberName<'s>, out: &mut Vec<&'a mut Expr<'s>>) {
        if let MemberName::Dynamic(e) = m {
            out.push(e)
        }
    }
    fn item<'a, 's>(i: &'a mut Item<'s>, out: &mut Vec<&'a mut Expr<'s>>) {
        out.extend(i.key.as_mut());
        out.push(&mut i.value);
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
        | Expr::ConstName { .. }
        | Expr::Magic(..) => {}
        Expr::Interp(parts, _) => {
            for p in parts {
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
        | Expr::Spread(a, _)
        | Expr::Named { value: a, .. }
        | Expr::Throw(a, _)
        | Expr::ObjectCast(a, _)
        | Expr::IncDec { place: a, .. } => out.push(a),
        Expr::Dim(a, b, _) => {
            out.push(a);
            out.extend(b.as_deref_mut());
        }
        Expr::Call { args, .. } | Expr::Isset(args) => out.extend(args.iter_mut()),
        Expr::Bin(_, a, b, _)
        | Expr::Coalesce(a, b)
        | Expr::Assign(a, b, _)
        | Expr::AssignRef(a, b, _)
        | Expr::AssignOp(_, a, b, _)
        | Expr::AssignCoalesce(a, b, _) => {
            out.push(a);
            out.push(b);
        }
        Expr::Ternary(c, t, o) => {
            out.push(c);
            out.extend(t.as_deref_mut());
            out.push(o);
        }
        Expr::Array(items, _, _) => items.iter_mut().for_each(|i| item(i, out)),
        Expr::List(items, _, _) => items.iter_mut().flatten().for_each(|i| item(i, out)),
        Expr::Destructure(pattern, value, _) => {
            out.push(value);
            pattern_parts_mut(pattern, out);
        }
        Expr::Match { subject, arms, .. } => {
            out.push(subject);
            for (conds, value) in arms {
                out.extend(conds.iter_mut().flatten());
                out.push(value);
            }
        }
        Expr::New { class: c, args, .. } => {
            class(c, out);
            out.extend(args.iter_mut());
        }
        Expr::Prop { base, name, .. } => {
            out.push(base);
            member(name, out);
        }
        Expr::MethodCall {
            base, name, args, ..
        } => {
            out.push(base);
            member(name, out);
            out.extend(args.iter_mut());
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
            out.extend(args.iter_mut());
        }
        Expr::ClassName(c, _) => class(c, out),
        Expr::InstanceOf(a, c, _) => {
            out.push(a);
            class(c, out);
        }
        Expr::Clone { subject, with, .. } => {
            out.push(subject);
            out.extend(with.as_deref_mut());
        }
        Expr::Closure(c) => {
            let c = &mut **c;
            out.extend(c.params.iter_mut().filter_map(|p| p.default.as_mut()));
            bodies.extend(c.body.iter_mut());
        }
        Expr::CallValue { callee, args, .. } => {
            out.push(callee);
            out.extend(args.iter_mut());
        }
        Expr::Fcc(_) => {}
        Expr::Yield { key, value, .. } => {
            out.extend(key.as_deref_mut());
            out.extend(value.as_deref_mut());
        }
        Expr::YieldFrom(a, _) => out.push(a),
        Expr::Pipe { value, call, .. } => {
            out.push(value);
            out.push(call);
        }
        Expr::Piped { .. } => {}
    }
}
