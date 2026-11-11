// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! The compiler: a page's statements into whp's own instructions, once per page. A compiled page
//! is kept by the store and only read by the requests that run it.

use std::collections::HashMap;

use crate::Refusal;
use crate::builtins;
use crate::lex::lex;
use crate::parse::{
    AsValue, BinOp, CastTo, ClassKind, ClassRef, Expr, IncludeKind, Item, Part, Pattern, Stmt,
    StmtKind, Target, UnOp, parse_page, significant,
};

const REFERENCES: &str = "references";
const CLASSES: &str = "classes";
const OBJECTS: &str = "objects";
const EXCEPTIONS: &str = "exceptions";
pub(crate) const NON_VARIABLE_RETURNED: &str = "a non-variable returned by reference";

/// `$GLOBALS`, which whp has only where it is indexed: `$GLOBALS[k]` is the request's variable
/// named k.
const GLOBALS: &[u8] = b"GLOBALS";
const GLOBALS_WHOLE: &str = "$GLOBALS as a whole";
const GLOBALS_WRITTEN: &str = "$GLOBALS written as a whole, which PHP refuses";
const GLOBALS_REFERENCE: &str = "a reference to $GLOBALS as a whole, which PHP refuses";
const GLOBALS_APPEND: &str = "[] on $GLOBALS, which PHP refuses";

/// The variables PHP itself defines, which whp does not have yet: a page that names one is
/// refused, since it would read them as unset.
pub(crate) const PREDEFINED: &[&[u8]] = &[
    b"_SERVER",
    b"_GET",
    b"_POST",
    b"_FILES",
    b"_COOKIE",
    b"_SESSION",
    b"_REQUEST",
    b"_ENV",
    b"argv",
    b"argc",
    b"http_response_header",
];

/// A compiled page: what [`compile_page`] makes of a page's source, kept by a
/// [`Store`](crate::Store) and only read by the requests that run it.
#[derive(Debug)]
pub struct Page {
    /// The page's path, resolved, as `__FILE__` gives it and `include_once` knows it.
    pub(crate) path: Box<[u8]>,
    pub(crate) dir: Box<[u8]>,
    pub(crate) main: Code,
    pub(crate) functions: Vec<Function>,
    pub(crate) names: Vec<Box<[u8]>>,
    pub(crate) lits: Vec<Lit>,
}

#[derive(Debug)]
pub struct Function {
    pub name: Box<[u8]>,
    /// The name, lowercased: functions are found without regard to case.
    pub key: Box<[u8]>,
    pub params: Vec<u32>,
    /// Which parameters are taken by reference.
    pub by_ref: Vec<bool>,
    pub required: usize,
    pub code: Code,
}

#[derive(Debug, Default)]
pub struct Code {
    pub ops: Vec<Op>,
    pub lines: Vec<u32>,
}

/// A literal a page holds.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Lit {
    Null,
    Bool(bool),
    Int(i64),
    /// A float, by its bits, so that literals compare and hash exactly.
    Float(u64),
    Str(Box<[u8]>),
}

/// whp's instructions. Values move through an operand stack; names and literals are the page's,
/// by index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Lit(u32),
    Load(u32),
    /// A variable that may be unset, for `??`, `isset` and `empty`: null when it is.
    LoadQuiet(u32),
    /// Pops a value into a variable and pushes it back: an assignment is an expression.
    Store(u32),
    /// Pops a key and pushes the request's variable it names, `$GLOBALS[key]`; one not set is
    /// refused, as PHP warns, or read as null where `quiet`.
    Global {
        quiet: bool,
    },
    /// `global $var;`: the variable bound to the request's variable of its name, made as null
    /// where it is not set.
    GlobalBind(u32),
    /// Pops a name and pushes the running scope's variable of that name, `$$name` or `${expr}`;
    /// one not set is refused, as PHP warns, or read as null where `quiet`.
    Named {
        quiet: bool,
    },
    /// `global $$name;`: pops a name and binds the variable of that name as [`Op::GlobalBind`]
    /// binds one.
    GlobalNamed,
    /// Pops a key and a container, pushes the element.
    Dim,
    DimQuiet,
    /// As [`Op::DimQuiet`], for `isset` and `empty`, which ask without a word where `??` speaks.
    DimAsk,
    /// Pops a value and the place's keys under it; writes the value into the place, and pushes
    /// it back.
    StoreDim(Path),
    IncDec {
        var: u32,
        pre: bool,
        inc: bool,
    },
    /// Pops a value and pushes whether it is not null: `isset`.
    NotNull,
    /// Pops the place's keys and unsets it.
    Unset(Path),
    Echo,
    Print,
    Pop,
    Dup,
    Bin(BinOp),
    /// `$var op= value`, the value on the stack: the variable is read after the value, as PHP
    /// reads it, and the result stored, and pushed when `keep`.
    Compound {
        var: u32,
        op: BinOp,
        keep: bool,
    },
    /// `place op= value`, the place's keys under the value: the element is read after the value,
    /// as PHP reads it, through the arrays on its path made writable; the result written into
    /// the element's home, and pushed when `keep`.
    CompoundDim {
        place: Path,
        op: BinOp,
        keep: bool,
    },
    /// `++` or `--` on an element, its keys on the stack, as [`Op::IncDec`] on a variable.
    IncDecDim {
        place: Path,
        pre: bool,
        inc: bool,
    },
    /// The first half of `place ??= value`, the place's keys on the stack: reads the element
    /// quietly, and where it is not null pops the keys, pushes it and jumps; else leaves the keys
    /// for the value and its [`Op::StoreDim`].
    CoalesceDim {
        place: Path,
        end: u32,
    },
    Unary(UnOp),
    Cast(CastTo),
    ToBool,
    Concat(u32),
    Jump(u32),
    JumpIfFalse(u32),
    JumpIfTrue(u32),
    /// Jumps keeping the value when it is truthy; else pops it.
    JumpIfTruthyKeep(u32),
    /// Jumps keeping the value when it is not null; else pops it.
    JumpIfNotNullKeep(u32),
    /// Jumps when the parameter was given; its default is computed otherwise.
    JumpIfBound(u32, u32),
    /// Finds the function a call names, before its arguments run, as PHP finds it.
    Find(u32),
    /// The argument at position `n` that is a place, its keys on the stack: its slot made for a
    /// write and passed as its cell where the function found takes `n` by reference, and its
    /// value read otherwise.
    Arg {
        n: u32,
        place: Path,
    },
    /// After the argument at position `n` that is neither a place nor a call: refused where the
    /// function found takes `n` by reference.
    ArgValue(u32),
    /// After the argument at position `n` that is a call: the cell it returned passed where the
    /// function found takes `n` by reference, and its value otherwise.
    ArgCall(u32),
    /// Calls the function [`Op::Find`] found with the arguments on the stack. Where `want_ref`,
    /// a cell the call returns by reference is kept for the instruction after it.
    Call {
        name: u32,
        argc: u32,
        want_ref: bool,
    },
    Return,
    /// `return place;` in a function that returns by reference, the place's keys on the stack:
    /// the place made for a write, and its cell returned.
    ReturnRef(Path),
    /// `return call();` in a function that returns by reference: the cell the call returned,
    /// refused where it returned none.
    ReturnCall,
    /// `place = &call()`, the place's keys under the call's value: the place bound to the cell
    /// the call returned, refused where it returned none.
    BindReturned(Path),
    /// Refuses the page when it is reached, as PHP stops or speaks only there.
    Refuse(&'static str),
    /// `static $var = …;`, the static numbered `id` on its page: where it is set, the variable is
    /// bound to it and the initializer jumped over, to `end`. A function's statics are the
    /// request's; a page's top-level ones (`top`) belong to that run of the page.
    StaticBind {
        var: u32,
        id: u32,
        top: bool,
        end: u32,
    },
    /// Pops the initializer's value: the static is made of it where it is still not set, else
    /// the value is let go, so the first initializer to finish is kept. The variable is bound
    /// to the static.
    StaticInit {
        var: u32,
        id: u32,
        top: bool,
    },
    NewArray,
    ArrayPush,
    ArraySet,
    /// Pops the keys of `place`, then of `source`, from under them: makes the source a reference,
    /// binds the place to it, and pushes its value. `place = &source`.
    AssignRef {
        place: Path,
        source: Path,
    },
    /// Pops a source's keys and appends a reference to it to the array literal under them:
    /// `[&source]`.
    ArrayPushRef(Path),
    /// Pops a source's keys and a key, and sets that key of the array literal under them to a
    /// reference to the source: `[key => &source]`.
    ArraySetRef(Path),
    IterInit,
    /// Starts a walk by reference: over the place `path` names, its keys on the stack, or over
    /// the value on the stack where there is none. `foreach (subject as &$v)`.
    IterInitRef(Option<Path>),
    IterNext {
        key: Option<u32>,
        value: u32,
        end: u32,
    },
    /// The next step of a walk whose value a list takes: its key pushed where `key`, then, by
    /// value, its value pushed, or, by reference, its element's cell made the list's source.
    /// Jumps to `end` when the walk is done.
    IterList {
        key: bool,
        end: u32,
    },
    PopIter,
    Include(IncludeKind),
    Unmatched,
    /// Moves the value under the top `n` values of the stack up to its top.
    Raise(u32),
    /// Pops a key and pushes that element of the value under it, which stays: one place of a
    /// list read by value. A null value gives null.
    ListGet,
    /// Pops a place's keys and makes the place, made for a write, the source of a list whose
    /// places are bound by reference.
    ListSource(Path),
    /// Pops a key and makes that element of the innermost list's source the source of what comes
    /// next: a place bound to it, or a list inside the list. The source becomes an array first
    /// where it is null, unset or false, and the element is made null where it is not there.
    ListCell,
    /// Pops a key and pushes that element of the innermost list's source, as it is now: a place
    /// of a list bound by reference that is itself read by value.
    ListGetRef,
    /// Pops a place's keys and binds the place to the element [`Op::ListCell`] made the source.
    ListBind(Path),
    /// Ends the innermost list's source; its value pushed where `keep`.
    ListEnd {
        keep: bool,
    },
}

/// A place as an instruction names it: its variable, how many keys follow it, and whether the
/// last is `[]`, which appends. Its keys are on the stack, `[]` taking none. Its root says where
/// it starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Path {
    pub var: u32,
    pub depth: u32,
    pub append: bool,
    pub root: Root,
}

/// Where a place starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Root {
    /// The variable `var` names, in the running scope.
    Var,
    /// `$GLOBALS[k]…`: the first key names the request's variable it starts from, and `var` names
    /// nothing.
    Globals,
    /// `$$name…` or `${expr}…`: the first key is the name of the running scope's variable it
    /// starts from, and `var` names nothing.
    Named,
}

impl Path {
    /// How many keys the place pops.
    pub fn keys(self) -> usize {
        (self.depth - self.append as u32) as usize
    }
}

/// Compiles one page from its source. `path` is the page's resolved path.
pub fn compile_page(path: &[u8], source: &[u8]) -> Result<Page, Refusal> {
    let refuse = |what: String, line: u32| Refusal {
        what,
        file: String::from_utf8_lossy(path).into_owned(),
        line,
    };
    let tokens = lex(source).map_err(|e| refuse(e.what.to_string(), e.line))?;
    let sig = significant(source, &tokens);
    let (stmts, unparsed) = parse_page(&sig);
    // The first construct read and not run refuses the page ahead of everything else on it,
    // a statement after it that does not parse included.
    if let Some((what, line)) = first_unrun(&stmts) {
        return Err(refuse(what.to_string(), line));
    }
    if let Some(e) = unparsed {
        return Err(refuse(e.what, e.line));
    }
    let dir = match path.iter().rposition(|&b| b == b'/') {
        Some(0) => b"/".to_vec(),
        Some(p) => path[..p].to_vec(),
        None => b".".to_vec(),
    };
    let mut pc = PageCompiler {
        path: path.to_vec(),
        dir: dir.clone(),
        names: Vec::new(),
        name_index: HashMap::new(),
        lits: Vec::new(),
        lit_index: HashMap::new(),
        functions: Vec::new(),
        statics: 0,
    };
    let result = (|| {
        let mut main = Emitter::default();
        for s in &stmts {
            if let StmtKind::Function(f) = &s.kind {
                pc.function(f)?;
            }
        }
        for s in &stmts {
            if !matches!(s.kind, StmtKind::Function(_)) {
                pc.stmt(&mut main, s)?;
            }
        }
        let one = pc.lit(Lit::Int(1));
        main.emit(Op::Lit(one));
        main.emit(Op::Return);
        Ok(main.code)
    })();
    let main = result.map_err(|r: Refusal| Refusal {
        file: String::from_utf8_lossy(path).into_owned(),
        ..r
    })?;
    Ok(Page {
        path: path.into(),
        dir: dir.into(),
        main,
        functions: pc.functions,
        names: pc.names,
        lits: pc.lits,
    })
}

struct PageCompiler {
    path: Vec<u8>,
    dir: Vec<u8>,
    names: Vec<Box<[u8]>>,
    name_index: HashMap<Vec<u8>, u32>,
    lits: Vec<Lit>,
    lit_index: HashMap<Lit, u32>,
    functions: Vec<Function>,
    /// The statics numbered so far, across the page's functions and its top level.
    statics: u32,
}

/// One body's instructions as they are written, and the loops open around the next one.
#[derive(Default)]
struct Emitter {
    code: Code,
    line: u32,
    loops: Vec<Loop>,
    /// Whether the body is a function's that returns by reference.
    returns_ref: bool,
    /// Whether the body is a function's, rather than the page's top level.
    in_function: bool,
    /// The variables the body declares static.
    statics: Vec<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoopKind {
    Plain,
    /// A `foreach`, whose walk a jump out of it pops.
    Foreach,
    /// A `switch`, whose subject a jump out of it pops.
    Switch,
}

struct Loop {
    kind: LoopKind,
    breaks: Vec<usize>,
    continues: Vec<usize>,
}

impl Emitter {
    fn emit(&mut self, op: Op) -> usize {
        self.code.ops.push(op);
        self.code.lines.push(self.line);
        self.code.ops.len() - 1
    }

    fn here(&self) -> u32 {
        self.code.ops.len() as u32
    }

    /// Points the jump at `at` to `target`.
    fn patch(&mut self, at: usize, target: u32) {
        self.code.ops[at] = match self.code.ops[at] {
            Op::Jump(_) => Op::Jump(target),
            Op::JumpIfFalse(_) => Op::JumpIfFalse(target),
            Op::JumpIfTrue(_) => Op::JumpIfTrue(target),
            Op::JumpIfTruthyKeep(_) => Op::JumpIfTruthyKeep(target),
            Op::JumpIfNotNullKeep(_) => Op::JumpIfNotNullKeep(target),
            Op::JumpIfBound(p, _) => Op::JumpIfBound(p, target),
            Op::IterNext { key, value, .. } => Op::IterNext {
                key,
                value,
                end: target,
            },
            Op::IterList { key, .. } => Op::IterList { key, end: target },
            Op::CoalesceDim { place, .. } => Op::CoalesceDim { place, end: target },
            Op::StaticBind { var, id, top, .. } => Op::StaticBind {
                var,
                id,
                top,
                end: target,
            },
            op => unreachable!("patching {op:?}"),
        };
    }

    fn at_line(&mut self, line: u32) {
        if line > 0 {
            self.line = line;
        }
    }
}

impl PageCompiler {
    fn name(&mut self, n: &[u8]) -> u32 {
        if let Some(&i) = self.name_index.get(n) {
            return i;
        }
        let i = self.names.len() as u32;
        self.names.push(n.into());
        self.name_index.insert(n.to_vec(), i);
        i
    }

    fn lit(&mut self, l: Lit) -> u32 {
        if let Some(&i) = self.lit_index.get(&l) {
            return i;
        }
        let i = self.lits.len() as u32;
        self.lits.push(l.clone());
        self.lit_index.insert(l, i);
        i
    }

    fn refuse<T>(&self, e: &Emitter, what: impl Into<String>) -> Result<T, Refusal> {
        Err(Refusal::at(what, e.line))
    }

    /// A variable a page names, refused where it is `$this` or one PHP itself defines.
    fn var(&mut self, e: &Emitter, name: &[u8]) -> Result<u32, Refusal> {
        if name == b"this" {
            return self.refuse(e, "$this");
        }
        // Indexed, `$GLOBALS` is a place's root, which never comes here.
        if name == GLOBALS {
            return self.refuse(e, GLOBALS_WHOLE);
        }
        if PREDEFINED.contains(&name) {
            return self.refuse(
                e,
                format!(
                    "${}, which it does not have yet",
                    String::from_utf8_lossy(name)
                ),
            );
        }
        Ok(self.name(name))
    }

    fn function(&mut self, f: &crate::parse::Function<'_>) -> Result<(), Refusal> {
        let mut e = Emitter {
            line: f.line,
            returns_ref: f.by_ref.is_some(),
            in_function: true,
            ..Default::default()
        };
        if let Some((what, line)) = f.refused {
            e.at_line(line);
            return self.refuse(&e, what);
        }
        let key: Box<[u8]> = f.name.to_ascii_lowercase().into();
        if builtins::php_has(&key) {
            return self.refuse(
                &e,
                format!(
                    "declaring {}(), which PHP already has",
                    String::from_utf8_lossy(f.name)
                ),
            );
        }
        let mut params = Vec::new();
        let mut required = 0;
        let mut seen_default = false;
        for (n, p) in f.params.iter().enumerate() {
            let idx = self.var(&e, p.name)?;
            if params.contains(&idx) {
                return self.refuse(&e, "a parameter named twice");
            }
            params.push(idx);
            match &p.default {
                Some(d) if !constant(d) => {
                    return self
                        .refuse(&e, "a parameter default that is not a constant expression");
                }
                Some(d) => {
                    seen_default = true;
                    let jump = e.emit(Op::JumpIfBound(idx, 0));
                    self.expr(&mut e, d)?;
                    e.emit(Op::Store(idx));
                    e.emit(Op::Pop);
                    let here = e.here();
                    e.patch(jump, here);
                }
                None if seen_default => {
                    return self.refuse(&e, "a required parameter after an optional one");
                }
                None => required = n + 1,
            }
        }
        for s in &f.body {
            self.stmt(&mut e, s)?;
        }
        if e.returns_ref {
            // Running off the end of a function that returns by reference returns null, which
            // PHP notices at its closing brace.
            e.at_line(f.end);
            e.emit(Op::Refuse(NON_VARIABLE_RETURNED));
        } else {
            let null = self.lit(Lit::Null);
            e.emit(Op::Lit(null));
            e.emit(Op::Return);
        }
        if self.functions.iter().any(|g| g.key == key) {
            return self.refuse(&e, "a function declared twice");
        }
        self.functions.push(Function {
            name: f.name.into(),
            key,
            params,
            by_ref: f.params.iter().map(|p| p.by_ref.is_some()).collect(),
            required,
            code: e.code,
        });
        Ok(())
    }

    fn body(&mut self, e: &mut Emitter, stmts: &[Stmt<'_>]) -> Result<(), Refusal> {
        for s in stmts {
            self.stmt(e, s)?;
        }
        Ok(())
    }

    fn stmt(&mut self, e: &mut Emitter, s: &Stmt<'_>) -> Result<(), Refusal> {
        e.at_line(s.line);
        match &s.kind {
            StmtKind::Class(_) | StmtKind::Try { .. } => {
                let (what, line) = unrun_stmt(s).unwrap_or((CLASSES, s.line));
                e.at_line(line);
                return self.refuse(e, what);
            }
            StmtKind::Html(text) => {
                let l = self.lit(Lit::Str((*text).into()));
                e.emit(Op::Lit(l));
                e.emit(Op::Echo);
            }
            StmtKind::Echo(args) => {
                for a in args {
                    self.expr(e, a)?;
                    e.emit(Op::Echo);
                }
            }
            // A compound assignment whose value is not used keeps nothing but its place.
            StmtKind::Expr(Expr::AssignOp(op, place, value, line)) => {
                self.assign_op(e, *op, place, value, *line, false)?;
            }
            StmtKind::Expr(x) => {
                self.expr(e, x)?;
                e.emit(Op::Pop);
            }
            StmtKind::If { arms, otherwise } => {
                let mut ends = Vec::new();
                for (cond, body) in arms {
                    self.expr(e, cond)?;
                    let skip = e.emit(Op::JumpIfFalse(0));
                    self.body(e, body)?;
                    ends.push(e.emit(Op::Jump(0)));
                    let here = e.here();
                    e.patch(skip, here);
                }
                if let Some(body) = otherwise {
                    self.body(e, body)?;
                }
                let here = e.here();
                for j in ends {
                    e.patch(j, here);
                }
            }
            StmtKind::While { cond, body } => {
                let top = e.here();
                self.expr(e, cond)?;
                let exit = e.emit(Op::JumpIfFalse(0));
                e.loops.push(Loop {
                    kind: LoopKind::Plain,
                    breaks: vec![exit],
                    continues: Vec::new(),
                });
                self.body(e, body)?;
                e.emit(Op::Jump(top));
                self.close_loop(e, top);
            }
            StmtKind::DoWhile { body, cond } => {
                let top = e.here();
                e.loops.push(Loop {
                    kind: LoopKind::Plain,
                    breaks: Vec::new(),
                    continues: Vec::new(),
                });
                self.body(e, body)?;
                let cont = e.here();
                self.expr(e, cond)?;
                e.emit(Op::JumpIfTrue(top));
                self.close_loop(e, cont);
            }
            StmtKind::For {
                init,
                cond,
                step,
                body,
            } => {
                for x in init {
                    self.expr(e, x)?;
                    e.emit(Op::Pop);
                }
                let top = e.here();
                let mut exit = None;
                for (n, x) in cond.iter().enumerate() {
                    self.expr(e, x)?;
                    if n + 1 < cond.len() {
                        e.emit(Op::Pop);
                    } else {
                        exit = Some(e.emit(Op::JumpIfFalse(0)));
                    }
                }
                e.loops.push(Loop {
                    kind: LoopKind::Plain,
                    breaks: exit.into_iter().collect(),
                    continues: Vec::new(),
                });
                self.body(e, body)?;
                let cont = e.here();
                for x in step {
                    self.expr(e, x)?;
                    e.emit(Op::Pop);
                }
                e.emit(Op::Jump(top));
                self.close_loop(e, cont);
            }
            StmtKind::Foreach {
                subject,
                key,
                value,
                by_ref,
                body,
            } => {
                // A list with a place bound by reference walks by reference.
                let by_ref = by_ref.is_some()
                    || matches!(value, AsValue::List(pattern) if pattern.has_ref());
                match by_ref {
                    // A variable or an element is walked in its slot; anything else is a
                    // temporary the walk holds alone.
                    true if is_place(subject) => {
                        let place = self.path(e, subject, false)?;
                        e.at_line(s.line);
                        e.emit(Op::IterInitRef(Some(place)));
                    }
                    true => {
                        self.expr(e, subject)?;
                        e.at_line(s.line);
                        e.emit(Op::IterInitRef(None));
                    }
                    false => {
                        self.expr(e, subject)?;
                        e.emit(Op::IterInit);
                    }
                }
                // A key or a value written to a variable whose name is computed is written as a
                // list's places are, from a step that pushes them.
                let (key, named_key) = match key {
                    None => (None, None),
                    Some(AsValue::Var(k)) => (Some(self.var(e, k)?), None),
                    Some(AsValue::Named(x) | AsValue::Place(x)) => (None, Some(x)),
                    Some(AsValue::List(_)) => unreachable!("a key is never a list"),
                };
                let pushes_key = key.is_some() || named_key.is_some();
                let next = e.here();
                let iter = match value {
                    AsValue::Var(v) if named_key.is_none() => {
                        let value = self.var(e, v)?;
                        e.emit(Op::IterNext { key, value, end: 0 })
                    }
                    AsValue::Var(_) | AsValue::Named(_) | AsValue::Place(_) => {
                        let place = match value {
                            AsValue::Var(v) => Expr::Var(v, s.line),
                            AsValue::Named(x) | AsValue::Place(x) => x.clone(),
                            AsValue::List(_) => unreachable!("a variable"),
                        };
                        let iter = e.emit(Op::IterList {
                            key: pushes_key,
                            end: 0,
                        });
                        if by_ref {
                            let to = self.path(e, &place, false)?;
                            e.at_line(s.line);
                            e.emit(Op::ListBind(to));
                        } else {
                            self.put(e, &place, s.line)?;
                        }
                        self.foreach_key(e, key, named_key, s.line)?;
                        iter
                    }
                    // The value is written to the list's places first, then the key.
                    AsValue::List(pattern) => {
                        let iter = e.emit(Op::IterList {
                            key: pushes_key,
                            end: 0,
                        });
                        if by_ref {
                            self.unpack_ref(e, pattern)?;
                            e.emit(Op::ListEnd { keep: false });
                        } else {
                            self.unpack(e, pattern)?;
                            e.emit(Op::Pop);
                        }
                        self.foreach_key(e, key, named_key, s.line)?;
                        iter
                    }
                };
                e.loops.push(Loop {
                    kind: LoopKind::Foreach,
                    breaks: vec![iter],
                    continues: Vec::new(),
                });
                self.body(e, body)?;
                e.emit(Op::Jump(next));
                // The loop's end pops its walk; a break lands there too.
                let lp = e.loops.pop().expect("the loop");
                let end = e.here();
                e.emit(Op::PopIter);
                for b in lp.breaks {
                    e.patch(b, end);
                }
                for c in lp.continues {
                    e.patch(c, next);
                }
            }
            StmtKind::Break(levels) => self.jump_out(e, *levels, true)?,
            StmtKind::Continue(levels) => self.jump_out(e, *levels, false)?,
            StmtKind::Return(x) if e.returns_ref => match x {
                Some(x) if is_place(x) => {
                    let place = self.path(e, x, false)?;
                    e.at_line(s.line);
                    e.emit(Op::ReturnRef(place));
                }
                Some(Expr::Call { name, args, line }) => {
                    self.call(e, name, args, *line, true)?;
                    e.at_line(s.line);
                    e.emit(Op::ReturnCall);
                }
                // PHP returns the value, and notices.
                Some(x) => {
                    self.expr(e, x)?;
                    e.at_line(s.line);
                    e.emit(Op::Refuse(NON_VARIABLE_RETURNED));
                }
                None => {
                    e.emit(Op::Refuse(NON_VARIABLE_RETURNED));
                }
            },
            StmtKind::Return(x) => {
                match x {
                    Some(x) => self.expr(e, x)?,
                    None => {
                        let null = self.lit(Lit::Null);
                        e.emit(Op::Lit(null));
                    }
                }
                e.emit(Op::Return);
            }
            StmtKind::Function(_) => return self.refuse(e, "a function declared inside a block"),
            StmtKind::Unset(places) => {
                for p in places {
                    if let Expr::Var(name, line) = p
                        && *name == GLOBALS
                    {
                        e.at_line(*line);
                        return self.refuse(e, GLOBALS_WRITTEN);
                    }
                    let place = self.path(e, p, false)?;
                    e.emit(Op::Unset(place));
                }
            }
            StmtKind::Block(b) => self.body(e, b)?,
            StmtKind::Static(decls) => {
                for (name, init) in decls {
                    e.at_line(s.line);
                    let var = self.var(e, name)?;
                    // PHP refuses the page before it runs.
                    if e.statics.contains(&var) {
                        return self.refuse(e, "a static variable declared twice");
                    }
                    e.statics.push(var);
                    let id = self.statics;
                    self.statics += 1;
                    let top = !e.in_function;
                    let bind = e.emit(Op::StaticBind {
                        var,
                        id,
                        top,
                        end: 0,
                    });
                    match init {
                        Some(x) => self.expr(e, x)?,
                        None => {
                            let null = self.lit(Lit::Null);
                            e.emit(Op::Lit(null));
                        }
                    }
                    e.at_line(s.line);
                    e.emit(Op::StaticInit { var, id, top });
                    let here = e.here();
                    e.patch(bind, here);
                }
            }
            StmtKind::Global(names) => {
                for name in names {
                    match name {
                        Expr::Var(name, line) => {
                            e.at_line(*line);
                            let var = self.var(e, name)?;
                            e.emit(Op::GlobalBind(var));
                        }
                        Expr::VarVar(name, line) => {
                            self.expr(e, name)?;
                            e.at_line(*line);
                            e.emit(Op::GlobalNamed);
                        }
                        _ => unreachable!("global names a variable"),
                    }
                }
            }
            StmtKind::Switch { subject, cases } => {
                // The subject stays on the stack while the cases are compared with it in turn.
                self.expr(e, subject)?;
                let mut tests = Vec::new();
                for (cond, _) in cases {
                    if let Some(c) = cond {
                        e.emit(Op::Dup);
                        self.expr(e, c)?;
                        e.emit(Op::Bin(BinOp::Equal));
                        tests.push(Some(e.emit(Op::JumpIfTrue(0))));
                    } else {
                        tests.push(None);
                    }
                }
                let no_match = e.emit(Op::Jump(0));
                e.loops.push(Loop {
                    kind: LoopKind::Switch,
                    breaks: vec![no_match],
                    continues: Vec::new(),
                });
                for (n, (_, body)) in cases.iter().enumerate() {
                    let here = e.here();
                    match tests[n] {
                        Some(j) => e.patch(j, here),
                        None => {
                            let lp = e.loops.last_mut().expect("the switch");
                            lp.breaks.retain(|&b| b != no_match);
                            e.patch(no_match, here);
                        }
                    }
                    self.body(e, body)?;
                }
                let lp = e.loops.pop().expect("the switch");
                let end = e.here();
                e.emit(Op::Pop);
                for b in lp.breaks {
                    e.patch(b, end);
                }
            }
        }
        Ok(())
    }

    /// Closes the innermost loop: breaks land after it, continues at `cont`.
    fn close_loop(&mut self, e: &mut Emitter, cont: u32) {
        let lp = e.loops.pop().expect("the loop");
        let end = e.here();
        for b in lp.breaks {
            e.patch(b, end);
        }
        for c in lp.continues {
            e.patch(c, cont);
        }
    }

    /// `break n` or `continue n`: the walks of the loops left are popped, then the jump.
    fn jump_out(&mut self, e: &mut Emitter, levels: u32, is_break: bool) -> Result<(), Refusal> {
        let n = levels as usize;
        if n > e.loops.len() {
            return self.refuse(e, "break or continue outside as many loops");
        }
        let target = e.loops.len() - n;
        if !is_break && e.loops[target].kind == LoopKind::Switch {
            return self.refuse(e, "continue targeting a switch, which PHP warns about");
        }
        let left: Vec<LoopKind> = e.loops[target + 1..].iter().map(|l| l.kind).collect();
        for kind in left {
            match kind {
                LoopKind::Foreach => e.emit(Op::PopIter),
                LoopKind::Switch => e.emit(Op::Pop),
                LoopKind::Plain => continue,
            };
        }
        let j = e.emit(Op::Jump(0));
        let lp = &mut e.loops[target];
        if is_break {
            lp.breaks.push(j)
        } else {
            lp.continues.push(j)
        };
        Ok(())
    }

    /// The keys of a place, pushed in order, and the path naming it. A place ending in `[]`
    /// appends, which only an assignment may do. `$GLOBALS[k]…` starts from the request's
    /// variable its first key names; `$$name…` from the variable its name, pushed first, names.
    fn path(
        &mut self,
        e: &mut Emitter,
        place: &Expr<'_>,
        append_ok: bool,
    ) -> Result<Path, Refusal> {
        let append = matches!(place, Expr::Dim(_, None, _));
        let mut keys: Vec<Option<&Expr<'_>>> = Vec::new();
        let mut at = place;
        loop {
            match at {
                Expr::Var(name, line) => {
                    e.at_line(*line);
                    let globals = *name == GLOBALS && !keys.is_empty();
                    if globals && keys.last().is_some_and(Option::is_none) {
                        return self.refuse(e, GLOBALS_APPEND);
                    }
                    let var = if globals { 0 } else { self.var(e, name)? };
                    self.keys(e, &keys, append_ok)?;
                    return Ok(Path {
                        var,
                        depth: keys.len() as u32,
                        append,
                        root: if globals { Root::Globals } else { Root::Var },
                    });
                }
                Expr::VarVar(name, line) => {
                    self.expr(e, name)?;
                    e.at_line(*line);
                    self.keys(e, &keys, append_ok)?;
                    return Ok(Path {
                        var: 0,
                        depth: keys.len() as u32 + 1,
                        append,
                        root: Root::Named,
                    });
                }
                Expr::Dim(base, key, line) => {
                    e.at_line(*line);
                    keys.push(key.as_deref());
                    at = base;
                }
                _ => return self.refuse(e, "writing to this expression"),
            }
        }
    }

    /// The keys a place gathered from its outermost `[…]` inward, pushed innermost first; `[]`
    /// may end them where `append_ok`.
    fn keys(
        &mut self,
        e: &mut Emitter,
        keys: &[Option<&Expr<'_>>],
        append_ok: bool,
    ) -> Result<(), Refusal> {
        for (n, k) in keys.iter().rev().enumerate() {
            match k {
                Some(k) => self.expr(e, k)?,
                None if n + 1 == keys.len() && append_ok => {}
                None => return self.refuse(e, "[] outside an assignment"),
            }
        }
        Ok(())
    }

    /// A place's keys, pushed in order, and the path naming it; `[]` may end it.
    fn place(&mut self, e: &mut Emitter, x: &Expr<'_>) -> Result<Path, Refusal> {
        self.path(e, x, true)
    }

    /// `place op= value`, a variable's or an element's; its result pushed when `keep`.
    fn assign_op(
        &mut self,
        e: &mut Emitter,
        op: BinOp,
        place: &Expr<'_>,
        value: &Expr<'_>,
        line: u32,
        keep: bool,
    ) -> Result<(), Refusal> {
        e.at_line(line);
        if let Expr::Var(name, _) = place {
            let var = self.var(e, name)?;
            self.expr(e, value)?;
            e.emit(Op::Compound { var, op, keep });
            return Ok(());
        }
        let place = self.place(e, place)?;
        self.expr(e, value)?;
        e.at_line(line);
        e.emit(Op::CompoundDim { place, op, keep });
        Ok(())
    }

    /// `place ??= value`: the place is read quietly, and only where it reads null is the value
    /// computed and written. An element's keys are computed once.
    fn assign_coalesce(
        &mut self,
        e: &mut Emitter,
        place: &Expr<'_>,
        value: &Expr<'_>,
        line: u32,
    ) -> Result<(), Refusal> {
        e.at_line(line);
        if let Expr::Var(name, l) = place {
            e.at_line(*l);
            let var = self.var(e, name)?;
            e.emit(Op::LoadQuiet(var));
            let done = e.emit(Op::JumpIfNotNullKeep(0));
            self.expr(e, value)?;
            e.emit(Op::Store(var));
            let here = e.here();
            e.patch(done, here);
            return Ok(());
        }
        let mut at = place;
        while let Expr::Dim(base, key, l) = at {
            if key.is_none() {
                e.at_line(*l);
                return self.refuse(e, "[] read by ??=, which PHP refuses");
            }
            at = base;
        }
        let place = self.place(e, place)?;
        e.at_line(line);
        let peek = e.emit(Op::CoalesceDim { place, end: 0 });
        self.expr(e, value)?;
        e.at_line(line);
        e.emit(Op::StoreDim(Path {
            append: false,
            ..place
        }));
        let here = e.here();
        e.patch(peek, here);
        Ok(())
    }

    /// `list = value`: the value computed once, then each place written in turn, its key and its
    /// own keys computed when its turn comes; the value is left on the stack. A list with a place
    /// bound by reference takes a place as its source, made for a write.
    fn destructure(
        &mut self,
        e: &mut Emitter,
        pattern: &Pattern<'_>,
        value: &Expr<'_>,
        line: u32,
    ) -> Result<(), Refusal> {
        e.at_line(line);
        if !pattern.has_ref() {
            self.expr(e, value)?;
            return self.unpack(e, pattern);
        }
        match value {
            x if is_globals(x) => self.refuse(e, GLOBALS_REFERENCE),
            x if is_place(x) => {
                let source = self.path(e, x, false)?;
                e.at_line(line);
                e.emit(Op::ListSource(source));
                self.unpack_ref(e, pattern)?;
                e.at_line(line);
                e.emit(Op::ListEnd { keep: true });
                Ok(())
            }
            // PHP gives a notice and destructures the value.
            Expr::Call { .. } => {
                self.expr(e, value)?;
                e.at_line(line);
                e.emit(Op::Refuse(
                    "a list bound by reference to a call's value, which PHP gives a notice for",
                ));
                Ok(())
            }
            Expr::Refused { .. } => self.expr(e, value),
            _ => self.refuse(
                e,
                "a list bound by reference to a value that is not a place, which PHP refuses",
            ),
        }
    }

    /// The places of a list read by value from the value on the stack, which stays there.
    fn unpack(&mut self, e: &mut Emitter, pattern: &Pattern<'_>) -> Result<(), Refusal> {
        let mut index = 0;
        for place in &pattern.places {
            let Some(place) = place else {
                index += 1;
                continue;
            };
            self.list_key(e, place.key.as_ref(), &mut index)?;
            e.at_line(pattern.line);
            e.emit(Op::ListGet);
            match &place.target {
                Target::List(inner) => {
                    self.unpack(e, inner)?;
                    e.emit(Op::Pop);
                }
                Target::Place(x) => self.put(e, x, pattern.line)?,
            }
        }
        Ok(())
    }

    /// The places of a list whose source is the innermost one [`Op::ListSource`] or
    /// [`Op::ListCell`] made: each bound by reference to its element, or read by value.
    fn unpack_ref(&mut self, e: &mut Emitter, pattern: &Pattern<'_>) -> Result<(), Refusal> {
        let mut index = 0;
        for place in &pattern.places {
            let Some(place) = place else {
                index += 1;
                continue;
            };
            self.list_key(e, place.key.as_ref(), &mut index)?;
            e.at_line(pattern.line);
            match &place.target {
                Target::Place(x) if place.by_ref.is_some() => {
                    e.emit(Op::ListCell);
                    let to = self.path(e, x, true)?;
                    e.at_line(pattern.line);
                    e.emit(Op::ListBind(to));
                }
                Target::Place(x) => {
                    e.emit(Op::ListGetRef);
                    self.put(e, x, pattern.line)?;
                }
                Target::List(inner) if inner.has_ref() => {
                    e.emit(Op::ListCell);
                    self.unpack_ref(e, inner)?;
                    e.emit(Op::ListEnd { keep: false });
                }
                Target::List(inner) => {
                    e.emit(Op::ListGetRef);
                    self.unpack(e, inner)?;
                    e.emit(Op::Pop);
                }
            }
        }
        Ok(())
    }

    /// The key a place of a list reads, pushed: the one it names, or the next int.
    fn list_key(
        &mut self,
        e: &mut Emitter,
        key: Option<&Expr<'_>>,
        index: &mut i64,
    ) -> Result<(), Refusal> {
        match key {
            Some(k) => self.expr(e, k),
            None => {
                let l = self.lit(Lit::Int(*index));
                *index += 1;
                e.emit(Op::Lit(l));
                Ok(())
            }
        }
    }

    /// Writes a walk's key, on the stack, to the variable `key` or the place `named`, and pops it.
    fn foreach_key(
        &mut self,
        e: &mut Emitter,
        key: Option<u32>,
        named: Option<&Expr<'_>>,
        line: u32,
    ) -> Result<(), Refusal> {
        if let Some(k) = key {
            e.emit(Op::Store(k));
            e.emit(Op::Pop);
        }
        if let Some(x) = named {
            self.put(e, x, line)?;
        }
        Ok(())
    }

    /// Writes the value on the stack into a place of a list, and pops it.
    fn put(&mut self, e: &mut Emitter, place: &Expr<'_>, line: u32) -> Result<(), Refusal> {
        match place {
            Expr::Var(name, l) => {
                e.at_line(*l);
                if *name == GLOBALS {
                    return self.refuse(e, GLOBALS_WRITTEN);
                }
                let n = self.var(e, name)?;
                e.emit(Op::Store(n));
            }
            _ => {
                let to = self.path(e, place, true)?;
                e.at_line(line);
                e.emit(Op::Raise(to.keys() as u32));
                e.emit(Op::StoreDim(to));
            }
        }
        e.emit(Op::Pop);
        Ok(())
    }

    /// A call: its function found, then each argument in turn, a place as its slot or its value
    /// and a call as the cell it returns or its value, as the function takes that position. Where
    /// `want_ref`, the cell the call returns by reference is kept for the next instruction.
    fn call(
        &mut self,
        e: &mut Emitter,
        name: &[u8],
        args: &[Expr<'_>],
        line: u32,
        want_ref: bool,
    ) -> Result<(), Refusal> {
        e.at_line(line);
        let n = self.name(&name.to_ascii_lowercase());
        e.emit(Op::Find(n));
        for (at, a) in args.iter().enumerate() {
            let at = at as u32;
            match a {
                Expr::Var(_, l) | Expr::VarVar(_, l) | Expr::Dim(_, _, l) if is_place(a) => {
                    let place = self.place(e, a)?;
                    e.at_line(*l);
                    e.emit(Op::Arg { n: at, place });
                }
                Expr::Call { name, args, line } => {
                    self.call(e, name, args, *line, true)?;
                    e.emit(Op::ArgCall(at));
                }
                a => {
                    self.expr(e, a)?;
                    e.emit(Op::ArgValue(at));
                }
            }
        }
        e.at_line(line);
        e.emit(Op::Call {
            name: n,
            argc: args.len() as u32,
            want_ref,
        });
        Ok(())
    }

    /// What `isset` or `empty` asks of: `$this` itself, which whp never sets, is asked of as null,
    /// as PHP asks of it outside an object; anything else is read as [`Self::quiet`] reads it.
    fn ask(&mut self, e: &mut Emitter, x: &Expr<'_>) -> Result<(), Refusal> {
        if let Expr::Var(b"this", line) = x {
            e.at_line(*line);
            let null = self.lit(Lit::Null);
            e.emit(Op::Lit(null));
            return Ok(());
        }
        self.quiet(e, x, true)
    }

    /// An expression read where an unset variable or a missing key is no error: it reads null.
    /// Where `ask`, as `isset` and `empty` read it.
    fn quiet(&mut self, e: &mut Emitter, x: &Expr<'_>, ask: bool) -> Result<(), Refusal> {
        match x {
            Expr::Var(name, line) => {
                e.at_line(*line);
                let n = self.var(e, name)?;
                e.emit(Op::LoadQuiet(n));
            }
            // `isset` and `empty` read the name quietly too; `??` reads it as any value.
            Expr::VarVar(name, line) => {
                match ask {
                    true => self.quiet(e, name, true)?,
                    false => self.expr(e, name)?,
                }
                e.at_line(*line);
                e.emit(Op::Named { quiet: true });
            }
            Expr::Dim(base, Some(key), line) if is_globals(base) => {
                self.expr(e, key)?;
                e.at_line(*line);
                e.emit(Op::Global { quiet: true });
            }
            Expr::Dim(base, Some(key), line) => {
                self.quiet(e, base, ask)?;
                self.expr(e, key)?;
                e.at_line(*line);
                e.emit(if ask { Op::DimAsk } else { Op::DimQuiet });
            }
            _ => self.expr(e, x)?,
        }
        Ok(())
    }

    fn expr(&mut self, e: &mut Emitter, x: &Expr<'_>) -> Result<(), Refusal> {
        match x {
            Expr::InstanceOf(_, _, line) | Expr::ObjectCast(_, line) => {
                e.at_line(*line);
                return self.refuse(e, OBJECTS);
            }
            Expr::New { .. }
            | Expr::Prop { .. }
            | Expr::MethodCall { .. }
            | Expr::StaticProp { .. }
            | Expr::StaticCall { .. }
            | Expr::ClassConst { .. }
            | Expr::ClassName(..)
            | Expr::Clone { .. }
            | Expr::Throw(..)
            | Expr::Magic(..) => {
                let (what, line) = unrun_expr(x).unwrap_or((OBJECTS, e.line));
                e.at_line(line);
                return self.refuse(e, what);
            }
            Expr::Null => {
                let l = self.lit(Lit::Null);
                e.emit(Op::Lit(l));
            }
            Expr::Bool(b) => {
                let l = self.lit(Lit::Bool(*b));
                e.emit(Op::Lit(l));
            }
            Expr::Int(i) => {
                let l = self.lit(Lit::Int(*i));
                e.emit(Op::Lit(l));
            }
            Expr::Float(x) => {
                let l = self.lit(Lit::Float(x.to_bits()));
                e.emit(Op::Lit(l));
            }
            Expr::Str(s) => {
                let l = self.lit(Lit::Str(s.as_slice().into()));
                e.emit(Op::Lit(l));
            }
            Expr::Interp(parts, line) => {
                e.at_line(*line);
                for p in parts {
                    match p {
                        Part::Text(t) => {
                            let l = self.lit(Lit::Str(t.as_slice().into()));
                            e.emit(Op::Lit(l));
                        }
                        Part::Expr(x) => self.expr(e, x)?,
                    }
                }
                e.emit(Op::Concat(parts.len() as u32));
            }
            Expr::Var(name, line) => {
                e.at_line(*line);
                let n = self.var(e, name)?;
                e.emit(Op::Load(n));
            }
            Expr::VarVar(name, line) => {
                self.expr(e, name)?;
                e.at_line(*line);
                e.emit(Op::Named { quiet: false });
            }
            Expr::Dim(base, key, line) => {
                let Some(key) = key else {
                    e.at_line(*line);
                    return self.refuse(e, "[] outside an assignment");
                };
                if is_globals(base) {
                    self.expr(e, key)?;
                    e.at_line(*line);
                    e.emit(Op::Global { quiet: false });
                    return Ok(());
                }
                self.expr(e, base)?;
                self.expr(e, key)?;
                e.at_line(*line);
                e.emit(Op::Dim);
            }
            Expr::Call { name, args, line } => self.call(e, name, args, *line, false)?,
            Expr::Unary(op, a, line) => {
                self.expr(e, a)?;
                e.at_line(*line);
                e.emit(Op::Unary(*op));
            }
            Expr::Cast(to, a, line) => {
                self.expr(e, a)?;
                e.at_line(*line);
                e.emit(Op::Cast(*to));
            }
            Expr::Bin(BinOp::And, a, b, _) => {
                self.expr(e, a)?;
                let short = e.emit(Op::JumpIfFalse(0));
                self.expr(e, b)?;
                e.emit(Op::ToBool);
                let done = e.emit(Op::Jump(0));
                let here = e.here();
                e.patch(short, here);
                let f = self.lit(Lit::Bool(false));
                e.emit(Op::Lit(f));
                let here = e.here();
                e.patch(done, here);
            }
            Expr::Bin(BinOp::Or, a, b, _) => {
                self.expr(e, a)?;
                let short = e.emit(Op::JumpIfTrue(0));
                self.expr(e, b)?;
                e.emit(Op::ToBool);
                let done = e.emit(Op::Jump(0));
                let here = e.here();
                e.patch(short, here);
                let t = self.lit(Lit::Bool(true));
                e.emit(Op::Lit(t));
                let here = e.here();
                e.patch(done, here);
            }
            Expr::Bin(op, a, b, line) => {
                self.expr(e, a)?;
                self.expr(e, b)?;
                e.at_line(*line);
                e.emit(Op::Bin(*op));
            }
            Expr::Coalesce(a, b) => {
                self.quiet(e, a, false)?;
                let done = e.emit(Op::JumpIfNotNullKeep(0));
                self.expr(e, b)?;
                let here = e.here();
                e.patch(done, here);
            }
            Expr::Ternary(c, then, otherwise) => match then {
                Some(then) => {
                    self.expr(e, c)?;
                    let skip = e.emit(Op::JumpIfFalse(0));
                    self.expr(e, then)?;
                    let done = e.emit(Op::Jump(0));
                    let here = e.here();
                    e.patch(skip, here);
                    self.expr(e, otherwise)?;
                    let here = e.here();
                    e.patch(done, here);
                }
                None => {
                    self.expr(e, c)?;
                    let done = e.emit(Op::JumpIfTruthyKeep(0));
                    self.expr(e, otherwise)?;
                    let here = e.here();
                    e.patch(done, here);
                }
            },
            Expr::Assign(place, value, line) => {
                e.at_line(*line);
                match &**place {
                    Expr::Var(name, l) => {
                        e.at_line(*l);
                        if *name == GLOBALS {
                            return self.refuse(e, GLOBALS_WRITTEN);
                        }
                        let n = self.var(e, name)?;
                        self.expr(e, value)?;
                        e.emit(Op::Store(n));
                    }
                    _ => {
                        let place = self.path(e, place, true)?;
                        self.expr(e, value)?;
                        e.emit(Op::StoreDim(place));
                    }
                }
            }
            Expr::AssignRef(place, source, line) => {
                if is_globals(place) || is_globals(source) {
                    e.at_line(*line);
                    return self.refuse(e, GLOBALS_REFERENCE);
                }
                if let Expr::Call {
                    name,
                    args,
                    line: at,
                } = &**source
                {
                    let place = self.place(e, place)?;
                    self.call(e, name, args, *at, true)?;
                    e.at_line(*line);
                    e.emit(Op::BindReturned(place));
                    return Ok(());
                }
                let place = self.place(e, place)?;
                let source = self.place(e, source)?;
                e.at_line(*line);
                e.emit(Op::AssignRef { place, source });
            }
            Expr::Destructure(pattern, value, line) => {
                self.destructure(e, pattern, value, *line)?
            }
            Expr::List(_, short, line) => {
                e.at_line(*line);
                return self.refuse(
                    e,
                    match short {
                        true => "an array element left out, which PHP refuses",
                        false => "list() outside an assignment, which PHP refuses",
                    },
                );
            }
            Expr::AssignOp(op, place, value, line) => {
                self.assign_op(e, *op, place, value, *line, true)?;
            }
            Expr::AssignCoalesce(place, value, line) => {
                self.assign_coalesce(e, place, value, *line)?
            }
            Expr::IncDec {
                pre,
                inc,
                place,
                line,
            } => {
                e.at_line(*line);
                let Expr::Var(name, _) = &**place else {
                    let place = self.place(e, place)?;
                    e.at_line(*line);
                    e.emit(Op::IncDecDim {
                        place,
                        pre: *pre,
                        inc: *inc,
                    });
                    return Ok(());
                };
                let var = self.var(e, name)?;
                e.emit(Op::IncDec {
                    var,
                    pre: *pre,
                    inc: *inc,
                });
            }
            Expr::Array(items, line, _) => {
                e.at_line(*line);
                e.emit(Op::NewArray);
                for item in items {
                    if let Some(line) = item.by_ref {
                        if matches!(item.value, Expr::Call { .. }) {
                            e.at_line(line);
                            return self.refuse(e, REFERENCES);
                        }
                        if let Some(k) = &item.key {
                            self.expr(e, k)?;
                        }
                        let source = self.place(e, &item.value)?;
                        e.at_line(line);
                        e.emit(match item.key {
                            Some(_) => Op::ArraySetRef(source),
                            None => Op::ArrayPushRef(source),
                        });
                        continue;
                    }
                    match &item.key {
                        Some(k) => {
                            self.expr(e, k)?;
                            self.expr(e, &item.value)?;
                            e.emit(Op::ArraySet);
                        }
                        None => {
                            self.expr(e, &item.value)?;
                            e.emit(Op::ArrayPush);
                        }
                    }
                }
            }
            Expr::Match {
                subject,
                arms,
                line,
            } => {
                e.at_line(*line);
                self.expr(e, subject)?;
                let mut to_arm = Vec::new();
                let mut default = None;
                for (n, (conds, _)) in arms.iter().enumerate() {
                    match conds {
                        Some(conds) => {
                            for c in conds {
                                e.emit(Op::Dup);
                                self.expr(e, c)?;
                                e.emit(Op::Bin(BinOp::Identical));
                                to_arm.push((n, e.emit(Op::JumpIfTrue(0))));
                            }
                        }
                        None => default = Some(n),
                    }
                }
                let to_default = match default {
                    Some(_) => Some(e.emit(Op::Jump(0))),
                    None => {
                        e.emit(Op::Unmatched);
                        None
                    }
                };
                let mut ends = Vec::new();
                for (n, (_, value)) in arms.iter().enumerate() {
                    let start = e.here();
                    for (arm, j) in &to_arm {
                        if *arm == n {
                            e.patch(*j, start);
                        }
                    }
                    if default == Some(n)
                        && let Some(j) = to_default
                    {
                        e.patch(j, start);
                    }
                    e.emit(Op::Pop);
                    self.expr(e, value)?;
                    ends.push(e.emit(Op::Jump(0)));
                }
                let here = e.here();
                for j in ends {
                    e.patch(j, here);
                }
            }
            Expr::Isset(places) => {
                let mut shorts = Vec::new();
                for (n, p) in places.iter().enumerate() {
                    if !matches!(
                        p,
                        Expr::Var(..) | Expr::VarVar(..) | Expr::Dim(_, Some(_), _)
                    ) {
                        return self.refuse(
                            e,
                            "isset() on something other than a variable or an element",
                        );
                    }
                    self.ask(e, p)?;
                    e.emit(Op::NotNull);
                    if n + 1 < places.len() {
                        shorts.push(e.emit(Op::JumpIfFalse(0)));
                    }
                }
                if !shorts.is_empty() {
                    let done = e.emit(Op::Jump(0));
                    let here = e.here();
                    for s in shorts {
                        e.patch(s, here);
                    }
                    let f = self.lit(Lit::Bool(false));
                    e.emit(Op::Lit(f));
                    let here = e.here();
                    e.patch(done, here);
                }
            }
            Expr::Empty(x) => {
                self.ask(e, x)?;
                e.emit(Op::Unary(UnOp::Not));
            }
            Expr::Include(kind, path, line) => {
                self.expr(e, path)?;
                e.at_line(*line);
                e.emit(Op::Include(*kind));
            }
            Expr::Print(x, line) => {
                self.expr(e, x)?;
                e.at_line(*line);
                e.emit(Op::Print);
            }
            Expr::Dir => {
                let l = self.lit(Lit::Str(self.dir.as_slice().into()));
                e.emit(Op::Lit(l));
            }
            Expr::File => {
                let l = self.lit(Lit::Str(self.path.as_slice().into()));
                e.emit(Op::Lit(l));
            }
            Expr::Line(n) => {
                let l = self.lit(Lit::Int(*n as i64));
                e.emit(Op::Lit(l));
            }
            Expr::Refused { what, line } => {
                e.at_line(*line);
                return self.refuse(e, *what);
            }
        }
        Ok(())
    }
}

/// Whether an expression is one PHP takes as a constant expression, as a parameter's default
/// must be: literals, and operators, arrays and their elements made of them.
fn constant(x: &Expr<'_>) -> bool {
    match x {
        Expr::Null
        | Expr::Bool(_)
        | Expr::Int(_)
        | Expr::Float(_)
        | Expr::Str(_)
        | Expr::Dir
        | Expr::File
        | Expr::Line(_)
        | Expr::Refused { .. }
        | Expr::InstanceOf(..)
        | Expr::ObjectCast(..) => true,
        Expr::Interp(parts, _) => parts.iter().all(|p| matches!(p, Part::Text(_))),
        Expr::Array(items, _, _) => items.iter().all(|item| {
            item.by_ref.is_none() && item.key.as_ref().is_none_or(constant) && constant(&item.value)
        }),
        Expr::Unary(_, a, _) => constant(a),
        Expr::Bin(_, a, b, _) | Expr::Coalesce(a, b) => constant(a) && constant(b),
        Expr::Dim(a, b, _) => constant(a) && b.as_deref().is_some_and(constant),
        Expr::Ternary(c, t, o) => constant(c) && t.as_deref().is_none_or(constant) && constant(o),
        _ => false,
    }
}

/// Whether an expression names a slot: a variable, or an element of one.
fn is_place(x: &Expr<'_>) -> bool {
    match x {
        Expr::Var(..) | Expr::VarVar(..) => true,
        Expr::Dim(base, _, _) => is_place(base),
        _ => false,
    }
}

/// Whether an expression is `$GLOBALS` itself, unindexed.
fn is_globals(x: &Expr<'_>) -> bool {
    matches!(x, Expr::Var(name, _) if *name == GLOBALS)
}

/// The first construct a page writes, in the order it writes them, which whp does not run yet:
/// a class, an object's syntax, an exception's, or a reference to a call in an array literal.
/// What it is, and its line.
fn first_unrun(stmts: &[Stmt<'_>]) -> Option<(&'static str, u32)> {
    stmts.iter().find_map(unrun_stmt)
}

fn unrun_stmt(s: &Stmt<'_>) -> Option<(&'static str, u32)> {
    let exprs = |xs: &[Expr<'_>]| xs.iter().find_map(unrun_expr);
    match &s.kind {
        StmtKind::Html(_) | StmtKind::Break(_) | StmtKind::Continue(_) => None,
        StmtKind::Echo(xs) | StmtKind::Unset(xs) | StmtKind::Global(xs) => exprs(xs),
        StmtKind::Expr(x) => unrun_expr(x),
        StmtKind::Return(x) => x.as_ref().and_then(unrun_expr),
        StmtKind::If { arms, otherwise } => arms
            .iter()
            .find_map(|(c, b)| unrun_expr(c).or_else(|| first_unrun(b)))
            .or_else(|| otherwise.as_deref().and_then(first_unrun)),
        StmtKind::While { cond, body } => unrun_expr(cond).or_else(|| first_unrun(body)),
        StmtKind::DoWhile { body, cond } => first_unrun(body).or_else(|| unrun_expr(cond)),
        StmtKind::For {
            init,
            cond,
            step,
            body,
        } => exprs(init)
            .or_else(|| exprs(cond))
            .or_else(|| exprs(step))
            .or_else(|| first_unrun(body)),
        StmtKind::Foreach {
            subject,
            key,
            value,
            body,
            ..
        } => unrun_expr(subject)
            .or_else(|| key.as_ref().and_then(unrun_target))
            .or_else(|| unrun_target(value))
            .or_else(|| first_unrun(body)),
        StmtKind::Function(f) => f
            .params
            .iter()
            .find_map(|p| p.default.as_ref().and_then(unrun_expr))
            .or_else(|| first_unrun(&f.body)),
        StmtKind::Block(b) => first_unrun(b),
        StmtKind::Switch { subject, cases } => unrun_expr(subject).or_else(|| {
            cases
                .iter()
                .find_map(|(c, b)| c.as_ref().and_then(unrun_expr).or_else(|| first_unrun(b)))
        }),
        StmtKind::Static(decls) => decls
            .iter()
            .find_map(|(_, x)| x.as_ref().and_then(unrun_expr)),
        StmtKind::Class(c) => Some(match c.attributes.first() {
            Some(a) => ("attributes", a.line),
            None if c.kind == ClassKind::Enum => ("enums", c.line),
            None => (CLASSES, c.line),
        }),
        StmtKind::Try { .. } => Some((EXCEPTIONS, s.line)),
    }
}

fn unrun_expr(x: &Expr<'_>) -> Option<(&'static str, u32)> {
    let exprs = |xs: &[Expr<'_>]| xs.iter().find_map(unrun_expr);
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
        | Expr::Refused { .. } => None,
        Expr::VarVar(name, _) => unrun_expr(name),
        Expr::Interp(parts, _) => parts.iter().find_map(|p| match p {
            Part::Text(_) => None,
            Part::Expr(x) => unrun_expr(x),
        }),
        Expr::Dim(base, key, _) => unrun_expr(base).or_else(|| key.as_deref().and_then(unrun_expr)),
        Expr::Call { args, .. } => exprs(args),
        Expr::Isset(xs) => exprs(xs),
        Expr::Unary(_, a, _)
        | Expr::Cast(_, a, _)
        | Expr::Empty(a)
        | Expr::Include(_, a, _)
        | Expr::Print(a, _)
        | Expr::IncDec { place: a, .. } => unrun_expr(a),
        Expr::Bin(_, a, b, _)
        | Expr::Coalesce(a, b)
        | Expr::Assign(a, b, _)
        | Expr::AssignOp(_, a, b, _)
        | Expr::AssignCoalesce(a, b, _) => unrun_expr(a).or_else(|| unrun_expr(b)),
        Expr::AssignRef(place, source, _) => unrun_expr(place).or_else(|| unrun_expr(source)),
        Expr::Ternary(c, then, otherwise) => unrun_expr(c)
            .or_else(|| then.as_deref().and_then(unrun_expr))
            .or_else(|| unrun_expr(otherwise)),
        Expr::Array(items, _, _) => items.iter().find_map(unrun_item),
        Expr::List(items, _, _) => items.iter().flatten().find_map(unrun_item),
        Expr::Destructure(pattern, value, _) => {
            unrun_pattern(pattern).or_else(|| unrun_expr(value))
        }
        Expr::Match { subject, arms, .. } => unrun_expr(subject).or_else(|| {
            arms.iter().find_map(|(conds, value)| {
                conds
                    .as_deref()
                    .and_then(exprs)
                    .or_else(|| unrun_expr(value))
            })
        }),
        Expr::New { line, .. } | Expr::Clone { line, .. } => Some((OBJECTS, *line)),
        Expr::Throw(_, line) => Some((EXCEPTIONS, *line)),
        Expr::Magic(_, line) => Some(("magic constants", *line)),
        Expr::Prop { base, line, .. } | Expr::MethodCall { base, line, .. } => {
            unrun_expr(base).or(Some((OBJECTS, *line)))
        }
        Expr::StaticProp { class, line, .. }
        | Expr::StaticCall { class, line, .. }
        | Expr::ClassConst { class, line, .. }
        | Expr::ClassName(class, line) => unrun_class(class).or(Some((CLASSES, *line))),
        // Refused where they are compiled, as they were before they were read.
        Expr::InstanceOf(a, class, _) => unrun_expr(a).or_else(|| unrun_class(class)),
        Expr::ObjectCast(a, _) => unrun_expr(a),
    }
}

/// A class named by a value: the value, as the page writes it.
fn unrun_class(class: &ClassRef<'_>) -> Option<(&'static str, u32)> {
    match class {
        ClassRef::Dynamic(x) => unrun_expr(x),
        _ => None,
    }
}

/// Each place of a list: its key, then what it writes, as the page writes them.
fn unrun_pattern(pattern: &Pattern<'_>) -> Option<(&'static str, u32)> {
    pattern.places.iter().flatten().find_map(|p| {
        p.key
            .as_ref()
            .and_then(unrun_expr)
            .or_else(|| match &p.target {
                Target::Place(x) => unrun_expr(x),
                Target::List(inner) => unrun_pattern(inner),
            })
    })
}

/// An item's key, its `&` to a call, then its value, as the page writes them.
fn unrun_item(item: &Item<'_>) -> Option<(&'static str, u32)> {
    let to_call = matches!(item.value, Expr::Call { .. });
    item.key
        .as_ref()
        .and_then(unrun_expr)
        .or_else(|| {
            item.by_ref
                .filter(|_| to_call)
                .map(|line| (REFERENCES, line))
        })
        .or_else(|| unrun_expr(&item.value))
}

/// What a `foreach` writes its key or value to, as the page writes it.
fn unrun_target(target: &AsValue<'_>) -> Option<(&'static str, u32)> {
    match target {
        AsValue::Var(_) => None,
        AsValue::Named(x) | AsValue::Place(x) => unrun_expr(x),
        AsValue::List(pattern) => unrun_pattern(pattern),
    }
}
