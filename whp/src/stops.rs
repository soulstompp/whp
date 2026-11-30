// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The errors that stop a page as PHP reads or compiles it, read off the page's tree before whp
//! compiles it: each with PHP's own words and line. What PHP rejects as it reads the page's
//! grammar stops it before anything it compiles; what it rejects as it compiles, in the order
//! the page writes it. The page gives the first and runs none of its code.

use std::collections::HashMap;

use crate::Compiled;
use crate::parse::{
    Class, ClassKind, ClassRef, Expr, Form, Member, MemberName, Stmt, StmtKind, TraitRule,
    TypeDecl, UseKind,
};
use crate::said::Stop;

/// What whp meets in `__halt_compiler()` at the page's top level.
const HALT: &str = "__halt_compiler(), which whp does not run yet";

/// The type names a type declaration writes unqualified only, as PHP names them.
const UNQUALIFIED: &[&[u8]] = &[
    b"int",
    b"float",
    b"bool",
    b"string",
    b"true",
    b"false",
    b"null",
    b"void",
    b"iterable",
    b"object",
    b"mixed",
    b"never",
    b"static",
];

/// What the tree of a page holds that stops it, read before its names are made full: what PHP
/// rejects as it reads it, what it rejects as it compiles it, and what whp does not run that
/// would come before them.
#[derive(Default)]
pub(crate) struct Found {
    pub(crate) reading: Vec<Stop>,
    pub(crate) compiling: Vec<Stop>,
    pub(crate) refused: Vec<(&'static str, u32)>,
}

impl Found {
    fn compile(&mut self, text: impl Into<Vec<u8>>, line: u32) {
        self.compiling.push(Stop {
            how: Compiled::Traced,
            text: text.into(),
            line,
        });
    }

    fn read(&mut self, how: Compiled, text: impl Into<Vec<u8>>, line: u32) {
        self.reading.push(Stop {
            how,
            text: text.into(),
            line,
        });
    }
}

/// Where a statement or an expression stands: the namespace its block declares, the class
/// whose method holds it, whether it stands inside anything but the page's top level, the
/// function whose statics it declares, the line of the braced namespace it stands in, and
/// whether it is part of a constant expression.
#[derive(Clone, Copy)]
struct Ctx<'a, 's> {
    ns: &'s [u8],
    class: Option<&'a Class<'s>>,
    nested: bool,
    scope: usize,
    braced: Option<u32>,
    /// Whether it stands in a constant expression.
    konst: bool,
}

enum Node<'a, 's> {
    Stmt(&'a Stmt<'s>, Ctx<'a, 's>),
    Expr(&'a Expr<'s>, Ctx<'a, 's>),
}

/// The type a value written as `e` has as PHP compiles it, where it is constant: PHP's name for
/// it, and whether `e` is a number written as one.
fn constant(e: &Expr<'_>) -> Option<(&'static str, bool)> {
    folded(e).map(|(t, number, _)| (t, number))
}

/// What [`constant`] gives for `e`, with the int a constant expression of ints gives where it
/// stays an int. A chain along its first operands, however long, is followed on a stack of its
/// own, not the thread's; each part else nests no deeper than the page's code.
fn folded(e: &Expr<'_>) -> Option<(&'static str, bool, Option<i64>)> {
    use crate::parse::BinOp;
    let mut chain = Vec::new();
    let mut at = e;
    while let Expr::Bin(op, a, b, _) = at {
        chain.push((*op, &**b));
        at = a;
    }
    let mut made = first_folded(at)?;
    for (op, b) in chain.into_iter().rev() {
        let ((ta, _, na), (tb, _, nb)) = (made, folded(b)?);
        let n = na.zip(nb).and_then(|(x, y)| match op {
            BinOp::Add => x.checked_add(y),
            BinOp::Sub => x.checked_sub(y),
            BinOp::Mul => x.checked_mul(y),
            _ => None,
        });
        made = match op {
            BinOp::Concat if ta != "array" && tb != "array" => ("string", false, None),
            BinOp::Add | BinOp::Sub | BinOp::Mul if n.is_some() => ("int", false, n),
            BinOp::Add | BinOp::Sub | BinOp::Mul => match (ta, tb) {
                ("float", "int" | "float") | ("int", "float") => ("float", false, None),
                _ => return None,
            },
            _ => return None,
        };
    }
    Some(made)
}

/// What [`folded`] gives for `e`, the first operand at the end of a chain: no operator.
fn first_folded(e: &Expr<'_>) -> Option<(&'static str, bool, Option<i64>)> {
    use crate::parse::UnOp;
    Some(match e {
        Expr::Int(n) => ("int", true, Some(*n)),
        Expr::Float(_) => ("float", true, None),
        Expr::Bool(true) => ("true", false, None),
        Expr::Bool(false) => ("false", false, None),
        Expr::Null => ("null", false, None),
        Expr::Str(_) => ("string", false, None),
        Expr::Array(items, _, _) => {
            let all = items.iter().all(|i| {
                i.by_ref.is_none()
                    && constant(&i.value).is_some()
                    && i.key.as_ref().is_none_or(|k| constant(k).is_some())
            });
            if !all {
                return None;
            }
            ("array", false, None)
        }
        Expr::Unary(op @ (UnOp::Neg | UnOp::Plus), a, _) => {
            let (t, _, n) = folded(a)?;
            let n = match op {
                UnOp::Neg => n.and_then(i64::checked_neg),
                _ => n,
            };
            match t {
                "int" if n.is_some() => ("int", false, n),
                "float" => ("float", false, None),
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// Whether `e`, written on the right of a list that binds by reference, is a place PHP can bind
/// to, or a call whose answer it binds when the page runs.
fn referenceable(e: &Expr<'_>) -> bool {
    matches!(
        e,
        Expr::Var(..)
            | Expr::VarVar(..)
            | Expr::Dim(..)
            | Expr::Prop { .. }
            | Expr::StaticProp { .. }
            | Expr::Call { .. }
            | Expr::MethodCall { .. }
            | Expr::StaticCall { .. }
            | Expr::CallValue { .. }
            | Expr::Assign(..)
            | Expr::AssignRef(..)
            | Expr::Destructure(..)
            | Expr::Ternary(..)
            | Expr::Coalesce(..)
            | Expr::Yield { .. }
            | Expr::YieldFrom(..)
            | Expr::Include(..)
            | Expr::Match { .. }
            | Expr::New { .. }
            | Expr::Clone { .. }
            | Expr::Refused { .. }
    )
}

/// A name the full name of a class `c` declares in namespace `ns`.
fn class_name(ns: &[u8], c: &Class<'_>) -> Vec<u8> {
    match ns.is_empty() {
        true => c.name.to_vec(),
        false => [ns, b"\\", c.name].concat(),
    }
}

/// What PHP rejects in a type as written: a name of its own types qualified, a name it reserves
/// as a type's last part, `self`, `parent` or `static` in an intersection where no class is
/// known as it compiles.
fn written_type(t: &TypeDecl<'_>, class: Option<&Class<'_>>, found: &mut Found) {
    let reserved = |s: &[u8]| {
        let last = s
            .rsplit(|&b| b == b'\\')
            .next()
            .unwrap_or(s)
            .to_ascii_lowercase();
        UNQUALIFIED.contains(&&last[..]) || last == b"array"
    };
    for n in &t.names {
        let text = n.text;
        let lower = text.to_ascii_lowercase();
        let say = |what: String| what.into_bytes();
        if let Some(r) = text.strip_prefix(b"\\") {
            let low = r.to_ascii_lowercase();
            if !r.contains(&b'\\') {
                if matches!(&low[..], b"self" | b"parent") {
                    let what = format!(
                        "'\\{}' is an invalid class name",
                        String::from_utf8_lossy(r)
                    );
                    found.compile(say(what), t.line);
                } else if UNQUALIFIED.contains(&&low[..]) {
                    let what = format!(
                        "Type declaration '{}' must be unqualified",
                        String::from_utf8_lossy(&low)
                    );
                    found.compile(say(what), t.line);
                } else if low == b"array" {
                    found.compile(
                        &b"Cannot use \"array\" as a type name as it is reserved"[..],
                        t.line,
                    );
                }
            } else if reserved(r) {
                let what = format!(
                    "Cannot use \"{}\" as a type name as it is reserved",
                    String::from_utf8_lossy(r)
                );
                found.compile(say(what), t.line);
            }
        } else if lower.starts_with(b"namespace\\") {
            let r = &lower[b"namespace\\".len()..];
            if !r.contains(&b'\\') && UNQUALIFIED.contains(&r) {
                let what = format!(
                    "Type declaration '{}' must be unqualified",
                    String::from_utf8_lossy(r)
                );
                found.compile(say(what), t.line);
            }
        } else if !n.plain {
            if reserved(text) {
                let what = format!(
                    "Cannot use \"{}\" as a type name as it is reserved",
                    String::from_utf8_lossy(text)
                );
                found.compile(say(what), t.line);
            }
        } else if n.group != 0 {
            let in_trait = class.is_some_and(|c| c.kind == ClassKind::Trait);
            if lower == b"static" || (in_trait && matches!(&lower[..], b"self" | b"parent")) {
                let what = format!(
                    "Type {} cannot be part of an intersection type",
                    String::from_utf8_lossy(text)
                );
                found.compile(say(what), t.line);
            }
        }
    }
}

/// Whether a declared type `t` takes a value of PHP's type `kind`: it names it, or `mixed`, or
/// `iterable` for an array.
fn takes(t: &TypeDecl<'_>, kind: &[u8]) -> bool {
    t.names.iter().any(|n| {
        let lower = n.text.to_ascii_lowercase();
        n.plain
            && n.group == 0
            && (lower == kind || lower == b"mixed" || (kind == b"array" && lower == b"iterable"))
    })
}

/// What PHP rejects in a magic method's declared types as it compiles class `c`, named `named`.
fn magic(c: &Class<'_>, named: &[u8], found: &mut Found) {
    for m in &c.members {
        let Member::Method(m) = m else {
            continue;
        };
        let lower = m.name.to_ascii_lowercase();
        let wants: &[&[u8]] = match &lower[..] {
            b"__get" | b"__isset" | b"__unset" | b"__set" => &[b"string"],
            b"__call" | b"__callstatic" => &[b"string", b"array"],
            _ => &[],
        };
        for (n, want) in wants.iter().enumerate() {
            let Some(p) = m.params.get(n) else {
                break;
            };
            if let Some(t) = &p.param.ty
                && !takes(t, want)
            {
                let what = [
                    named,
                    b"::",
                    m.name,
                    format!("(): Parameter #{} ($", n + 1).as_bytes(),
                    p.param.name.strip_prefix(b"$").unwrap_or(p.param.name),
                    b") must be of type ",
                    want,
                    b" when declared",
                ]
                .concat();
                found.compile(what, m.line);
                break;
            }
        }
        if lower == b"__debuginfo"
            && let Some(t) = &m.returns
            && !t.names.iter().all(|n| {
                n.plain
                    && n.group == 0
                    && matches!(&n.text.to_ascii_lowercase()[..], b"array" | b"null")
            })
        {
            let what = [
                named,
                b"::",
                m.name,
                b"(): Return type must be ?array when declared",
            ]
            .concat();
            found.compile(what, m.line);
        }
    }
}

/// What stops the page in its tree as written, its names not yet made full.
pub(crate) fn written(stmts: &[Stmt<'_>]) -> Found {
    let mut found = Found::default();
    let mut ns: &[u8] = b"";
    let mut braced = None;
    let mut scopes = 1usize;
    let mut statics: HashMap<usize, Vec<&[u8]>> = HashMap::new();
    let mut consts: Vec<&[u8]> = Vec::new();
    for top in stmts {
        match &top.kind {
            StmtKind::Namespace { name, braced: b } => {
                ns = name.unwrap_or(b"");
                braced = b.then_some(top.line);
                consts.clear();
                continue;
            }
            StmtKind::NamespaceEnd => {
                (ns, braced) = (b"", None);
                consts.clear();
                continue;
            }
            // A constant the global namespace declares takes its name there; one a namespace
            // declares, its namespaced name, which no import's name is.
            StmtKind::Const(items) if ns.is_empty() => {
                consts.extend(items.iter().map(|(n, _, _)| *n))
            }
            StmtKind::Use(imports) => {
                for i in imports.iter().filter(|i| i.kind == UseKind::Const) {
                    let alias = i.alias_or_last();
                    if consts.contains(&alias) {
                        let what = [
                            &b"Cannot use const "[..],
                            &i.target(),
                            b" as ",
                            alias,
                            b" because the name is already in use",
                        ]
                        .concat();
                        found.compile(what, i.line);
                    }
                }
            }
            _ => {}
        }
        let ctx = Ctx {
            ns,
            class: None,
            nested: false,
            scope: 0,
            braced,
            konst: false,
        };
        let mut stack = vec![Node::Stmt(top, ctx)];
        while let Some(node) = stack.pop() {
            match node {
                Node::Stmt(s, ctx) => {
                    statement(s, ctx, &mut found, &mut statics);
                    let inner = Ctx {
                        nested: true,
                        ..ctx
                    };
                    let mut bodies: Vec<Node<'_, '_>> = Vec::new();
                    match &s.kind {
                        StmtKind::Function(f) => {
                            scopes += 1;
                            let c = Ctx {
                                class: None,
                                scope: scopes,
                                ..inner
                            };
                            bodies.extend(f.body.iter().map(|b| Node::Stmt(b, c)));
                        }
                        StmtKind::Class(c) => {
                            for m in &c.members {
                                if let Member::Method(m) = m
                                    && let Some(b) = &m.body
                                {
                                    scopes += 1;
                                    let cx = Ctx {
                                        class: Some(c),
                                        scope: scopes,
                                        ..inner
                                    };
                                    bodies.extend(b.iter().map(|b| Node::Stmt(b, cx)));
                                }
                            }
                        }
                        _ => {
                            crate::tree::stmt_bodies(s, &mut |b| bodies.push(Node::Stmt(b, inner)))
                        }
                    }
                    let mut exprs: Vec<Node<'_, '_>> = Vec::new();
                    // A constant's value, a default, a static's start and a directive's value
                    // are constant expressions, which PHP reads by rules of their own.
                    let konst = matches!(
                        s.kind,
                        StmtKind::Const(_)
                            | StmtKind::Static(_)
                            | StmtKind::Class(_)
                            | StmtKind::Function(_)
                            | StmtKind::Declare { .. }
                    );
                    let at = Ctx { konst, ..ctx };
                    crate::tree::stmt_parts(s, &mut |x| exprs.push(Node::Expr(x, at)));
                    // The page's order: the statement's own expressions, then its bodies.
                    stack.extend(bodies.into_iter().rev());
                    stack.extend(exprs.into_iter().rev());
                }
                Node::Expr(x, ctx) => {
                    expression(x, ctx, &mut found);
                    let mut parts: Vec<Node<'_, '_>> = Vec::new();
                    if let Expr::Closure(c) = x {
                        scopes += 1;
                        let names = statics.entry(scopes).or_default();
                        names.extend(c.uses.iter().map(|u| u.name));
                        let cx = Ctx {
                            nested: true,
                            scope: scopes,
                            konst: false,
                            ..ctx
                        };
                        parts.extend(c.body.iter().map(|b| Node::Stmt(b, cx)));
                    }
                    // A closure's parts are its defaults.
                    let at = Ctx {
                        konst: ctx.konst || matches!(x, Expr::Closure(_)),
                        ..ctx
                    };
                    crate::tree::expr_parts(x, &mut |y| parts.push(Node::Expr(y, at)));
                    stack.extend(parts.into_iter().rev());
                }
            }
        }
    }
    found
}

/// What PHP rejects in statement `s`, standing where `ctx` says.
fn statement<'a, 's>(
    s: &'a Stmt<'s>,
    ctx: Ctx<'a, 's>,
    found: &mut Found,
    statics: &mut HashMap<usize, Vec<&'s [u8]>>,
) {
    match &s.kind {
        StmtKind::Expr(Expr::Call {
            name,
            form: Form::Unqualified,
            args,
            ..
        }) if args.is_empty() && name.eq_ignore_ascii_case(b"__halt_compiler") => {
            if ctx.nested {
                found.read(
                    Compiled::Untraced,
                    &b"__HALT_COMPILER() can only be used from the outermost scope"[..],
                    s.line,
                );
            } else if let Some(open) = ctx.braced {
                found.read(
                    Compiled::Parse,
                    format!("Unclosed '{{' on line {open}"),
                    s.line,
                );
            } else {
                found.refused.push((HALT, s.line));
            }
        }
        StmtKind::Function(f) => {
            if !ctx.ns.is_empty() && f.name.eq_ignore_ascii_case(b"assert") {
                found.compile(
                    &b"Defining a custom assert() function is not allowed, as the function has special semantics"[..],
                    s.line,
                );
            }
            for t in f.params.iter().flat_map(|p| &p.ty).chain(&f.returns) {
                written_type(t, None, found);
            }
        }
        StmtKind::Static(decls) => {
            let names = statics.entry(ctx.scope).or_default();
            for (n, _) in decls {
                if names.contains(n) {
                    let what = [&b"Duplicate declaration of static variable $"[..], n].concat();
                    found.compile(what, s.line);
                } else {
                    names.push(n);
                }
            }
        }
        StmtKind::Declare { directives, .. } => {
            for d in directives {
                if d.name.eq_ignore_ascii_case(b"ticks")
                    && !matches!(d.value, Expr::Int(_) | Expr::Float(_) | Expr::Str(_))
                {
                    found.compile(&b"declare(ticks) value must be a literal"[..], d.line);
                }
            }
        }
        StmtKind::Class(c) => class(c, ctx, found),
        _ => {}
    }
}

/// What PHP rejects in class `c` as written: a name it reserves as its parent or an interface,
/// a magic method's types, its types, its traits' aliases.
fn class<'a, 's>(c: &'a Class<'s>, ctx: Ctx<'a, 's>, found: &mut Found) {
    let reserved =
        |n: &[u8]| matches!(&n.to_ascii_lowercase()[..], b"self" | b"parent" | b"static");
    let as_class = c.kind != ClassKind::Interface;
    for n in &c.extends {
        if reserved(n) {
            let kind = if as_class { "class" } else { "interface" };
            let what = format!(
                "Cannot use \"{}\" as {kind} name, as it is reserved",
                String::from_utf8_lossy(n)
            );
            found.compile(what, c.line);
        }
    }
    for n in &c.implements {
        if reserved(n) {
            let what = format!(
                "Cannot use \"{}\" as interface name, as it is reserved",
                String::from_utf8_lossy(n)
            );
            found.compile(what, c.line);
        }
    }
    magic(c, &class_name(ctx.ns, c), found);
    for m in &c.members {
        match m {
            Member::Method(m) => {
                for t in m.params.iter().flat_map(|p| &p.param.ty).chain(&m.returns) {
                    written_type(t, Some(c), found);
                }
            }
            Member::Property(p) => {
                if let Some(t) = &p.ty {
                    written_type(t, Some(c), found);
                }
            }
            Member::Use(u) => {
                for r in &u.rules {
                    let TraitRule::Alias {
                        modifier: Some((k, line)),
                        ..
                    } = r
                    else {
                        continue;
                    };
                    use crate::lex::Kw;
                    match k {
                        Kw::Readonly => found.read(
                            Compiled::Untraced,
                            &b"Cannot use the readonly modifier on a method"[..],
                            *line,
                        ),
                        Kw::Final => {}
                        _ => {
                            let what = format!(
                                "Cannot use \"{}\" as method modifier in trait alias",
                                k.text()
                            );
                            found.compile(what, u.line);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// Whether a call of `name`, written as `form` in a block of namespace `ns`, with `args`, is one
/// of PHP's built-ins it compiles as no call (`strlen($s)`, `is_int($v)`, …): its result is no
/// function's, and PHP rejects it where a variable is written or passed by reference.
pub(crate) fn uncalled_builtin(name: &[u8], form: Form, args: &[Expr<'_>], ns: &[u8]) -> bool {
    const ONE: &[&[u8]] = &[
        b"boolval",
        b"count",
        b"sizeof",
        b"defined",
        b"doubleval",
        b"floatval",
        b"intval",
        b"strval",
        b"gettype",
        b"is_array",
        b"is_bool",
        b"is_double",
        b"is_float",
        b"is_int",
        b"is_integer",
        b"is_long",
        b"is_null",
        b"is_object",
        b"is_resource",
        b"is_scalar",
        b"is_string",
        b"strlen",
        b"get_class",
    ];
    if !(form == Form::Fully || (form == Form::Unqualified && ns.is_empty())) {
        return false;
    }
    if args
        .iter()
        .any(|a| matches!(a, Expr::Spread(..) | Expr::Named { .. } | Expr::Fcc(_)))
    {
        return false;
    }
    let key = name.to_ascii_lowercase();
    match args.len() {
        0 => matches!(&key[..], b"get_class" | b"get_called_class"),
        1 => ONE.contains(&&key[..]),
        2 => key == b"array_key_exists",
        _ => false,
    }
}

/// What PHP rejects in expression `x`, standing where `ctx` says.
fn expression<'a, 's>(x: &'a Expr<'s>, ctx: Ctx<'a, 's>, found: &mut Found) {
    let not_a_string = |e: &Expr<'_>| constant(e).is_some_and(|(t, _)| t != "string");
    match x {
        Expr::MethodCall { name, line, .. } | Expr::StaticCall { name, line, .. } if matches!(name, MemberName::Dynamic(e) if not_a_string(e)) =>
        {
            found.compile(&b"Method name must be a string"[..], *line);
        }
        _ => {}
    }
    match x {
        // A constant expression's classes PHP reads by rules of its own.
        Expr::New { .. }
        | Expr::StaticProp { .. }
        | Expr::StaticCall { .. }
        | Expr::ClassConst { .. }
        | Expr::ClassName(..)
            if ctx.konst => {}
        Expr::New { class, line, .. }
        | Expr::StaticProp { class, line, .. }
        | Expr::StaticCall { class, line, .. }
        | Expr::ClassConst { class, line, .. }
            if matches!(class, ClassRef::Dynamic(e) if not_a_string(e)) =>
        {
            found.compile(&b"Illegal class name"[..], *line);
        }
        Expr::ClassName(ClassRef::Dynamic(e), line) => match constant(e) {
            Some((_, true)) => found.compile(&b"Illegal class name"[..], *line),
            Some((t, false)) if t != "string" => {
                found.compile(format!("Cannot use \"::class\" on {t}"), *line);
            }
            _ => {}
        },
        Expr::MethodCall {
            base,
            args,
            nullsafe,
            line,
            ..
        } if matches!(args[..], [Expr::Fcc(_)]) && (*nullsafe || base.nullsafe_chain()) => {
            found.compile(
                &b"Cannot combine nullsafe operator with Closure creation"[..],
                *line,
            );
        }
        Expr::AssignRef(_, value, _) if matches!(&**value, Expr::Call { name, form, args, .. } if uncalled_builtin(name, *form, args, ctx.ns)) =>
        {
            let Expr::Call { line, ends, .. } = &**value else {
                unreachable!("a call")
            };
            found.compile(
                &b"Cannot use result of built-in function in write context"[..],
                (*ends).max(*line),
            );
        }
        Expr::Destructure(p, value, line) if p.has_ref() && !referenceable(value) => {
            found.compile(
                &b"Cannot assign reference to non referenceable value"[..],
                *line,
            );
        }
        Expr::Closure(c) => {
            for t in c.params.iter().flat_map(|p| &p.ty).chain(&c.returns) {
                written_type(t, ctx.class, found);
            }
            // What PHP rejects in the closure's `use`, each on the line PHP names.
            for (n, u) in c.uses.iter().enumerate() {
                let name = String::from_utf8_lossy(u.name);
                let (text, line) = if u.name == b"this" {
                    ("Cannot use $this as lexical variable".to_string(), c.line)
                } else if u.name == b"GLOBALS" || crate::compile::SUPERGLOBALS.contains(&u.name) {
                    (
                        "Cannot use auto-global as lexical variable".to_string(),
                        c.line,
                    )
                } else if c.params.iter().any(|p| p.name == u.name) {
                    // PHP names the line of the last parameter.
                    let last = c.params.last().map_or(c.line, |p| p.line);
                    (
                        format!("Cannot use lexical variable ${name} as a parameter name"),
                        last,
                    )
                } else if let Some(d) = c.uses[..n].iter().find(|d| d.name == u.name) {
                    (format!("Cannot use variable ${name} twice"), d.line)
                } else {
                    continue;
                };
                found.compile(text.into_bytes(), line);
                break;
            }
        }
        _ => {}
    }
}

/// What stops the page in its tree once its names are full: an attribute applied where PHP
/// rejects it, and a type naming one class twice or an intersection beside a wider one.
pub(crate) fn resolved(stmts: &[Stmt<'_>]) -> Vec<Stop> {
    let mut found = Found::default();
    for c in crate::tree::classes(stmts) {
        let dynamic = c.attributes.iter().any(|a| {
            a.name
                .strip_prefix(b"\\")
                .unwrap_or(a.name)
                .eq_ignore_ascii_case(b"AllowDynamicProperties")
        });
        let kind = match c.kind {
            ClassKind::Enum => Some("enum"),
            ClassKind::Interface => Some("interface"),
            ClassKind::Trait => Some("trait"),
            ClassKind::Class if c.modifiers.is_readonly => Some("readonly class"),
            ClassKind::Class => None,
        };
        if dynamic && let Some(kind) = kind {
            let what = format!(
                "Cannot apply #[\\AllowDynamicProperties] to {kind} {}",
                String::from_utf8_lossy(c.name)
            );
            found.compile(what, c.line);
        }
        for m in &c.members {
            if let Member::Method(m) = m {
                for t in m.params.iter().flat_map(|p| &p.param.ty).chain(&m.returns) {
                    redundant(t, &mut found);
                }
            }
        }
    }
    for s in crate::tree::statements(stmts) {
        if let StmtKind::Function(f) = &s.kind {
            for t in f.params.iter().flat_map(|p| &p.ty).chain(&f.returns) {
                redundant(t, &mut found);
            }
        }
    }
    found.compiling
}

/// What PHP rejects in a type whose names are full: an intersection naming one class twice, two
/// intersections of the same classes, an intersection beside a narrower one.
fn redundant(t: &TypeDecl<'_>, found: &mut Found) {
    let shown = |n: &[u8]| n.strip_prefix(b"\\").unwrap_or(n).to_vec();
    let key = |n: &[u8]| shown(n).to_ascii_lowercase();
    let mut groups: Vec<Vec<&[u8]>> = Vec::new();
    let mut at = 0;
    while at < t.names.len() {
        let g = t.names[at].group;
        if g == 0 {
            at += 1;
            continue;
        }
        let mut group: Vec<&[u8]> = Vec::new();
        while at < t.names.len() && t.names[at].group == g {
            let n = t.names[at].text;
            if group.iter().any(|h| key(h) == key(n)) {
                let what = [&b"Duplicate type "[..], &shown(n), b" is redundant"].concat();
                found.compile(what, t.line);
                return;
            }
            group.push(n);
            at += 1;
        }
        groups.push(group);
    }
    let joined = |g: &[&[u8]]| g.iter().map(|n| shown(n)).collect::<Vec<_>>().join(&b'&');
    let within = |a: &[&[u8]], b: &[&[u8]]| a.iter().all(|n| b.iter().any(|m| key(m) == key(n)));
    for (i, g) in groups.iter().enumerate() {
        for h in &groups[..i] {
            let what = match (within(g, h), within(h, g)) {
                (true, true) => [
                    &b"Type "[..],
                    &joined(g),
                    b" is redundant with type ",
                    &joined(h),
                ]
                .concat(),
                (false, true) => [
                    &b"Type "[..],
                    &joined(g),
                    b" is redundant as it is more restrictive than type ",
                    &joined(h),
                ]
                .concat(),
                (true, false) => [
                    &b"Type "[..],
                    &joined(h),
                    b" is redundant as it is more restrictive than type ",
                    &joined(g),
                ]
                .concat(),
                (false, false) => continue,
            };
            found.compile(what, t.line);
            return;
        }
    }
}
