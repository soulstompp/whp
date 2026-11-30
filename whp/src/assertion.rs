// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The description PHP gives an `assert()` written with none: the call as PHP writes it back from
//! what it read. Every expression is in PHP's own spelling: spaces around its operators, a string
//! quoted as PHP quotes it, a float as `echo` writes it with `.0` where it reads as whole,
//! constants and names as written, and parentheses only where PHP's own writing puts them. What
//! PHP writes back otherwise than whp has read is named instead.

use crate::lex::Magic;
use crate::parse::{
    BinOp, CastTo, ClassRef, Expr, Form, Item, ListPlace, MemberName, Part, Pattern, Target, UnOp,
};

/// How tightly each kind of expression holds together as PHP writes it back: one written inside
/// another that holds tighter is put in parentheses.
mod hold {
    pub const ASSIGN: u8 = 41;
    pub const TERNARY: u8 = 42;
    pub const COALESCE: u8 = 45;
    pub const XOR: u8 = 40;
    pub const OR: u8 = 50;
    pub const AND: u8 = 60;
    pub const BIT_OR: u8 = 80;
    pub const BIT_XOR: u8 = 90;
    pub const BIT_AND: u8 = 100;
    pub const EQUALITY: u8 = 110;
    pub const COMPARISON: u8 = 120;
    pub const CONCAT: u8 = 130;
    pub const SHIFT: u8 = 140;
    pub const ADD: u8 = 150;
    pub const MUL: u8 = 160;
    pub const UNARY: u8 = 170;
    pub const POW: u8 = 180;
    /// What an element's base must hold to stand without parentheses: no operator does.
    pub const DIM_BASE: u8 = 200;
    /// A name, a literal, a call, a member: never in parentheses.
    pub const PRIMARY: u8 = 255;
}

/// How deep an expression whp writes back: one deeper is named instead.
const DEEPEST: u32 = 256;

/// How an operator's operands group when it is written twice over.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Left,
    Right,
    Neither,
}

/// An operator's text, how tightly it holds, and how its operands group.
fn bin(op: BinOp) -> (&'static [u8], u8, Group) {
    use Group::*;
    match op {
        BinOp::Add => (b"+", hold::ADD, Left),
        BinOp::Sub => (b"-", hold::ADD, Left),
        BinOp::Mul => (b"*", hold::MUL, Left),
        BinOp::Div => (b"/", hold::MUL, Left),
        BinOp::Mod => (b"%", hold::MUL, Left),
        BinOp::Pow => (b"**", hold::POW, Right),
        BinOp::Concat => (b".", hold::CONCAT, Left),
        BinOp::Equal => (b"==", hold::EQUALITY, Neither),
        BinOp::NotEqual => (b"!=", hold::EQUALITY, Neither),
        BinOp::Identical => (b"===", hold::EQUALITY, Neither),
        BinOp::NotIdentical => (b"!==", hold::EQUALITY, Neither),
        BinOp::Less => (b"<", hold::COMPARISON, Neither),
        BinOp::LessOrEqual => (b"<=", hold::COMPARISON, Neither),
        BinOp::Greater => (b">", hold::COMPARISON, Neither),
        BinOp::GreaterOrEqual => (b">=", hold::COMPARISON, Neither),
        BinOp::Spaceship => (b"<=>", hold::COMPARISON, Neither),
        BinOp::And => (b"&&", hold::AND, Left),
        BinOp::Or => (b"||", hold::OR, Left),
        BinOp::Xor => (b"xor", hold::XOR, Left),
        BinOp::BitAnd => (b"&", hold::BIT_AND, Left),
        BinOp::BitOr => (b"|", hold::BIT_OR, Left),
        BinOp::BitXor => (b"^", hold::BIT_XOR, Left),
        BinOp::ShiftLeft => (b"<<", hold::SHIFT, Left),
        BinOp::ShiftRight => (b">>", hold::SHIFT, Left),
    }
}

/// What each operand of an operator holding `p` that groups `g` must hold to stand bare.
fn operands(p: u8, g: Group) -> (u8, u8) {
    match g {
        Group::Left => (p, p + 1),
        Group::Right => (p + 1, p),
        Group::Neither => (p + 1, p + 1),
    }
}

/// What PHP writes back a call of `assert` given `args` as, for its description; or, where PHP
/// writes something back otherwise than whp has read, what that is.
pub(crate) fn described(args: &[Expr<'_>], precision: i64) -> Result<Vec<u8>, &'static str> {
    let mut w = Writer {
        out: b"assert(".to_vec(),
        precision,
        depth: 0,
    };
    w.args(args)?;
    w.out.push(b')');
    Ok(w.out)
}

struct Writer {
    out: Vec<u8>,
    precision: i64,
    depth: u32,
}

type Written = Result<(), &'static str>;

/// Whether PHP writes a variable in a string in braces before `next`: before a byte that would
/// go on with its name, or an element's `[`.
fn braced_before(next: u8) -> bool {
    next.is_ascii_alphanumeric() || next == b'_' || next >= 0x80 || next == b'['
}

impl Writer {
    fn put(&mut self, s: &[u8]) {
        self.out.extend_from_slice(s);
    }

    fn args(&mut self, args: &[Expr<'_>]) -> Written {
        for (n, a) in args.iter().enumerate() {
            if n > 0 {
                self.put(b", ");
            }
            match a {
                Expr::Named { name, value, .. } => {
                    self.put(name);
                    self.put(b": ");
                    self.expr(value, 0)?;
                }
                Expr::Spread(v, _) => {
                    self.put(b"...");
                    self.expr(v, 0)?;
                }
                Expr::Fcc(_) => self.put(b"..."),
                a => self.expr(a, 0)?,
            }
        }
        Ok(())
    }

    /// `e`, in parentheses where it holds less tightly than `min`.
    fn expr(&mut self, e: &Expr<'_>, min: u8) -> Written {
        self.depth += 1;
        if self.depth > DEEPEST {
            return Err("an assertion nested deeper than whp writes back");
        }
        let wrap = holds(e) < min;
        if wrap {
            self.out.push(b'(');
        }
        self.inner(e)?;
        if wrap {
            self.out.push(b')');
        }
        self.depth -= 1;
        Ok(())
    }

    fn inner(&mut self, e: &Expr<'_>) -> Written {
        match e {
            Expr::Null => self.put(b"null"),
            Expr::Bool(true) => self.put(b"true"),
            Expr::Bool(false) => self.put(b"false"),
            Expr::Int(n) => self.put(n.to_string().as_bytes()),
            Expr::Float(x) => {
                let start = self.out.len();
                crate::print::at_precision(*x, self.precision, &mut self.out);
                if x.is_finite() && !self.out[start..].iter().any(|&c| c == b'.' || c == b'E') {
                    self.put(b".0");
                }
            }
            Expr::Str(s) => self.string(s),
            Expr::Interp(parts, _) => self.interpolated(parts)?,
            Expr::Var(name, _) => {
                self.out.push(b'$');
                self.put(name);
            }
            Expr::VarVar(inner, _) => match &**inner {
                Expr::Var(..) | Expr::VarVar(..) => {
                    self.out.push(b'$');
                    self.expr(inner, hold::PRIMARY)?;
                }
                _ => return Err("an assertion naming a variable by a value"),
            },
            Expr::Dim(base, key, _) => {
                self.expr(base, hold::DIM_BASE)?;
                self.out.push(b'[');
                if let Some(k) = key {
                    self.expr(k, 0)?;
                }
                self.out.push(b']');
            }
            Expr::Call {
                name, form, args, ..
            } => {
                self.name(name, *form);
                self.out.push(b'(');
                self.args(args)?;
                self.out.push(b')');
            }
            Expr::CallValue { callee, args, .. } => {
                if matches!(
                    &**callee,
                    Expr::Str(_) | Expr::Interp(..) | Expr::Closure(_)
                ) {
                    return Err("an assertion calling a string or a closure written in it");
                }
                self.expr(callee, 0)?;
                self.out.push(b'(');
                self.args(args)?;
                self.out.push(b')');
            }
            Expr::Unary(op, x, _) => {
                self.put(match op {
                    UnOp::Not => b"!",
                    UnOp::Neg => b"-",
                    UnOp::Plus => b"+",
                    UnOp::BitNot => b"~",
                    UnOp::Silence => b"@",
                });
                self.expr(x, hold::UNARY + 1)?;
            }
            Expr::Cast(to, x, _) => {
                self.put(match to {
                    CastTo::Int => b"(int)",
                    CastTo::Float => b"(float)",
                    CastTo::Str => b"(string)",
                    CastTo::Bool => b"(bool)",
                    CastTo::Array => b"(array)",
                });
                self.expr(x, hold::UNARY + 1)?;
            }
            Expr::ObjectCast(x, _) => {
                self.put(b"(object)");
                self.expr(x, hold::UNARY + 1)?;
            }
            Expr::Bin(op, a, b, _) => {
                let (text, p, g) = bin(*op);
                let (l, r) = operands(p, g);
                self.expr(a, l)?;
                self.out.push(b' ');
                self.put(text);
                self.out.push(b' ');
                self.expr(b, r)?;
            }
            Expr::Coalesce(a, b) => {
                let (l, r) = operands(hold::COALESCE, Group::Right);
                self.expr(a, l)?;
                self.put(b" ?? ");
                self.expr(b, r)?;
            }
            Expr::Ternary(c, then, otherwise) => {
                self.expr(c, hold::TERNARY)?;
                match then {
                    Some(t) => {
                        self.put(b" ? ");
                        self.expr(t, hold::TERNARY + 1)?;
                        self.put(b" : ");
                    }
                    None => self.put(b" ?: "),
                }
                self.expr(otherwise, hold::TERNARY + 1)?;
            }
            Expr::Assign(p, v, _) => self.assign(p, b" = ", v)?,
            Expr::AssignRef(p, v, _) => self.assign(p, b" =& ", v)?,
            Expr::AssignCoalesce(p, v, _) => self.assign(p, b" ??= ", v)?,
            Expr::AssignOp(op, p, v, _) => {
                self.expr(p, 0)?;
                self.out.push(b' ');
                self.put(bin(*op).0);
                self.put(b"= ");
                self.expr(v, hold::ASSIGN)?;
            }
            Expr::IncDec {
                pre, inc, place, ..
            } => {
                let op: &[u8] = if *inc { b"++" } else { b"--" };
                if *pre {
                    self.put(op);
                }
                self.expr(place, hold::UNARY + 1)?;
                if !*pre {
                    self.put(op);
                }
            }
            Expr::Array(items, _, _) => self.items(items.iter().map(Some))?,
            Expr::List(items, _, _) => self.items(items.iter().map(Option::as_ref))?,
            Expr::Destructure(pattern, value, _) => {
                self.pattern(pattern)?;
                self.put(b" = ");
                self.expr(value, hold::ASSIGN)?;
            }
            Expr::Isset(args) => {
                for (n, a) in args.iter().enumerate() {
                    if n > 0 {
                        self.put(b" && ");
                    }
                    self.put(b"isset(");
                    self.expr(a, 0)?;
                    self.out.push(b')');
                }
            }
            Expr::Empty(x) => {
                self.put(b"empty(");
                self.expr(x, 0)?;
                self.out.push(b')');
            }
            Expr::Dir => self.put(b"__DIR__"),
            Expr::File => self.put(b"__FILE__"),
            Expr::Line(_) => self.put(b"__LINE__"),
            Expr::Magic(m, _) => self.put(magic(*m)),
            Expr::ConstName { name, form, .. } => self.name(name, *form),
            Expr::New { class, args, .. } => {
                self.put(b"new ");
                match class {
                    ClassRef::Dynamic(x)
                        if !matches!(
                            &**x,
                            Expr::Var(..)
                                | Expr::Prop { .. }
                                | Expr::StaticProp { .. }
                                | Expr::Dim(..)
                        ) =>
                    {
                        return Err("an assertion making an object of a class named by a value");
                    }
                    c => self.class(c)?,
                }
                self.out.push(b'(');
                self.args(args)?;
                self.out.push(b')');
            }
            Expr::Prop {
                base,
                name,
                nullsafe,
                ..
            } => {
                self.expr(base, 0)?;
                self.put(if *nullsafe { b"?->" } else { b"->" });
                self.member(name)?;
            }
            Expr::MethodCall {
                base,
                name,
                args,
                nullsafe,
                ..
            } => {
                self.expr(base, 0)?;
                self.put(if *nullsafe { b"?->" } else { b"->" });
                self.member(name)?;
                self.out.push(b'(');
                self.args(args)?;
                self.out.push(b')');
            }
            Expr::StaticProp { class, name, .. } => {
                self.class(class)?;
                self.put(b"::");
                match name {
                    MemberName::Named(n) => {
                        self.out.push(b'$');
                        self.put(n);
                    }
                    MemberName::Dynamic(_) => {
                        return Err("an assertion naming a static property by a value");
                    }
                }
            }
            Expr::StaticCall {
                class, name, args, ..
            } => {
                self.class(class)?;
                self.put(b"::");
                self.member(name)?;
                self.out.push(b'(');
                self.args(args)?;
                self.out.push(b')');
            }
            Expr::ClassConst { class, name, .. } => {
                self.class(class)?;
                self.put(b"::");
                self.member(name)?;
            }
            Expr::ClassName(class, _) => {
                self.class(class)?;
                self.put(b"::class");
            }
            Expr::InstanceOf(x, class, _) => {
                self.expr(x, 0)?;
                self.put(b" instanceof ");
                self.class(class)?;
            }
            Expr::Spread(..) | Expr::Named { .. } | Expr::Fcc(_) => {
                return Err("an assertion with an argument where PHP takes none");
            }
            Expr::Match { .. } => return Err("an assertion holding a match"),
            Expr::Closure(_) => return Err("an assertion holding a closure"),
            Expr::Print(..) => return Err("an assertion holding print"),
            Expr::Include(..) => return Err("an assertion holding an include"),
            Expr::Yield { .. } | Expr::YieldFrom(..) => return Err("an assertion holding yield"),
            Expr::Throw(..) => return Err("an assertion holding throw"),
            Expr::Clone { .. } => return Err("an assertion holding clone"),
            Expr::Pipe { .. } | Expr::Piped { .. } => return Err("an assertion holding a pipe"),
            Expr::Refused { what, .. } => return Err(what),
        }
        Ok(())
    }

    fn assign(&mut self, place: &Expr<'_>, op: &[u8], value: &Expr<'_>) -> Written {
        self.expr(place, 0)?;
        self.put(op);
        self.expr(value, hold::ASSIGN)
    }

    /// A name as written: `\` before a fully qualified one, `namespace\` before a relative one.
    fn name(&mut self, name: &[u8], form: Form) {
        match form {
            Form::Fully => self.out.push(b'\\'),
            Form::Relative => self.put(b"namespace\\"),
            Form::Unqualified | Form::Qualified => {}
        }
        self.put(name);
    }

    fn class(&mut self, c: &ClassRef<'_>) -> Written {
        match c {
            ClassRef::Named(n) => self.put(n),
            ClassRef::SelfClass => self.put(b"self"),
            ClassRef::Parent => self.put(b"parent"),
            ClassRef::Static => self.put(b"static"),
            ClassRef::Dynamic(x) => {
                if matches!(&**x, Expr::Str(_) | Expr::Interp(..)) {
                    return Err("an assertion naming a class by a string");
                }
                self.expr(x, 0)?;
            }
        }
        Ok(())
    }

    fn member(&mut self, name: &MemberName<'_>) -> Written {
        match name {
            MemberName::Named(n) => self.put(n),
            MemberName::Dynamic(x) => match &**x {
                Expr::Var(..) => self.expr(x, 0)?,
                Expr::Str(s) => self.put(s),
                _ => return Err("an assertion naming a member by a value"),
            },
        }
        Ok(())
    }

    fn items<'a, 's: 'a>(&mut self, items: impl Iterator<Item = Option<&'a Item<'s>>>) -> Written {
        self.out.push(b'[');
        for (n, item) in items.enumerate() {
            if n > 0 {
                self.put(b", ");
            }
            let Some(item) = item else {
                continue;
            };
            if let Some(k) = &item.key {
                self.expr(k, 0)?;
                self.put(b" => ");
            }
            if item.by_ref.is_some() {
                self.out.push(b'&');
            }
            self.expr(&item.value, 0)?;
        }
        self.out.push(b']');
        Ok(())
    }

    fn pattern(&mut self, p: &Pattern<'_>) -> Written {
        self.out.push(b'[');
        for (n, place) in p.places.iter().enumerate() {
            if n > 0 {
                self.put(b", ");
            }
            let Some(ListPlace {
                key,
                target,
                by_ref,
            }) = place
            else {
                continue;
            };
            if let Some(k) = key {
                self.expr(k, 0)?;
                self.put(b" => ");
            }
            if by_ref.is_some() {
                self.out.push(b'&');
            }
            match target {
                Target::Place(x) => self.expr(x, 0)?,
                Target::List(inner) => self.pattern(inner)?,
            }
        }
        self.out.push(b']');
        Ok(())
    }

    /// A string PHP read whole: in single quotes, or in double quotes where it holds a control
    /// byte, which PHP writes as its escape.
    fn string(&mut self, s: &[u8]) {
        if s.iter().any(|&c| c < 0x20) {
            self.out.push(b'"');
            self.escaped(s);
            self.out.push(b'"');
            return;
        }
        self.out.push(b'\'');
        for &c in s {
            if matches!(c, b'\'' | b'\\') {
                self.out.push(b'\\');
            }
            self.out.push(c);
        }
        self.out.push(b'\'');
    }

    /// Text inside double quotes, escaped as PHP writes it back.
    fn escaped(&mut self, s: &[u8]) {
        for &c in s {
            match c {
                b'\n' => self.put(b"\\n"),
                b'\r' => self.put(b"\\r"),
                b'\t' => self.put(b"\\t"),
                0x0b => self.put(b"\\v"),
                0x0c => self.put(b"\\f"),
                0x1b => self.put(b"\\e"),
                b'\\' | b'"' | b'$' => {
                    self.out.push(b'\\');
                    self.out.push(c);
                }
                0..0x20 => {
                    self.out.push(b'\\');
                    self.out.push(b'0' + (c >> 6));
                    self.out.push(b'0' + ((c >> 3) & 7));
                    self.out.push(b'0' + (c & 7));
                }
                _ => self.out.push(c),
            }
        }
    }

    /// A string with variables in it: a plain variable as `$name`, in braces where the text after
    /// it would go on with its name; anything else in braces.
    fn interpolated(&mut self, parts: &[Part<'_>]) -> Written {
        // Text alone, as a nowdoc reads, is a string PHP read whole.
        if parts.iter().all(|p| matches!(p, Part::Text(_))) {
            let mut whole = Vec::new();
            for p in parts {
                if let Part::Text(t) = p {
                    whole.extend_from_slice(t);
                }
            }
            self.string(&whole);
            return Ok(());
        }
        self.out.push(b'"');
        for (n, part) in parts.iter().enumerate() {
            match part {
                Part::Text(t) => self.escaped(t),
                Part::Expr(Expr::Var(name, _)) => {
                    let braced = matches!(
                        parts.get(n + 1),
                        Some(Part::Text(t)) if t.first().is_some_and(|&c| braced_before(c))
                    );
                    self.put(if braced { b"{$" } else { b"$" });
                    self.put(name);
                    if braced {
                        self.out.push(b'}');
                    }
                }
                Part::Expr(x) => {
                    self.out.push(b'{');
                    self.expr(x, 0)?;
                    self.out.push(b'}');
                }
            }
        }
        self.out.push(b'"');
        Ok(())
    }
}

/// How tightly `e` holds together as PHP writes it back.
fn holds(e: &Expr<'_>) -> u8 {
    match e {
        Expr::Assign(..)
        | Expr::AssignRef(..)
        | Expr::AssignOp(..)
        | Expr::AssignCoalesce(..)
        | Expr::Destructure(..) => hold::ASSIGN,
        Expr::Ternary(..) => hold::TERNARY,
        Expr::Coalesce(..) => hold::COALESCE,
        Expr::Bin(op, ..) => bin(*op).1,
        Expr::Isset(args) if args.len() > 1 => hold::AND,
        Expr::Unary(..) | Expr::Cast(..) | Expr::ObjectCast(..) | Expr::IncDec { .. } => {
            hold::UNARY
        }
        _ => hold::PRIMARY,
    }
}

/// A magic constant as PHP writes it back.
fn magic(m: Magic) -> &'static [u8] {
    match m {
        Magic::Class => b"__CLASS__",
        Magic::Dir => b"__DIR__",
        Magic::File => b"__FILE__",
        Magic::Function => b"__FUNCTION__",
        Magic::Line => b"__LINE__",
        Magic::Method => b"__METHOD__",
        Magic::Namespace => b"__NAMESPACE__",
        Magic::Trait => b"__TRAIT__",
        Magic::Property => b"__PROPERTY__",
    }
}
