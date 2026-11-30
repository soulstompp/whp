// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A request: one page run to its end. What the request makes lives in blocks: the request's own,
//! dropped whole when the page has gone out, and one for each call, dropped when the call returns.
//! What a call gives back is copied out of its block first.
//!
//! PHP's frames are kept in the machine, never on Rust's stack: a call pushes a frame and a return
//! pops one, so a page may call as deep as its memory allows, and the request's state is all in
//! the machine at every instruction. So a request stops at any instruction that must wait, hands
//! its host what it waits on, and resumes there. The machine owns everything the request made,
//! and nothing in it borrows anything of the request's, so a request moves between threads whole.

mod answers;
mod arguments;
mod binding;
mod callbacks;
mod cloning;
mod closures;
mod constants;
mod drive;
mod enums;
mod errors;
mod extensions;
mod generators;
mod json;
mod lazy;
mod limits;
mod magic;
mod members;
mod opcache;
mod plugins;
mod sent;
mod settings;
mod throwing;
mod traces;
mod typed;

use crate::plugin::Change;
use answers::{Offset, Spot};
use drive::{Drive, Inner, Puts};
use generators::GenRun;
use limits::Clock;
use magic::{Asking, Hook};
use settings::{Display, stream_scheme};
use throwing::{Fast, Thrown};

pub(crate) use generators::METHODS as GENERATOR_METHODS;
pub(crate) use lazy::{PRINTED as WHP_PRINTED, is_whp_value};
pub(crate) use typed::{fit_value, ref_misfit};

use std::io::Write;
use std::time::Duration;

use hashbrown::{HashMap, HashSet};

use crate::Refusal;
use crate::block::{At, Blocks, CYCLE_COLLECTION, Held, Home, Owed};
use crate::builtins;
use crate::compile::{
    ArrayLit, CLOSURE_CLASS, Class, ClassSpec, Code, Function, GENERATOR_CLASS, Konst, Lit, Op,
    Page, Path, Root, STD_CLASS, SUPERGLOBALS,
};
use crate::http::{self, HttpRequest};
use crate::opcache::Dropped;
use crate::parse::{BinOp, CastTo, ClassKind, IncludeKind, UnOp};
use crate::store::Store;
use crate::value::{
    ArrayRef, CellRef, Key, Num, Numeric, ObjRef, Piece, Slot, Str, Value, byte, compare,
    identical, leading_int, loose_equal, nan_made, numeric, spaceship, text_piece, to_float,
    to_int, to_int_operand, to_key, to_number, truthy, type_name,
};

/// What a class declared where another of its name is already declared meets.
const REJECTED: &str = "a class PHP rejects as it is declared";

/// What a call meets returning with a variable whose place in PHP's order of release whp does
/// not know, holding an object.
const UNKNOWN_ORDER: &str = "a call's variables released in an order whp does not know";

/// What a destructor meets throwing while `exit` or a throwable no frame caught leaves the frames
/// under it.
const THROW_WHILE_ENDING: &str = "a throw out of a destructor while the request leaves its frames";

/// What a throw meets while messages the instruction that threw raised wait on the error handler,
/// which PHP calls before the throw.
const THROW_BEFORE_HANDLER: &str =
    "a throw while messages its instruction raised wait on the error handler";

/// What a pipe meets whose call takes its value by reference, which PHP throws for.
const PIPE_BY_REF: &str = "a by-reference parameter on the right of |>";

/// What a destructor meets that a `return` runs as it leaves a loop around a try statement it
/// is in, inside another it is in: a throw out of it is the outer statement's, which whp does not
/// reach from the return.
const LOOP_AROUND_TRY: &str =
    "a destructor a return runs leaving a loop between two try statements it is in";

/// What `unset` meets through a property `__get` gives, which PHP notices has no effect.
const UNSET_THROUGH_GET: &str =
    "unset through a property __get gives, an indirect modification PHP notices";

/// What an error handler meets warning of a variable not set that `count()`, `sizeof()` or
/// `get_class()` reads as an instruction of its own: PHP goes on past a handler's throw to the
/// call's own TypeError, the throw chained under it.
const LATE_CHAINED: &str = "a variable not set passed to count(), sizeof() or get_class() with \
                            an error handler, whose throw PHP chains under the call's TypeError";

/// What a variable not set meets passed to `in_array()` beside an array or a `strict` whp does
/// not work out as PHP does while compiling, which decides the line PHP warns on.
const IN_ARRAY_UNWORKED: &str = "a variable not set passed to in_array() on another line than \
                                 the call, beside an array PHP may work out while compiling and \
                                 whp does not";

/// What PHP throws where a method is named by a value that is not a string.
const METHOD_NAME: &[u8] = b"Method name must be a string";

/// What PHP throws where a `new`, an `instanceof` or a `::` names its class by a value that is
/// neither a string nor an object.
const NOT_A_CLASS_NAME: &[u8] = b"Class name must be a valid object or a string";

/// The bits of a path's `props` for the keys after its root, `rest`, the tail of `keys`.
fn rest_props(path: Path, keys: &[Value], rest: &[Value]) -> u32 {
    u32::try_from(keys.len() - rest.len())
        .ok()
        .and_then(|n| path.props.checked_shr(n))
        .unwrap_or(0)
}

/// The bit of a path's `props` for its key `n`, 1 where that key is a property's name: 0 past
/// the bits `props` holds, since a path names no property there.
pub(crate) fn prop_bit(props: u32, n: usize) -> u32 {
    u32::try_from(n)
        .ok()
        .and_then(|n| props.checked_shr(n))
        .map_or(0, |p| p & 1)
}

/// What a request did, read when it ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// The bytes of its page.
    pub out_bytes: u64,
    /// The bytes the request's own block held, its growing strings among them.
    pub block_bytes: usize,
    /// The most bytes the request's blocks held at once.
    pub peak_bytes: usize,
    /// The calls of the page's own functions it made.
    pub calls: u64,
    /// The bytes the largest block of a call held.
    pub call_block_max: usize,
    /// The status PHP's process ends with: 0, or what `exit` gave it, as the process keeps it.
    pub status: u8,
    /// Whether PHP's server answers the request `500 Internal Server Error`: an error ended it
    /// that `display_errors` kept out of the page, before any of the page went out.
    pub server_error: bool,
}

/// What a request waits on before it can go on.
#[derive(Debug)]
pub enum Wait {
    /// `sleep()` or `usleep()`: the request waits this long.
    Sleep(Duration),
    /// A page the store has not kept: the host loads it ([`Store::load_on`]), hands it to the
    /// request ([`Request::loaded`]), and resumes the request, which includes it.
    Page {
        /// The page's path, as the page that includes it writes it.
        path: Vec<u8>,
        /// The directory of the page that includes it.
        from_dir: Vec<u8>,
        /// The request's working directory, where PHP looks for a relative path first.
        cwd: Vec<u8>,
        /// The request's `include_path`, along which PHP looks for a relative path.
        include_path: Vec<u8>,
    },
    /// A plugin's call that waits: the host polls the future to its end on its own runtime,
    /// hands the request its answer ([`Request::answered`]), and resumes the request, which
    /// goes on with the call's value or throws what it threw.
    Later(crate::plugin::Later),
    /// Bytes for a file on the host, a log's or `error_log()`'s: the host appends them to the
    /// file, making it where there is none, tells the request how that went
    /// ([`Request::appended`]), and resumes it.
    Append {
        /// The file's path, absolute.
        path: Vec<u8>,
        /// What is appended to it.
        bytes: Vec<u8>,
        /// The permissions a file made for it is given, before the process's umask.
        mode: u32,
    },
}

/// Where a request stands after it ran: waiting, or done.
#[derive(Debug)]
pub enum Step {
    /// It waits on this; its page so far has gone to the sink.
    Wait(Wait),
    /// It ended, its whole page gone to the sink.
    Done(Outcome),
}

/// What a host on the command line gives a request, as PHP's command line gives its page: the
/// page's path and its arguments as written, the process's environment in the order the process
/// received it, and when the request began.
#[derive(Debug, Clone, Default)]
pub struct CommandLine {
    /// The page's path as written on the command line, which `$argv[0]` and `$_SERVER`'s
    /// `PHP_SELF`, `SCRIPT_NAME`, `SCRIPT_FILENAME` and `PATH_TRANSLATED` give as it is.
    pub path: Vec<u8>,
    /// Every argument after the page, as written.
    pub args: Vec<Vec<u8>>,
    /// Each variable of the environment, its name and its value.
    pub env: Vec<(Vec<u8>, Vec<u8>)>,
    /// When the request began, since the Unix epoch.
    pub time: Duration,
}

/// What fills a request's superglobals, `$argv` and `$argc`: the command line, `whp serve` with
/// the HTTP request, or nothing. Under `whp serve` with no request given, as under nothing, a page
/// that reaches one is refused.
#[derive(Debug, Clone, Default)]
enum Host {
    #[default]
    None,
    CommandLine(CommandLine),
    Served(Option<Box<HttpRequest>>),
}

/// The superglobals PHP's command line makes for every request, after `$argv` and `$argc`, in
/// its order; the others are made once a page that names them begins.
const MADE_FIRST: [&[u8]; 5] = [b"_GET", b"_POST", b"_COOKIE", b"_FILES", b"_SERVER"];

/// The superglobals PHP's server makes for every request, in its order; the others are made once
/// a page that names them begins.
const SERVED_FIRST: [&[u8]; 4] = [b"_GET", b"_POST", b"_COOKIE", b"_FILES"];

/// The superglobals PHP makes for every request when `auto_globals_jit` is off, in its order,
/// after `$argv` and `$argc` on the command line.
const MADE_AT_ONCE: [&[u8]; 7] = [
    b"_GET",
    b"_POST",
    b"_COOKIE",
    b"_SERVER",
    b"_ENV",
    b"_REQUEST",
    b"_FILES",
];

/// The query's input variables, the first `max_input_vars` of them, and whether it held more,
/// which PHP's request startup warns of.
fn served_get(given: &HttpRequest, limits: &http::Limits) -> (Vec<http::Var>, bool) {
    http::query_vars_kept(&given.query, limits, limits.max_input_vars)
}

/// The `Cookie` header's input variables, the first `max_input_vars` of them, and whether it
/// held more, which PHP's request startup warns of.
fn served_cookies(given: &HttpRequest, limits: &http::Limits) -> (Vec<http::Var>, bool) {
    let header = http::header(&given.headers, b"cookie").unwrap_or_default();
    http::cookie_vars_kept(&header, limits)
}

/// `REQUEST_TIME_FLOAT` and `REQUEST_TIME` of a request that began at `time`.
fn request_time(time: Duration) -> (Value, Value) {
    let float = time.as_secs() as f64 + f64::from(time.subsec_micros()) / 1_000_000.0;
    (Value::Float(float), Value::Int(time.as_secs() as i64))
}

/// Whether an environment variable's name is one PHP keeps in `$_ENV` and `$_SERVER`: not empty,
/// and with no space, `.`, `[` or `=` in it.
fn kept_env_name(name: &[u8]) -> bool {
    !name.is_empty() && !name.iter().any(|b| matches!(b, b' ' | b'.' | b'[' | b'='))
}

/// One request, which its host drives: [`Request::resume`] runs it until it ends or must wait.
/// The request owns everything it has made, so it moves whole between threads while it waits.
pub struct Request<'s, S: Store + ?Sized> {
    machine: Machine<'s, S>,
}

impl<'s, S: Store + ?Sized> Request<'s, S> {
    /// A request for `entry`, which its host has fetched. Its working directory is `entry`'s own
    /// directory, as PHP's server has it, until [`Request::in_dir`] gives it another.
    pub fn new(store: &'s S, entry: &'static Page) -> Self {
        let mut machine = Machine::new(store);
        machine.cwd = entry.dir.clone();
        machine.start(entry);
        Request { machine }
    }

    /// Gives the request its working directory, an absolute path: on the command line, the
    /// process's. A relative include looks there first.
    pub fn in_dir(&mut self, cwd: &[u8]) {
        self.machine.cwd = cwd.into();
    }

    /// Gives the request what PHP's command line gives its page, before it first runs: `$argv`,
    /// `$argc`, `$_SERVER` and `$_ENV` are made of it, and the other superglobals empty.
    /// Without it, and under `whp serve`, a page that reaches a superglobal or `$GLOBALS` as a
    /// whole is refused, and `$argv` and `$argc` are plain variables.
    pub fn command_line(&mut self, given: CommandLine) {
        self.machine.host = Host::CommandLine(given);
    }

    /// Runs the request on from where it stopped, writing its page to `sink`, until it ends or
    /// must wait.
    pub fn resume(&mut self, sink: &mut dyn Write) -> Result<Step, Refusal> {
        // The page's own time is the polls' time: what the host does while it waits is not.
        self.machine.poll_begins();
        let ran = self.machine.run(sink);
        self.machine.poll_ends();
        let ran = ran?;
        if ran.is_none() && self.machine.head.is_none() {
            self.machine.head = Some(self.machine.content_type());
        }
        match ran {
            Some(wait) => Ok(Step::Wait(wait)),
            None => Ok(Step::Done(Outcome {
                out_bytes: self.machine.out_bytes,
                block_bytes: self.machine.blocks.request_bytes(),
                peak_bytes: self.machine.blocks.peak_bytes(),
                calls: self.machine.calls,
                call_block_max: self.machine.blocks.call_block_max(),
                status: self.machine.status,
                server_error: self.machine.server_error,
            })),
        }
    }

    /// What reads the bytes the request's blocks hold, after the request has gone too: 0 once
    /// it has gone.
    #[cfg(feature = "count")]
    pub fn held_bytes(&self) -> crate::HeldBytes {
        self.machine.blocks.held_bytes()
    }

    /// What the request has written to stderr since this was last asked, as PHP's process writes
    /// it there: the errors `log_errors` logs, and those `display_errors` shows on stderr.
    pub fn stderr(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.machine.stderr)
    }

    /// Served by `whp serve`, the response's head as PHP's server sends it, once it has: its
    /// `Content-type` (none where it sends no such header), as `default_mimetype` and
    /// `default_charset` said when the page's first bytes left PHP's output buffer, or when it
    /// ended. Nothing until then: the host sends none of the page before it.
    pub fn head(&self) -> Option<Option<&[u8]>> {
        self.machine.head.as_ref().map(Option::as_deref)
    }

    /// Tells the request it is served by `whp serve`, as PHP's server serves a page: it prints
    /// errors as HTML, and runs a page through OPcache once the page's file is two seconds old
    /// ([`Page::modified_at`]), and the request refuses what OPcache answers otherwise.
    /// Until [`Request::http`] gives it the HTTP request, nothing fills its superglobals: a page
    /// that reaches one, or `$GLOBALS` as a whole, is refused.
    pub fn served(&mut self) {
        self.machine.host = Host::Served(None);
        self.machine.opcache.on = opcache::ENABLE;
        self.machine.blocks.serve();
        self.machine.html_errors = true;
    }

    /// Tells the request it is served by `whp serve`, as [`Request::served`] does, and gives it
    /// the HTTP request, which fills its superglobals as PHP's server fills them, before it first
    /// runs: `$_GET`, `$_POST`, `$_COOKIE` and `$_FILES` for every request, and `$_SERVER`,
    /// `$_ENV` and `$_REQUEST` once a page that names them begins. `$argv` and `$argc` are plain
    /// variables. `$_POST` and `$_FILES` are made of the form its host read off the body
    /// ([`crate::read_form`]), each file already written where its `tmp_name` says. A request
    /// whose query or cookies hold more input variables than PHP takes is refused before its page.
    pub fn http(&mut self, given: HttpRequest) {
        self.served();
        self.machine.host = Host::Served(Some(Box::new(given)));
    }

    /// Hands the request the page it waited on, which its include runs when it resumes. The
    /// request never asks the store for it again, so a store need not keep what it loads.
    pub fn loaded(&mut self, page: &'static Page) {
        self.machine.loaded = Some(page);
    }

    /// Gives the request the plugins its host compiled in, before it first runs: their
    /// functions, classes and constants are the page's to use as PHP's own are.
    pub fn plugins(&mut self, host: &'static crate::plugin::Host) {
        self.machine.plugins = Some(host);
        self.machine.blocks.compiled_in(host);
    }

    /// Gives the request the settings of the process it runs in, before it first runs: what
    /// `ini_get` and the other setting functions read. Without it the request has PHP's own
    /// defaults, as PHP has them with no php.ini. What the page sets is the request's own.
    pub fn settings(&mut self, process: &'static crate::ini::Process) {
        self.machine.process = Some(process);
    }

    /// Hands the request the answer of the plugin's future it waited on ([`Wait::Later`]):
    /// when it resumes, the call gives that value, throws that throwable, or is refused.
    pub fn answered(&mut self, answer: Result<crate::plugin::Data, crate::plugin::Stop>) {
        self.machine.answer = Some(answer);
    }

    /// Has `memory_get_usage()` and `memory_get_peak_usage()` answer whp's count of what PHP would
    /// hold, never below PHP's own answer, as the checks of the count read it; whp has neither
    /// function otherwise.
    #[cfg(feature = "count")]
    pub fn count_memory(&mut self) {
        self.machine.blocks.answer_memory();
    }

    /// Tells the request how the append it waited on went ([`Wait::Append`]): done, or the
    /// error the host met opening or writing the file.
    pub fn appended(&mut self, answer: std::io::Result<()>) {
        self.machine.errors.appended = Some(answer.map_err(|e| e.raw_os_error()));
    }

    /// Audits every array's, every cell's and every object's holder count as the request runs:
    /// after each of its first 20,000 instructions, every 1,000th to a million, and every
    /// 100,000th past it. A count that differs from the holders found stops the request with a
    /// panic naming it.
    #[cfg(feature = "count")]
    pub fn audit_counts(&mut self) {
        self.machine.audits = true;
    }

    /// A refusal met while the host did what the request waited on, such as a page it could not
    /// load, placed at the request's include.
    pub fn failed(&self, r: Refusal) -> Refusal {
        match self.machine.waiting_at {
            Some((path, line)) if r.line == 0 && r.file.is_empty() => Refusal {
                line,
                ..r.in_file(path)
            },
            _ => r,
        }
    }

    /// Runs the request to its end on the calling thread, writing its page to `sink`: each
    /// sleep blocks the thread, and each page is loaded from the request's store where the
    /// request waits for it. It has no runtime to poll a plugin's wait on, and refuses one by the
    /// plugin's call, at its line.
    pub fn finish(mut self, sink: &mut dyn Write) -> Result<Outcome, Refusal> {
        loop {
            match self.resume(sink)? {
                Step::Done(outcome) => return Ok(outcome),
                Step::Wait(Wait::Sleep(d)) => std::thread::sleep(d),
                Step::Wait(Wait::Page {
                    path,
                    from_dir,
                    cwd,
                    include_path,
                }) => {
                    let page = self
                        .machine
                        .store
                        .load_on(&path, &from_dir, &cwd, &include_path)
                        .map_err(|r| self.failed(r))?;
                    self.loaded(page);
                }
                Step::Wait(Wait::Later(later)) => {
                    let what = format!(
                        "a wait of the plugin's {}(), which a request run on its own thread has \
                         no runtime to poll",
                        later.function()
                    );
                    return Err(self.failed(Refusal::at(what, 0)));
                }
                Step::Wait(Wait::Append { .. }) => {
                    let what = "a log written to a file, which a request run on its own thread \
                                has no host to write";
                    return Err(self.failed(Refusal::at(what, 0)));
                }
            }
        }
    }
}

/// Runs `entry` as one request to its end, writing its page to `sink`, as
/// [`Request::finish`] runs it: each sleep blocks the thread, and each page is loaded where the
/// request waits for it. No host fills its superglobals ([`Request::command_line`]).
pub fn run<S: Store + ?Sized>(
    store: &S,
    entry: &'static Page,
    sink: &mut dyn Write,
) -> Result<Outcome, Refusal> {
    Request::new(store, entry).finish(sink)
}

/// Where the request's end stands, once its page has run, or `exit` has unwound every frame.
/// Its shutdown functions are refused before it.
enum Ending {
    /// The walk over the request's variables, from the last back: the names in order, the next
    /// to look at counting down, and whether this walk has released any.
    Walk {
        names: Vec<Box<[u8]>>,
        next: usize,
        released: bool,
    },
    /// The destructor of every object still alive, by id: the place to look from.
    Objects(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FrameKind {
    Main,
    Function,
    Include,
    /// A destructor's call, run when its object's last holder went.
    Destructor,
    /// A destructor's call that a cycle collection runs.
    Collected,
}

#[derive(Clone, Copy)]
struct Frame {
    page: &'static Page,
    code: &'static Code,
    pc: usize,
    /// The block whose variables the frame reads: its call's, or the request's.
    scope: Home,
    base: usize,
    walks: usize,
    kind: FrameKind,
    /// Whether its caller takes a cell it returns by reference.
    want_ref: bool,
    /// The run of a page the frame belongs to: 0 for the entry page's, each include's numbered
    /// after it.
    run: u32,
    /// Whether a call is returning: its value lies on the stack at its base, and its variables are
    /// being let go, each destructor that falls due running before the next release.
    leaving: bool,
    /// The cell a returning call hands its caller by reference, with one holder.
    kept: Option<CellRef>,
    /// Whether `exit` is unwinding the frame, and whether what it holds has been let go.
    unwinding: bool,
    unwound: bool,
    /// Whether a `return` is letting go of what a loop around every try statement it is in
    /// holds: a throw out of a destructor that runs passes the frame's try statements.
    returning: bool,
    /// The class whose method the frame runs, which `self` names and whose members it reaches,
    /// and the class called, which `static` names.
    class: Option<&'static Class>,
    called: Option<&'static Class>,
    /// What a call the machine makes for an instruction does with its value.
    inner: Inner,
    /// The hook the frame runs for a property, with its object and the property's name: PHP calls
    /// that hook for that property of that object again only once it has returned.
    hook: Option<(ObjRef, Str, Hook)>,
    /// The function a call runs, with the number of arguments it was given; or how a page's
    /// run was included.
    func: Option<(&'static Function, u32)>,
    included: Option<IncludeKind>,
    /// How many of the machine's calls, lists and copies under way were there when it began.
    marks: Marks,
    /// Whether the call that began the frame was made from code in strict mode, whose mode a
    /// parameter's default is converted in.
    strict_call: bool,
    /// Where the frame is a call a walk over an object of a plugin's class that iterates makes
    /// of its `InternalIterator`, or of the object's `getIterator()`, which PHP makes without a
    /// call a trace shows: whether the walk is a built-in's (`iterator_to_array()` and the
    /// rest) rather than a `foreach`.
    unseen: Option<bool>,
    /// Whether `call_user_func()` given a spread or a named argument made the call, from inside
    /// its own.
    user_call: bool,
    /// The closure a call of one runs, which the call holds while it runs; a generator's frame
    /// runs its closure, which the generator holds.
    closure: Option<ObjRef>,
    /// Where the frame is a generator's, running: its generator and what the frame under it
    /// wants of it.
    generating: Option<GenRun>,
}

/// How long the machine's lists of what its instructions have under way were when a frame
/// began: a throw caught in the frame, or leaving it, cuts them back to these.
#[derive(Clone, Copy, Default)]
struct Marks {
    pending: u32,
    lists: u32,
    cloning: u32,
    debugged: u32,
    jsoned: u32,
    nulled: u32,
    texting: u32,
    silences: u32,
}

/// A `foreach` walking an array or an object: by value, the array or the object it holds; by
/// reference, the cell it holds, and the array or object that cell held when the walk last
/// stepped.
struct Walk {
    on: On,
    pos: usize,
    /// The cell a walk by reference holds; it holds no array or object of its own then.
    cell: Option<CellRef>,
    /// The object PHP makes for a walk over an `Iterator` once it has the iterator, which takes
    /// an id of its own and goes after the iterator when the walk ends.
    keeper: Option<ObjRef>,
    /// The `IteratorAggregate` a walk over one holds until the iterator's first `valid()` has
    /// answered.
    aggregate: Option<Value>,
}

/// What a walk walks: an array, or an object's properties, with the array of those made on it
/// as the walk last saw it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum On {
    Array(ArrayRef),
    Object(ObjRef, Option<ArrayRef>),
    /// An object of a class that implements `Iterator`, walked through its methods.
    Iter(ObjRef),
    /// Nothing: a `foreach` over a value that is neither, which PHP warns of and skips.
    Nothing,
}

const NOT_AN_ARRAY_BY_REF: &str = "foreach by reference over something other than an array";

/// What PHP deprecates of false written into as an array.
const FALSE_TO_ARRAY: &[u8] = b"Automatic conversion of false to array is deprecated";

/// What a write through false refuses where the error handler takes the deprecation it raises:
/// PHP calls the handler before it makes the array, and writes nothing where the handler changed
/// what holds the false.
const FALSE_HANDLED: &str = "an array made of false, whose deprecation the error handler takes, \
                             which PHP makes only once the handler returns";

/// What a walk over an object refuses where the array of the properties made on the object was
/// made again as it walked, its places moved.
const PROPS_MOVED: &str =
    "a foreach over an object whose properties moved to another block as it walked";

/// What a walk by reference over an object refuses where its variable is given another value as
/// it walks, which PHP walks from its start.
const OBJECT_REPLACED: &str =
    "a foreach by reference over an object whose variable is given another value as it walks";

/// How an element is read: as an expression reads it, where a missing one is refused; quietly,
/// as `??` and `??=` read it, where it reads null; or as `isset` and `empty` ask after it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Read {
    Loud,
    Quiet,
    Ask,
}

/// The function a call found before its arguments ran.
#[derive(Clone, Copy)]
enum Callee {
    Own(&'static Page, &'static Function),
    /// A method of the class of the object under the call's arguments.
    Method(&'static Page, &'static Function),
    /// `sleep()` or `usleep()`.
    Waits,
    Builtin(builtins::Builtin),
    /// A plugin's function, by its place among its host's.
    Plugin(u32),
    /// The call the page whp wrote for a plugin's class makes in each of its methods, to the
    /// class's Rust method of the same name.
    PluginMethod,
    /// A method another extension adds to a plugin's class, called on the object under the
    /// call's arguments: its addition, and its place among the addition's methods.
    Added(u32, u32),
    /// One of PHP's that takes its first argument by reference, by its lowercased name.
    ByRef(builtins::ByRef, &'static [u8]),
    /// One of PHP's that may name a class by a string.
    Classes(builtins::ClassBuiltin),
    /// A method called as `C::m()`: with the running method's `$this` where it is not static
    /// and that object is of the class named, and the class `static` names in it.
    Static {
        page: &'static Page,
        func: &'static Function,
        this: Option<ObjRef>,
        called: &'static Class,
    },
    /// `get_called_class()`.
    CalledClass,
    /// `func_num_args()`.
    NumArgs,
    /// `constant()`, or, where true, `defined()`.
    Constant(bool),
    /// `define()`.
    Define,
    /// `function_exists()`.
    FunctionExists,
    /// What a page asks of the extensions loaded.
    Extensions(extensions::Ask),
    /// What a page asks of the settings, or sets.
    Settings(settings::Ask),
    /// What a page asks of the messages it raised, or raises.
    Errors(errors::Ask),
    /// The constructor of a class that declares none: its arguments run and are let go.
    NoCtor,
    /// `gc_collect_cycles()`, whose collection may run destructors.
    Collect,
    /// `iterator_to_array()`, or, where false, `iterator_count()`, which may call an iterator's
    /// methods.
    Iterate(bool),
    /// `cases()`, `from()` or `tryFrom()` of an enum.
    Enum(enums::EnumCall, &'static Class),
    /// A method its class does not have, or the running code may not reach: its class's
    /// `__call`, with the object where there is one, or `__callStatic`, given the name as the page
    /// wrote it and the arguments as an array. Where `under`, the object lies under the
    /// arguments, as a `->` call leaves it.
    Hooked {
        page: &'static Page,
        func: &'static Function,
        name: Str,
        this: Option<ObjRef>,
        called: &'static Class,
        under: bool,
    },
    /// A closure's own code, the closure under the call's arguments: the closure holds what it
    /// took, its statics and its `$this`.
    Closure(&'static Page, &'static Function, ObjRef),
    /// `bind()`, `bindTo()`, `call()`, `fromCallable()` or `__invoke()` of `Closure`.
    ClosureOwn(closures::Own),
    /// `func_get_args()`.
    GetArgs,
    /// `is_callable()`.
    IsCallable,
    /// One of `Generator`'s own methods, the generator under the call's arguments.
    GeneratorOwn(generators::GenMethod),
    /// One of PHP's built-ins that calls a callable back.
    Back(callbacks::Back),
    /// `register_shutdown_function()`, `set_exception_handler()` or
    /// `restore_exception_handler()`.
    Handlers(callbacks::Handlers),
    /// One of the `Whp\` functions.
    Whp(lazy::WhpFn),
    /// The closure `Whp\map()`, `Whp\filter()` or `Whp\take()` made, under the call's
    /// arguments.
    WhpApply(ObjRef),
}

const REORDERING_A_WALK: &str = "reordering an array a foreach walks by reference";

/// A call whose arguments are running: its function, and the cells of the arguments it takes
/// by reference, by position, each with one holder.
struct Pending {
    callee: Callee,
    cells: Vec<(u32, CellRef)>,
    /// The name a call of a function found it by, lowercased; empty for a method.
    name: &'static [u8],
    /// What a call given spreads or named arguments has been sent so far.
    sent: Option<Box<sent::Sent>>,
    /// Whether its arguments are passed by value whatever the function takes, as
    /// `call_user_func()` passes them.
    by_value: bool,
    /// Whether the call is a call of a value, which PHP's trace always shows as a frame of its
    /// own.
    of_value: bool,
    /// How many operands were on the stack when it was found: its arguments lie above them.
    at: usize,
    /// Whether a built-in's trace shows it as a frame of its own, where the call decides that
    /// rather than the built-in.
    frame: Option<bool>,
    /// Whether it is the constructor call of a `new`, whose object lies under its arguments.
    newed: bool,
    /// Whether `call_user_func()` given a spread or a named argument makes it, from inside its
    /// own call.
    user_call: bool,
}

impl Pending {
    /// A call of `callee`, found by `name`, whose arguments are about to run.
    fn of(callee: Callee, name: &'static [u8]) -> Self {
        Pending {
            callee,
            cells: Vec::new(),
            name,
            sent: None,
            by_value: false,
            of_value: false,
            at: 0,
            frame: None,
            newed: false,
            user_call: false,
        }
    }
}

/// What one instruction leaves the machine to do.
enum Flow {
    Go,
    Done,
    Wait(Wait),
}

/// A cycle collection whose destructors run as frames: the objects whose destructors it runs, in
/// PHP's order, the next to run, the frames there were when it began, and whether
/// `gc_collect_cycles()` called it, which is given its count.
struct Collection {
    dtors: Vec<ObjRef>,
    next: usize,
    base: usize,
    manual: bool,
}

/// A variable not set that a place's instruction reads as a key, or as the value it writes
/// ([`Op::KeyVar`]): the variable, its line, the step of the place it stands for, and where on
/// the operand stack it was pushed.
struct HeldKey {
    at: At,
    line: u32,
    step: u32,
    pos: usize,
}

struct Machine<'s, S: Store + ?Sized> {
    blocks: Blocks,
    calls: u64,
    /// The calls of the page's own functions in progress.
    live_calls: usize,
    store: &'s S,
    out_bytes: u64,
    stack: Vec<Value>,
    frames: Vec<Frame>,
    walks: Vec<Walk>,
    /// The sources of the lists bound by reference being written, the innermost last: each the
    /// cell of the place or element it reads, with one holder for the list.
    lists: Vec<CellRef>,
    /// The pieces of a concatenation, kept from one to the next.
    pieces: Vec<Piece>,
    /// What the last built-in wrote to the page.
    printed: Vec<u8>,
    /// The functions declared, by their full names lowercased.
    functions: HashMap<&'static [u8], (&'static Page, &'static Function)>,
    /// The namespaced functions, by their full names lowercased, that a call of their name in
    /// their namespace found missing and fell back from to the global function.
    fell_back: HashSet<&'static [u8]>,
    /// The constants the page declared, by their keys: each namespace part lowercased, the last
    /// part as written.
    constants: HashMap<Box<[u8]>, Value>,
    /// The namespaced constants, by their keys, that a read of their name in their namespace found
    /// missing and fell back from to the global constant.
    const_fell_back: HashSet<&'static [u8]>,
    /// The classes declared, by lowercased name, each with the run of a page that declared it and
    /// that page, whose names its methods' code reads.
    classes: HashMap<&'static [u8], (&'static Class, u32, &'static Page)>,
    /// The classes declared, in PHP's order: each page's in the order it writes them, the pages
    /// in the order first run, with the place of each beside it.
    declared: Vec<&'static Class>,
    declared_at: Vec<(u32, u32)>,
    /// Each page run, by its place, numbered in the order first run.
    page_ranks: HashMap<usize, u32>,
    /// Each class's static properties, made at their first use, by the class's place: an array in
    /// the request's block the machine holds one holder of.
    static_props: HashMap<usize, ArrayRef>,
    /// The class whose static properties each of those arrays holds, where one of them is typed.
    static_owner: HashMap<ArrayRef, &'static Class>,
    /// Each enum whose cases have been made, by its place: all of a backed one's are made at
    /// once.
    enums_made: HashSet<usize>,
    /// The values of backed enums' cases, by their enum's place and their own among its
    /// constants.
    enum_values: HashMap<(usize, u32), Value>,
    /// The class constants computed, by their class's place and their own among its constants,
    /// one holder of each; and those being computed, the innermost last.
    consts: HashMap<(usize, u32), Value>,
    const_busy: Vec<(usize, u32)>,
    /// The classes whose constants and static properties are computed, as PHP computes them as
    /// a class's first object is made, by the class's place.
    classes_ready: HashSet<usize>,
    /// The runs of a page begun: the entry page's, then one for each include.
    runs: u32,
    included: HashSet<&'static [u8]>,
    /// Whether the entry page has been declared: its first run does it.
    started: bool,
    /// The page `auto_prepend_file` names, until it begins to run, and the page
    /// `auto_append_file` names, until it does.
    prepend: Option<&'static [u8]>,
    append: Option<&'static [u8]>,
    /// Whether the prepended page runs, and the entry page waits to begin after it.
    prepending: bool,
    /// Whether the entry page has ended and the appended page is to run.
    append_due: bool,
    /// The page the host loaded while the request waited, for the include that waited on it.
    loaded: Option<&'static Page>,
    /// The request's working directory, where a relative include looks first.
    cwd: Box<[u8]>,
    /// The page and line of the include the request waits at.
    waiting_at: Option<(&'static [u8], u32)>,
    /// The calls whose arguments are running, the innermost last.
    pending: Vec<Pending>,
    /// The cell the call just returned by reference, with one holder, for the instruction after
    /// a call that takes one.
    returned: Option<CellRef>,
    /// The statics of the page's functions, one cell each for the request, by the page's place
    /// and the static's number on it; the table holds one holder of each.
    statics: HashMap<(usize, u32), CellRef>,
    /// The top-level statics of each run of a page in progress, the entry page's first and each
    /// include's after it, the innermost last; each holds one holder of its cells, let go when
    /// its run ends.
    page_statics: Vec<Vec<(u32, CellRef)>>,
    /// The destructors running, the innermost last: each one's object, with the queue's holder of
    /// it, and the releases owed after it.
    dying: Vec<(ObjRef, Owed)>,
    /// For each run of a page included in progress, the request's variables its names listed
    /// first, the innermost last.
    include_names: Vec<Vec<Box<[u8]>>>,
    /// The request's end, once begun.
    ending: Option<Ending>,
    /// Whether the request's end has run to its last phase.
    ended: bool,
    /// The page and the line the request's end stands at: the entry page's last, or the `exit`
    /// that ended it.
    end_at: Option<(&'static Page, u32)>,
    /// The status the request ends with, as `exit` gave it.
    status: u8,
    /// Whether an `exit` came once the request's end had begun, or a throwable went uncaught
    /// there: no destructor runs after it.
    stopped: bool,
    /// Whether what PHP prints of an error is HTML, as its server prints it.
    html_errors: bool,
    /// The time the page itself has run, as `max_execution_time` counts it: the round's polls of
    /// the request, its waits left out.
    clock: Clock,
    /// What the request wrote to stderr and its host has not taken yet.
    stderr: Vec<u8>,
    /// The request's error handlers, and what the messages the instruction running raised
    /// write, written after it.
    errors: errors::Errors,
    /// The last message raised, for `error_get_last()`.
    last_error: Option<errors::Last>,
    /// The first error PHP raised as it compiled a page, past its grammar, once printed: its
    /// level, message, file and line. Every fatal error after it is printed as it, with its own
    /// trace.
    compile_fatal: Option<(i64, Vec<u8>, Vec<u8>, u32)>,
    /// The trace of the calls in progress the last fatal error was placed with, as an array
    /// the request holds, for `error_get_last()` once the error is printed.
    fatal_trace: Option<Value>,
    /// After a fatal error, while its frames are given up for the shutdown functions: every
    /// object alive then, each with its holders before, pinned; and the count of the request's
    /// memory before.
    fatal_end: Option<(Vec<(ObjRef, u32)>, u64)>,
    /// The objects a frame given up after a fatal error held, which PHP never lets go of: kept
    /// until the request's last phase.
    fatal_kept: Vec<ObjRef>,
    /// The `@`s whose operands run, the innermost last, and the level the innermost set, where
    /// the setting's is not the level messages are reported at.
    silences: Vec<errors::Silence>,
    level_set: Option<i64>,
    /// Whether PHP's server answers the request 500: an error ended it, not shown in the page,
    /// before any of the page went out.
    server_error: bool,
    /// The `Content-type` PHP's server sent the response's head with, once it has sent it (none
    /// where it sends no such header).
    head: Option<Option<Vec<u8>>>,
    /// The settings of the process the request runs in, where its host gave them; PHP's own
    /// defaults where it did not.
    process: Option<&'static crate::ini::Process>,
    /// The settings the request itself changed, by their place among the base's: its own, and
    /// gone with it.
    local: HashMap<usize, Option<Vec<u8>>>,
    /// What fills the variables PHP makes before the page's first line.
    host: Host,
    /// The superglobals the request has made, each once.
    made: Vec<&'static [u8]>,
    /// The request's entry page.
    entry: Option<&'static Page>,
    /// A cycle collection running its destructors.
    collection: Option<Collection>,
    /// The calls of the methods of PHP's interfaces the machine is making for instructions, the
    /// innermost last.
    drives: Vec<Drive>,
    /// The built-ins calling a callable back, the innermost last: where each stands.
    backs: Vec<callbacks::Backing>,
    /// Whether one of PHP's built-ins is beginning a call a `Whp\` old name gave way to.
    forwarding: bool,
    /// Whether a callable is being found as the twin's own code finds it, in a namespace's
    /// function, with no class in scope and no `$this`.
    unscoped: bool,
    /// The functions `register_shutdown_function()` registered, each with its arguments, in the
    /// order registered, and how many have run.
    shutdowns: Vec<callbacks::Shutdown>,
    shut: usize,
    /// Whether the request's end has begun running its shutdown functions.
    shutting: bool,
    /// The handler `set_exception_handler()` set, null where there is none, and those it set
    /// before, for `restore_exception_handler()`.
    exception_handler: Value,
    handlers: Vec<Value>,
    /// The handlers running, each taking a throwable no frame caught, the innermost last.
    handling: Vec<Value>,
    /// Whether a class declared implements `ArrayAccess`, so that a write through `[]` may call
    /// its methods.
    array_access: bool,
    /// The copies `clone` is making, the innermost last, each with the places of its `readonly`
    /// properties set again while it is made.
    cloning: Vec<(ObjRef, Vec<u32>)>,
    /// The `var_dump` and `print_r` calls whose arguments' `__debugInfo` are being called, the
    /// innermost last.
    debugged: Vec<magic::Debugging>,
    /// The `json_encode` calls whose objects' `jsonSerialize()` are being called, the innermost
    /// last.
    jsoned: Vec<json::Jsonning>,
    /// The built-in calls whose deprecations of the nulls they are passed are being raised, the
    /// innermost last.
    nulled: Vec<arguments::Nulled>,
    /// The instructions on an element of an `ArrayAccess` object that wait on the error handler,
    /// each to run again once it has returned: its frame's depth, the instruction, the stack's
    /// length with the object on top, the object and the key; the innermost last.
    held_owns: Vec<(usize, usize, usize, ObjRef, Value)>,
    /// The returns by reference of a value that is no variable whose notice the error handler
    /// takes before the return runs again: the frame's depth and its next instruction; the
    /// innermost last.
    noticed_returns: Vec<(usize, usize)>,
    /// The keys of the place the next instruction reaches that are variables not set, and its
    /// value where it is one ([`Op::KeyVar`]), each with its line and its step: PHP warns of each
    /// as it comes to that step.
    held_keys: Vec<HeldKey>,
    /// Where on the operand stack the place the running instruction reaches begins: the held
    /// keys pushed from there are its own, any below an enclosing place's. None outside such an
    /// instruction.
    held_base: usize,
    /// The depths of the frames whose `unset` of a declared property let go of a value whose
    /// destructor is due: while it runs, PHP still counts the property on its object.
    unsetting: Vec<usize>,
    /// The copies of arrays a built-in's call made to write the `__toString` of their objects
    /// into before it runs.
    texting: Vec<ArrayRef>,
    /// The throws not caught yet, the innermost last; the throwable a catch is being chosen for;
    /// and the `finally`s running, the innermost last.
    throws: Vec<Thrown>,
    caught: Option<ObjRef>,
    fasts: Vec<Fast>,
    /// What OPcache does to the request in PHP's server, where `whp serve` serves it.
    opcache: opcache::Opcache,
    /// The plugins the request's host compiled in, beside whp's base, which every host has: the
    /// base alone where the request is given no host.
    plugins: Option<&'static crate::plugin::Host>,
    /// The arguments of the base's call running, as the request holds them.
    base_args: Vec<Value>,
    /// What the base's call running drew from a page's engine, once the draw is done; the engine
    /// whose `generate()` it waits on once it ends, with the draw under way; and the base's calls
    /// waiting on one, each the next last.
    base_drawn: Option<Result<crate::random::Drawn, crate::random::Failure>>,
    base_generate: Option<(ObjRef, crate::random::Pending)>,
    generating: Vec<plugins::Generating>,
    /// The plugin's call the request waits on, and the answer its host handed it.
    later: Option<plugins::Waiting>,
    answer: Option<Result<crate::plugin::Data, crate::plugin::Stop>>,
    /// The objects of classes not a plugin's that a plugin's answer made, whose constructors
    /// run once it is pushed; the lists of those under way, each the next last; and the
    /// properties each constructor running gives its object after it.
    making: Vec<plugins::Making>,
    constructing: Vec<Vec<plugins::Making>>,
    made_late: Vec<plugins::Making>,
    /// The calls of callables a plugin's answer holds, made once it is pushed, in the order it
    /// holds them; and the lists of those under way, each the next last.
    calling: Vec<plugins::Calling>,
    applying: Vec<Vec<plugins::Calling>>,
    /// The parameters of the plugin's method running, for what it writes back.
    reaching: Option<&'static [crate::plugin::Param]>,
    /// The objects passed to the plugin's call whose answer is being made, which it may give
    /// back.
    answer_objects: Vec<ObjRef>,
    /// The object of the plugin's method whose answer is being made, and its class, which keeps
    /// what the answer makes for it to keep.
    answer_this: Option<(ObjRef, u32)>,
    /// The object whose plugin method runs, which what it keeps belongs to.
    reaching_this: Option<ObjRef>,
    /// The objects a plugin's call made for its answer, held until the answer is made.
    handed: Vec<ObjRef>,
    /// The objects a plugin's call read of what its object keeps, which it may give back.
    reachable: Vec<ObjRef>,
    /// Whether the `getIterator()` about to run is a walk's over an object of a plugin's class
    /// that iterates, and the `InternalIterator` it made for the walk, which is the walk's own
    /// object, as PHP makes one for a walk over its own classes.
    walk_internal: bool,
    walk_iterator: Option<ObjRef>,
    /// Whether the plugin's call running is a walk's `getIterator()`.
    walking: bool,
    /// Whether the walk about to begin is a built-in's rather than a `foreach`; and the
    /// `InternalIterator`s made for walks, each with whether its walk is a built-in's, whose
    /// calls a trace does not show.
    walk_collect: bool,
    internal_walks: Vec<(ObjRef, bool)>,
    /// What the call about to be entered runs besides its function: the closure, with the class
    /// its code runs in, and whether a callback built-in made the call.
    entering: closures::Entering,
    /// The arguments the built-in about to be called was given that it takes converted, by
    /// position, each with one holder: PHP's trace shows them as given.
    given: Vec<(usize, Value)>,
    /// The lines of the steps of the place the instruction running walks, where they are on more
    /// than one line: each step before the last is taken on its own.
    steps: &'static [u32],
    /// The arguments each call in progress was given past those its function names, by the
    /// number of frames there were once it began, the innermost last: kept where its code asks
    /// for them with `func_get_args()`.
    extra_args: Vec<(usize, Vec<Value>)>,
    /// Whether the holder counts are audited as the request runs, and the instructions it ran.
    #[cfg(feature = "count")]
    audits: bool,
    #[cfg(feature = "count")]
    ran: u64,
}

fn lit(l: &'static Lit) -> Value {
    match l {
        Lit::Null => Value::Null,
        Lit::Bool(b) => Value::Bool(*b),
        Lit::Int(i) => Value::Int(*i),
        Lit::Float(bits) => Value::Float(f64::from_bits(*bits)),
        Lit::Str(s) => Value::Str(Str::Page(s)),
    }
}

/// A page as the statics' table knows it: by its place, which stays the same for the request.
fn page_key(page: &'static Page) -> usize {
    std::ptr::from_ref(page) as usize
}

/// `&`, `|` or `^` of two strings, byte by byte: `|` as long as the longer, the others as the shorter.
fn bytewise(op: BinOp, x: &[u8], y: &[u8]) -> Vec<u8> {
    let (long, short) = if x.len() >= y.len() { (x, y) } else { (y, x) };
    match op {
        BinOp::BitOr => long
            .iter()
            .enumerate()
            .map(|(n, &c)| c | short.get(n).copied().unwrap_or(0))
            .collect(),
        BinOp::BitAnd => short.iter().zip(long).map(|(a, b)| a & b).collect(),
        _ => short.iter().zip(long).map(|(a, b)| a ^ b).collect(),
    }
}

/// `+`, `-`, `*`, `/` and `**` as PHP computes them: two ints stay an int while the answer fits,
/// and become a float where it would not; anything with a float is a float. `0 ** -1` is INF,
/// with PHP's deprecation.
fn arith(b: &Blocks, op: BinOp, x: Num, y: Num, line: u32) -> Result<Value, Refusal> {
    let floats = |f: fn(f64, f64) -> f64| Value::Float(f(x.float(), y.float()));
    Ok(match (op, x, y) {
        (BinOp::Div, _, _) if y.float() == 0.0 => {
            return Err(Refusal::throws(DIVISION_BY_ZERO, "Division by zero", line));
        }
        (BinOp::Add, Num::Int(p), Num::Int(q)) => {
            p.checked_add(q).map_or(floats(|a, b| a + b), Value::Int)
        }
        (BinOp::Sub, Num::Int(p), Num::Int(q)) => {
            p.checked_sub(q).map_or(floats(|a, b| a - b), Value::Int)
        }
        (BinOp::Mul, Num::Int(p), Num::Int(q)) => {
            p.checked_mul(q).map_or(floats(|a, b| a * b), Value::Int)
        }
        (BinOp::Div, Num::Int(p), Num::Int(q)) if p.checked_rem(q) == Some(0) => {
            p.checked_div(q).map_or(floats(|a, b| a / b), Value::Int)
        }
        (BinOp::Pow, _, _) => {
            let p = crate::math::pow(x, y);
            if let Some(d) = p.deprecated {
                b.note(crate::block::E_DEPRECATED, d, line);
            }
            p.value.value()
        }
        (BinOp::Add, _, _) => floats(|a, b| a + b),
        (BinOp::Sub, _, _) => floats(|a, b| a - b),
        (BinOp::Mul, _, _) => floats(|a, b| a * b),
        (BinOp::Div, _, _) => floats(|a, b| a / b),
        _ => unreachable!("an arithmetic operator"),
    })
}

/// Writes a piece of text to the page.
/// The write that makes an element's path writable, which names what PHP rejects on the way.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Writing {
    /// An assignment, or `unset`.
    Value,
    /// A reference taken or bound.
    Ref,
    /// A compound assignment.
    Compound,
    /// `++` or `--`.
    Step,
}

/// What `++` (`inc`) or `--` makes of a value: an int past its range becomes a float, null
/// becomes 1 under `++`, and a numeric string becomes its number, stepped. A string that is not
/// numeric is stepped as text under `++` and kept under `--` (the empty one becomes -1), null
/// is kept under `--` and a bool under either, each with what PHP raises.
fn stepped(blocks: &mut Blocks, old: Value, inc: bool, line: u32) -> Result<Value, Refusal> {
    use crate::block::{E_DEPRECATED, E_WARNING};
    let step = if inc { 1.0 } else { -1.0 };
    let old = match old {
        Value::Str(s) => match numeric(blocks.bytes(s)) {
            Numeric::Int(i) => Value::Int(i),
            Numeric::Float(x) => Value::Float(x),
            _ if inc => {
                blocks.note(
                    E_DEPRECATED,
                    "Increment on non-numeric string is deprecated, use str_increment() instead",
                    line,
                );
                let text = text_stepped(blocks.bytes(s));
                let d = blocks.current_block();
                return Ok(Value::Str(blocks.adopt(d, text)));
            }
            _ if blocks.bytes(s).is_empty() => {
                blocks.note(
                    E_DEPRECATED,
                    "Decrement on empty string is deprecated as non-numeric",
                    line,
                );
                return Ok(Value::Int(-1));
            }
            _ => {
                blocks.note(
                    E_DEPRECATED,
                    "Decrement on non-numeric string has no effect and is deprecated",
                    line,
                );
                return Ok(old);
            }
        },
        old => old,
    };
    Ok(match old {
        Value::Null if inc => Value::Int(1),
        Value::Null | Value::Bool(_) => {
            let text = format!(
                "{} on type {} has no effect, this will change in the next major version of PHP",
                if inc { "Increment" } else { "Decrement" },
                type_name(old)
            );
            blocks.note(E_WARNING, text, line);
            old
        }
        Value::Int(i) => {
            let n = if inc {
                i.checked_add(1)
            } else {
                i.checked_sub(1)
            };
            n.map_or(Value::Float(i as f64 + step), Value::Int)
        }
        Value::Float(x) => Value::Float(x + step),
        v @ (Value::Array(_) | Value::Object(_)) => {
            let mut m = match inc {
                true => b"Cannot increment ".to_vec(),
                false => b"Cannot decrement ".to_vec(),
            };
            m.extend(type_shown(blocks, v));
            return Err(Refusal::throws(TYPE_ERROR, m, line));
        }
        Value::Str(_) => unreachable!("a string stepped above"),
    })
}

/// A string that is not numeric, stepped as `++` steps it: its last letter or digit moves on,
/// carrying past `z`, `Z` and `9` into the one before, until a byte that is neither; a carry out
/// of the first puts `a`, `A` or `1` before it, as the first is. The empty string becomes `1`.
fn text_stepped(s: &[u8]) -> Vec<u8> {
    if s.is_empty() {
        return b"1".to_vec();
    }
    let mut out = s.to_vec();
    let mut first = None;
    for i in (0..out.len()).rev() {
        let (low, high) = match out[i] {
            b'a'..=b'z' => (b'a', b'z'),
            b'A'..=b'Z' => (b'A', b'Z'),
            b'0'..=b'9' => (b'0', b'9'),
            _ => return out,
        };
        if out[i] != high {
            out[i] += 1;
            return out;
        }
        out[i] = low;
        first = Some(low);
    }
    let lead = match first {
        Some(b'0') => b'1',
        Some(b) => b,
        None => return out,
    };
    out.insert(0, lead);
    out
}

/// The classes of what PHP throws for values and operators, by name.
const TYPE_ERROR: &[u8] = b"TypeError";
const ERROR: &[u8] = b"Error";
const ARITHMETIC_ERROR: &[u8] = b"ArithmeticError";
const DIVISION_BY_ZERO: &[u8] = b"DivisionByZeroError";

/// An arithmetic or bitwise operator as PHP writes it in its errors.
fn op_text(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Mod => "%",
        BinOp::Pow => "**",
        BinOp::BitAnd => "&",
        BinOp::BitOr => "|",
        BinOp::BitXor => "^",
        BinOp::ShiftLeft => "<<",
        BinOp::ShiftRight => ">>",
        _ => unreachable!("an arithmetic or bitwise operator"),
    }
}

/// A value's type as PHP names it in an error: an object by its class.
fn type_shown(b: &Blocks, v: Value) -> Vec<u8> {
    match v {
        Value::Object(o) => b.class_of(o).name.to_vec(),
        v => type_name(v).as_bytes().to_vec(),
    }
}

/// A value as PHP names it where its type alone is not enough: `true` and `false` by their value.
fn value_shown(b: &Blocks, v: Value) -> Vec<u8> {
    match v {
        Value::Bool(true) => b"true".to_vec(),
        Value::Bool(false) => b"false".to_vec(),
        v => type_shown(b, v),
    }
}

/// What PHP throws for `x op y`, where it does not take one of them.
fn unsupported(b: &Blocks, op: BinOp, x: Value, y: Value, line: u32) -> Refusal {
    let mut m = b"Unsupported operand types: ".to_vec();
    m.extend(type_shown(b, x));
    m.push(b' ');
    m.extend_from_slice(op_text(op).as_bytes());
    m.push(b' ');
    m.extend(type_shown(b, y));
    Refusal::throws(TYPE_ERROR, m, line)
}

/// A value as an operand of arithmetic, where PHP takes it as one: an array, an object and a
/// string that is not numeric are none.
fn operand(b: &Blocks, v: Value, line: u32) -> Result<Option<Num>, Refusal> {
    match takes_operand(b, v) {
        true => to_number(b, v, line).map(Some),
        false => Ok(None),
    }
}

/// `x` and `y` as the operands of `op`, `x` taken first, PHP throwing at the first it does not
/// take.
fn operands(b: &Blocks, op: BinOp, x: Value, y: Value, line: u32) -> Result<(Num, Num), Refusal> {
    let p = operand(b, x, line)?.ok_or_else(|| unsupported(b, op, x, y, line))?;
    let q = operand(b, y, line)?.ok_or_else(|| unsupported(b, op, x, y, line))?;
    Ok((p, q))
}

/// Whether arithmetic takes `v` as an operand at all.
fn takes_operand(b: &Blocks, v: Value) -> bool {
    match v {
        Value::Array(_) | Value::Object(_) => false,
        Value::Str(s) => numeric(b.bytes(s)) != Numeric::No,
        _ => true,
    }
}

/// `pow($num, $exponent)`: `$num ** $exponent`, its operands taken as `**` takes them.
pub(crate) fn power(b: &Blocks, x: Value, y: Value, line: u32) -> Result<Value, Refusal> {
    let (p, q) = operands(b, BinOp::Pow, x, y, line)?;
    arith(b, BinOp::Pow, p, q, line)
}

/// `x` and `y` as the int operands of `%`, a bitwise operator or a shift, `x` taken first.
fn int_operands(
    b: &Blocks,
    op: BinOp,
    x: Value,
    y: Value,
    line: u32,
) -> Result<(i64, i64), Refusal> {
    let int = |v: Value| match takes_operand(b, v) {
        true => to_int_operand(b, v, line),
        false => Err(unsupported(b, op, x, y, line)),
    };
    Ok((int(x)?, int(y)?))
}

/// What PHP throws for key `k`, which is no offset of what it reaches into: `doing` is what it
/// was doing (`Cannot access offset`), `place` where (`on array`).
fn offset_type(b: &Blocks, k: Value, doing: &str, place: &str, line: u32) -> Refusal {
    let mut m = doing.as_bytes().to_vec();
    m.extend_from_slice(b" of type ");
    m.extend(type_shown(b, k));
    m.push(b' ');
    m.extend_from_slice(place.as_bytes());
    Refusal::throws(TYPE_ERROR, m, line)
}

/// `k` as the key of an array an element is read or written in: an array or an object is none.
fn array_key(b: &Blocks, k: Value, place: &str, line: u32) -> Result<Key, Refusal> {
    match k {
        Value::Array(_) | Value::Object(_) => {
            Err(offset_type(b, k, "Cannot access offset", place, line))
        }
        k => to_key(b, k, line),
    }
}

/// `k` as the key of an array an element is unset in: an array or an object is none.
fn unset_key(b: &Blocks, k: Value, line: u32) -> Result<Key, Refusal> {
    match k {
        Value::Array(_) | Value::Object(_) => {
            Err(offset_type(b, k, "Cannot unset offset", "on array", line))
        }
        // Null is the empty string's key here without a word.
        Value::Null => Ok(Key::Str(Str::Page(b""))),
        k => to_key(b, k, line),
    }
}

/// `k` as an offset of a string a write or a read that is not quiet takes, with the text of the
/// warning PHP raises taking it: an int, or a string of one, taken without a word; a string that
/// only starts with an int, taken as that int, illegal; a float in the int range, a bool or null,
/// cast. Another string, an array and an object PHP throws for.
fn string_offset(b: &Blocks, k: Value, line: u32) -> Result<(i64, Option<Vec<u8>>), Refusal> {
    const CAST: &[u8] = b"String offset cast occurred";
    match k {
        Value::Int(i) => Ok((i, None)),
        Value::Str(s) => match (numeric(b.bytes(s)), leading_int(b.bytes(s))) {
            (Numeric::Int(i), _) => Ok((i, None)),
            (Numeric::Leading, Some(i)) => Ok((i, Some(illegal_offset(b.bytes(s))))),
            _ => Err(offset_type(b, k, "Cannot access offset", "on string", line)),
        },
        Value::Array(_) | Value::Object(_) => {
            Err(offset_type(b, k, "Cannot access offset", "on string", line))
        }
        Value::Float(x) if crate::value::INT_RANGE.contains(&x) => {
            Ok((x as i64, Some(CAST.to_vec())))
        }
        Value::Float(_) => Err(Refusal::at(
            "a float that is no int as a string offset",
            line,
        )),
        Value::Bool(x) => Ok((x as i64, Some(CAST.to_vec()))),
        Value::Null => Ok((0, Some(CAST.to_vec()))),
    }
}

/// The warning PHP raises writing more than one byte to a string's offset.
const ONLY_FIRST_BYTE: &[u8] = b"Only the first byte will be assigned to the string offset";

/// What a write into an array refuses where the error handler takes a message its key raises:
/// PHP calls the handler before it writes, and writes nothing where the handler throws.
const KEY_HANDLED: &str = "an array written at a key whose message the error handler takes, \
                           which PHP writes only once the handler returns";

/// What a compound assignment or `++`/`--` refuses where the error handler takes the warning
/// that a key, a property or a global variable is not set: PHP calls the handler before it
/// writes.
const MISSING_HANDLED: &str = "a compound write or ++/-- of a key, property or global variable not \
                               set, whose warning the error handler takes, which PHP writes only \
                               once the handler returns";

/// What a write to a string's offset refuses where the error handler takes a warning raised
/// before the byte is written, as [`KEY_HANDLED`] says.
const OFFSET_HANDLED: &str = "a string offset written with a warning the error handler takes, \
                              which PHP writes only once the handler returns";

/// What `settype()` refuses where the error handler takes a warning its conversion raises: PHP
/// calls the handler before it writes the variable, whatever the handler did to it.
const SETTYPE_HANDLED: &str = "settype() converting a value whose warning the error handler \
                               takes, which PHP writes only once the handler returns";

/// What a read of an array, and `array_key_exists()`, refuse where the error handler takes a
/// message the key raises: PHP reads the array after the handler returns where the array
/// outlives it, and finds nothing where the handler let go of the last holder of it. An array PHP
/// keeps with the page's code outlives every handler, and is read as whp reads it.
const READ_KEY_HANDLED: &str = "an array read at a key whose message the error handler takes, \
                                which PHP answers by whether the handler let go of the array";

/// What a `sprintf()` refuses where it warns under the error handler, or throws, and its format
/// is one PHP may work out while compiling and whp does not: whether its trace shows the call
/// hangs on whether PHP compiled it as an instruction of its own.
const SPRINTF_UNSURE: &str = "sprintf() of a format whp does not work out as PHP compiles it, \
                              warning under an error handler or throwing";

/// What an operator refuses that says something, or throws, where its last operand is a class
/// constant written on another line than its class, which PHP may work out as it compiles,
/// putting the operator on the class's line: whp does not tell whether it does.
const LINE_UNSURE: &str = "an operator whose last operand is a class constant on another line \
                           than its class, which PHP may work out as it compiles";

/// What a `call_user_func()` written across lines refuses, naming by a string a function another
/// page declared: PHP calls it on the call's own line where it knew the function as it compiled
/// the page, which hangs on the order the pages ran in.
const USER_CALL_ELSEWHERE: &str = "call_user_func() across lines naming a function another page \
                                   declared, whose line hangs on whether PHP knew it compiling \
                                   this page";

/// What a trace refuses through a call `call_user_func()` given a spread or a named argument
/// makes, which PHP makes from inside its own call: the trace shows that call, with its
/// arguments as it was given them, which whp does not keep.
pub(super) const USER_CALL_TRACE: &str = "a trace through call_user_func() given a spread or a \
                                          named argument, which PHP shows calling its callable";

/// What a compound assignment refuses where the error handler takes a message its operator
/// raises: PHP calls the handler before it writes, and writes nothing where the handler throws.
const COMPOUND_HANDLED: &str = "a compound assignment whose operator raises a message the error \
                                handler takes, which PHP writes only once the handler returns";

/// What `++` or `--` refuses where the error handler takes the deprecation of a string it
/// changes, as [`KEY_HANDLED`] says.
const STEP_HANDLED: &str = "++ or -- on a non-numeric string whose deprecation the error \
                            handler takes, which PHP writes only once the handler returns";

/// The warning PHP raises taking `key`, a string that only starts with an int, as a string
/// offset.
fn illegal_offset(key: &[u8]) -> Vec<u8> {
    [&b"Illegal string offset \""[..], key, b"\""].concat()
}

fn emit(
    blocks: &Blocks,
    out_bytes: &mut u64,
    sink: &mut dyn Write,
    p: Piece,
    line: u32,
) -> Result<(), Refusal> {
    let bytes = match &p {
        Piece::Str(s) => blocks.bytes(*s),
        Piece::Text(t) => t.bytes(),
    };
    *out_bytes += bytes.len() as u64;
    sink.write_all(bytes)
        .map_err(|e| Refusal::at(format!("writing the page out: {e}"), line))
}

impl<'s, S: Store + ?Sized> Machine<'s, S> {
    fn new(store: &'s S) -> Self {
        Machine {
            blocks: Blocks::new(),
            calls: 0,
            live_calls: 0,
            store,
            out_bytes: 0,
            stack: Vec::new(),
            frames: Vec::new(),
            walks: Vec::new(),
            lists: Vec::new(),
            pieces: Vec::new(),
            printed: Vec::new(),
            functions: HashMap::new(),
            fell_back: HashSet::new(),
            constants: HashMap::new(),
            const_fell_back: HashSet::new(),
            classes: HashMap::new(),
            declared: Vec::new(),
            declared_at: Vec::new(),
            page_ranks: HashMap::new(),
            static_props: HashMap::new(),
            static_owner: HashMap::new(),
            enums_made: HashSet::new(),
            enum_values: HashMap::new(),
            consts: HashMap::new(),
            const_busy: Vec::new(),
            classes_ready: HashSet::new(),
            runs: 0,
            included: HashSet::new(),
            started: false,
            prepend: None,
            append: None,
            prepending: false,
            append_due: false,
            loaded: None,
            cwd: Box::default(),
            waiting_at: None,
            pending: Vec::new(),
            returned: None,
            statics: HashMap::new(),
            page_statics: Vec::new(),
            dying: Vec::new(),
            include_names: Vec::new(),
            ending: None,
            ended: false,
            end_at: None,
            status: 0,
            stopped: false,
            html_errors: false,
            clock: Clock::default(),
            stderr: Vec::new(),
            errors: errors::Errors::default(),
            last_error: None,
            compile_fatal: None,
            fatal_trace: None,
            fatal_end: None,
            fatal_kept: Vec::new(),
            silences: Vec::new(),
            level_set: None,
            server_error: false,
            head: None,
            process: None,
            local: HashMap::new(),
            host: Host::None,
            made: Vec::new(),
            entry: None,
            collection: None,
            drives: Vec::new(),
            backs: Vec::new(),
            forwarding: false,
            unscoped: false,
            shutdowns: Vec::new(),
            shut: 0,
            shutting: false,
            exception_handler: Value::Null,
            handlers: Vec::new(),
            handling: Vec::new(),
            array_access: false,
            cloning: Vec::new(),
            debugged: Vec::new(),
            jsoned: Vec::new(),
            nulled: Vec::new(),
            held_owns: Vec::new(),
            noticed_returns: Vec::new(),
            held_keys: Vec::new(),
            held_base: usize::MAX,
            unsetting: Vec::new(),
            texting: Vec::new(),
            throws: Vec::new(),
            caught: None,
            fasts: Vec::new(),
            opcache: opcache::Opcache::new(opcache::ENABLE_CLI),
            plugins: Some(crate::plugin::base_host()),
            base_args: Vec::new(),
            base_drawn: None,
            base_generate: None,
            generating: Vec::new(),
            later: None,
            answer: None,
            making: Vec::new(),
            constructing: Vec::new(),
            made_late: Vec::new(),
            calling: Vec::new(),
            applying: Vec::new(),
            reaching: None,
            answer_objects: Vec::new(),
            answer_this: None,
            reaching_this: None,
            handed: Vec::new(),
            reachable: Vec::new(),
            walk_internal: false,
            walk_iterator: None,
            walking: false,
            walk_collect: false,
            internal_walks: Vec::new(),
            entering: closures::Entering::default(),
            given: Vec::new(),
            steps: &[],
            extra_args: Vec::new(),
            #[cfg(feature = "count")]
            audits: false,
            #[cfg(feature = "count")]
            ran: 0,
        }
    }

    /// Makes a page's functions callable and its classes declared, as PHP declares them when the
    /// page is reached, in its run numbered `run`. A class whose name is taken already, by
    /// another class or by one of PHP's, is left to its statement, which PHP rejects.
    fn declare(&mut self, page: &'static Page, run: u32, line: u32) -> Result<(), Refusal> {
        let next = self.page_ranks.len() as u32;
        self.page_ranks
            .entry(std::ptr::from_ref(page) as usize)
            .or_insert(next);
        for f in page.functions.iter().filter(|f| f.hoisted) {
            self.declare_function(page, f)?;
        }
        for c in page.classes.iter().filter(|c| c.hoisted) {
            if !self.classes.contains_key(&*c.key)
                && !builtins::php_has_class(&c.key)
                && self.parent_found(page, c, line).is_ok()
            {
                self.classes.insert(&c.key, (c, run, page));
                self.note_declared(page, c);
            }
        }
        Ok(())
    }

    /// Function `f` of `page` declared, refused at its declaration where its name is taken or a
    /// call of it in its namespace fell back to the global function.
    fn declare_function(
        &mut self,
        page: &'static Page,
        f: &'static Function,
    ) -> Result<(), Refusal> {
        let refused = |what: String| Err(Refusal::at(what, f.line).in_file(&page.path));
        if self.fell_back.contains(&*f.key) {
            return refused(crate::compile::FELL_BACK.to_string());
        }
        if self.functions.contains_key(&*f.key) {
            return refused(format!(
                "declaring {}() again",
                String::from_utf8_lossy(&f.name)
            ));
        }
        if builtins::php_has(&f.key) {
            return refused(builtins::declares_php_s(&f.key, &f.name));
        }
        if self.plugin_function(&f.key).is_some() {
            return refused(format!(
                "declaring {}(), which a plugin compiled in has",
                String::from_utf8_lossy(&f.name)
            ));
        }
        if lazy::key(&f.key).is_some() {
            return refused(format!(
                "declaring {}(), which whp has built in",
                String::from_utf8_lossy(&f.name)
            ));
        }
        self.functions.insert(&f.key, (page, f));
        Ok(())
    }

    /// Class `c` of `page` declared, in its place among those declared.
    fn note_declared(&mut self, page: &'static Page, c: &'static Class) {
        let next = self.page_ranks.len() as u32;
        let rank = *self
            .page_ranks
            .entry(std::ptr::from_ref(page) as usize)
            .or_insert(next);
        let at = (rank, c.kin.order);
        let n = self.declared_at.partition_point(|&p| p < at);
        self.declared_at.insert(n, at);
        self.declared.insert(n, c);
        self.array_access |= c.kin.interfaces.iter().any(|(k, _)| &**k == b"arrayaccess");
    }

    /// Whether the parent of class `c` of `page` is declared as the class's declaration needs:
    /// `stdClass`, or the class the page declares by that name. A parent not declared PHP throws
    /// for; one another page declares, whp did not link the class to.
    fn parent_found(&self, page: &'static Page, c: &Class, line: u32) -> Result<(), Refusal> {
        let Some(p) = &c.parent else {
            return Ok(());
        };
        if *p.key == *b"stdclass" || crate::throwables::class(&p.key).is_some() {
            return Ok(());
        }
        if let Some(found) = self.plugin_parent(page, &p.key, line) {
            return found;
        }
        match (self.classes.get(&*p.key), p.on_page) {
            (Some(&(found, _, _)), Some(at)) if std::ptr::eq(found, &page.classes[at as usize]) => {
                Ok(())
            }
            (Some(_), _) => Err(Refusal::at(
                "a class whose parent another page declares",
                line,
            )),
            (None, _) if builtins::php_has_class(&p.key) => {
                Err(Refusal::at(builtins::lacks_class(&p.key), line))
            }
            (None, _) => Err(Refusal::throws(ERROR, not_found(b"Class", &p.name), line)),
        }
    }

    /// Whether the traits and interfaces class `c` of `page` needs are declared as its
    /// declaration needs them, its traits first: each the class the page declares by that name.
    /// One not declared, or a class or an interface used as a trait, PHP throws for; one another
    /// page declares, whp did not link the class to.
    fn needs_found(&self, page: &'static Page, c: &Class, line: u32) -> Result<(), Refusal> {
        let traits = c.kin.needs.iter().filter(|n| n.kind == ClassKind::Trait);
        let others = c.kin.needs.iter().filter(|n| n.kind != ClassKind::Trait);
        for n in traits.chain(others) {
            match (self.classes.get(&*n.key), n.on_page) {
                (Some(&(found, _, _)), Some(at))
                    if std::ptr::eq(found, &page.classes[at as usize]) =>
                {
                    if n.kind == ClassKind::Trait && found.kin.kind != ClassKind::Trait {
                        let mut m = c.name.to_vec();
                        m.extend_from_slice(b" cannot use ");
                        m.extend_from_slice(&found.name);
                        m.extend_from_slice(b" - it is not a trait");
                        return Err(Refusal::throws(ERROR, m, line));
                    }
                }
                (Some(_), _) => {
                    return Err(Refusal::at(
                        "a class whose interface or trait another page declares",
                        line,
                    ));
                }
                (None, _) if builtins::php_has_class(&n.key) => {
                    return Err(Refusal::at(builtins::lacks_class(&n.key), line));
                }
                (None, _) => {
                    let kind: &[u8] = match n.kind {
                        ClassKind::Trait => b"Trait",
                        _ => b"Interface",
                    };
                    return Err(Refusal::throws(ERROR, not_found(kind, &n.name), line));
                }
            }
        }
        Ok(())
    }

    /// The class `key`, lowercased, names: one the request declared, or `stdClass`. One no one
    /// declared PHP throws for, by its name as `spelled`.
    fn class(&self, key: &[u8], spelled: &[u8], line: u32) -> Result<&'static Class, Refusal> {
        if let Some(&(c, _, _)) = self.classes.get(key) {
            return Ok(c);
        }
        if key == b"stdclass" {
            return Ok(&STD_CLASS);
        }
        if key == b"closure" {
            return Ok(&CLOSURE_CLASS);
        }
        if key == b"generator" {
            return Ok(&GENERATOR_CLASS);
        }
        if let Some(c) = crate::throwables::class(key) {
            return Ok(c);
        }
        if builtins::php_has_class(key) {
            return Err(Refusal::at(builtins::lacks_class(key), line));
        }
        self.opcache_missed(key, line)?;
        Err(Refusal::throws(ERROR, not_found(b"Class", spelled), line))
    }

    fn pop(&mut self) -> Value {
        self.stack.pop().expect("an operand")
    }

    /// A call found, whose arguments run next, above the operands on the stack now.
    fn push_pending(&mut self, mut p: Pending) {
        p.at = self.stack.len();
        self.pending.push(p);
    }

    fn top(&self) -> Value {
        *self.stack.last().expect("an operand")
    }

    /// `v` as `echo` and `print` write it: an object of a class with no `__toString` PHP throws
    /// for, once `v` is let go.
    fn echoed(&mut self, v: Value, line: u32) -> Result<Piece, Refusal> {
        match (v, text_piece(&self.blocks, v, line)) {
            (Value::Object(o), Err(_)) if !crate::value::stringable(&self.blocks, o) => {
                let mut m = b"Object of class ".to_vec();
                m.extend_from_slice(&self.blocks.class_of(o).name);
                m.extend_from_slice(b" could not be converted to string");
                Err(self.held_for_throw(Refusal::throws(ERROR, m, line), &[v]))
            }
            (_, piece) => piece,
        }
    }

    /// `r`, with what the instruction took off the stack, `held`, let go in that order where `r`
    /// is a throw, as PHP lets go of an instruction's operands before the values under them.
    fn held_for_throw(&mut self, r: Refusal, held: &[Value]) -> Refusal {
        if r.thrown.is_some() {
            for &v in held {
                self.blocks.release_temp(v);
            }
        }
        r
    }

    /// The order PHP lets go of an assignment's keys and its value, `v`, where it throws: the
    /// key it threw at first where that is before the last, the value first where it threw at
    /// the last; an array or an object PHP throws for as a key is where it threw.
    fn assigned_order(keys: &[Value], v: Value) -> Vec<Value> {
        let at = keys
            .iter()
            .position(|k| matches!(k, Value::Array(_) | Value::Object(_)));
        match at {
            Some(j) if j + 1 < keys.len() => {
                let mut out = vec![keys[j]];
                out.extend(
                    keys.iter()
                        .enumerate()
                        .filter(|&(n, _)| n != j)
                        .map(|(_, &k)| k),
                );
                out.push(v);
                out
            }
            _ => [&[v], keys].concat(),
        }
    }

    fn frame(&mut self) -> &mut Frame {
        self.frames.last_mut().expect("a frame")
    }

    /// Sets the entry page up to run. Its declaration waits for its first instruction, so that a
    /// page declaring a function twice is refused when it runs, as PHP does.
    fn start(&mut self, entry: &'static Page) {
        self.frames.push(Frame {
            page: entry,
            code: &entry.main,
            pc: 0,
            scope: Home::REQUEST,
            base: 0,
            walks: 0,
            kind: FrameKind::Main,
            want_ref: false,
            run: 0,
            leaving: false,
            kept: None,
            unwinding: false,
            unwound: false,
            returning: false,
            inner: Inner::No,
            class: None,
            called: None,
            hook: None,
            func: None,
            included: None,
            marks: Marks::default(),
            strict_call: false,
            unseen: None,
            user_call: false,
            closure: None,
            generating: None,
        });
        self.page_statics.push(Vec::new());
        self.end_at = Some((entry, 0));
        self.entry = Some(entry);
    }

    /// Makes the variables the request's host gives every request, in PHP's order: on the
    /// command line `$argv` and `$argc`, then the superglobals of [`MADE_FIRST`]; under `whp
    /// serve` those of [`SERVED_FIRST`], `$_GET` and `$_COOKIE` read off the request and `$_POST`
    /// and `$_FILES` off its form. What PHP's request startup warns of reading them is raised
    /// here, before the page.
    fn fill(&mut self) -> Result<(), Refusal> {
        self.process_says()?;
        match std::mem::take(&mut self.host) {
            Host::CommandLine(given) => {
                let filled = self.fill_command_line(&given);
                self.host = Host::CommandLine(given);
                filled.map_err(|r| self.no_room_to_start(r))?;
            }
            Host::Served(Some(given)) => {
                let filled = self.fill_served(&given);
                let read = given.input_read;
                self.host = Host::Served(Some(given));
                for w in filled.map_err(|r| self.no_room_to_start(r))? {
                    self.raise_startup(&w)?;
                }
                self.input_in_time(read)?;
            }
            other => self.host = other,
        }
        Ok(())
    }

    /// Where the error handler takes the notice a call's value assigned by reference raises, whp
    /// refuses: PHP assigns only once the handler returns, and nothing where it throws.
    fn assigned_after_handler(&self, line: u32) -> Result<(), Refusal> {
        match self.handles(errors::E_NOTICE) {
            true => Err(Refusal::at(
                "a call's value assigned by reference, whose notice the error handler takes, \
                 where PHP assigns only once the handler returns",
                line,
            )),
            false => Ok(()),
        }
    }

    /// A refusal met making the variables a request starts with, named as such where it is the
    /// request's memory that has no room for them.
    fn no_room_to_start(&self, r: Refusal) -> Refusal {
        match self.blocks.memory_past() {
            Some(past) => Refusal::at(
                format!("the variables every request starts with ($argv, $_SERVER), {past}"),
                0,
            ),
            None => r,
        }
    }

    /// Where `max_input_time` limits the request's input, whp refuses a request whose input in
    /// hand took longer than it to reach the page, where PHP stops at its timer.
    fn input_in_time(&self, read: Option<std::time::Instant>) -> Result<(), Refusal> {
        let limit = self
            .process_settings()
            .quantity(b"max_input_time")
            .unwrap_or(-1);
        match read {
            Some(at) if limit > 0 && at.elapsed() > Duration::from_secs(limit.unsigned_abs()) => {
                Err(Refusal::at(
                    "a request whose input took longer than max_input_time to read",
                    0,
                ))
            }
            _ => Ok(()),
        }
    }

    /// Where `memory_limit` leaves the request no room for them, whp refuses at its start.
    fn fill_command_line(&mut self, given: &CommandLine) -> Result<(), Refusal> {
        let argv = self.blocks.new_array(Home::REQUEST);
        for a in std::iter::once(&given.path).chain(&given.args) {
            let s = self.blocks.adopt(Home::REQUEST, a.clone());
            self.blocks.push(argv, Value::Str(s), 0)?;
        }
        let argc = Value::Int(1 + given.args.len() as i64);
        self.blocks
            .set_var(Home::REQUEST, b"argv", Value::Array(argv));
        self.blocks.set_var(Home::REQUEST, b"argc", argc);
        let names: &[&'static [u8]] = match self.setting_on(b"auto_globals_jit") {
            true => &MADE_FIRST,
            false => &MADE_AT_ONCE,
        };
        for &name in names {
            let v = match name {
                b"_SERVER" if self.ordered(b'S') => self.server(given, argv, argc)?,
                b"_ENV" if self.ordered(b'E') => Value::Array(self.env(&given.env)?),
                _ => Value::Array(self.blocks.new_array(Home::REQUEST)),
            };
            self.blocks.set_var(Home::REQUEST, name, v);
            self.made.push(name);
        }
        Ok(())
    }

    /// Fills the superglobals off the HTTP request, giving what PHP's request startup warns of.
    fn fill_served(&mut self, given: &HttpRequest) -> Result<Vec<Vec<u8>>, Refusal> {
        let limits = http::Limits::of(self.process_settings());
        // The fill reads every source whole, kept or not.
        let (get, get_over) = served_get(given, &limits);
        let (cookies, cookies_over) = served_cookies(given, &limits);
        // What PHP's request startup warns of goes before the page: the body's, then the
        // query's, then the cookies'. Where it warns of more than one, which it was not read
        // saying, or of a source `variables_order` leaves out, whp refuses.
        let mut warnings = given.form.warnings.clone();
        for (over, letter) in [(get_over, b'G'), (cookies_over, b'C')] {
            if over && !self.ordered(letter) {
                return Err(Refusal::at(
                    "a source past max_input_vars that variables_order leaves out",
                    0,
                ));
            }
            if over {
                warnings.push(http::too_many_vars(&limits));
            }
        }
        if warnings.len() > 1 {
            return Err(Refusal::at(
                "a request PHP's request startup warns of more than once",
                0,
            ));
        }
        let get = match self.ordered(b'G') {
            true => self.input_array(get, false),
            false => self.blocks.new_array(Home::REQUEST),
        };
        let (post, files) = match self.ordered(b'P') {
            true => (
                self.input_array(given.form.fields.clone(), false),
                self.files(&given.form.uploads),
            ),
            false => (
                self.blocks.new_array(Home::REQUEST),
                self.blocks.new_array(Home::REQUEST),
            ),
        };
        let cookies = match self.ordered(b'C') {
            true => self.input_array(cookies, true),
            false => self.blocks.new_array(Home::REQUEST),
        };
        let jit = self.setting_on(b"auto_globals_jit");
        let names: &[&'static [u8]] = if jit { &SERVED_FIRST } else { &MADE_AT_ONCE };
        for &name in names {
            let v = match name {
                b"_GET" => Value::Array(get),
                b"_POST" => Value::Array(post),
                b"_COOKIE" => Value::Array(cookies),
                b"_FILES" => Value::Array(files),
                _ => match self.served_late(given, name) {
                    Some(v) => v?,
                    None => continue,
                },
            };
            self.blocks.set_var(Home::REQUEST, name, v);
            self.made.push(name);
        }
        Ok(warnings)
    }

    /// Whether `variables_order` has PHP make the superglobal its `letter` names: `E` `$_ENV`,
    /// `G` `$_GET`, `P` `$_POST` and `$_FILES`, `C` `$_COOKIE`, `S` `$_SERVER`, in either case.
    fn ordered(&self, letter: u8) -> bool {
        self.setting(b"variables_order")
            .unwrap_or_default()
            .iter()
            .any(|c| c.eq_ignore_ascii_case(&letter))
    }

    /// The sources `$_REQUEST` is made of, each over the one before: `request_order`'s `G`, `P`
    /// and `C`, in its order, or `variables_order`'s where it has none.
    fn request_sources(&self) -> Vec<u8> {
        let order = match self.setting(b"request_order") {
            Some(o) if !o.is_empty() => o,
            _ => self.setting(b"variables_order").unwrap_or_default(),
        };
        order
            .iter()
            .map(u8::to_ascii_uppercase)
            .filter(|c| matches!(c, b'G' | b'P' | b'C'))
            .collect()
    }

    /// The superglobal `name` PHP's server makes only once a page names it, unless
    /// `auto_globals_jit` is off: `$_SERVER`, `$_ENV` and `$_REQUEST`, as `variables_order` and
    /// `request_order` say. None for any other.
    fn served_late(&mut self, given: &HttpRequest, name: &[u8]) -> Option<Result<Value, Refusal>> {
        Some(Ok(match name {
            b"_SERVER" if self.ordered(b'S') => return Some(self.served_server(given)),
            b"_ENV" if self.ordered(b'E') => return Some(self.env(&given.env).map(Value::Array)),
            b"_SERVER" | b"_ENV" => Value::Array(self.blocks.new_array(Home::REQUEST)),
            b"_REQUEST" => {
                // The fill read every source whole before the page began.
                let limits = http::Limits::of(self.process_settings());
                let request = self.blocks.new_array(Home::REQUEST);
                for source in self.request_sources() {
                    let vars = match source {
                        b'G' => served_get(given, &limits).0,
                        b'P' => given.form.fields.clone(),
                        _ => served_cookies(given, &limits).0,
                    };
                    let from = self.input_array(vars, source == b'C');
                    self.input_merge(request, from);
                    self.blocks.release_temp(Value::Array(from));
                }
                Value::Array(request)
            }
            _ => return None,
        }))
    }

    /// `$_SERVER` as the command line makes it: the environment, then the page's path as written
    /// four times, the document root, the request's time twice, and `$argv` and `$argc`, each
    /// written over a variable of the environment of its name where there is one.
    fn server(
        &mut self,
        given: &CommandLine,
        argv: ArrayRef,
        argc: Value,
    ) -> Result<Value, Refusal> {
        let server = self.env(&given.env)?;
        let path = Value::Str(self.blocks.adopt(Home::REQUEST, given.path.clone()));
        let (float, int) = request_time(given.time);
        self.blocks.share(Value::Array(argv));
        let keys: [(&'static [u8], Value); 9] = [
            (b"PHP_SELF", path),
            (b"SCRIPT_NAME", path),
            (b"SCRIPT_FILENAME", path),
            (b"PATH_TRANSLATED", path),
            (b"DOCUMENT_ROOT", Value::Str(Str::Page(b""))),
            (b"REQUEST_TIME_FLOAT", float),
            (b"REQUEST_TIME", int),
            (b"argv", Value::Array(argv)),
            (b"argc", argc),
        ];
        for (k, v) in keys {
            self.blocks.set(server, Key::Str(Str::Page(k)), v, 0)?;
        }
        Ok(Value::Array(server))
    }

    /// `$_SERVER` as PHP's server makes it: the served directory, the connection, the server, the
    /// request line and where its path found the page, the query, the headers and the
    /// credentials they carry, and the request's time twice. It holds no environment.
    fn served_server(&mut self, given: &HttpRequest) -> Result<Value, Refusal> {
        let server = self.blocks.new_array(Home::REQUEST);
        let mut script_filename = given.document_root.clone();
        script_filename.extend_from_slice(&given.script_name);
        let mut php_self = given.script_name.clone();
        php_self.extend(given.path_info.iter().flatten());
        let mut keys: Vec<(Vec<u8>, Vec<u8>)> = vec![
            (b"DOCUMENT_ROOT".to_vec(), given.document_root.clone()),
            (b"REMOTE_ADDR".to_vec(), given.remote_addr.clone()),
            (
                b"REMOTE_PORT".to_vec(),
                given.remote_port.to_string().into_bytes(),
            ),
            (b"SERVER_SOFTWARE".to_vec(), given.software.clone()),
            (b"SERVER_PROTOCOL".to_vec(), given.protocol.clone()),
            (b"SERVER_NAME".to_vec(), given.server_name.clone()),
            (
                b"SERVER_PORT".to_vec(),
                given.server_port.to_string().into_bytes(),
            ),
            (b"REQUEST_URI".to_vec(), given.target.clone()),
            (b"REQUEST_METHOD".to_vec(), given.method.clone()),
            (b"SCRIPT_NAME".to_vec(), given.script_name.clone()),
            (b"SCRIPT_FILENAME".to_vec(), script_filename),
        ];
        if let Some(info) = &given.path_info {
            keys.push((b"PATH_INFO".to_vec(), info.clone()));
        }
        keys.push((b"PHP_SELF".to_vec(), php_self));
        if !given.query.is_empty() {
            keys.push((b"QUERY_STRING".to_vec(), given.query.clone()));
        }
        keys.extend(http::header_keys(&given.headers));
        if let Some(auth) = http::header(&given.headers, b"authorization") {
            keys.extend(
                http::auth_keys(&auth)
                    .into_iter()
                    .map(|(k, v)| (k.to_vec(), v)),
            );
        }
        for (k, v) in keys {
            let k = Key::Str(self.blocks.adopt(Home::REQUEST, k));
            let v = Value::Str(self.blocks.adopt(Home::REQUEST, v));
            self.blocks.set(server, k, v, 0)?;
        }
        let (float, int) = request_time(given.time);
        for (k, v) in [(&b"REQUEST_TIME_FLOAT"[..], float), (b"REQUEST_TIME", int)] {
            self.blocks.set(server, Key::Str(Str::Page(k)), v, 0)?;
        }
        Ok(Value::Array(server))
    }

    /// The environment as `$_ENV` holds it, in the request's block: each variable PHP keeps, in
    /// the order the process received them, a name given twice holding its last value at its
    /// first place, and a name written as a whole decimal int an int key.
    fn env(&mut self, vars: &[(Vec<u8>, Vec<u8>)]) -> Result<ArrayRef, Refusal> {
        let env = self.blocks.new_array(Home::REQUEST);
        for (name, value) in vars.iter().filter(|(n, _)| kept_env_name(n)) {
            let key = match crate::value::int_key(name) {
                Some(i) => Key::Int(i),
                None => Key::Str(self.blocks.adopt(Home::REQUEST, name.clone())),
            };
            let v = Value::Str(self.blocks.adopt(Home::REQUEST, value.clone()));
            self.blocks.set(env, key, v, 0)?;
        }
        Ok(env)
    }

    /// An input variable's name or key as an array's key: a whole decimal int an int key.
    fn input_key(&mut self, name: &[u8]) -> Key {
        match crate::value::int_key(name) {
            Some(i) => Key::Int(i),
            None => Key::Str(self.blocks.adopt(Home::REQUEST, name.to_vec())),
        }
    }

    /// The array PHP makes of a source's input variables, in the request's block: each in turn
    /// written at its name and keys, a later one written over an earlier, an array made where a
    /// key holds none, and an empty key appending (dropped where the array takes no next key). With
    /// `first_wins`, as for cookies, a name with no keys that is already set is skipped.
    fn input_array(&mut self, vars: Vec<http::Var>, first_wins: bool) -> ArrayRef {
        let root = self.blocks.new_array(Home::REQUEST);
        for var in vars {
            let top = self.input_key(&var.top);
            if var.keys.is_empty() && first_wins && self.blocks.get(root, top).is_some() {
                continue;
            }
            let v = Value::Str(self.blocks.adopt(Home::REQUEST, var.value));
            self.input_set(root, top, var.keys.iter().map(|k| k.as_deref()), v);
        }
        root
    }

    /// Writes `v`, a string or an int, into `root` at `top` and each key after it, an array made
    /// where a key holds none, and an empty key appending; nothing is written where an array
    /// takes no next key.
    fn input_set<'k>(
        &mut self,
        root: ArrayRef,
        top: Key,
        keys: impl Iterator<Item = Option<&'k [u8]>>,
        v: Value,
    ) {
        let mut at = (root, Some(top));
        for key in keys {
            let Some(inner) = self.input_sub_array(at.0, at.1) else {
                return;
            };
            at = (inner, key.map(|k| self.input_key(k)));
        }
        let _ = match at.1 {
            Some(k) => self.blocks.set(at.0, k, v, 0),
            None => self.blocks.push(at.0, v, 0).map(|_| ()),
        };
    }

    /// `$_FILES` as PHP's server makes it of a form's file parts, in the order they came: each
    /// part's six keys at its name, and where its name holds keys, each of the six holding them.
    fn files(&mut self, uploads: &[http::Upload]) -> ArrayRef {
        let root = self.blocks.new_array(Home::REQUEST);
        for u in uploads {
            let top = self.input_key(&u.at.top);
            let fields: [(&'static [u8], Value); 6] = [
                (
                    b"name",
                    Value::Str(self.blocks.adopt(Home::REQUEST, u.name.clone())),
                ),
                (
                    b"full_path",
                    Value::Str(self.blocks.adopt(Home::REQUEST, u.full_path.clone())),
                ),
                (
                    b"type",
                    Value::Str(self.blocks.adopt(Home::REQUEST, u.kind.clone())),
                ),
                (
                    b"tmp_name",
                    Value::Str(self.blocks.adopt(Home::REQUEST, u.tmp_name.clone())),
                ),
                (b"error", Value::Int(i64::from(u.error))),
                (b"size", Value::Int(u.size as i64)),
            ];
            for (field, v) in fields {
                let keys =
                    std::iter::once(Some(field)).chain(u.at.keys.iter().map(|k| k.as_deref()));
                self.input_set(root, top, keys, v);
            }
        }
        root
    }

    /// The array at `key` of `array`, made there where it holds none, or appended where `key` is
    /// none: none where the array takes no next key.
    fn input_sub_array(&mut self, array: ArrayRef, key: Option<Key>) -> Option<ArrayRef> {
        if let Some(k) = key
            && let Some(Value::Array(a)) = self.blocks.get(array, k)
        {
            return Some(a);
        }
        let new = self.blocks.new_array(Home::REQUEST);
        match key {
            Some(k) => self.blocks.set(array, k, Value::Array(new), 0).ok()?,
            None => {
                self.blocks.push(array, Value::Array(new), 0).ok()?;
            }
        }
        Some(new)
    }

    /// Writes `from`'s entries into `into`, as `$_REQUEST` takes each source over the one before:
    /// where both hold an array at a key, the one into the other, and otherwise `from`'s value in
    /// the key's place.
    fn input_merge(&mut self, into: ArrayRef, from: ArrayRef) {
        for (k, v) in self.blocks.entries(from) {
            if let (Some(Value::Array(a)), Value::Array(b)) = (self.blocks.get(into, k), v) {
                self.input_merge(a, b);
                continue;
            }
            self.blocks.share(v);
            let _ = self.blocks.set(into, k, v, 0);
        }
    }

    /// Makes the superglobals `page` names that the request makes only once a page names them,
    /// in the order the page names them, each once a request: on the command line, `$_ENV` and
    /// `$_REQUEST`; under `whp serve` `$_SERVER` too, and `$_REQUEST` made of the request's own
    /// query, form and cookies, whatever the page wrote since.
    fn superglobals_of(&mut self, page: &'static Page) -> Result<(), Refusal> {
        let host = std::mem::take(&mut self.host);
        let made = self.superglobals_made(page, &host);
        self.host = host;
        made
    }

    fn superglobals_made(&mut self, page: &'static Page, host: &Host) -> Result<(), Refusal> {
        for &name in &page.superglobals {
            if self.made.contains(&name) {
                continue;
            }
            let v = match (host, name) {
                (Host::CommandLine(given), b"_ENV") if self.ordered(b'E') => {
                    Value::Array(self.env(&given.env)?)
                }
                (Host::CommandLine(_), b"_ENV" | b"_REQUEST") => {
                    Value::Array(self.blocks.new_array(Home::REQUEST))
                }
                (Host::Served(Some(given)), _) => match self.served_late(given, name) {
                    Some(v) => v?,
                    None => continue,
                },
                _ => continue,
            };
            self.blocks.set_var(Home::REQUEST, name, v);
            self.made.push(name);
        }
        Ok(())
    }

    /// What a request whose host does not fill the superglobals is refused as where it reaches
    /// `what`: a superglobal, or `$GLOBALS` as a whole.
    fn unfilled(&self, what: &str, line: u32) -> Result<(), Refusal> {
        match self.host {
            Host::CommandLine(_) | Host::Served(Some(_)) => Ok(()),
            Host::Served(None) | Host::None => Err(Refusal::at(
                format!("{what}, which the request's host does not fill"),
                line,
            )),
        }
    }

    /// Whether `name` is a variable the code of a page running in the request's scope names, which
    /// keeps its place among the request's variables while it is unset: the entry page's, and
    /// those of each page included there that is still running.
    fn named_by_a_page(&self, name: &[u8]) -> bool {
        let names = |page: &'static Page| {
            page.main
                .vars
                .iter()
                .any(|&n| *page.names[n as usize] == *name)
        };
        self.entry.is_some_and(names)
            || self
                .frames
                .iter()
                .any(|f| f.kind == FrameKind::Include && f.scope == Home::REQUEST && names(f.page))
    }

    /// Stops the request where an array's, a cell's or an object's count differs from the holders
    /// found: every variable, element, cell value and property, and the machine's own below.
    #[cfg(feature = "count")]
    fn audit(&self, page: &'static Page, line: u32) {
        let mut roots: Vec<(Slot, &str)> = Vec::new();
        roots.extend(
            self.stack
                .iter()
                .map(|&v| (Slot::Val(v), "the operand stack")),
        );
        for w in &self.walks {
            roots.push(match (w.cell, w.on) {
                (Some(c), _) => (Slot::Ref(c), "a walk by reference"),
                (None, On::Array(a)) => (Slot::Val(Value::Array(a)), "a walk by value"),
                (None, On::Object(o, _) | On::Iter(o)) => {
                    (Slot::Val(Value::Object(o)), "a walk by value")
                }
                (None, On::Nothing) => continue,
            });
            if let Some(a) = w.aggregate {
                roots.push((Slot::Val(a), "a walk's aggregate"));
            }
            if let Some(k) = w.keeper {
                roots.push((Slot::Val(Value::Object(k)), "a walk's keeper"));
            }
        }
        roots.extend(
            self.lists
                .iter()
                .map(|&c| (Slot::Ref(c), "a list's source")),
        );
        for p in &self.pending {
            roots.extend(
                p.cells
                    .iter()
                    .map(|&(_, c)| (Slot::Ref(c), "a pending call")),
            );
        }
        roots.extend(self.returned.map(|c| (Slot::Ref(c), "the returned cell")));
        roots.extend(
            self.statics
                .values()
                .map(|&c| (Slot::Ref(c), "a function's static")),
        );
        roots.extend(
            self.static_props
                .values()
                .map(|&a| (Slot::Val(Value::Array(a)), "a class's static properties")),
        );
        roots.extend(
            self.consts
                .values()
                .map(|&v| (Slot::Val(v), "a class constant")),
        );
        roots.extend(
            self.constants
                .values()
                .map(|&v| (Slot::Val(v), "a constant")),
        );
        for run in &self.page_statics {
            roots.extend(run.iter().map(|&(_, c)| (Slot::Ref(c), "a page's static")));
        }
        roots.extend(self.making_held().into_iter().map(|v| {
            (
                Slot::Val(v),
                "an object of a plugin's answer whose constructor is to run",
            )
        }));
        roots.extend(self.generating_held().into_iter().map(|v| {
            (
                Slot::Val(v),
                "a base's call waiting on its engine's generate()",
            )
        }));
        roots.extend(
            self.calling_held()
                .into_iter()
                .map(|v| (Slot::Val(v), "a call a plugin's answer holds")),
        );
        roots.extend(
            self.waiting_held()
                .into_iter()
                .map(|v| (Slot::Val(v), "a plugin's call waiting on its answer")),
        );
        roots.extend(self.handlers_held());
        for (o, owed) in &self.dying {
            roots.push((Slot::Val(Value::Object(*o)), "a running destructor's queue"));
            roots.extend(
                owed.slots()
                    .map(|s| (s, "a release owed after a destructor")),
            );
        }
        for f in &self.frames {
            roots.extend(f.kept.map(|c| (Slot::Ref(c), "a returning call's cell")));
            // A generator's frame runs a closure its generator holds.
            roots.extend(
                f.closure
                    .filter(|_| f.generating.is_none())
                    .map(|o| (Slot::Val(Value::Object(o)), "a closure's call")),
            );
        }
        roots.extend(
            self.generator_roots()
                .into_iter()
                .map(|v| (Slot::Val(v), "a generator's frame")),
        );
        for (_, given) in &self.extra_args {
            roots.extend(
                given
                    .iter()
                    .map(|&v| (Slot::Val(v), "a call's arguments past its own")),
            );
        }
        for o in self.blocks.collection_holds() {
            roots.push((Slot::Val(Value::Object(o)), "a cycle collection's hold"));
        }
        roots.extend(
            self.debugged
                .iter()
                .filter_map(|d| d.given)
                .map(|v| (Slot::Val(v), "what __debugInfo gave")),
        );
        roots.extend(
            self.jsoned
                .iter()
                .flat_map(|j| &j.given)
                .map(|&(_, v)| (Slot::Val(v), "what jsonSerialize() gave")),
        );
        roots.extend(
            self.throw_roots()
                .into_iter()
                .map(|v| (Slot::Val(v), "a throw or a finally under way")),
        );
        roots.extend(
            self.handler_roots()
                .into_iter()
                .map(|v| (Slot::Val(v), "an error handler")),
        );
        if let Some(d) = self.blocks.audit(&roots) {
            panic!(
                "{d}, after the instruction at {}:{line}",
                String::from_utf8_lossy(&page.path)
            );
        }
    }

    /// Runs on until the request ends (none) or must wait.
    fn run(&mut self, sink: &mut dyn Write) -> Result<Option<Wait>, Refusal> {
        if !self.started {
            self.started = true;
            self.settings_read();
            let entry = self.frames[0].page;
            self.startup_raised(sink)
                .map_err(|r| r.in_file(&entry.path))?;
            self.limits_begin();
            self.page_runs(entry);
            self.fill().map_err(|r| r.in_file(&entry.path))?;
            self.plugins_begin();
            self.included.insert(&entry.path);
            // The pages `auto_prepend_file` and `auto_append_file` name run before and after the
            // entry page, each as a page of its own; the entry page begins once the first ends.
            let process = self.process_settings();
            let around = |name: &[u8]| process.get(name).filter(|p| !p.is_empty());
            self.prepend = around(b"auto_prepend_file");
            self.append = around(b"auto_append_file");
            if self.prepend.is_none() {
                match self.entry_begins() {
                    Ok(()) => {}
                    // The error PHP raises as it compiles the page ends the request before any
                    // of it runs.
                    Err(r) if r.compiled_how().is_some() => {
                        return self
                            .fatal_printed(r, sink)
                            .map_err(|r| r.in_file(&entry.path));
                    }
                    Err(r) => return Err(r),
                }
            }
            // What PHP said as it compiled the page goes out before the page's first byte.
            self.put_raised(sink, 0)
                .map_err(|r| r.in_file(&entry.path))?;
        }
        // A plugin's call that waited goes on with its future's answer.
        self.plugin_resumed()?;
        // A log the request waited on the host to append is written, and what its messages
        // wrote after it.
        let page = self.frames.last().map(|f| f.page).or(self.entry);
        match self.log_resumed(sink) {
            Ok(Some(next)) => return Ok(next),
            Ok(None) => {}
            Err(r) => {
                return Err(match page {
                    Some(p) => r.in_file(&p.path),
                    None => r,
                });
            }
        }
        loop {
            if self.prepend.is_some() || self.append_due {
                match self.around_step() {
                    Ok(Some(wait)) => return Ok(Some(wait)),
                    Ok(None) => {}
                    Err(r) if r.compiled_how().is_some() => match self.fatal_printed(r, sink)? {
                        // The shutdown functions follow, where the request goes on.
                        None if !self.ended => continue,
                        wait => return Ok(wait),
                    },
                    Err(r) => return Err(r),
                }
                self.put_raised(sink, 0)?;
            }
            let top = self.frames.last().copied();
            let (end_page, end_line) = self.end_at.expect("a request started");
            let page = top.map_or(end_page, |f| f.page);
            // A destructor that fell due runs before the next instruction of the frame whose
            // release made it due; a returning call goes once its variables are let go; a frame
            // `exit` unwinds lets go of what it holds, then goes. With no frame left, the
            // request's end runs.
            // A cycle collection PHP runs on its own runs before the next instruction too, its
            // destructors one by one, as frames.
            let here = top.map_or(end_line, |f| f.code.lines[f.pc.saturating_sub(1)]);
            // A message the error handler takes calls it before anything else the instruction
            // that raised it leaves; one an `exit` left goes with it.
            let (flow, line) = if self.handler_due() {
                if self.throw_here() {
                    (Err(Refusal::at(THROW_BEFORE_HANDLER, here)), here)
                } else if top.is_some_and(|f| f.unwinding) {
                    self.handler_dropped();
                    (Ok(Flow::Go), here)
                } else {
                    (self.handler_begins(here, sink), here)
                }
            } else if let Some((o, owed)) = self.blocks.take_due() {
                (self.destruct(o, owed, here).map(|()| Flow::Go), here)
            } else if self
                .collection
                .as_ref()
                .is_some_and(|c| self.frames.len() == c.base)
            {
                (self.collection_step(here), here)
            } else if self.blocks.collection_due() {
                (self.begin_collection(false, here), here)
            } else if let Some(f) = top {
                if f.unwinding {
                    let line = f.code.lines[f.pc.saturating_sub(1)];
                    if self.throw_here() {
                        (Err(Refusal::at(THROW_WHILE_ENDING, line)), line)
                    } else {
                        (self.unwind(), line)
                    }
                } else if f.leaving {
                    (self.leave(), f.code.lines[f.pc - 1])
                } else if self.throw_here() {
                    let line = f.code.lines[f.pc.saturating_sub(1)];
                    (self.catch_step(line, sink), line)
                } else if let Some(d) = self.drives.last()
                    && d.base == self.frames.len()
                {
                    // A call the machine made for the instruction has returned: the instruction
                    // goes on.
                    let line = d.line;
                    (self.drive_step(sink), line)
                } else {
                    let op = f.code.ops[f.pc];
                    let line = f.code.lines[f.pc];
                    self.frame().pc += 1;
                    let depth = self.frames.len();
                    // A place the instruction writes through takes each step on its own line.
                    self.steps = match op {
                        Op::StoreDim(place)
                        | Op::CompoundDim { place, .. }
                        | Op::IncDecDim { place, .. }
                        | Op::CoalesceDim { place, .. }
                        | Op::Arg { place, .. } => self.steps_of(place),
                        _ => &[],
                    };
                    let unsure = f.code.unsure_lines.contains(&(f.pc as u32));
                    let raised = self.messages_raised();
                    let flow = match self.step(op, f, line, sink) {
                        Ok(Flow::Go) => match self.stepped(depth, f.pc) {
                            Some(r) => Err(r),
                            None => Ok(Flow::Go),
                        },
                        flow => flow,
                    };
                    // An instruction whose line whp cannot tell says nothing.
                    let flow = match flow {
                        Ok(_)
                        | Err(Refusal {
                            thrown: Some(_), ..
                        }) if unsure && self.messages_raised() > raised => {
                            Err(Refusal::at(LINE_UNSURE, line))
                        }
                        Err(r) if unsure && r.thrown.is_some() => {
                            Err(Refusal::at(LINE_UNSURE, line))
                        }
                        flow => flow,
                    };
                    // What a step of the place throws, it throws on the step's line.
                    let line = match &flow {
                        Err(r) if r.thrown.is_some() && !self.steps.is_empty() => r.line,
                        _ => line,
                    };
                    self.steps = &[];
                    // The keys a place's instruction held it warns of by its end, whatever way
                    // it took.
                    let placed = matches!(
                        op,
                        Op::CompoundDim { .. }
                            | Op::IncDecDim { .. }
                            | Op::Arg { .. }
                            | Op::StoreDim(_)
                            | Op::CoalesceDim { .. }
                    );
                    let flow = match (flow, placed) {
                        (flow, false) => flow,
                        (Ok(flow), true) => self.held_keys_warned().map(|()| flow),
                        (flow, true) => {
                            let base = self.held_base;
                            self.held_keys.retain(|h| h.pos < base);
                            flow
                        }
                    };
                    if placed {
                        self.held_base = usize::MAX;
                    }
                    (flow, line)
                }
            } else if self.throw_here() {
                (self.catch_step(end_line, sink), end_line)
            } else if let Some(d) = self.drives.last()
                && d.base == 0
            {
                // A call the machine made once no frame was left has returned.
                let line = d.line;
                (self.drive_step(sink), line)
            } else {
                (self.end_step(end_line), end_line)
            };
            let flow = match flow {
                // What PHP throws in an instruction is thrown where the instruction ran.
                Err(r) if r.thrown.is_some() && top.is_some_and(|f| !f.unwinding && !f.leaving) => {
                    self.throw_named(r, None, line).map(|()| Flow::Go)
                }
                flow => flow,
            };
            let flow = match flow {
                // A walk that went deeper than PHP's stack lets PHP go stops the page there.
                Ok(_) if self.blocks.too_deep().is_some() => Err(Refusal::at(
                    self.blocks.too_deep().expect("a walk too deep"),
                    line,
                )),
                // What PHP's collector does that whp has not read stops the page there.
                Ok(_) if self.blocks.gc_refused().is_some() => Err(Refusal::at(
                    self.blocks.gc_refused().expect("a refusal"),
                    line,
                )),
                // Memory past what whp can tell PHP holds within its limit stops the page there.
                Ok(flow) => self.memory_step(line).map(|()| flow),
                flow => flow,
            };
            // What the instruction raised goes into the page after what it wrote.
            let flow = self.after_raised(flow, sink, line);
            #[cfg(feature = "count")]
            if self.audits && flow.is_ok() {
                self.ran += 1;
                if self.ran <= 20_000
                    || (self.ran <= 1_000_000 && self.ran.is_multiple_of(1_000))
                    || self.ran.is_multiple_of(100_000)
                {
                    self.audit(page, line);
                }
            }
            match flow {
                Ok(Flow::Go) => {}
                Ok(Flow::Done) => return Ok(None),
                Ok(Flow::Wait(w)) => return Ok(Some(w)),
                // A fatal error PHP raises ends the page there, printed as PHP prints it; the
                // shutdown functions follow, where there are any to run.
                Err(r) if r.fatal.is_some() => match self.fatal_printed(r, sink) {
                    Ok(None) if !self.ended => {}
                    Ok(wait) => return Ok(wait),
                    Err(r) => return Err(r.in_file(&page.path)),
                },
                Err(r) => return Err(r.in_file(&page.path)),
            }
        }
    }

    /// One instruction.
    fn step(&mut self, op: Op, f: Frame, line: u32, sink: &mut dyn Write) -> Result<Flow, Refusal> {
        // A write through a reference a typed property holds converts in the mode of the code
        // making it.
        self.blocks.strict = f.page.strict;
        let name = |i: u32| -> &'static [u8] { &f.page.names[i as usize] };
        // A place rooted at `$GLOBALS[k]` or `$$name` names no variable of the page: its `var`
        // is no index, and the page may record no name at all.
        let var = |p: Path| -> &'static [u8] {
            match p.root {
                Root::Var | Root::Static { named: false, .. } => name(p.var),
                Root::Globals | Root::Named | Root::Static { .. } => b"",
            }
        };
        match op {
            Op::Lit(i) => self.stack.push(lit(&f.page.lits[i as usize])),
            Op::Load(n) => {
                let v = match self.blocks.var(f.scope, name(n)) {
                    Some(v) => v,
                    None if name(n) == b"this" => {
                        return Err(Refusal::at("reading $this, which is not set", line));
                    }
                    None => {
                        self.undefined_variable(At::Var(f.scope, name(n)), false, line)?;
                        Value::Null
                    }
                };
                self.blocks.share(v);
                self.stack.push(v);
            }
            Op::LoadQuiet(n) => {
                let v = self.blocks.var(f.scope, name(n)).unwrap_or(Value::Null);
                self.blocks.share(v);
                self.stack.push(v);
            }
            Op::LoadAsked(n) => {
                let held = matches!(
                    self.blocks.slot(At::Var(f.scope, name(n))),
                    Some(Slot::Ref(_))
                );
                let v = self.blocks.var(f.scope, name(n)).unwrap_or(Value::Null);
                self.blocks.share(v);
                self.stack.push(Value::Bool(held));
                self.stack.push(v);
            }
            Op::Reread(n) => {
                let key = self.pop();
                let before = self.pop();
                let Value::Bool(held) = self.pop() else {
                    unreachable!("a mark under the variable")
                };
                let v = match before {
                    Value::Array(_) => before,
                    _ => {
                        self.blocks.release_temp(before);
                        let now = self.blocks.slot(At::Var(f.scope, name(n)));
                        let made = !held && matches!(now, Some(Slot::Ref(_)));
                        match self.blocks.var(f.scope, name(n)) {
                            Some(v @ (Value::Object(_) | Value::Str(_))) if !made => {
                                self.blocks.share(v);
                                v
                            }
                            _ => Value::Null,
                        }
                    }
                };
                self.stack.push(v);
                self.stack.push(key);
            }
            Op::KeyVar(n, step) => {
                let v = match self.blocks.var(f.scope, name(n)) {
                    Some(v) => v,
                    None => {
                        self.held_keys.push(HeldKey {
                            at: At::Var(f.scope, name(n)),
                            line,
                            step,
                            pos: self.stack.len(),
                        });
                        Value::Null
                    }
                };
                self.blocks.share(v);
                self.stack.push(v);
            }
            Op::Global { quiet } => {
                let key = self.pop();
                let at = self.global_at(key, line)?;
                let v = match self.value_at(at) {
                    Some(v) => v,
                    None if quiet => Value::Null,
                    None => {
                        self.undefined_variable(at, true, line)?;
                        Value::Null
                    }
                };
                self.blocks.share(v);
                self.blocks.release_temp(key);
                self.stack.push(v);
            }
            Op::GlobalsWhole => {
                self.unfilled("$GLOBALS as a whole", line)?;
                let d = self.blocks.current_block();
                let a = self.blocks.globals_array(d, line)?;
                self.stack.push(Value::Array(a));
            }
            Op::GlobalBind(n) => {
                let global = At::Var(Home::REQUEST, name(n));
                if f.scope == Home::REQUEST {
                    // At the top level the name is the request's variable already.
                    if self.blocks.slot(global).is_none() {
                        self.blocks.set_var(Home::REQUEST, name(n), Value::Null);
                    }
                } else {
                    let c = self.blocks.cell_at(global, line)?;
                    self.blocks.bind(At::Var(f.scope, name(n)), c, line)?;
                }
            }
            Op::Named { quiet } => {
                let n = self.pop();
                let v = self
                    .named_at(f.scope, n, line)
                    .and_then(|at| match self.value_at(at) {
                        Some(v) => Ok(v),
                        None if quiet => Ok(Value::Null),
                        None => self
                            .undefined_variable(at, false, line)
                            .map(|()| Value::Null),
                    });
                self.blocks.release_temp(n);
                let v = v?;
                self.blocks.share(v);
                self.stack.push(v);
            }
            Op::GlobalNamed => {
                let n = self.pop();
                let bound = self.named_at(Home::REQUEST, n, line).and_then(|global| {
                    let At::Named(_, key) = global else {
                        unreachable!("a name made at run time")
                    };
                    if f.scope == Home::REQUEST {
                        // At the top level the name is the request's variable already.
                        if self.blocks.slot(global).is_none() {
                            self.blocks.write(global, Value::Null, line)?;
                        }
                        return Ok(());
                    }
                    let c = self.blocks.cell_at(global, line)?;
                    self.blocks.bind(At::Named(f.scope, key), c, line)
                });
                self.blocks.release_temp(n);
                bound?;
            }
            Op::Store(n) => {
                // Through a typed property's reference, the assignment gives the value converted.
                let v = self.pop();
                let v = match self.blocks.fit_for(At::Var(f.scope, name(n)), v, line) {
                    Ok(v) => v,
                    Err(r) => return Err(self.held_for_throw(r, &[v])),
                };
                self.stack.push(v);
                self.blocks.share(v);
                self.blocks.write(At::Var(f.scope, name(n)), v, line)?;
            }
            Op::Pick(n) => {
                let v = self.stack[self.stack.len() - 1 - n as usize];
                self.dup(v);
            }
            Op::DropUnder(n) => {
                let top = self.pop();
                for _ in 0..n {
                    let v = self.pop();
                    self.blocks.release_temp(v);
                }
                self.stack.push(top);
            }
            Op::Dim | Op::DimQuiet | Op::DimAsk | Op::DimIsset | Op::DimEmpty => {
                let key = self.pop();
                let container = self.pop();
                let read = match op {
                    Op::Dim => Read::Loud,
                    Op::DimQuiet => Read::Quiet,
                    _ => Read::Ask,
                };
                if let Some(o) = self.answering(container) {
                    let how = match op {
                        Op::DimIsset => Offset::Isset,
                        Op::DimEmpty => Offset::Empty,
                        _ => Offset::Read,
                    };
                    let v = match self.answer_dim(o, key, how, line) {
                        Ok(v) => v,
                        Err(r) => return Err(self.held_for_throw(r, &[container, key])),
                    };
                    self.blocks.release_temp(container);
                    self.blocks.release_temp(key);
                    self.stack.push(v);
                    return Ok(Flow::Go);
                }
                // An `ArrayAccess` object's `offsetGet` PHP calls once the handler has taken
                // what reading the key raised, on the object read before it.
                if op == Op::Dim
                    && self.own_object(container, b"arrayaccess").is_some()
                    && self.handler_first()
                {
                    self.stack.push(container);
                    self.stack.push(key);
                    self.frame().pc -= 1;
                    return Ok(Flow::Go);
                }
                if self.own_dim(container, key, read, op == Op::DimIsset, line)? {
                    return Ok(Flow::Go);
                }
                let v = match self.element(container, key, read, line) {
                    Ok(v) => v,
                    Err(r) => return Err(self.held_for_throw(r, &[container, key])),
                };
                self.blocks.share(v);
                self.blocks.release_temp(container);
                self.blocks.release_temp(key);
                self.stack.push(v);
            }
            Op::StoreDim(place) => {
                let held = self.held_own();
                let v = self.top();
                let n_keys = place.keys();
                let at = self.stack.len() - 1 - n_keys;
                self.held_base = at;
                let keys: Vec<Value> = self.stack[at..self.stack.len() - 1].to_vec();
                self.stack.remove(at + n_keys);
                self.stack.truncate(at);
                if let Some((held, key)) = held {
                    let Value::Object(o) = held else {
                        unreachable!("an ArrayAccess object held over the handler")
                    };
                    let set = self.own_set(o, key, v, line);
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    self.blocks.release_temp(held);
                    return set.map(|()| Flow::Go);
                }
                let (root, rest) = self.root(f.scope, var(place), place, &keys, line)?;
                let props = rest_props(place, &keys, rest);
                if let Some((o, spot)) =
                    self.answer_target(root, rest, props, place.append, line)
                        .map_err(|r| self.held_for_throw(r, &Self::assigned_order(&keys, v)))?
                {
                    let what = match spot {
                        Spot::Property => Change::WriteProperty,
                        Spot::Offset => Change::WriteOffset,
                        Spot::Append => Change::Append,
                    };
                    let r = match self.held_keys_warned() {
                        Ok(()) => self.answer_changed(o, what, line),
                        Err(r) => r,
                    };
                    return Err(self.held_for_throw(r, &Self::assigned_order(&keys, v)));
                }
                if let Some((o, key)) = self
                    .own_container(root, rest, props, place.append, line)
                    .map_err(|r| self.held_for_throw(r, &Self::assigned_order(&keys, v)))?
                {
                    if let Err(r) = self.held_keys_warned() {
                        return Err(self.held_for_throw(r, &Self::assigned_order(&keys, v)));
                    }
                    // PHP calls `offsetSet` once the handler has taken what reading the key or
                    // the value raised, on the object found before it.
                    if self.handler_first() {
                        self.stack.extend(keys.iter().copied());
                        self.stack.push(v);
                        self.hold_own(o, key);
                        return Ok(Flow::Go);
                    }
                    let set = self.own_set(o, key, v, line);
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    return set.map(|()| Flow::Go);
                }
                if let Some((o, n)) = self
                    .hook_target(root, rest, props, place.append, Hook::Set, line)
                    .map_err(|r| self.held_for_throw(r, &Self::assigned_order(&keys, v)))?
                {
                    if let Err(r) = self.held_keys_warned() {
                        return Err(self.held_for_throw(r, &Self::assigned_order(&keys, v)));
                    }
                    // PHP calls `__set` once the handler has taken what reading the value
                    // raised, on the object read after it.
                    if self.handler_first() {
                        self.stack.extend(keys.iter().copied());
                        self.stack.push(v);
                        self.frame().pc -= 1;
                        return Ok(Flow::Go);
                    }
                    let set = self.hook_set(o, n, v, line);
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    return set.map(|()| Flow::Go);
                }
                let v = match self.store_at(root, rest, props, place.append, v, line) {
                    Ok(v) => v,
                    Err(r) => return Err(self.held_for_throw(r, &Self::assigned_order(&keys, v))),
                };
                for k in keys {
                    self.blocks.release_temp(k);
                }
                self.stack.push(v);
            }
            Op::IncDec { var, pre, inc } => {
                let old = match self.blocks.var(f.scope, name(var)) {
                    Some(old) => old,
                    None if name(var) == b"this" => {
                        return Err(Refusal::at(
                            format!(
                                "++ or -- on ${}, which is not set",
                                String::from_utf8_lossy(name(var))
                            ),
                            line,
                        ));
                    }
                    None => {
                        // The request's own variable the handler reaches, as PHP calls it
                        // before the write.
                        if f.scope == Home::REQUEST && self.handles(errors::E_WARNING) {
                            return Err(Refusal::at(MISSING_HANDLED, line));
                        }
                        self.undefined_variable(At::Var(f.scope, name(var)), false, line)?;
                        Value::Null
                    }
                };
                let new = self.step_of(old, inc, line)?;
                // An int stepped past its range through a typed property's reference PHP throws
                // for in words of its own.
                if let (Value::Int(_), Value::Float(_)) = (old, new)
                    && let Some(r) = self
                        .blocks
                        .step_misfit(At::Var(f.scope, name(var)), inc, line)
                {
                    return Err(r);
                }
                let new = self
                    .blocks
                    .fit_for(At::Var(f.scope, name(var)), new, line)
                    .map_err(Refusal::unthrown)?;
                self.blocks.write(At::Var(f.scope, name(var)), new, line)?;
                self.stack.push(if pre { new } else { old });
            }
            Op::IncDecDim { place, pre, inc } => {
                let at = self.stack.len() - place.keys();
                self.held_base = at;
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let (root, rest) = self.root(f.scope, var(place), place, &keys, line)?;
                let props = rest_props(place, &keys, rest);
                if let Some((o, spot)) = self
                    .answer_target(root, rest, props, place.append, line)
                    .map_err(|r| self.held_for_throw(r, &keys))?
                {
                    let r = match spot {
                        Spot::Property => self.answer_changed(o, Change::WriteProperty, line),
                        _ => Refusal::at(
                            "++ or -- on an offset of an object whose class answers for its \
                             members, a notice PHP prints",
                            line,
                        ),
                    };
                    return Err(self.held_for_throw(r, &keys));
                }
                if self
                    .own_container(root, rest, props, place.append, line)
                    .map_err(|r| self.held_for_throw(r, &keys))?
                    .is_some()
                {
                    return Err(Refusal::at(
                        "++ or -- on an element of an ArrayAccess object, a notice PHP prints",
                        line,
                    ));
                }
                if let Some(target) = self
                    .hook_target(root, rest, props, place.append, Hook::Get, line)
                    .map_err(|r| self.held_for_throw(r, &keys))?
                {
                    let step = self.hook_step(target, (pre, inc), line);
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    return step.map(|()| Flow::Go);
                }
                let global = matches!(place.root, Root::Globals);
                let slot = match self.op_place(
                    root,
                    rest,
                    props,
                    place.append,
                    Writing::Step,
                    global,
                    line,
                ) {
                    Ok(s) => s,
                    Err(r) => return Err(self.held_for_throw(r, &keys)),
                };
                let old = self
                    .blocks
                    .deref(self.blocks.slot(slot).expect("an element"));
                // A property `++` or `--` may not write PHP refuses before it steps the value.
                if let Err(r) = self.check_write(slot, typed::Reach::Assign, line) {
                    return Err(self.held_for_throw(r, &keys));
                }
                let new = match self.step_of(old, inc, line) {
                    Ok(n) => n,
                    Err(r) => return Err(self.held_for_throw(r, &keys)),
                };
                let new = match self.fit_step(slot, old, new, inc, line) {
                    Ok(n) => n,
                    Err(r) => return Err(self.held_for_throw(r, &keys)),
                };
                self.blocks.write(slot, new, line)?;
                for k in keys {
                    self.blocks.release_temp(k);
                }
                self.stack.push(if pre { new } else { old });
            }
            Op::CoalesceDim { place, end } => {
                let at = self.stack.len() - place.keys();
                self.held_base = at;
                let keys: Vec<Value> = self.stack[at..].to_vec();
                let (root, rest) = self.root(f.scope, var(place), place, &keys, line)?;
                let props = rest_props(place, &keys, rest);
                // A member read quietly; where it is null, the assignment after throws.
                if let Some((o, spot)) =
                    self.answer_target(root, rest, props, place.append, line)?
                {
                    self.held_keys_warned()?;
                    let k = rest[rest.len() - 1];
                    let v = match spot {
                        Spot::Property => self.answer_prop(o, k, Asking::Quiet, line)?,
                        Spot::Offset => self.answer_dim(o, k, Offset::Read, line)?,
                        Spot::Append => return Err(Refusal::at("[] read by ??=", line)),
                    };
                    if !matches!(v, Value::Null) {
                        for k in self.stack.drain(at..) {
                            self.blocks.release_temp(k);
                        }
                        self.stack.push(v);
                        self.frame().pc = end as usize;
                    }
                    return Ok(Flow::Go);
                }
                if let Some(own) = self.own_container(root, rest, props, place.append, line)? {
                    self.held_keys_warned()?;
                    return self
                        .own_coalesce(own, (end, place.keys() as u32), line)
                        .map(|()| Flow::Go);
                }
                if let Some(target) =
                    self.hook_target(root, rest, props, place.append, Hook::Isset, line)?
                {
                    self.held_keys_warned()?;
                    return self
                        .hook_coalesce(target, (end, place.keys() as u32), line)
                        .map(|()| Flow::Go);
                }
                let mut v = self.value_at(root).unwrap_or(Value::Null);
                for (n, &k) in rest.iter().enumerate() {
                    self.held_step_warned(n)?;
                    v = match prop_bit(props, n) {
                        1 => self.property(v, k, Read::Quiet, line)?,
                        _ => self.element(v, k, Read::Quiet, line)?,
                    };
                }
                if !matches!(v, Value::Null) {
                    self.blocks.share(v);
                    for k in self.stack.drain(at..) {
                        self.blocks.release_temp(k);
                    }
                    self.stack.push(v);
                    self.frame().pc = end as usize;
                }
            }
            Op::NotNull => {
                let v = self.pop();
                self.blocks.release_temp(v);
                self.stack.push(Value::Bool(!matches!(v, Value::Null)));
            }
            Op::Unset(place) => {
                let at = self.stack.len() - place.keys();
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                // `unset(C::$name)` PHP throws for, once it has found the class.
                if let Root::Static { class, named } = place.root
                    && place.depth == place.root.leading()
                    && !place.append
                {
                    let by = (class == ClassSpec::Dynamic).then(|| keys[0]);
                    let found = self.spec_class(&f, class, by, line).map(|c| {
                        let prop = match (named, keys.last()) {
                            (true, Some(&Value::Str(s))) => Some(self.blocks.bytes(s).to_vec()),
                            (true, _) => None,
                            (false, _) => Some(var(place).to_vec()),
                        };
                        (c, prop)
                    });
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    let (c, prop) = found?;
                    let Some(prop) = prop else {
                        return Err(Refusal::at(
                            "unset() of a static property named by a value that is not a string",
                            line,
                        ));
                    };
                    let m = [
                        &b"Attempt to unset static property "[..],
                        &c.name,
                        b"::$",
                        &prop,
                    ]
                    .concat();
                    return Err(Refusal::throws(ERROR, m, line));
                }
                let (root, rest) = self.root(f.scope, var(place), place, &keys, line)?;
                let props = rest_props(place, &keys, rest);
                if let Some((o, spot)) = self
                    .answer_target(root, rest, props, place.append, line)
                    .map_err(|r| self.held_for_throw(r, &keys))?
                {
                    let what = match spot {
                        Spot::Property => Change::UnsetProperty,
                        _ => Change::UnsetOffset,
                    };
                    let r = self.answer_changed(o, what, line);
                    return Err(self.held_for_throw(r, &keys));
                }
                let own = self
                    .own_container(root, rest, props, place.append, line)
                    .map_err(|r| self.held_for_throw(r, &keys))?;
                let unset = match own {
                    Some((o, key)) => self.own_unset(o, key, line),
                    None => match self
                        .hook_target(root, rest, props, false, Hook::Unset, line)
                        .map_err(|r| self.held_for_throw(r, &keys))?
                    {
                        Some((o, n)) => self.hook_unset(o, n, line),
                        None => {
                            let named = !matches!(place.root, Root::Var);
                            self.unset(root, rest, props, named, line)
                        }
                    },
                };
                for k in keys {
                    self.blocks.release_temp(k);
                }
                unset?;
            }
            Op::CheckReturn(returns) => self.check_return(returns, line)?,
            Op::CheckParam(n) => self.check_param(n as usize)?,
            Op::Returned(across) => self.returned(across, line)?,
            Op::OffTheEnd(never) => self.off_the_end(never, line)?,
            // PHP's command line skips a page's shebang line; its server prints it as text, and
            // rejects a declaration after it that must come first.
            Op::Shebang(i) if matches!(self.host, Host::Served(_)) => {
                if let Some((what, at)) = f.page.served_unrun {
                    return Err(Refusal::at(what, at));
                }
                let v = lit(&f.page.lits[i as usize]);
                let piece = self.echoed(v, line)?;
                emit(&self.blocks, &mut self.out_bytes, sink, piece, line)?;
                self.wrote();
            }
            Op::Shebang(_) => {}
            Op::Echo if self.own_text(0, line)? => {}
            Op::Print if self.own_text(0, line)? => {}
            Op::Echo => {
                let v = self.pop();
                let piece = self.echoed(v, line)?;
                self.echo_out(piece, sink, line)?;
                self.blocks.release_temp(v);
            }
            Op::Print => {
                let v = self.pop();
                let piece = self.echoed(v, line)?;
                self.echo_out(piece, sink, line)?;
                self.blocks.release_temp(v);
                self.stack.push(Value::Int(1));
            }
            Op::Pop => {
                let v = self.pop();
                self.blocks.release_temp(v);
            }
            Op::Dup => {
                let v = self.top();
                self.blocks.share(v);
                self.stack.push(v);
            }
            Op::CheckClass => {
                let by = self.top();
                self.spec_class(&f, ClassSpec::Dynamic, Some(by), line)?;
            }
            Op::Put(n) => {
                let v = self.pop();
                let at = self.stack.len() - 1 - n as usize;
                let was = std::mem::replace(&mut self.stack[at], v);
                self.blocks.release_temp(was);
            }
            Op::Bin(BinOp::Concat) if self.own_text(1, line)? || self.own_text(0, line)? => {}
            Op::Bin(op) if self.own_compared(op, line)? => {}
            Op::Cast(CastTo::Str) if self.own_text(0, line)? => {}
            Op::Concat(n) if self.own_text_among(n as usize, line)? => {}
            Op::BinUnsure(op) => {
                let (a, b) = (
                    self.stack[self.stack.len() - 2],
                    self.stack[self.stack.len() - 1],
                );
                let strings = matches!((a, b), (Value::Str(_), Value::Str(_)));
                let takes = |v: Value| operand(&self.blocks, v, line).map_or(true, |n| n.is_some());
                if !strings && !(takes(a) && takes(b)) {
                    return Err(Refusal::at(
                        "an operand PHP does not take, an error PHP throws naming the operands \
                         in an order whp does not know",
                        line,
                    ));
                }
                return self.step(Op::Bin(op), f, line, sink);
            }
            Op::Bin(op) => {
                let b = self.pop();
                let a = self.pop();
                let made = if op == BinOp::Concat && f.code.onto.contains(&(f.pc as u32)) {
                    self.concat_onto(a, b, line)
                } else {
                    self.binary(op, a, b, line)
                };
                let r = match made {
                    Ok(r) => r,
                    Err(r) => return Err(self.held_for_throw(r, &[a, b])),
                };
                // Comparing two objects puts both among PHP's roots, and comparing arrays puts
                // nothing there; comparing an object with anything else may.
                let compares = matches!(
                    op,
                    BinOp::Equal
                        | BinOp::NotEqual
                        | BinOp::Less
                        | BinOp::LessOrEqual
                        | BinOp::Greater
                        | BinOp::GreaterOrEqual
                        | BinOp::Spaceship
                );
                match (a, b) {
                    (Value::Object(x), Value::Object(y)) if compares && x != y => {
                        self.blocks.release_held(a);
                        self.blocks.release_held(b);
                    }
                    (Value::Object(_), _) | (_, Value::Object(_)) if compares => {
                        self.blocks.release(a);
                        self.blocks.release(b);
                    }
                    _ => {
                        self.blocks.release_temp(a);
                        self.blocks.release_temp(b);
                    }
                }
                self.stack.push(r);
            }
            Op::Unary(op) => {
                let a = self.pop();
                let r = match self.unary(op, a, line) {
                    Ok(r) => r,
                    Err(r) => return Err(self.held_for_throw(r, &[a])),
                };
                self.blocks.release_temp(a);
                self.stack.push(r);
            }
            Op::Silence => self.silence_begins(),
            Op::Unsilence => self.silence_ends(),
            Op::ToBool => {
                let a = self.pop();
                self.blocks.release_temp(a);
                self.stack.push(Value::Bool(truthy(&self.blocks, a, line)?));
            }
            Op::Cast(to) => {
                let v = self.pop();
                let r = match to {
                    CastTo::Int => Value::Int(to_int(&self.blocks, v, line)?),
                    CastTo::Float => Value::Float(to_float(&self.blocks, v, line)?),
                    CastTo::Bool => Value::Bool(truthy(&self.blocks, v, line)?),
                    CastTo::Str => match v {
                        Value::Str(_) => v,
                        v => Value::Str(self.blocks.concat(
                            self.blocks.current_block(),
                            &[text_piece(&self.blocks, v, line)?],
                            false,
                            line,
                        )?),
                    },
                    CastTo::Array => match v {
                        Value::Array(_) => v,
                        Value::Null => {
                            Value::Array(self.blocks.new_array(self.blocks.current_block()))
                        }
                        Value::Float(x) if x.is_nan() => {
                            nan_made(&self.blocks, v, "array", line);
                            let a = self.blocks.new_array(self.blocks.current_block());
                            self.blocks.push(a, v, line)?;
                            Value::Array(a)
                        }
                        // A closure has no properties to give: it is the array's one element.
                        Value::Object(o) if self.blocks.closure(o).is_some() => {
                            let a = self.blocks.new_array(self.blocks.current_block());
                            self.blocks.share(v);
                            self.blocks.push(a, v, line)?;
                            Value::Array(a)
                        }
                        Value::Object(o) => {
                            let d = self.blocks.current_block();
                            Value::Array(self.blocks.object_to_array(o, d, line)?)
                        }
                        v => {
                            let a = self.blocks.new_array(self.blocks.current_block());
                            self.blocks.push(a, v, line)?;
                            Value::Array(a)
                        }
                    },
                };
                if !matches!(
                    (v, r),
                    (Value::Array(_), Value::Array(_)) | (Value::Str(_), Value::Str(_))
                ) {
                    self.blocks.release_temp(v);
                }
                self.stack.push(r);
            }
            Op::Concat(n) => {
                let at = self.stack.len() - n as usize;
                let mut pieces = std::mem::take(&mut self.pieces);
                pieces.clear();
                for k in at..self.stack.len() {
                    pieces.push(text_piece(&self.blocks, self.stack[k], line)?);
                }
                let joined = self
                    .blocks
                    .concat(self.blocks.current_block(), &pieces, false, line);
                self.pieces = pieces;
                let joined = joined?;
                for k in at..self.stack.len() {
                    self.blocks.release_temp(self.stack[k]);
                }
                self.stack.truncate(at);
                self.stack.push(Value::Str(joined));
            }
            Op::Compound { var, op, keep } => {
                let b = self.pop();
                let a = match self.blocks.var(f.scope, name(var)) {
                    Some(a) => a,
                    None if name(var) == b"this" => {
                        return Err(Refusal::at("reading $this, which is not set", line));
                    }
                    None => {
                        // The request's own variable the handler reaches, as PHP calls it
                        // before the write.
                        if f.scope == Home::REQUEST && self.handles(errors::E_WARNING) {
                            return Err(Refusal::at(MISSING_HANDLED, line));
                        }
                        if let Err(r) =
                            self.undefined_variable(At::Var(f.scope, name(var)), false, line)
                        {
                            return Err(self.held_for_throw(r, &[b]));
                        }
                        Value::Null
                    }
                };
                if op == BinOp::Add
                    && let (Value::Array(_), Value::Array(from)) = (a, b)
                {
                    let r = self.union_at(At::Var(f.scope, name(var)), from, line)?;
                    self.blocks.release_temp(b);
                    if keep {
                        self.blocks.share(r);
                        self.stack.push(r);
                    }
                    return Ok(Flow::Go);
                }
                let noted = self.blocks.noted_len();
                let r = match op {
                    BinOp::Concat => {
                        let pieces = [
                            text_piece(&self.blocks, a, line)?,
                            text_piece(&self.blocks, b, line)?,
                        ];
                        let home = self.blocks.value_home(At::Var(f.scope, name(var)));
                        Value::Str(self.blocks.concat(home, &pieces, true, line)?)
                    }
                    op => match self.binary(op, a, b, line) {
                        Ok(r) => r,
                        Err(r) => return Err(self.held_for_throw(r, &[b])),
                    },
                };
                if self.blocks.noted_len() > noted && self.handles(self.blocks.noted_levels(noted))
                {
                    return Err(Refusal::at(COMPOUND_HANDLED, line));
                }
                self.blocks.release_temp(b);
                let r = match self.blocks.fit_for(At::Var(f.scope, name(var)), r, line) {
                    Ok(v) => v,
                    Err(e) => return Err(self.held_for_throw(e, &[r])),
                };
                if keep {
                    self.blocks.share(r);
                    self.stack.push(r);
                }
                self.blocks.write(At::Var(f.scope, name(var)), r, line)?;
            }
            Op::CompoundDim {
                place,
                op,
                keep,
                late,
            } => {
                let b = self.pop();
                let at = self.stack.len() - place.keys();
                self.held_base = at;
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                // The value read quietly, a variable not set, is warned of once the element is
                // reached.
                let unset = late
                    .map(|v| At::Var(f.scope, name(v)))
                    .filter(|&v| self.blocks.slot(v).is_none());
                let root_found = self.root(f.scope, var(place), place, &keys, line);
                let (root, rest) = root_found?;
                let props = rest_props(place, &keys, rest);
                if let Some((o, spot)) =
                    self.answer_target(root, rest, props, place.append, line)
                        .map_err(|r| self.held_for_throw(r, &Self::assigned_order(&keys, b)))?
                {
                    if let Some(v) = unset {
                        self.undefined_variable(v, false, line)
                            .map_err(|r| self.held_for_throw(r, &Self::assigned_order(&keys, b)))?;
                    }
                    // The member is read and the operator applied, then the write throws.
                    let k = rest.last().copied();
                    let old = match (spot, k) {
                        (Spot::Property, Some(k)) => self.answer_prop(o, k, Asking::Loud, line),
                        (Spot::Offset, Some(k)) => self.answer_dim(o, k, Offset::Read, line),
                        _ => Err(Refusal::at("a compound assignment to []", line)),
                    };
                    let r = old.and_then(|old| {
                        let r = match op {
                            BinOp::Concat => text_piece(&self.blocks, old, line).and_then(|a| {
                                let c = text_piece(&self.blocks, b, line)?;
                                let d = self.blocks.current_block();
                                Ok(Value::Str(self.blocks.concat(d, &[a, c], false, line)?))
                            }),
                            op => self.binary(op, old, b, line),
                        };
                        self.blocks.release_temp(old);
                        r
                    });
                    let r = match r {
                        Ok(v) => {
                            self.blocks.release_temp(v);
                            let what = match spot {
                                Spot::Property => Change::WriteProperty,
                                _ => Change::WriteOffset,
                            };
                            self.answer_changed(o, what, line)
                        }
                        Err(r) => r,
                    };
                    return Err(self.held_for_throw(r, &Self::assigned_order(&keys, b)));
                }
                if let Some(own) = self
                    .own_container(root, rest, props, place.append, line)
                    .map_err(|r| self.held_for_throw(r, &Self::assigned_order(&keys, b)))?
                {
                    if let Some(v) = unset {
                        self.undefined_variable(v, false, line)
                            .map_err(|r| self.held_for_throw(r, &Self::assigned_order(&keys, b)))?;
                    }
                    let done = self.own_compound(own, b, (op, keep), line);
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    return done.map(|()| Flow::Go);
                }
                if let Some(target) = self
                    .hook_target(root, rest, props, place.append, Hook::Get, line)
                    .map_err(|r| self.held_for_throw(r, &Self::assigned_order(&keys, b)))?
                {
                    if let Some(v) = unset {
                        self.undefined_variable(v, false, line)
                            .map_err(|r| self.held_for_throw(r, &Self::assigned_order(&keys, b)))?;
                    }
                    let done = self.hook_compound(target, b, (op, keep), line);
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    return done.map(|()| Flow::Go);
                }
                let global = matches!(place.root, Root::Globals);
                let slot = match self.op_place(
                    root,
                    rest,
                    props,
                    place.append,
                    Writing::Compound,
                    global,
                    line,
                ) {
                    Ok(s) => s,
                    Err(r) => {
                        return Err(self.held_for_throw(r, &Self::assigned_order(&keys, b)));
                    }
                };
                if let Some(v) = unset
                    && let Err(r) = self.undefined_variable(v, false, line)
                {
                    return Err(self.held_for_throw(r, &Self::assigned_order(&keys, b)));
                }
                let a = self
                    .blocks
                    .deref(self.blocks.slot(slot).expect("an element"));
                if op == BinOp::Add
                    && let (Value::Array(_), Value::Array(from)) = (a, b)
                {
                    let r = self.union_at(slot, from, line)?;
                    self.blocks.release_temp(b);
                    if keep {
                        self.blocks.share(r);
                        self.stack.push(r);
                    }
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    return Ok(Flow::Go);
                }
                let noted = self.blocks.noted_len();
                let r = match op {
                    // `.=` grows the string in the element's home, so a loop of them stays as long
                    // as the string it makes.
                    BinOp::Concat => {
                        let pieces = [
                            text_piece(&self.blocks, a, line)?,
                            text_piece(&self.blocks, b, line)?,
                        ];
                        let home = self.blocks.value_home(slot);
                        Value::Str(self.blocks.concat(home, &pieces, true, line)?)
                    }
                    op => match self.binary(op, a, b, line) {
                        Ok(r) => r,
                        Err(r) => {
                            return Err(self.held_for_throw(r, &Self::assigned_order(&keys, b)));
                        }
                    },
                };
                if self.blocks.noted_len() > noted && self.handles(self.blocks.noted_levels(noted))
                {
                    return Err(Refusal::at(COMPOUND_HANDLED, line));
                }
                let r = match self.fit_at(slot, r, line) {
                    Ok(r) => r,
                    Err(e) => {
                        self.blocks.release_temp(r);
                        return Err(self.held_for_throw(e, &Self::assigned_order(&keys, b)));
                    }
                };
                self.blocks.release_temp(b);
                if keep {
                    self.blocks.share(r);
                    self.stack.push(r);
                }
                self.blocks.write(slot, r, line)?;
                for k in keys {
                    self.blocks.release_temp(k);
                }
            }
            Op::Jump(t) => self.frame().pc = t as usize,
            Op::JumpIfFalse(t) => {
                let v = self.pop();
                self.blocks.release_temp(v);
                if !truthy(&self.blocks, v, line)? {
                    self.frame().pc = t as usize;
                }
            }
            Op::JumpIfTrue(t) => {
                let v = self.pop();
                self.blocks.release_temp(v);
                if truthy(&self.blocks, v, line)? {
                    self.frame().pc = t as usize;
                }
            }
            Op::JumpIfTruthyKeep(t) => {
                if truthy(&self.blocks, self.top(), line)? {
                    self.frame().pc = t as usize;
                } else {
                    let v = self.pop();
                    self.blocks.release_temp(v);
                }
            }
            Op::JumpIfNotNullKeep(t) => {
                if !matches!(self.top(), Value::Null) {
                    self.frame().pc = t as usize;
                } else {
                    self.pop();
                }
            }
            Op::JumpIfBound(p, t) => {
                if self.blocks.has_var(f.scope, name(p)) {
                    self.frame().pc = t as usize;
                }
            }
            Op::Find { key, spelled } => {
                let callee = self.find(name(key), name(spelled), line)?;
                self.push_pending(Pending::of(callee, name(key)));
            }
            Op::FindOrGlobal {
                key,
                global,
                spelled,
            } => {
                let plugin = self.plugin_function(name(key));
                let (callee, found) = match self.functions.get(name(key)) {
                    Some(&(page, func)) => {
                        self.shared_lookup(f.page, name(key), line)?;
                        (Callee::Own(page, func), name(key))
                    }
                    // A plugin's function in the namespace is found as PHP finds a built-in's.
                    None if plugin.is_some() => (
                        Callee::Plugin(plugin.expect("a plugin's function")),
                        name(key),
                    ),
                    None => {
                        let callee = self.find(name(global), name(spelled), line)?;
                        self.fell_back.insert(name(key));
                        (callee, name(global))
                    }
                };
                // A built-in found only as the call is made is a call of its own in the trace.
                let mut p = Pending::of(callee, found);
                p.frame = Some(true);
                self.push_pending(p);
            }
            Op::DeclareFunction(n) => {
                self.declare_function(f.page, &f.page.functions[n as usize])?
            }
            Op::LateArg {
                n,
                place,
                back,
                unsure,
            } => {
                let unset = self.blocks.var(f.scope, var(place)).is_none();
                if unset && unsure {
                    return Err(Refusal::at(IN_ARRAY_UNWORKED, line));
                }
                if unset
                    && self.handles(errors::E_WARNING)
                    && let Some(p) = self.pending.last()
                    && matches!(p.name, b"count" | b"sizeof" | b"get_class")
                {
                    return Err(Refusal::at(LATE_CHAINED, line));
                }
                if let Some(v) = self.arg(f.scope, n, (var(place), place, &[]), line)? {
                    let slot = self.stack.len() - back as usize;
                    let old = std::mem::replace(&mut self.stack[slot], v);
                    self.blocks.release_temp(old);
                }
                if let Some(p) = self.pending.last_mut() {
                    // A cell it takes by reference stands among the others in their order.
                    p.cells.sort_by_key(|&(i, _)| i);
                    // A call that warned of a variable not set shows no frame of its own.
                    if unset {
                        p.frame = Some(false);
                    }
                }
            }
            Op::Arg { n, place } => {
                let held = self.held_own();
                let at = self.stack.len() - place.keys();
                self.held_base = at;
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                if let Some((held, key)) = held {
                    let Value::Object(o) = held else {
                        unreachable!("an ArrayAccess object held over the handler")
                    };
                    let got = self.own_arg(o, key, line);
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    self.blocks.release_temp(held);
                    return got.map(|()| Flow::Go);
                }
                let v = self.arg(f.scope, n, (var(place), place, &keys), line);
                for k in keys {
                    self.blocks.release_temp(k);
                }
                let v = v.and_then(|v| self.held_keys_warned().map(|()| v));
                // An element of an `ArrayAccess` object is its `offsetGet`'s value, pushed when
                // that call returns.
                if let Some(v) = v? {
                    self.stack.push(v);
                }
            }
            Op::ArgValue { n, thrown } => {
                if self.takes_ref(n) {
                    if thrown && let Some(m) = self.not_by_reference(n) {
                        return Err(Refusal::throws(ERROR, m, line));
                    }
                    return Err(Refusal::at(
                        "an argument by reference that is not a variable",
                        line,
                    ));
                }
            }
            Op::ArgCall(n) => {
                let c = self.returned.take();
                match c {
                    _ if !self.takes_ref(n) => {
                        if let Some(c) = c {
                            self.blocks.release_cell(c);
                        }
                    }
                    Some(c) => {
                        let v = self.pop();
                        self.blocks.release_temp(v);
                        self.stack.push(Value::Null);
                        let n = self.at_of(n).unwrap_or(n);
                        self.pending
                            .last_mut()
                            .expect("a found call")
                            .cells
                            .push((n, c));
                    }
                    // PHP passes the value in a reference of its own, and notices.
                    None => {
                        self.raise_error(
                            errors::E_NOTICE,
                            b"Only variables should be passed by reference",
                            line,
                        )?;
                        let v = self.pop();
                        let c = self.blocks.new_cell_in(v, self.blocks.current_block());
                        self.stack.push(Value::Null);
                        let n = self.at_of(n).unwrap_or(n);
                        self.pending
                            .last_mut()
                            .expect("a found call")
                            .cells
                            .push((n, c));
                    }
                }
            }
            Op::Spread(plain) => self.spread(plain, line)?,
            Op::NameArg { name: n, plain } => self.name_arg(name(n), plain, line),
            Op::PassNamed => self.pass_named()?,
            Op::Settle => self.settle(line)?,
            Op::ReturnRef(place) => {
                let at = self.stack.len() - place.keys();
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let c = self
                    .place_of(f.scope, var(place), place, &keys, Writing::Ref, line)
                    .and_then(|slot| self.blocks.cell_at(slot, line));
                for k in keys {
                    self.blocks.release_temp(k);
                }
                let c = c?;
                let v = self.blocks.cell_value(c);
                self.blocks.share(v);
                self.stack.push(v);
                return self.ret(Some(c), line);
            }
            Op::ReturnCall => {
                let Some(c) = self.returned.take() else {
                    return self.return_temp(line);
                };
                return self.ret(Some(c), line);
            }
            Op::ReturnTemp => return self.return_temp(line),
            Op::BindReturned(place) => {
                // A property `__get` or `__set` answers PHP warns and notices of, then throws.
                if place.root == Root::Var && place.props != 0 {
                    let n = self.stack.len();
                    let keys: Vec<Value> = self.stack[n - 1 - place.keys()..n - 1].to_vec();
                    let (root, rest) = self.root(f.scope, var(place), place, &keys, line)?;
                    let props = rest_props(place, &keys, rest);
                    for hook in [Hook::Get, Hook::Set] {
                        if self
                            .hook_target(root, rest, props, place.append, hook, line)?
                            .is_some()
                        {
                            return Err(Refusal::at(
                                "a reference assignment to a property __get or __set answers",
                                line,
                            ));
                        }
                    }
                }
                // From a function that does not return by reference, PHP assigns the value as
                // `=` does, and notices.
                // Into an array's element, PHP reaches the element for a reference first, saying
                // what that reach meets and making the element, and notices only then.
                if self.returned.is_none()
                    && place.root == Root::Var
                    && place.props == 0
                    && (place.keys() > 0 || place.append)
                {
                    let v = self.pop();
                    let at = self.stack.len() - place.keys();
                    let keys: Vec<Value> = self.stack[at..].to_vec();
                    self.stack.truncate(at);
                    let reached =
                        self.place_of(f.scope, var(place), place, &keys, Writing::Ref, line);
                    for k in keys {
                        self.blocks.release_temp(k);
                    }
                    let noticed = reached.and_then(|dst| {
                        self.assigned_after_handler(line)?;
                        self.raise_error(
                            errors::E_NOTICE,
                            b"Only variables should be assigned by reference",
                            line,
                        )?;
                        Ok(dst)
                    });
                    let dst = match noticed {
                        Ok(dst) => dst,
                        Err(r) => {
                            self.blocks.release_temp(v);
                            return Err(r);
                        }
                    };
                    let v = self.fit_at(dst, v, line)?;
                    self.blocks.share(v);
                    self.blocks.write(dst, v, line)?;
                    self.stack.push(v);
                    return Ok(Flow::Go);
                }
                if self.returned.is_none() {
                    self.assigned_after_handler(line)?;
                    self.raise_error(
                        errors::E_NOTICE,
                        b"Only variables should be assigned by reference",
                        line,
                    )?;
                    return self.step(Op::StoreDim(place), f, line, sink);
                }
                let v = self.pop();
                let at = self.stack.len() - place.keys();
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let c = self.returned.take().expect("a cell the call returned");
                let bound = self
                    .place_of(f.scope, var(place), place, &keys, Writing::Ref, line)
                    .and_then(|dst| self.blocks.bind(dst, c, line));
                for k in keys {
                    self.blocks.release_temp(k);
                }
                bound?;
                self.stack.push(v);
            }
            Op::Refuse(what) => return Err(Refusal::at(what, line)),
            Op::NoThis => {
                return Err(Refusal::throws(
                    ERROR,
                    "Using $this when not in object context",
                    line,
                ));
            }
            Op::Const { key, spelled } => {
                let v = self.read_constant(Some(f.page), name(key), None, name(spelled), line)?;
                self.stack.push(v);
            }
            Op::ConstOrGlobal {
                key,
                global,
                spelled,
            } => {
                let v = self.read_constant(
                    Some(f.page),
                    name(key),
                    Some(name(global)),
                    name(spelled),
                    line,
                )?;
                self.stack.push(v);
            }
            Op::DeclareConst(key) => {
                let v = self.pop();
                self.declare_constant(name(key), v, line)?;
            }
            Op::Throw => self.throw_op(line)?,
            Op::Intrinsic(step) => self.intrinsic(step, line)?,
            Op::Catch { class, to } => {
                if self.caught_is(name(class)) {
                    self.frame().pc = to as usize;
                }
            }
            Op::Caught => self.take_caught(false),
            Op::Rethrow => self.take_caught(true),
            Op::FastCall { to, region, value } => {
                self.fast_call(region, f.pc + 1, value);
                self.frame().pc = to as usize;
            }
            Op::FastRet(region) => self.fast_ret(region, line)?,
            Op::FastDiscard(region) => self.fast_leave(region, line)?,
            // A closure's statics are its own, each closure's apart.
            Op::StaticBind { var, id, end, .. } if self.closure_static(&f, id).is_some() => {
                let (o, n) = self.closure_static(&f, id).expect("a closure's static");
                if let Some(Slot::Ref(c)) = self.blocks.closure_slot(o, n) {
                    self.blocks.share_cell(c);
                    self.blocks.bind(At::Var(f.scope, name(var)), c, line)?;
                    self.frame().pc = end as usize;
                }
            }
            Op::StaticInit { var, id, .. } if self.closure_static(&f, id).is_some() => {
                let (o, n) = self.closure_static(&f, id).expect("a closure's static");
                let v = self.pop();
                let c = match self.blocks.closure_slot(o, n) {
                    Some(Slot::Ref(c)) => {
                        self.blocks.release_temp(v);
                        c
                    }
                    _ => {
                        let home = self.blocks.closure_home(o).expect("a closure's block");
                        let c = self.blocks.new_cell_in(v, home);
                        self.blocks.set_closure_slot(o, n, Slot::Ref(c));
                        c
                    }
                };
                self.blocks.share_cell(c);
                self.blocks.bind(At::Var(f.scope, name(var)), c, line)?;
            }
            Op::StaticBind { var, id, top, end } => {
                if let Some(c) = self.static_cell(f.page, id, top) {
                    self.blocks.share_cell(c);
                    self.blocks.bind(At::Var(f.scope, name(var)), c, line)?;
                    self.frame().pc = end as usize;
                }
            }
            Op::StaticInit { var, id, top } => {
                let v = self.pop();
                let c = match self.static_cell(f.page, id, top) {
                    // A call made while the initializer ran set it first, and is kept.
                    Some(c) => {
                        self.blocks.release_temp(v);
                        c
                    }
                    None => {
                        // A function's static lives as long as the request; a page's top-level
                        // one as long as the scope its run reads.
                        let c = self
                            .blocks
                            .new_ref(v, if top { f.scope } else { Home::REQUEST });
                        if top {
                            let run = self.page_statics.last_mut().expect("a page's run");
                            run.push((id, c));
                        } else {
                            self.statics.insert((page_key(f.page), id), c);
                        }
                        c
                    }
                };
                self.blocks.share_cell(c);
                self.blocks.bind(At::Var(f.scope, name(var)), c, line)?;
            }
            // A built-in that takes an object with `__toString` as a string takes its string,
            // and `var_dump` and `print_r` print what `__debugInfo` gives; what PHP deprecates
            // taking a null is raised among them, in the arguments' order.
            Op::Call { name: n, argc, .. }
                if self.nulls_due(name(n), self.argc_now(argc), false, line)? => {}
            Op::Call { argc, .. } if self.own_text_typed(self.argc_now(argc), line)? => {}
            Op::Call { name: n, argc, .. }
                if self.own_text_args(name(n), self.argc_now(argc), line)? => {}
            Op::Call { name: n, argc, .. }
                if self.nulls_due(name(n), self.argc_now(argc), true, line)? => {}
            Op::Call { name: n, argc, .. }
                if self.debug_due(name(n), self.argc_now(argc), sink, line)? => {}
            Op::Call { name: n, argc, .. }
                if self.json_due(name(n), self.argc_now(argc), line)? => {}
            Op::Call {
                name: n,
                argc,
                want_ref,
            } => {
                self.texting.clear();
                let debugged = self.take_debugged();
                if f.code.folds.contains(&(f.pc as u32)) && self.cached(f.page) {
                    self.blocks.fold_next();
                }
                if f.code.pairs.contains(&(f.pc as u32)) {
                    self.blocks.pair_next();
                }
                let called = self.call(name(n), self.argc_now(argc), want_ref, false, line);
                self.blocks.take_fold();
                self.blocks.take_pair();
                if let Some(d) = debugged {
                    self.drop_debugged(d);
                }
                self.drop_json_given();
                let called = called?;
                // What it printed waits on the error handler where the handler is called for
                // what it raised: PHP made the text, calling the handler, then printed it.
                if !self.printed.is_empty() && self.handler_waits_here() {
                    let printed = std::mem::take(&mut self.printed);
                    self.write_after_handler(printed);
                }
                if !self.printed.is_empty() {
                    // What the call raised goes out before what it printed.
                    self.put_raised(sink, line)?;
                    self.out_bytes += self.printed.len() as u64;
                    sink.write_all(&self.printed)
                        .map_err(|e| Refusal::at(format!("writing the page out: {e}"), line))?;
                    self.wrote();
                    self.printed.clear();
                }
                if let Some(w) = called {
                    return Ok(Flow::Wait(w));
                }
            }
            Op::Return => return self.return_op(line),
            Op::Exit(_) if self.collection.is_some() => {
                return Err(Refusal::at(CYCLE_COLLECTION, line));
            }
            Op::Exit(_) if self.drives.iter().any(|d| d.native().is_some()) => {
                return Err(Refusal::at(lazy::EXITED, line));
            }
            Op::Exit(given) => {
                let status = if given {
                    let v = self.pop();
                    let status = self.exit_status(v, sink, line);
                    self.blocks.release_temp(v);
                    status?
                } else {
                    0
                };
                self.exit(status, f.page, line);
            }
            Op::NewArray => {
                let a = self.blocks.new_array(self.blocks.current_block());
                self.stack.push(Value::Array(a));
                // An array OPcache may let go of sooner, with what it holds.
                if f.code.dropped.iter().any(|&(at, _)| at as usize == f.pc) && self.cached(f.page)
                {
                    self.blocks.opcache_unsure();
                }
            }
            Op::MarkArray(lit) => {
                let Value::Array(a) = self.top() else {
                    unreachable!("an array literal")
                };
                // An include's code is PHP's anew for each run of it; a function's is one.
                let run = match f.kind {
                    FrameKind::Main | FrameKind::Include => f.run,
                    _ => 0,
                };
                let held = match lit {
                    ArrayLit::Whole => {
                        let id = (std::ptr::from_ref(f.code) as usize, run, f.pc as u32);
                        if self.cached(f.page) {
                            self.blocks.opcache_literal(id);
                        }
                        Held::Literal(id)
                    }
                    ArrayLit::Empty => Held::Empty,
                    ArrayLit::Unsure => Held::Unsure,
                };
                self.blocks.mark_array(a, held);
            }
            Op::ArrayPush => {
                let v = self.pop();
                let Value::Array(a) = self.top() else {
                    unreachable!("an array literal")
                };
                self.blocks.push(a, v, line)?;
            }
            Op::ArraySet => {
                let v = self.pop();
                let k = self.pop();
                let key = match array_key(&self.blocks, k, "on array", line) {
                    Ok(key) => key,
                    Err(r) => return Err(self.held_for_throw(r, &[v, k])),
                };
                let Value::Array(a) = self.top() else {
                    unreachable!("an array literal")
                };
                self.blocks.set(a, key, v, line)?;
            }
            Op::AssignRef { place, source } => {
                let at = self.stack.len() - place.keys() - source.keys();
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let (pk, sk) = keys.split_at(place.keys());
                let v = self.assign_ref(
                    f.scope,
                    (var(place), place, pk),
                    (var(source), source, sk),
                    line,
                );
                for k in keys {
                    self.blocks.release_temp(k);
                }
                let v = v?;
                // PHP reads the value after the destructor of the one it replaced has run.
                if self.blocks.destructor_due()
                    && !matches!(f.code.ops.get(f.pc + 1), Some(Op::Pop))
                {
                    self.blocks.release_temp(v);
                    return Err(Refusal::at(
                        "a reference assignment's value used where the value it replaced has a destructor to run",
                        line,
                    ));
                }
                self.stack.push(v);
            }
            Op::ArrayPushRef(source) | Op::ArraySetRef(source) => {
                let at = self.stack.len() - source.keys();
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let key = matches!(op, Op::ArraySetRef(_)).then(|| self.pop());
                let src = self.place_of(f.scope, var(source), source, &keys, Writing::Ref, line);
                let src = match src {
                    Ok(src) => src,
                    Err(r) => {
                        let held: Vec<Value> = key.into_iter().chain(keys).collect();
                        return Err(self.held_for_throw(r, &held));
                    }
                };
                let c = self.blocks.cell_at(src, line)?;
                let Value::Array(a) = self.top() else {
                    unreachable!("an array literal")
                };
                match key {
                    Some(k) => {
                        let key = to_key(&self.blocks, k, line)?;
                        self.blocks.bind(At::Elem(a, key), c, line)?;
                        self.blocks.release_temp(k);
                    }
                    None => self.blocks.push_ref(a, c, line)?,
                }
                for k in keys {
                    self.blocks.release_temp(k);
                }
            }
            Op::IterInit => {
                let v = self.pop();
                if self.own_walk(v, line)? {
                    return Ok(Flow::Go);
                }
                let on = match v {
                    Value::Array(a) => On::Array(a),
                    // The stack's holder of the object is the walk's now.
                    Value::Object(o) => On::Object(o, self.blocks.object_dynamic(o)),
                    v => {
                        self.blocks.release_temp(v);
                        self.not_walked(v, line)?;
                        On::Nothing
                    }
                };
                self.walks.push(Walk {
                    on,
                    pos: 0,
                    cell: None,
                    keeper: None,
                    aggregate: None,
                });
            }
            Op::IterInitRef(place) => {
                let c = match place {
                    Some(place) => {
                        let at = self.stack.len() - place.keys();
                        let keys: Vec<Value> = self.stack[at..].to_vec();
                        self.stack.truncate(at);
                        let c = self.root(f.scope, var(place), place, &keys, line).and_then(
                            |(root, rest)| {
                                let props = rest_props(place, &keys, rest);
                                self.walked_cell(root, rest, props, line)
                            },
                        );
                        for k in keys {
                            self.blocks.release_temp(k);
                        }
                        c?
                    }
                    None => {
                        let v = self.pop();
                        match self.returned.take() {
                            // A function's cell returned by reference is walked as it is.
                            Some(c) if matches!(v, Value::Array(_) | Value::Object(_)) => {
                                self.blocks.release_temp(v);
                                Some(c)
                            }
                            r => {
                                if let Some(c) = r {
                                    self.blocks.release_cell(c);
                                }
                                if !matches!(v, Value::Array(_) | Value::Object(_)) {
                                    self.blocks.release_temp(v);
                                    self.not_walked(v, line)?;
                                    None
                                } else {
                                    Some(self.blocks.new_ref(v, self.blocks.current_block()))
                                }
                            }
                        }
                    }
                };
                let Some(c) = c else {
                    self.walks.push(Walk {
                        on: On::Nothing,
                        pos: 0,
                        cell: None,
                        keeper: None,
                        aggregate: None,
                    });
                    return Ok(Flow::Go);
                };
                if let Err(r) = self.own_walk_by_ref(self.blocks.cell_value(c), line) {
                    self.blocks.release_cell_temp(c);
                    return Err(r);
                }
                if let Value::Object(o) = self.blocks.cell_value(c)
                    && self.blocks.generator(o).is_some()
                {
                    self.own_walk_ref(c, o, line)?;
                    return Ok(Flow::Go);
                }
                let on = match self.blocks.cell_value(c) {
                    Value::Array(a) => On::Array(a),
                    Value::Object(o) => On::Object(o, self.blocks.object_dynamic(o)),
                    _ => unreachable!("a walked array or object"),
                };
                self.walks.push(Walk {
                    on,
                    pos: 0,
                    cell: Some(c),
                    keeper: None,
                    aggregate: None,
                });
            }
            Op::IterNext { key, value, end } if self.walked_iterator().is_some() => {
                self.walk_step(Puts::Vars { key, value }, end, line)?;
            }
            Op::IterList { key, end } if self.walked_iterator().is_some() => {
                self.walk_step(Puts::Push { key }, end, line)?;
            }
            Op::IterNext { key, value, end }
                if self.walks.last().is_some_and(|w| w.cell.is_some()) =>
            {
                if !self.step_ref(f.scope, key.map(name), name(value), line)? {
                    self.frame().pc = end as usize;
                }
            }
            Op::IterNext { key, value, end } => match self.step_value(line)? {
                None => self.frame().pc = end as usize,
                Some((k, v)) => {
                    self.blocks.share(v);
                    self.blocks.write(At::Var(f.scope, name(value)), v, line)?;
                    if let Some(key) = key {
                        self.blocks
                            .write(At::Var(f.scope, name(key)), k.value(), line)?;
                    }
                }
            },
            Op::IterList { key, end } if self.walks.last().is_some_and(|w| w.cell.is_some()) => {
                match self.step_ref_cell(line)? {
                    None => self.frame().pc = end as usize,
                    Some((k, c)) => {
                        if key {
                            self.stack.push(k.value());
                        }
                        self.lists.push(c);
                    }
                }
            }
            Op::IterList { key, end } => match self.step_value(line)? {
                None => self.frame().pc = end as usize,
                Some((k, v)) => {
                    if key {
                        self.stack.push(k.value());
                    }
                    self.blocks.share(v);
                    self.stack.push(v);
                }
            },
            Op::PopIter => {
                let walk = self.walks.pop().expect("a walk");
                self.end_walk(walk);
            }
            Op::Raise(n) => {
                let v = self.stack.remove(self.stack.len() - 1 - n as usize);
                self.stack.push(v);
            }
            Op::ListGet => {
                let key = self.pop();
                if let Some(o) = self.answering(self.top()) {
                    let v = match self.answer_dim(o, key, Offset::Read, line) {
                        Ok(v) => v,
                        Err(r) => return Err(self.held_for_throw(r, &[key])),
                    };
                    self.blocks.release_temp(key);
                    self.stack.push(v);
                    return Ok(Flow::Go);
                }
                if self.own_list_get(key, line)? {
                    return Ok(Flow::Go);
                }
                let container = self.top();
                let v = match self.list_read(container, key, line) {
                    Ok(v) => v,
                    Err(r) => return Err(self.held_for_throw(r, &[key])),
                };
                self.blocks.share(v);
                self.blocks.release_temp(key);
                self.stack.push(v);
            }
            Op::ListSource(place) => {
                let at = self.stack.len() - place.keys();
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let src = self.place_of(f.scope, var(place), place, &keys, Writing::Ref, line);
                for k in keys {
                    self.blocks.release_temp(k);
                }
                let c = self.blocks.cell_at(src?, line)?;
                self.lists.push(c);
            }
            Op::ListCell => {
                let key = self.pop();
                let source = *self.lists.last().expect("a list's source");
                let found = self
                    .list_array(source, line)
                    .and_then(|arr| Ok((arr, self.write_key(key, line)?)));
                let (arr, k) = match found {
                    Ok(found) => found,
                    Err(r) => return Err(self.held_for_throw(r, &[key])),
                };
                self.blocks.release_temp(key);
                let c = self.blocks.cell_at(At::Elem(arr, k), line)?;
                self.lists.push(c);
            }
            Op::ListGetRef => {
                let key = self.pop();
                let source = *self.lists.last().expect("a list's source");
                let held = self.blocks.cell_value(source);
                let v = match self.list_read(held, key, line) {
                    Ok(v) => v,
                    Err(r) => return Err(self.held_for_throw(r, &[key])),
                };
                self.blocks.share(v);
                self.blocks.release_temp(key);
                self.stack.push(v);
            }
            Op::ListBind(place) => {
                let at = self.stack.len() - place.keys();
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let c = self.lists.pop().expect("a list's element");
                let to = self.place_of(f.scope, var(place), place, &keys, Writing::Ref, line);
                for k in keys {
                    self.blocks.release_temp(k);
                }
                match to {
                    Ok(to) => self.blocks.bind(to, c, line)?,
                    Err(r) => {
                        self.blocks.release_cell_temp(c);
                        return Err(r);
                    }
                }
            }
            Op::ListOfCall(to) => match self.returned.take() {
                Some(c) => {
                    let v = self.pop();
                    self.blocks.release_temp(v);
                    self.lists.push(c);
                }
                None => self.frame().pc = to as usize,
            },
            Op::ListTemp => {
                let key = self.pop();
                let container = self.top();
                if let Value::Object(_) = container {
                    return Err(Refusal::at(
                        "a list bound by reference to an object a call gave",
                        line,
                    ));
                }
                self.raise_error(
                    errors::E_NOTICE,
                    b"Attempting to set reference to non referenceable value",
                    line,
                )?;
                let v = match self.list_read(container, key, line) {
                    Ok(v) => v,
                    Err(r) => return Err(self.held_for_throw(r, &[key])),
                };
                self.blocks.share(v);
                self.blocks.release_temp(key);
                let c = self.blocks.new_cell_in(v, self.blocks.current_block());
                self.lists.push(c);
            }
            Op::ListEnd { keep } => {
                let c = self.lists.pop().expect("a list's source");
                if keep {
                    let v = self.blocks.cell_value(c);
                    self.blocks.share(v);
                    self.stack.push(v);
                }
                self.blocks.release_cell_temp(c);
            }
            Op::Include(kind) => {
                let path: Vec<u8> = match text_piece(&self.blocks, self.top(), line)? {
                    Piece::Str(s) => self.blocks.bytes(s).to_vec(),
                    Piece::Text(t) => t.bytes().to_vec(),
                };
                if let Some(scheme) = stream_scheme(&path) {
                    return Err(Refusal::at(
                        format!(
                            "an include of a path through PHP's {} stream wrapper, which whp does \
                             not open",
                            String::from_utf8_lossy(scheme)
                        ),
                        line,
                    ));
                }
                let include_path = self.setting(b"include_path").unwrap_or_default().to_vec();
                let Some(page) = self.loaded.take().or_else(|| {
                    self.store
                        .kept_on(&path, &f.page.dir, &self.cwd, &include_path)
                }) else {
                    // The page is loaded while the request waits; then this include runs again.
                    self.frame().pc -= 1;
                    self.waiting_at = Some((&f.page.path, line));
                    return Ok(Flow::Wait(Wait::Page {
                        path,
                        from_dir: f.page.dir.to_vec(),
                        cwd: self.cwd.to_vec(),
                        include_path,
                    }));
                };
                let p = self.pop();
                self.blocks.release_temp(p);
                let once = matches!(kind, IncludeKind::IncludeOnce | IncludeKind::RequireOnce);
                if once && self.included.contains(&*page.path) {
                    self.stack.push(Value::Bool(true));
                } else {
                    self.included.insert(&page.path);
                    self.page_runs(page);
                    self.runs += 1;
                    self.opcache_begins(page, false)?;
                    self.included_says(page, line)
                        .map_err(|r| r.in_file(&page.path))?;
                    self.declare(page, self.runs, line)?;
                    let (base, walks) = (self.stack.len(), self.walks.len());
                    self.frames.push(Frame {
                        page,
                        code: &page.main,
                        pc: 0,
                        scope: f.scope,
                        base,
                        walks,
                        kind: FrameKind::Include,
                        want_ref: false,
                        run: self.runs,
                        leaving: false,
                        kept: None,
                        unwinding: false,
                        unwound: false,
                        returning: false,
                        inner: Inner::No,
                        class: f.class,
                        called: f.called,
                        hook: None,
                        func: None,
                        included: Some(kind),
                        marks: self.marks(),
                        strict_call: false,
                        unseen: None,
                        user_call: false,
                        closure: None,
                        generating: None,
                    });
                    self.page_statics.push(Vec::new());
                    // The superglobals it names that the request has not made are made first.
                    self.superglobals_of(page).map_err(|mut r| {
                        r.line = line;
                        r
                    })?;
                    // At the top level the included page's names join the request's, after those
                    // listed already, as its code first names them.
                    let names = if f.scope == Home::REQUEST {
                        let names = page.main.vars.iter().map(|&n| &*page.names[n as usize]);
                        self.blocks.list_globals(names)
                    } else {
                        Vec::new()
                    };
                    self.include_names.push(names);
                }
            }
            Op::Unmatched => {
                // The subject stays on the stack, for the throw to let go of.
                let v = self.top();
                let mut m = b"Unhandled match case ".to_vec();
                // Under `zend.exception_ignore_args` the subject shows by its type alone, and so
                // does a string where no byte of one is shown.
                let by_type = self.setting_on(b"zend.exception_ignore_args");
                let shown = self.shown_string();
                match v {
                    Value::Array(_) => m.extend_from_slice(b"of type array"),
                    Value::Object(o) if by_type || !crate::builtins::is_enum(&self.blocks, o) => {
                        m.extend_from_slice(b"of type ");
                        m.extend_from_slice(&self.blocks.class_of(o).name);
                    }
                    Value::Str(_) if by_type || shown == 0 => {
                        m.extend_from_slice(b"of type string");
                    }
                    Value::Null if by_type => m.extend_from_slice(b"of type null"),
                    Value::Bool(_) if by_type => m.extend_from_slice(b"of type bool"),
                    Value::Int(_) if by_type => m.extend_from_slice(b"of type int"),
                    Value::Float(_) if by_type => m.extend_from_slice(b"of type float"),
                    v => traces::arg(&self.blocks, v, shown, &mut m),
                }
                return Err(Refusal::throws(b"UnhandledMatchError", m, line));
            }
            Op::Prop | Op::PropQuiet | Op::PropAsk | Op::PropIsset | Op::PropEmpty => {
                let n = self.pop();
                let base = self.pop();
                let read = match op {
                    Op::Prop => Read::Loud,
                    Op::PropQuiet => Read::Quiet,
                    _ => Read::Ask,
                };
                let asking = match op {
                    Op::Prop => Asking::Loud,
                    Op::PropIsset => Asking::Isset,
                    Op::PropEmpty => Asking::Empty,
                    _ => Asking::Quiet,
                };
                if let Some(o) = self.answering(base) {
                    let v = match self.answer_prop(o, n, asking, line) {
                        Ok(v) => v,
                        Err(r) => return Err(self.held_for_throw(r, &[n, base])),
                    };
                    self.blocks.release_temp(base);
                    self.blocks.release_temp(n);
                    self.stack.push(v);
                    return Ok(Flow::Go);
                }
                match self.hook_read(base, n, asking, line) {
                    Ok(true) => return Ok(Flow::Go),
                    Ok(false) => {}
                    Err(r) => return Err(self.held_for_throw(r, &[n, base])),
                }
                let v = match self.property(base, n, read, line) {
                    Ok(v) => v,
                    Err(r) => return Err(self.held_for_throw(r, &[n, base])),
                };
                self.blocks.share(v);
                self.blocks.release_temp(base);
                self.blocks.release_temp(n);
                self.stack.push(v);
            }
            Op::ObjectCast => {
                let v = self.pop();
                let d = self.blocks.current_block();
                nan_made(&self.blocks, v, "object", line);
                let r = match v {
                    Value::Object(_) => v,
                    Value::Array(a) => {
                        // A key written as a private or protected property's name PHP keeps as
                        // such, its member reached otherwise than a page's own.
                        let mangled = self.blocks.entries(a).into_iter().any(|(k, _)| {
                            matches!(k, Key::Str(s) if self.blocks.bytes(s).first() == Some(&0))
                        });
                        if mangled {
                            return Err(Refusal::at(
                                "(object) of an array with a key starting with a NUL byte",
                                line,
                            ));
                        }
                        let o = self.blocks.array_to_object(a, d, line)?;
                        self.blocks.release_temp(v);
                        Value::Object(o)
                    }
                    Value::Null => Value::Object(self.blocks.new_object(&STD_CLASS, Vec::new(), d)),
                    v => {
                        let o = self.blocks.new_object(&STD_CLASS, Vec::new(), d);
                        self.blocks
                            .write(At::Prop(o, Str::Page(b"scalar")), v, line)?;
                        Value::Object(o)
                    }
                };
                self.stack.push(r);
            }
            Op::DeclareClass(n) => {
                let c = &f.page.classes[n as usize];
                match self.classes.get(&*c.key) {
                    Some(&(declared, run, _))
                        if c.hoisted && std::ptr::eq(declared, c) && run == f.run => {}
                    None if !c.hoisted && !builtins::php_has_class(&c.key) => {
                        let found = self
                            .parent_found(f.page, c, line)
                            .and_then(|()| self.needs_found(f.page, c, line));
                        let rejected = c.kin.rejected;
                        self.opcache_declaring(c, found.is_err(), line)?;
                        found?;
                        if let Some((what, at)) = rejected {
                            // PHP's fatal error, where whp knows its words.
                            return Err(match &c.kin.says {
                                Some((how, m)) => {
                                    // A compile error PHP raises as it links the class.
                                    let r = Refusal::compiled(*how, m.to_vec(), at);
                                    let mut r = self.fatal_traced(r, None, at);
                                    // At line 0 PHP names no file.
                                    if at == 0
                                        && let Some((file, ..)) =
                                            r.fatal.as_mut().and_then(|f| f.at.as_mut())
                                    {
                                        *file = b"Unknown".to_vec();
                                    }
                                    r
                                }
                                None => Refusal::at(what, at),
                            });
                        }
                        self.linked_says(f.page, c)?;
                        self.classes.insert(&c.key, (c, f.run, f.page));
                        self.opcache_declared(c);
                        self.note_declared(f.page, c);
                    }
                    _ => return Err(Refusal::at(REJECTED, line)),
                }
            }
            Op::New(spec) => {
                let named = (spec == ClassSpec::Dynamic).then(|| self.pop());
                let class = self.spec_class(&f, spec, named, line);
                if let Some(v) = named {
                    self.blocks.release_temp(v);
                }
                let made = self.make(class?, line)?;
                // An object PHP's server, through OPcache, never makes.
                if made
                    && let Some(&(_, d)) =
                        f.code.dropped.iter().find(|&&(at, _)| at as usize == f.pc)
                    && self.cached(f.page)
                    && let Some(&Value::Object(o)) = self.stack.last()
                {
                    self.blocks.opcache_dropped(o, d == Dropped::Sure);
                }
            }
            Op::FindMethod { key: n, spelled } => {
                let named = match n {
                    Some(_) => Value::Null,
                    None => self.pop(),
                };
                let spelled = match named {
                    Value::Str(s) => s,
                    _ => Str::Page(name(spelled)),
                };
                let key = match (n, named) {
                    (Some(k), _) => Some(name(k).to_vec()),
                    (None, Value::Str(s)) => Some(self.blocks.bytes(s).to_ascii_lowercase()),
                    _ => None,
                };
                if let Some(callee) = key
                    .as_deref()
                    .and_then(|k| self.closure_method(k).or_else(|| self.generator_method(k)))
                {
                    self.blocks.release_temp(named);
                    self.push_pending(Pending::of(callee, b""));
                    return Ok(Flow::Go);
                }
                let named_ok = n.is_some() || matches!(named, Value::Str(_));
                let magic = self.magic_spelled(named).unwrap_or(spelled);
                let found = self
                    .method(named, n.map(name), spelled, line)
                    .or_else(|e| self.added_method(spelled, line).unwrap_or(Err(e)))
                    .or_else(|e| {
                        if named_ok {
                            self.missing_method(spelled, magic).ok_or(e)
                        } else {
                            Err(e)
                        }
                    });
                self.blocks.release_temp(named);
                let callee = found?;
                self.push_pending(Pending::of(callee, b""));
            }
            Op::CallMethod { argc, .. } if self.own_text_typed(self.argc_now(argc), line)? => {}
            Op::CallMethod { argc, keep } => {
                let want_ref = matches!(
                    f.code.ops.get(f.pc + 1),
                    Some(Op::ArgCall(_) | Op::IterInitRef(None))
                );
                if let Some(w) = self.call(b"", self.argc_now(argc), want_ref, keep, line)? {
                    return Ok(Flow::Wait(w));
                }
            }
            Op::FindStatic {
                class,
                name: n,
                spelled,
            } => {
                let named = match n {
                    Some(_) => None,
                    None => Some(self.pop()),
                };
                let by = (class == ClassSpec::Dynamic).then(|| self.pop());
                let magic = named.and_then(|v| self.magic_spelled(v));
                let found = (|| {
                    let c = self.spec_class(&f, class, by, line)?;
                    let (key, spelled) = match (n, named) {
                        (Some(n), _) => (name(n).to_vec(), Str::Page(name(spelled))),
                        (None, Some(Value::Str(s))) => {
                            (self.blocks.bytes(s).to_ascii_lowercase(), s)
                        }
                        _ => {
                            return Err(Refusal::throws(ERROR, METHOD_NAME, line));
                        }
                    };
                    if std::ptr::eq(c, &*CLOSURE_CLASS) {
                        return self.closure_static_method(&key).ok_or_else(|| {
                            Refusal::at("a static method of Closure whp does not have", line)
                        });
                    }
                    // `C::__construct()` written so, of a class with no constructor.
                    let find = |k: &[u8]| self.declared_class(k);
                    if n.is_some()
                        && key == b"__construct"
                        && matches!(
                            crate::family::find_method(&find, f.class, c, &key),
                            crate::family::Method::Missing
                        )
                    {
                        return Err(Refusal::throws(ERROR, "Cannot call constructor", line));
                    }
                    self.static_method(&f, class, c, &key, self.blocks.bytes(spelled), line)
                        .or_else(|e| {
                            self.missing_static(&f, class, c, &key, magic.unwrap_or(spelled), line)
                                .unwrap_or(Err(e))
                        })
                })();
                for v in [named, by].into_iter().flatten() {
                    self.blocks.release_temp(v);
                }
                self.push_pending(Pending::of(found?, b""));
            }
            Op::CallStatic(argc) if self.own_text_typed(self.argc_now(argc), line)? => {}
            Op::CallStatic(argc) => {
                let want_ref = matches!(
                    f.code.ops.get(f.pc + 1),
                    Some(Op::ArgCall(_) | Op::IterInitRef(None))
                );
                if let Some(w) = self.call(b"", self.argc_now(argc), want_ref, false, line)? {
                    return Ok(Flow::Wait(w));
                }
            }
            Op::InstanceOf(spec) => {
                let by = (spec == ClassSpec::Dynamic).then(|| self.pop());
                let key: Option<Vec<u8>> = match (spec, by) {
                    (ClassSpec::Named(n, _), _) => Some(name(n).to_vec()),
                    (ClassSpec::Dynamic, Some(Value::Str(s))) => {
                        let bytes = self.blocks.bytes(s);
                        Some(
                            bytes
                                .strip_prefix(b"\\")
                                .unwrap_or(bytes)
                                .to_ascii_lowercase(),
                        )
                    }
                    (ClassSpec::Dynamic, Some(Value::Object(o))) => {
                        Some(self.blocks.class_of(o).key.to_vec())
                    }
                    (ClassSpec::Dynamic, _) => None,
                    (spec, _) => Some(self.spec_class(&f, spec, None, line)?.key.to_vec()),
                };
                if let Some(v) = by {
                    self.blocks.release_temp(v);
                }
                let Some(key) = key else {
                    return Err(Refusal::throws(ERROR, NOT_A_CLASS_NAME, line));
                };
                let v = self.pop();
                let find = |k: &[u8]| self.declared_class(k);
                let is = matches!(v, Value::Object(o)
                    if crate::family::is_a(&find, self.blocks.class_of(o), &key));
                self.blocks.release_temp(v);
                self.stack.push(Value::Bool(is));
            }
            Op::ClassConst { class, name: n } => {
                let named = match n {
                    Some(_) => None,
                    None => Some(self.pop()),
                };
                let by = (class == ClassSpec::Dynamic).then(|| self.pop());
                let found = (|| {
                    let c = self.spec_class(&f, class, by, line)?;
                    let key = match (n, named) {
                        (Some(n), _) => name(n).to_vec(),
                        (None, Some(Value::Str(s))) => self.blocks.bytes(s).to_vec(),
                        (None, Some(v)) if !matches!(v, Value::Object(_) | Value::Bool(_)) => {
                            let mut m = b"Cannot use value of type ".to_vec();
                            m.extend_from_slice(type_name(v).as_bytes());
                            m.extend_from_slice(b" as class constant name");
                            return Err(Refusal::throws(TYPE_ERROR, m, line));
                        }
                        _ => {
                            return Err(Refusal::at(
                                "a constant's name that is not a string, an error PHP throws",
                                line,
                            ));
                        }
                    };
                    // `self::{'class'}`, `static::` and `parent::` give the class's name.
                    if n.is_none()
                        && matches!(
                            class,
                            ClassSpec::Own | ClassSpec::Parent | ClassSpec::Called
                        )
                        && key.eq_ignore_ascii_case(b"class")
                    {
                        return Ok(Value::Str(Str::Page(&c.name)));
                    }
                    self.class_const(c, &key, f.class, line)
                })();
                for v in [named, by].into_iter().flatten() {
                    self.blocks.release_temp(v);
                }
                self.stack.push(found?);
            }
            Op::ClassName(spec) => {
                let v = match spec {
                    ClassSpec::Dynamic => {
                        let v = self.pop();
                        let class = match v {
                            Value::Object(o) => Some(self.blocks.class_of(o)),
                            _ => None,
                        };
                        self.blocks.release_temp(v);
                        match (v, class) {
                            (_, Some(class)) => Value::Str(Str::Page(&class.name)),
                            (Value::Bool(_), _) => {
                                return Err(Refusal::at(
                                    "::class on a bool, an error PHP throws",
                                    line,
                                ));
                            }
                            (v, _) => {
                                let mut m = b"Cannot use \"::class\" on ".to_vec();
                                m.extend_from_slice(type_name(v).as_bytes());
                                return Err(Refusal::throws(TYPE_ERROR, m, line));
                            }
                        }
                    }
                    spec => Value::Str(Str::Page(&self.spec_class(&f, spec, None, line)?.name)),
                };
                self.stack.push(v);
            }
            Op::StaticProp {
                class,
                name: n,
                quiet,
            } => {
                let named = match n {
                    Some(_) => None,
                    None => Some(self.pop()),
                };
                let by = (class == ClassSpec::Dynamic).then(|| self.pop());
                let found = (|| {
                    let c = self.spec_class(&f, class, by, line)?;
                    let key: Vec<u8> = match (n, named) {
                        (Some(n), _) => name(n).to_vec(),
                        (None, Some(v)) => self
                            .prop_name(v, line)
                            .map(|s| self.blocks.bytes(s).to_vec())?,
                        _ => unreachable!("a static property's name"),
                    };
                    let at = self.static_place(c, &key, quiet, line)?;
                    if let Some(at) = at
                        && !quiet
                        && self.blocks.slot(at).is_none()
                        && self.guard(at).is_some()
                    {
                        return Err(self.not_initialized(at, line));
                    }
                    Ok(at.and_then(|at| self.value_at(at)).unwrap_or(Value::Null))
                })();
                for v in [named, by].into_iter().flatten() {
                    self.blocks.release_temp(v);
                }
                let v = found?;
                self.blocks.share(v);
                self.stack.push(v);
            }
            Op::Promote(n) => {
                let Some(Value::Object(o)) = self.blocks.var(f.scope, b"this") else {
                    unreachable!("a constructor's object")
                };
                let v = self.blocks.var(f.scope, name(n)).expect("a parameter");
                self.blocks.share(v);
                let at = self
                    .prop_place(o, Str::Page(name(n)), false, line)?
                    .expect("a promoted property");
                // A promoted parameter's type is its parameter's too: the argument is converted
                // as the parameter takes it.
                let fitted = self.fit_at(at, v, line)?;
                let changed = std::mem::discriminant(&fitted) != std::mem::discriminant(&v);
                if changed
                    && f.strict_call
                    && !matches!((v, fitted), (Value::Int(_), Value::Float(_)))
                {
                    return Err(Refusal::at(
                        "a promoted parameter's argument converted under strict types",
                        line,
                    ));
                }
                if changed {
                    self.blocks.set_var(f.scope, name(n), fitted);
                }
                self.blocks.write(at, fitted, line)?;
            }
            Op::AssertSkip(t) => {
                if !self.assertions_run() {
                    self.stack.push(Value::Bool(true));
                    self.frame().pc = t as usize;
                }
            }
            Op::JumpIfNull(t) => {
                if matches!(self.top(), Value::Null) {
                    self.frame().pc = t as usize;
                }
            }
            Op::ArgProp(n) => {
                if self.takes_ref(n) {
                    return Err(Refusal::at("a property passed by reference", line));
                }
            }
            Op::JumpIfByRef { n, to } => {
                if self.takes_ref(n) {
                    self.frame().pc = to as usize;
                }
            }
            Op::Clone { with } => self.clone_op(with, line)?,
            Op::MakeClosure(n) => self.make_closure(&f, n, line)?,
            Op::NeedThis => {
                if !matches!(self.blocks.var(f.scope, b"this"), Some(Value::Object(_))) {
                    return Err(Refusal::throws(
                        ERROR,
                        "Using $this when not in object context",
                        line,
                    ));
                }
            }
            Op::Undisabled(via) => {
                let name: &[u8] = match via {
                    crate::compile::Via::CallUserFuncArray => b"call_user_func_array",
                    _ => b"call_user_func",
                };
                if self.process_settings().disabled(name) {
                    let mut m = b"Call to undefined function ".to_vec();
                    m.extend_from_slice(name);
                    m.extend_from_slice(b"()");
                    return Err(Refusal::throws(ERROR, m, line));
                }
            }
            // What PHP throws finding the callable of a `call_user_func()` it calls itself, it
            // throws inside that call.
            Op::FindValue(via) if f.code.user_calls.contains(&(f.pc as u32)) => {
                match self.find_value(via, line) {
                    Err(r) if r.thrown.is_some() => return Err(Refusal::at(USER_CALL_TRACE, line)),
                    r => r?,
                }
                if let Some(p) = self.pending.last_mut() {
                    p.user_call = true;
                }
            }
            // A function another page declared PHP knew as it compiled this one where that page
            // ran first, and then calls it on the call's own line: whp does not tell which.
            Op::FindValue(_)
                if f.code.user_found.iter().any(|(at, key)| {
                    *at == f.pc as u32
                        && self
                            .functions
                            .get(&key[..])
                            .is_some_and(|&(p, _)| !std::ptr::eq(p, f.page))
                }) =>
            {
                return Err(Refusal::at(USER_CALL_ELSEWHERE, line));
            }
            Op::FindValue(via) => self.find_value(via, line)?,
            Op::ByName => {
                if let Some(p) = self.pending.last_mut() {
                    p.of_value = false;
                }
            }
            Op::PipeArg => {
                if self.takes_ref(0) {
                    return Err(Refusal::at(PIPE_BY_REF, line));
                }
            }
            Op::PipeValue => {
                let c = self.pop();
                let v = self.pop();
                self.stack.push(c);
                if let Err(r) = self.find_value(crate::compile::Via::Value, line) {
                    self.blocks.release_temp(v);
                    return Err(r);
                }
                if self.takes_ref(0) {
                    self.blocks.release_temp(v);
                    return Err(Refusal::at(PIPE_BY_REF, line));
                }
                self.stack.push(v);
            }
            Op::CallValue { argc, .. }
                if self.nulls_due(self.found_name(), self.argc_now(argc), false, line)? => {}
            Op::CallValue { argc, .. } if self.own_text_typed(self.argc_now(argc), line)? => {}
            Op::CallValue { argc, .. }
                if self.own_text_args(self.found_name(), self.argc_now(argc), line)? => {}
            Op::CallValue { argc, .. }
                if self.nulls_due(self.found_name(), self.argc_now(argc), true, line)? => {}
            Op::CallValue { argc, .. }
                if self.debug_due(self.found_name(), self.argc_now(argc), sink, line)? => {}
            Op::CallValue { argc, want_ref } => {
                let argc = self.argc_now(argc);
                let key = self.pending.last().expect("a found call").name;
                self.texting.clear();
                let debugged = self.take_debugged();
                let called = self.call(key, argc, want_ref, false, line);
                if let Some(d) = debugged {
                    self.drop_debugged(d);
                }
                let called = called?;
                if !self.printed.is_empty() {
                    self.put_raised(sink, line)?;
                    self.out_bytes += self.printed.len() as u64;
                    sink.write_all(&self.printed)
                        .map_err(|e| Refusal::at(format!("writing the page out: {e}"), line))?;
                    self.printed.clear();
                }
                if let Some(w) = called {
                    return Ok(Flow::Wait(w));
                }
            }
            Op::SpreadArgs => self.spread_args(line)?,
            Op::MakeFcc => self.make_fcc(line)?,
            Op::Generate => self.generate()?,
            Op::Yield { key } => self.yield_op(key, false, line)?,
            Op::YieldThrough => self.yield_op(true, true, line)?,
            Op::YieldRef { key, place } => {
                let at = self.stack.len() - place.keys();
                let keys: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let c = self
                    .place_of(f.scope, var(place), place, &keys, Writing::Ref, line)
                    .and_then(|slot| self.blocks.cell_at(slot, line));
                for k in keys {
                    self.blocks.release_temp(k);
                }
                self.yield_cell(c?, key, line)?;
            }
            Op::YieldFrom(end) => self.yield_from(end, line)?,
        }
        Ok(Flow::Go)
    }

    /// An empty array a built-in made, which PHP may give as its shared empty array: how PHP
    /// holds it is not known.
    fn unsure_if_empty(&mut self, r: Value, args: &[Value]) {
        if let Value::Array(a) = r
            && self.blocks.len(a) == 0
            && !args.iter().any(|v| matches!(v, Value::Array(b) if *b == a))
        {
            self.blocks.mark_array(a, Held::Unsure);
        }
    }

    /// `new`: an object of `class` pushed, and its constructor found for the arguments that come
    /// next; false where its constructor is one the running code may not reach, which throws.
    fn make(&mut self, class: &'static Class, line: u32) -> Result<bool, Refusal> {
        let made: Option<&[u8]> = match class.kin.kind {
            ClassKind::Class if class.kin.is_abstract => Some(b"abstract class"),
            ClassKind::Class => None,
            ClassKind::Interface => Some(b"interface"),
            ClassKind::Trait => Some(b"trait"),
            ClassKind::Enum => Some(b"enum"),
        };
        if let Some(what) = made {
            let mut m = b"Cannot instantiate ".to_vec();
            m.extend_from_slice(what);
            m.push(b' ');
            m.extend_from_slice(&class.name);
            return Err(Refusal::throws(ERROR, m, line));
        }
        if std::ptr::eq(class, &*CLOSURE_CLASS) {
            return Err(Refusal::throws(
                ERROR,
                "Instantiation of class Closure is not allowed",
                line,
            ));
        }
        if std::ptr::eq(class, &*GENERATOR_CLASS) {
            return Err(Refusal::throws(
                ERROR,
                "The \"Generator\" class is reserved for internal use and cannot be manually instantiated",
                line,
            ));
        }
        // A constructor the running code may not reach PHP throws for once the object is made:
        // the object goes after its throwable is made.
        let o = self.instantiate(class, line)?;
        // A class whose objects PHP makes only by its own code throws for `new` once the object
        // is made.
        if let Some(thrown) = self
            .plugins
            .and_then(|h| h.class_at(class).and_then(|ci| h.new_throws(ci)))
        {
            let raised = self.raise_named(thrown, line);
            self.blocks.release_temp(Value::Object(o));
            return raised.map(|()| false);
        }
        let callee = match self.constructor(class, line) {
            Ok(c) => c,
            Err(r) if r.thrown.is_some() => {
                let thrown = self.throw_named(r, None, line);
                // The object made for a constructor the running code may not reach is never
                // destroyed as a live one.
                self.blocks.never_destruct(o);
                self.blocks.release_temp(Value::Object(o));
                return thrown.map(|()| false);
            }
            Err(r) => {
                self.blocks.release_temp(Value::Object(o));
                return Err(r);
            }
        };
        if crate::throwables::is_throwable(class) {
            self.made_throwable(o, None, line)?;
        }
        self.stack.push(Value::Object(o));
        let mut p = Pending::of(callee, b"");
        p.newed = true;
        self.push_pending(p);
        Ok(true)
    }

    /// The objects of the `new`s whose arguments are running above operand `from`: each goes
    /// with no destructor to run where its arguments are cut short.
    fn news_above(&self, from: usize) -> Vec<ObjRef> {
        self.pending
            .iter()
            .filter(|p| p.newed && p.at > from)
            .filter_map(|p| match self.stack.get(p.at - 1) {
                Some(&Value::Object(o)) => Some(o),
                _ => None,
            })
            .collect()
    }

    /// The page that declared `class`, a class the request declared.
    fn page_of(&self, class: &'static Class) -> &'static Page {
        match self.classes.get(&*class.key) {
            Some(&(c, _, page)) if std::ptr::eq(c, class) => page,
            _ if crate::throwables::is_own(class) => crate::throwables::page(),
            _ => unreachable!("a declared class"),
        }
    }

    /// The instruction running, on the element at `key` of `ArrayAccess` object `o`, waits on the
    /// error handler and runs again once it has returned: `o` is held on top of the stack, over
    /// the operands the instruction put back, so PHP's call reaches the object found before the
    /// handler ran.
    fn hold_own(&mut self, o: ObjRef, key: Value) {
        self.dup(Value::Object(o));
        let depth = self.frames.len();
        let pc = self.frame().pc - 1;
        self.held_owns.push((depth, pc, self.stack.len(), o, key));
        self.frame().pc = pc;
    }

    /// The object and the key [`Machine::hold_own`] held for the instruction running, popped,
    /// where it is the one that waited. One held by a frame at this depth or deeper that is not
    /// this one a throw left, and goes.
    fn held_own(&mut self) -> Option<(Value, Value)> {
        let depth = self.frames.len();
        let pc = self.frames.last()?.pc - 1;
        let (len, top) = (self.stack.len(), self.stack.last().copied());
        let found = self.held_owns.iter().position(|h| {
            (h.0, h.1, h.2) == (depth, pc, len) && matches!(top, Some(Value::Object(o)) if o == h.3)
        });
        let held = found.map(|n| self.held_owns.remove(n));
        self.held_owns.retain(|h| h.0 < depth);
        held.map(|h| (self.pop(), h.4))
    }

    /// PHP's warnings for what the place being reached still holds of its own ([`HeldKey`]), by
    /// step.
    fn held_keys_warned(&mut self) -> Result<(), Refusal> {
        let base = self.held_base;
        let (mut own, rest): (Vec<HeldKey>, Vec<HeldKey>) = std::mem::take(&mut self.held_keys)
            .into_iter()
            .partition(|h| h.pos >= base);
        self.held_keys = rest;
        own.sort_by_key(|h| h.step);
        for h in own {
            self.undefined_variable(h.at, false, h.line)?;
        }
        Ok(())
    }

    /// PHP's warnings for what the place being reached holds of its own for its step `step`: the
    /// key that is a variable not set, or past its keys the value written.
    fn held_step_warned(&mut self, step: usize) -> Result<(), Refusal> {
        let base = self.held_base;
        while let Some(i) = self
            .held_keys
            .iter()
            .position(|h| h.pos >= base && h.step as usize == step)
        {
            let h = self.held_keys.remove(i);
            self.undefined_variable(h.at, false, h.line)?;
        }
        Ok(())
    }

    /// As [`Machine::held_step_warned`], for a step into the slot at `at`: where that holds a
    /// scalar PHP throws for reaching into, it throws before it reads the key.
    fn held_key_due(&mut self, at: At, step: usize) -> Result<(), Refusal> {
        if self.held_keys.is_empty() || self.held_base == usize::MAX {
            return Ok(());
        }
        let scalar = matches!(
            self.value_at(at),
            Some(Value::Int(_) | Value::Float(_) | Value::Bool(true))
        );
        if scalar && self.guard(at).is_none() {
            return Ok(());
        }
        self.held_step_warned(step)
    }

    /// The name `__call` or `__callStatic` is given for a method named by the string `named`
    /// that holds a NUL byte: PHP gives it the bytes before the first.
    fn magic_spelled(&mut self, named: Value) -> Option<Str> {
        let Value::Str(s) = named else {
            return None;
        };
        let bytes = self.blocks.bytes(s);
        let at = bytes.iter().position(|&b| b == 0)?;
        let cut = bytes[..at].to_vec();
        match self.string(&cut) {
            Value::Str(t) => Some(t),
            _ => None,
        }
    }

    /// The method the object on top of the stack has by the name `key` gives, lowercased, or else
    /// by the value `named`, a string. A value that is no object, a name that is no string, and
    /// a method its class does not have, PHP throws for.
    fn method(
        &self,
        named: Value,
        key: Option<&'static [u8]>,
        spelled: Str,
        line: u32,
    ) -> Result<Callee, Refusal> {
        let base = self.top();
        let Value::Object(o) = base else {
            return Err(match named {
                Value::Null | Value::Str(_) => {
                    let mut m = b"Call to a member function ".to_vec();
                    m.extend_from_slice(self.blocks.bytes(spelled));
                    m.extend_from_slice(b"() on ");
                    m.extend_from_slice(&value_shown(&self.blocks, base));
                    Refusal::throws(ERROR, m, line)
                }
                _ => Refusal::at(
                    "a method's name that is not a string on something not an object",
                    line,
                ),
            });
        };
        let lower;
        let key = match (key, named) {
            (Some(k), _) => k,
            (None, Value::Str(s)) => {
                lower = self.blocks.bytes(s).to_ascii_lowercase();
                &lower[..]
            }
            _ => {
                return Err(Refusal::throws(ERROR, METHOD_NAME, line));
            }
        };
        let class = self.blocks.class_of(o);
        self.instance_method(class, key, spelled, line)
    }

    /// An object of `class`, made in the running call's block, its properties at their defaults.
    /// Before the class's first object is made its constants and its static properties are
    /// computed, as PHP computes them; what PHP throws in one whp refuses.
    fn instantiate(&mut self, class: &'static Class, line: u32) -> Result<ObjRef, Refusal> {
        let id = std::ptr::from_ref(class) as usize;
        if !self.classes_ready.contains(&id) {
            self.class_ready(class, line)?;
            self.classes_ready.insert(id);
        }
        self.instantiated(class, line)
    }

    /// [`Machine::instantiate`]'s object, its properties at their defaults.
    fn instantiated(&mut self, class: &'static Class, line: u32) -> Result<ObjRef, Refusal> {
        let d = self.blocks.current_block();
        let mut props = Vec::with_capacity(class.defaults.len());
        for (i, (k, info)) in class.defaults.iter().zip(&class.info).enumerate() {
            let v = match k {
                Konst::Unset => {
                    props.push(None);
                    continue;
                }
                Konst::Expr(x) => {
                    let owner = self.declared_class(&info.owner).unwrap_or(class);
                    let v = self.eval(x, owner, line)?;
                    match &info.ty {
                        Some(t) => match self.fit(t, v, d, true, line) {
                            Ok(v) => v,
                            // A default PHP finds its property's type does not take it throws
                            // for where `new` runs, the defaults made before it let go.
                            Err(r) if r.what == typed::NOT_ITS_TYPE => {
                                let named =
                                    members::member(&info.owner_name, b"::$", &class.props[i]);
                                let r =
                                    typed::misfit(&self.blocks, b"property", &named, t, v, line);
                                self.blocks.release_temp(v);
                                for s in props.into_iter().flatten() {
                                    self.blocks.release_slot(s);
                                }
                                return Err(r);
                            }
                            Err(r) => return Err(r),
                        },
                        None => v,
                    }
                }
                k => self.konst(k, d, line)?,
            };
            props.push(Some(Slot::Val(v)));
        }
        Ok(self.blocks.new_object(class, props, d))
    }

    /// A property's default, made in block `d`.
    fn konst(&mut self, k: &'static Konst, d: Home, line: u32) -> Result<Value, Refusal> {
        Ok(match k {
            Konst::Lit(l) => lit(l),
            Konst::Expr(_) | Konst::Unset => unreachable!("a default computed in its class"),
            Konst::Array(items) => {
                let a = self.blocks.new_array(d);
                for (key, v) in items {
                    let v = self.konst(v, d, line)?;
                    match key {
                        Some(key) => {
                            let key = to_key(&self.blocks, lit(key), line)?;
                            self.blocks.set(a, key, v, line)?;
                        }
                        None => {
                            self.blocks.push(a, v, line)?;
                        }
                    }
                }
                // PHP keeps a default with its class, the same array for every object.
                let held = if items.is_empty() {
                    Held::Empty
                } else {
                    let id = (std::ptr::from_ref(k) as usize, u32::MAX, 0);
                    if self.any_cached() {
                        self.blocks.opcache_literal(id);
                    }
                    Held::Literal(id)
                };
                self.blocks.mark_array(a, held);
                Value::Array(a)
            }
        })
    }

    /// A property's name, as PHP takes a value for one: a string as it is, a number or a bool as
    /// echo writes it. A name starting with a NUL byte PHP throws for.
    fn prop_name(&mut self, name: Value, line: u32) -> Result<Str, Refusal> {
        let s = self.prop_text(name, line)?;
        if self.blocks.bytes(s).first() == Some(&0) {
            return Err(Refusal::throws(
                ERROR,
                "Cannot access property starting with \"\\0\"",
                line,
            ));
        }
        Ok(s)
    }

    /// A property's name as [`Machine::prop_name`] takes it, a NUL byte first among the rest.
    fn prop_text(&mut self, name: Value, line: u32) -> Result<Str, Refusal> {
        Ok(match name {
            Value::Str(s) => s,
            Value::Array(_) | Value::Object(_) => {
                return Err(Refusal::at(
                    format!(
                        "{} as a property's name, an error PHP throws",
                        match name {
                            Value::Array(_) => "an array",
                            _ => "an object",
                        }
                    ),
                    line,
                ));
            }
            v => match text_piece(&self.blocks, v, line)? {
                Piece::Str(s) => s,
                Piece::Text(t) => {
                    let d = self.blocks.current_block();
                    self.blocks.adopt(d, t.bytes().to_vec())
                }
            },
        })
    }

    /// Reads `base->name`. Quietly, as `??`, `isset` and `empty` read, a property that is not
    /// there or a value that is no object reads null; otherwise null, with PHP's warning.
    fn property(
        &mut self,
        base: Value,
        name: Value,
        read: Read,
        line: u32,
    ) -> Result<Value, Refusal> {
        let Value::Object(o) = base else {
            if read == Read::Loud {
                let name = self.prop_text(name, line)?;
                let mut m = b"Attempt to read property \"".to_vec();
                m.extend_from_slice(members::c_text(self.blocks.bytes(name)));
                m.extend_from_slice(b"\" on ");
                m.extend_from_slice(&value_shown(&self.blocks, base));
                self.raise_error(errors::E_WARNING, &m, line)?;
            }
            return Ok(Value::Null);
        };
        let name = match read {
            Read::Loud => self.prop_name(name, line)?,
            _ => self.prop_name(name, line).map_err(Refusal::unthrown)?,
        };
        let Some(at) = self.prop_place(o, name, read != Read::Loud, line)? else {
            return Ok(Value::Null);
        };
        match self.blocks.slot(at) {
            Some(s) => Ok(self.blocks.deref(s)),
            None if read == Read::Loud && self.guard(at).is_some_and(|g| g.ty.is_some()) => {
                Err(self.not_initialized(at, line))
            }
            None if read == Read::Loud => {
                self.undefined_property(at, line)?;
                Ok(Value::Null)
            }
            None => Ok(Value::Null),
        }
    }

    /// The object the slot at `at` holds, whose property `name` a write of kind `why` reaches,
    /// the place written where `last`. Anything else PHP throws for.
    fn object_in(
        &self,
        at: At,
        name: Str,
        (why, last): (Writing, bool),
        line: u32,
    ) -> Result<ObjRef, Refusal> {
        match self.value_at(at) {
            Some(Value::Object(o)) => Ok(o),
            v => {
                let what: &[u8] = match why {
                    _ if !last => b"modify",
                    Writing::Value | Writing::Compound => b"assign",
                    Writing::Ref => b"modify",
                    Writing::Step => b"increment/decrement",
                };
                let mut m = b"Attempt to ".to_vec();
                m.extend_from_slice(what);
                m.extend_from_slice(b" property \"");
                m.extend_from_slice(self.blocks.bytes(name));
                m.extend_from_slice(b"\" on ");
                m.extend_from_slice(&value_shown(&self.blocks, v.unwrap_or(Value::Null)));
                Err(Refusal::throws(ERROR, m, line))
            }
        }
    }

    /// The slot one step past the slot at `at`, made for a write of kind `why`: the property `k`
    /// names of the object it holds, where `prop`, or else the element `k` keys of the array it
    /// holds, made writable.
    fn step_into(
        &mut self,
        at: At,
        k: Value,
        prop: bool,
        (why, last): (Writing, bool),
        line: u32,
    ) -> Result<At, Refusal> {
        if prop {
            // A write through a declared property not initialized is a write into it, which
            // a readonly one, or one the running code may not set, refuses.
            if why != Writing::Step
                && matches!(at, At::Declared(..))
                && self.blocks.slot(at).is_none()
            {
                self.check_write(at, typed::Reach::Through, line)?;
            }
            let name = self.prop_name(k, line)?;
            let o = self.object_in(at, name, (why, last), line)?;
            return Ok(self
                .prop_place(o, name, false, line)?
                .expect("a property reached"));
        }
        self.reach_into(at, Some(k), why, last, line)?;
        let arr = self.container(at, why, line)?;
        Ok(At::Elem(arr, self.write_key(k, line)?))
    }

    /// What PHP throws where a write reaches with key `k` into the string the slot at `at` holds
    /// and then into a property of what that gives: nothing where it holds no string. The
    /// warning PHP raises taking the offset comes first.
    fn offset_as_object(&mut self, at: At, k: Value, line: u32) -> Result<(), Refusal> {
        if self.guard(at).is_some() || !matches!(self.value_at(at), Some(Value::Str(_))) {
            return Ok(());
        }
        let (_, warning) = string_offset(&self.blocks, k, line)?;
        if let Some(w) = warning {
            self.raise_error(errors::E_WARNING, &w, line)?;
        }
        Err(Refusal::throws(
            ERROR,
            "Cannot use string offset as an object",
            line,
        ))
    }

    /// What PHP throws where a write of kind `why` reaches into the string or the scalar the
    /// slot at `at` holds, with key `k` (none for `[]`), the place written where `last`: nothing
    /// where it holds anything else, or where a write PHP makes to a string's offset is made.
    /// Where PHP throws for a string's offset, the warning it raises taking the offset comes
    /// first.
    fn reach_into(
        &mut self,
        at: At,
        k: Option<Value>,
        why: Writing,
        last: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        if self.guard(at).is_some() {
            return Ok(());
        }
        match self.value_at(at) {
            Some(Value::Str(_)) => {
                let Some(k) = k else {
                    return Err(Refusal::throws(
                        ERROR,
                        "[] operator not supported for strings",
                        line,
                    ));
                };
                let (_, warning) = string_offset(&self.blocks, k, line)?;
                let what = match why {
                    _ if !last => "Cannot use string offset as an array",
                    Writing::Value => return Ok(()),
                    Writing::Ref => "Cannot create references to/from string offsets",
                    Writing::Compound => "Cannot use assign-op operators with string offsets",
                    Writing::Step => "Cannot increment/decrement string offsets",
                };
                if let Some(w) = warning {
                    self.raise_error(errors::E_WARNING, &w, line)?;
                }
                Err(Refusal::throws(ERROR, what, line))
            }
            Some(Value::Int(_) | Value::Float(_) | Value::Bool(true)) => Err(Refusal::throws(
                ERROR,
                "Cannot use a scalar value as an array",
                line,
            )),
            _ => Ok(()),
        }
    }

    /// Reads `container[key]`. A missing element reads null: aloud, PHP warns of its key. An
    /// offset of null, a bool or a number reads null: aloud, PHP warns of it.
    fn element(
        &mut self,
        container: Value,
        key: Value,
        read: Read,
        line: u32,
    ) -> Result<Value, Refusal> {
        let quiet = read != Read::Loud;
        if let (Value::Str(_), Value::Object(_)) = (container, key)
            && quiet
        {
            return Err(Refusal::at(
                "an object as a string offset, an error PHP throws",
                line,
            ));
        }
        match container {
            Value::Array(a) => {
                let place = match read {
                    Read::Ask => "in isset or empty",
                    _ => "on array",
                };
                let noted = self.blocks.noted_len();
                let k = array_key(&self.blocks, key, place, line)?;
                if self.blocks.noted_len() > noted
                    && self.handles(self.blocks.noted_levels(noted))
                    && !self.blocks.kept_with_code(a)
                {
                    return Err(Refusal::at(READ_KEY_HANDLED, line));
                }
                match self.blocks.get(a, k) {
                    Some(v) => Ok(v),
                    None if quiet => Ok(Value::Null),
                    None => self.undefined_key(k, line).map(|()| Value::Null),
                }
            }
            Value::Str(s) => {
                // Quietly, as `??`, `??=` and `isset` read, PHP takes a bool, null or a whole
                // float as the int it casts to; a float with a fraction `??` truncates without
                // a word, where `isset` and `empty` deprecate it.
                let offset = match key {
                    _ if !quiet => {
                        let (i, warning) = string_offset(&self.blocks, key, line)?;
                        if let Some(w) = warning {
                            self.raise_error(errors::E_WARNING, &w, line)?;
                        }
                        Some(i)
                    }
                    Value::Int(i) => Some(i),
                    Value::Str(k) => match numeric(self.blocks.bytes(k)) {
                        Numeric::Int(i) => Some(i),
                        // `isset` and `empty` answer without a word, where `??` warns.
                        Numeric::Leading if read == Read::Quiet => {
                            match leading_int(self.blocks.bytes(k)) {
                                Some(i) => {
                                    let w = illegal_offset(self.blocks.bytes(k));
                                    self.raise_error(errors::E_WARNING, &w, line)?;
                                    Some(i)
                                }
                                None => None,
                            }
                        }
                        _ => None,
                    },
                    Value::Bool(b) if quiet => Some(b as i64),
                    Value::Null if quiet => Some(0),
                    Value::Float(x)
                        if read == Read::Quiet && crate::value::INT_RANGE.contains(&x) =>
                    {
                        Some(x as i64)
                    }
                    Value::Float(x) if quiet => Some(crate::value::whole(x, line)?),
                    _ => None,
                };
                let s = self.blocks.bytes(s);
                let at = offset.and_then(|i| {
                    if i < 0 {
                        (s.len() as i64).checked_add(i)
                    } else {
                        Some(i)
                    }
                });
                match (at.filter(|&i| i >= 0 && (i as usize) < s.len()), offset) {
                    (Some(i), _) => Ok(Value::Str(byte(s[i as usize]))),
                    (None, Some(i)) if !quiet => {
                        let w = format!("Uninitialized string offset {i}");
                        self.raise_error(errors::E_WARNING, w.as_bytes(), line)?;
                        Ok(Value::Str(Str::Page(b"")))
                    }
                    (None, _) => Ok(Value::Null),
                }
            }
            // PHP throws for this however it is read, `isset` and `??` too.
            Value::Object(o) => Err(self.as_array(o, line)),
            _ if quiet => Ok(Value::Null),
            v => {
                let mut text = b"Trying to access array offset on ".to_vec();
                text.extend(value_shown(&self.blocks, v));
                self.raise_error(crate::block::E_WARNING, &text, line)?;
                Ok(Value::Null)
            }
        }
    }

    /// The array the slot at `at` holds, made ready for a write in the home of what the slot
    /// holds (its cell's, where it holds one): made where it holds null or nothing, and copied
    /// where another holder shares it or it lies in another block. What PHP rejects there is named
    /// for the write that met it.
    fn container(&mut self, at: At, why: Writing, line: u32) -> Result<ArrayRef, Refusal> {
        let home = self.blocks.value_home(at);
        let held = self.blocks.slot(at).map(|s| self.blocks.deref(s));
        if !matches!(held, Some(Value::Object(_))) {
            self.check_write(at, typed::Reach::Through, line)?;
        }
        match held {
            None | Some(Value::Null) if !self.takes_array(at) => {
                let Some(t) = self.guard(at).and_then(|g| g.ty) else {
                    return Err(Refusal::at(
                        "an array made in a typed property that does not take one, an error PHP throws",
                        line,
                    ));
                };
                let mut m = b"Cannot auto-initialize an array inside property ".to_vec();
                m.extend_from_slice(&self.prop_shown(at));
                m.extend_from_slice(b" of type ");
                m.extend_from_slice(&t.shown);
                Err(Refusal::throws(TYPE_ERROR, m, line))
            }
            None | Some(Value::Null) => {
                let a = self.blocks.new_array(home);
                if let Err(r) = self.blocks.hold(at, Value::Array(a), line) {
                    // What PHP throws as the slot is written lets go of the array made for it.
                    if r.thrown.is_some() {
                        self.blocks.release_temp(Value::Array(a));
                    }
                    return Err(r);
                }
                Ok(a)
            }
            Some(Value::Array(a)) if self.blocks.refs(a) <= 1 && a.home() == home => {
                self.blocks.writing(a);
                Ok(a)
            }
            Some(Value::Array(a)) => {
                let copy = self.blocks.copy(home, a);
                if let Some(Slot::Ref(c)) = self.blocks.slot(at) {
                    self.follow(c, a, copy);
                }
                if let Some(old) = self.blocks.hold(at, Value::Array(copy), line)? {
                    self.blocks.release_temp(old);
                }
                Ok(copy)
            }
            Some(Value::Str(_)) => Err(Refusal::at(
                match why {
                    Writing::Value => "a string offset used as an array, which PHP throws for",
                    Writing::Ref => "references to a string offset",
                    Writing::Compound => {
                        "a compound assignment to a string offset, which PHP throws for"
                    }
                    Writing::Step => "++ or -- on a string offset, which PHP throws for",
                },
                line,
            )),
            Some(Value::Object(o)) => Err(self.as_array(o, line)),
            Some(Value::Bool(false)) if self.takes_array(at) => {
                if self.handles(crate::block::E_DEPRECATED) {
                    return Err(Refusal::at(FALSE_HANDLED, line));
                }
                self.raise_error(crate::block::E_DEPRECATED, FALSE_TO_ARRAY, line)?;
                let a = self.blocks.new_array(home);
                if let Err(r) = self.blocks.hold(at, Value::Array(a), line) {
                    if r.thrown.is_some() {
                        self.blocks.release_temp(Value::Array(a));
                    }
                    return Err(r);
                }
                Ok(a)
            }
            Some(Value::Bool(false)) if why == Writing::Ref => Err(Refusal::at(
                "a reference that turns false into an array",
                line,
            )),
            Some(_) if why == Writing::Ref => Err(Refusal::at("a reference into a scalar", line)),
            Some(_) => Err(Refusal::at(
                "writing an element of a value that is not an array",
                line,
            )),
        }
    }

    /// Where a place starts, and the keys after it: its variable; for `$GLOBALS[k]…`, the
    /// request's variable its first key names; for `$$name…`, the variable its name names.
    fn root<'k>(
        &mut self,
        scope: Home,
        var: &'static [u8],
        path: Path,
        keys: &'k [Value],
        line: u32,
    ) -> Result<(At, &'k [Value]), Refusal> {
        Ok(match path.root {
            Root::Var => (At::Var(scope, var), keys),
            Root::Globals => (self.global_at(keys[0], line)?, &keys[1..]),
            Root::Named => (self.named_at(scope, keys[0], line)?, &keys[1..]),
            Root::Static { class, named } => {
                let f = *self.frames.last().expect("a frame");
                let lead = path.root.leading() as usize;
                let by = (class == ClassSpec::Dynamic).then(|| keys[0]);
                let c = self.spec_class(&f, class, by, line)?;
                let prop: Vec<u8> = match named {
                    true => {
                        let s = self.prop_name(keys[lead - 1], line)?;
                        self.blocks.bytes(s).to_vec()
                    }
                    false => var.to_vec(),
                };
                let at = self.static_place(c, &prop, false, line)?;
                (at.expect("a static property reached"), &keys[lead..])
            }
        })
    }

    /// The request's variable `$GLOBALS[key]` names: the key converted as an array key is, then
    /// taken as the name. A name the page writes is the page's; any other is made at run time, and
    /// so is `this`, which the page never writes, so that every write to it is refused.
    fn global_at(&self, key: Value, line: u32) -> Result<At, Refusal> {
        let key = to_key(&self.blocks, key, line)?;
        self.reaches_superglobal(key, line)?;
        Ok(match key {
            Key::Str(Str::Page(name)) if name != b"this" => At::Var(Home::REQUEST, name),
            k => At::Named(Home::REQUEST, k),
        })
    }

    /// The variable of the scope whose block is `scope` that `$$name` names: the name's value
    /// taken as a string, as echo writes it. In the request's scope a superglobal's name is the
    /// superglobal; in a function's it is an ordinary local.
    fn named_at(&mut self, scope: Home, name: Value, line: u32) -> Result<At, Refusal> {
        let key = match name {
            Value::Int(i) => Key::Int(i),
            v => match text_piece(&self.blocks, v, line)? {
                Piece::Str(s) => Key::Str(s),
                Piece::Text(t) => {
                    let d = self.blocks.current_block();
                    Key::Str(self.blocks.adopt(d, t.bytes().to_vec()))
                }
            },
        };
        if scope == Home::REQUEST {
            self.reaches_superglobal(key, line)?;
        }
        Ok(At::Named(scope, key))
    }

    /// Refuses a key naming a superglobal where the request's host does not fill them.
    fn reaches_superglobal(&self, key: Key, line: u32) -> Result<(), Refusal> {
        match key {
            Key::Str(s) if SUPERGLOBALS.contains(&self.blocks.bytes(s)) => self.unfilled(
                &format!("${}", String::from_utf8_lossy(self.blocks.bytes(s))),
                line,
            ),
            _ => Ok(()),
        }
    }

    /// The name of a place's root as a refusal writes it: `$x`.
    fn root_name(&self, at: At) -> String {
        let name = match at {
            At::Var(_, name) => name.to_vec(),
            At::Named(_, k) => self.blocks.global_name(k),
            At::Elem(..) | At::Prop(..) | At::Declared(..) => {
                return "a static property".to_string();
            }
        };
        format!("${}", String::from_utf8_lossy(&name))
    }

    /// The value the slot at `at` holds, if it is there.
    fn value_at(&self, at: At) -> Option<Value> {
        self.blocks.slot(at).map(|s| self.blocks.deref(s))
    }

    /// The slot the place `path` names in `scope`, its keys given, made for a write as
    /// [`Machine::place_at`] makes it.
    fn place_of(
        &mut self,
        scope: Home,
        var: &'static [u8],
        path: Path,
        keys: &[Value],
        why: Writing,
        line: u32,
    ) -> Result<At, Refusal> {
        let (root, rest) = self.root(scope, var, path, keys, line)?;
        let props = rest_props(path, keys, rest);
        if why == Writing::Ref && rest.is_empty() && self.guard(root).is_some() {
            return Err(Refusal::at(typed::GUARDED_REF, line));
        }
        let steps = self.steps_of(path);
        let was = std::mem::replace(&mut self.steps, steps);
        let at = self.place_at(root, rest, props, path.append, why, line);
        self.steps = was;
        let at = at?;
        if why == Writing::Ref {
            self.check_ref(at, line)?;
        }
        Ok(at)
    }

    /// The lines of the steps of `path`, a place of the running frame's code, where they are on
    /// more than one line.
    fn steps_of(&self, path: Path) -> &'static [u32] {
        match (path.root, path.steps.checked_sub(1), self.frames.last()) {
            (Root::Var, Some(i), Some(f)) => f.code.steps.get(i as usize).map_or(&[], |s| &s[..]),
            _ => &[],
        }
    }

    /// The line step `n` of the place walked is taken on: its own, where a step after it is on
    /// another line; the instruction's `line` for the last.
    fn step_line(&self, n: usize, line: u32) -> u32 {
        match self.steps.get(n) {
            Some(&l) if n + 1 < self.steps.len() => l,
            _ => line,
        }
    }

    /// What `++` (`inc`) or `--` makes of `old`, as [`stepped`] says, refused where the error
    /// handler takes what PHP raises stepping a string it then changes: PHP calls the handler
    /// before it writes, and writes nothing where the handler throws.
    pub(super) fn step_of(&mut self, old: Value, inc: bool, line: u32) -> Result<Value, Refusal> {
        let before = self.blocks.noted_len();
        let new = stepped(&mut self.blocks, old, inc, line)?;
        let changes = matches!(old, Value::Str(_)) && (inc || matches!(new, Value::Int(_)));
        if changes
            && self.blocks.noted_len() > before
            && self.handles(self.blocks.noted_levels(before))
        {
            return Err(Refusal::at(STEP_HANDLED, line));
        }
        Ok(new)
    }

    /// `k` as the key of an array a write reaches into, as [`array_key`] takes it, refused where
    /// the error handler takes what PHP raises taking it.
    fn write_key(&self, k: Value, line: u32) -> Result<Key, Refusal> {
        let before = self.blocks.noted_len();
        let key = array_key(&self.blocks, k, "on array", line)?;
        if self.blocks.noted_len() > before && self.handles(self.blocks.noted_levels(before)) {
            return Err(Refusal::at(KEY_HANDLED, line));
        }
        Ok(key)
    }

    /// The slot `root[k1]…[kn]` names, or `root[k1]…[]` when `append`, with its path made for a
    /// write: the arrays on the way made or copied, a property where its bit in `props` is set
    /// reached on the object its step holds, and `[]` appending a null. A property `__get` gives
    /// PHP reaches through the value it returns, which whp does not.
    fn place_at(
        &mut self,
        root: At,
        keys: &[Value],
        props: u32,
        append: bool,
        why: Writing,
        line: u32,
    ) -> Result<At, Refusal> {
        let mut at = root;
        let whole = line;
        for (n, &k) in keys.iter().enumerate() {
            let line = self.step_line(n, whole);
            if prop_bit(props, n) == 0 {
                self.held_key_due(at, n)?;
                if n + 1 < keys.len() && prop_bit(props, n + 1) == 1 {
                    self.offset_as_object(at, k, line)?;
                }
                self.reach_into(at, Some(k), why, n + 1 == keys.len() && !append, line)?;
                let arr = self.container(at, why, line)?;
                at = At::Elem(arr, self.write_key(k, line)?);
                continue;
            }
            if let Some(Value::Object(o)) = self.value_at(at) {
                let name = self.prop_name(k, line)?;
                if self.hooked(o, name, Hook::Get) {
                    let last = n + 1 == keys.len() && !append;
                    return Err(Refusal::at(
                        match (last, why) {
                            (true, Writing::Ref) => magic::HOOKED_REF,
                            _ => magic::INSIDE_HOOKED,
                        },
                        line,
                    ));
                }
            }
            at = self.step_into(at, k, true, (why, false), line)?;
        }
        if append {
            self.reach_into(at, None, why, true, line)?;
            let arr = self.container(at, why, line)?;
            at = At::Elem(arr, self.blocks.push(arr, Value::Null, line)?);
        }
        Ok(at)
    }

    /// `place += from` where both are arrays: the place's array made writable in its home and
    /// `from`'s entries added under the keys it does not hold. Gives back the array.
    fn union_at(&mut self, at: At, from: ArrayRef, line: u32) -> Result<Value, Refusal> {
        let arr = self.container(at, Writing::Compound, line)?;
        self.blocks.union_into(arr, from, line)?;
        Ok(Value::Array(arr))
    }

    /// `root[k1]…[kn] = v`, or `root[k1]…[] = v` when `append`, taking the caller's holder of
    /// `v`: the path made for a write and `v` written at its end. Where the last key is an offset
    /// of a string, that string's byte is written instead. Gives back the value the assignment
    /// gives: `v`, or the string of the byte written. With no key, `v` is written to the root,
    /// as `$GLOBALS['x'] = v` writes it.
    fn store_at(
        &mut self,
        root: At,
        keys: &[Value],
        props: u32,
        append: bool,
        v: Value,
        line: u32,
    ) -> Result<Value, Refusal> {
        if keys.is_empty() && !append {
            let v = self.fit_at(root, v, line)?;
            self.blocks.share(v);
            if let Err(r) = self.blocks.write(root, v, line) {
                if r.thrown.is_some() {
                    self.blocks.release_temp(v);
                }
                return Err(r);
            }
            return Ok(v);
        }
        let walk = if append {
            keys
        } else {
            &keys[..keys.len() - 1]
        };
        let mut at = root;
        for (n, k) in walk.iter().enumerate() {
            let line = self.step_line(n, line);
            self.held_key_due(at, n)?;
            if prop_bit(props, n) == 0 && n + 1 < keys.len() && prop_bit(props, n + 1) == 1 {
                self.offset_as_object(at, *k, line)?;
            }
            at = self.step_into(
                at,
                *k,
                prop_bit(props, n) == 1,
                (Writing::Value, false),
                line,
            )?;
        }
        if !append && prop_bit(props, keys.len() - 1) == 1 {
            // A variable as the value PHP reads before it reaches the property, and before the
            // variable naming the property.
            self.held_step_warned(keys.len())?;
            self.held_keys_warned()?;
            let place =
                self.step_into(at, keys[keys.len() - 1], true, (Writing::Value, true), line)?;
            let v = self.fit_at(place, v, line)?;
            self.blocks.share(v);
            if let Err(r) = self.blocks.write(place, v, line) {
                // What PHP throws as the property is made lets go of the holder shared for it.
                if r.thrown.is_some() {
                    self.blocks.release_temp(v);
                }
                return Err(r);
            }
            return Ok(v);
        }
        if let Some(Value::Str(s)) = self.blocks.slot(at).map(|s| self.blocks.deref(s)) {
            if append {
                self.reach_into(at, None, Writing::Value, true, line)?;
                return Err(Refusal::at("[] on a string, which PHP throws for", line));
            }
            self.held_step_warned(keys.len() - 1)?;
            self.check_write(at, typed::Reach::Through, line)?;
            let b = self.write_offset(at, s, keys[keys.len() - 1], v, line)?;
            self.blocks.release_temp(v);
            return Ok(b.map_or(Value::Null, |b| Value::Str(byte(b))));
        }
        let last = (!append).then(|| keys[keys.len() - 1]);
        if !append {
            self.held_key_due(at, keys.len() - 1)?;
        }
        self.reach_into(at, last, Writing::Value, true, line)?;
        let arr = self.container(at, Writing::Value, line)?;
        let place = match last {
            None => {
                self.held_keys_warned()?;
                At::Elem(arr, self.blocks.push(arr, Value::Null, line)?)
            }
            Some(k) => {
                let key = self.write_key(k, line)?;
                // A variable as the value PHP reads once it has reached the element.
                self.held_keys_warned()?;
                At::Elem(arr, key)
            }
        };
        // Through a reference a typed property holds, the value is converted as it takes it.
        let v = self.blocks.fit_for(place, v, line)?;
        self.blocks.share(v);
        self.blocks.write(place, v, line)?;
        Ok(v)
    }

    /// `$s[key] = v` on string `s`, which the slot at `at` holds: a new string, made in the slot's
    /// home, with the one byte `v` writes at that offset, spaces filling any gap past the end.
    /// Gives back the byte, or none where the offset is before the string's start and nothing is
    /// written. PHP warns taking an offset that is not an int, at an offset before the start, at
    /// an array written and at more than one byte, in that order, and writes the first byte.
    fn write_offset(
        &mut self,
        at: At,
        s: Str,
        key: Value,
        v: Value,
        line: u32,
    ) -> Result<Option<u8>, Refusal> {
        let (offset, warning) = string_offset(&self.blocks, key, line)?;
        let mut warned = warning.is_some();
        if let Some(w) = warning {
            self.raise_error(errors::E_WARNING, &w, line)?;
        }
        // A variable as the value PHP reads once it has taken the offset.
        self.held_keys_warned()?;
        let len = self.blocks.bytes(s).len() as i64;
        let pos = if offset < 0 { len + offset } else { offset };
        if pos < 0 {
            let w = format!("Illegal string offset {offset}");
            self.raise_error(errors::E_WARNING, w.as_bytes(), line)?;
            return Ok(None);
        }
        let b = match v {
            Value::Array(_) => {
                warned = true;
                self.raise_error(errors::E_WARNING, b"Array to string conversion", line)?;
                self.raise_error(errors::E_WARNING, ONLY_FIRST_BYTE, line)?;
                b'A'
            }
            v => {
                let p = text_piece(&self.blocks, v, line)?;
                let bytes = match &p {
                    Piece::Str(s) => self.blocks.bytes(*s),
                    Piece::Text(t) => t.bytes(),
                };
                match *bytes {
                    [] => {
                        return Err(Refusal::throws(
                            ERROR,
                            "Cannot assign an empty string to a string offset",
                            line,
                        ));
                    }
                    [b] => b,
                    [b, ..] => {
                        warned = true;
                        self.raise_error(errors::E_WARNING, ONLY_FIRST_BYTE, line)?;
                        b
                    }
                }
            }
        };
        if warned && self.handles(errors::E_WARNING) {
            return Err(Refusal::at(OFFSET_HANDLED, line));
        }
        let old = self.blocks.bytes(s);
        let pos = usize::try_from(pos).unwrap_or(usize::MAX);
        self.blocks
            .string_fits(pos.saturating_add(1).max(old.len()), line)?;
        let mut out = old.to_vec();
        if pos < out.len() {
            out[pos] = b;
        } else {
            out.resize(pos, b' ');
            out.push(b);
        }
        let home = self.blocks.value_home(at);
        let new = self.blocks.adopt(home, out);
        self.blocks.write(at, Value::Str(new), line)?;
        Ok(Some(b))
    }

    /// The slot a compound assignment or `++`/`--` reads and writes, `root[k1]…[kn]` or
    /// `root[k1]…[]`, with its path made for a write as [`Machine::place_at`] makes it. Where the
    /// variable, read as `$GLOBALS[…]` where `global`, or a key on the way is not set, PHP warns
    /// and makes it null, null being made an array without a word; `[]` appends a null.
    #[allow(clippy::too_many_arguments)]
    fn op_place(
        &mut self,
        root: At,
        keys: &[Value],
        props: u32,
        append: bool,
        why: Writing,
        global: bool,
        line: u32,
    ) -> Result<At, Refusal> {
        let mut at = root;
        if self.blocks.slot(at).is_none() {
            let var = self.root_name(root);
            // `$this` by a name made at run time is never set; writing it is what PHP throws for.
            if var == "$this" {
                return Err(Refusal::throws(ERROR, "Cannot re-assign $this", line));
            }
            if !matches!(root, At::Var(..) | At::Named(..)) {
                return Err(Refusal::at(
                    format!("reading {var}, which is not set"),
                    line,
                ));
            }
            if global && self.handles(errors::E_WARNING) {
                return Err(Refusal::at(MISSING_HANDLED, line));
            }
            self.undefined_variable(root, global, line)?;
            self.blocks.write(root, Value::Null, line)?;
        }
        for (n, k) in keys.iter().enumerate() {
            // Each step reads and writes on its own line, the last too.
            let line = self.steps.get(n).copied().unwrap_or(line);
            let prop = prop_bit(props, n) == 1;
            let last = n + 1 == keys.len() && !append;
            self.held_key_due(at, n)?;
            if !prop && n + 1 < keys.len() && prop_bit(props, n + 1) == 1 {
                self.offset_as_object(at, *k, line)?;
            }
            at = self.step_into(at, *k, prop, (why, last), line)?;
            if self.blocks.slot(at).is_none() {
                if prop && self.guard(at).is_some_and(|g| g.ty.is_some()) {
                    return Err(self.not_initialized(at, line));
                }
                if self.handles(errors::E_WARNING) {
                    return Err(Refusal::at(MISSING_HANDLED, line));
                }
                let At::Elem(_, key) = at else {
                    // The property is made, with PHP's deprecation where its class takes none,
                    // before PHP warns it was not set.
                    self.blocks.write(at, Value::Null, line)?;
                    self.undefined_property(at, line)?;
                    continue;
                };
                self.undefined_key(key, line)?;
                self.blocks.write(at, Value::Null, line)?;
            }
        }
        if append {
            self.reach_into(at, None, why, true, line)?;
            let arr = self.container(at, why, line)?;
            at = At::Elem(arr, self.blocks.push(arr, Value::Null, line)?);
        }
        Ok(at)
    }

    /// `place = &source`, each a variable, its path and its keys: the source's path is made for a
    /// write and its slot made a reference, then the place's path is made and the place bound to
    /// it. Gives back the value they now share.
    fn assign_ref(
        &mut self,
        scope: Home,
        place: (&'static [u8], Path, &[Value]),
        source: (&'static [u8], Path, &[Value]),
        line: u32,
    ) -> Result<Value, Refusal> {
        let (var, path, keys) = source;
        let src = self.place_of(scope, var, path, keys, Writing::Ref, line)?;
        let c = self.blocks.cell_at(src, line)?;
        let (var, path, keys) = place;
        let dst = match self.place_of(scope, var, path, keys, Writing::Ref, line) {
            Ok(dst) => dst,
            Err(r) => {
                self.blocks.release_cell_temp(c);
                return Err(r);
            }
        };
        self.blocks.bind(dst, c, line)?;
        let v = self.blocks.cell_value(c);
        self.blocks.share(v);
        Ok(v)
    }

    /// The cell a walk by reference over `root[k1]…[kn]` holds: the place's path made for a
    /// write, the array it holds made writable in its home, and its slot made a cell if it holds
    /// a value. A place that holds an object is made a cell as it is. A place that holds neither
    /// is refused, as PHP warns.
    fn walked_cell(
        &mut self,
        root: At,
        keys: &[Value],
        props: u32,
        line: u32,
    ) -> Result<Option<CellRef>, Refusal> {
        // A variable not set is read, as PHP warns of it, and stays unset.
        if keys.is_empty()
            && matches!(root, At::Var(..) | At::Named(..))
            && self.value_at(root).is_none()
        {
            self.undefined_variable(root, false, line)?;
            self.not_walked(Value::Null, line)?;
            return Ok(None);
        }
        let at = self.place_at(root, keys, props, false, Writing::Ref, line)?;
        self.check_ref(at, line)?;
        let held = self.blocks.slot(at).map(|s| self.blocks.deref(s));
        match held {
            Some(Value::Array(_)) => {
                self.container(at, Writing::Ref, line)?;
            }
            Some(Value::Object(_)) => {}
            // An element not there is made, holding null.
            None => {
                self.blocks.write(at, Value::Null, line)?;
                self.not_walked(Value::Null, line)?;
                return Ok(None);
            }
            Some(v) => {
                self.not_walked(v, line)?;
                return Ok(None);
            }
        }
        self.blocks.cell_at(at, line).map(Some)
    }

    /// Raises PHP's warning for a `foreach` over `v`, which is neither an array nor an object.
    fn not_walked(&mut self, v: Value, line: u32) -> Result<(), Refusal> {
        let mut text = b"foreach() argument must be of type array|object, ".to_vec();
        text.extend(value_shown(&self.blocks, v));
        text.extend_from_slice(b" given");
        self.raise_error(crate::block::E_WARNING, &text, line)
    }

    /// One step of the innermost walk, by value: the next element's key and value, if there is
    /// one.
    fn step_value(&mut self, line: u32) -> Result<Option<(Key, Value)>, Refusal> {
        let w = self.walks.len() - 1;
        if self.walks[w].on == On::Nothing {
            return Ok(None);
        }
        let On::Array(array) = self.walks[w].on else {
            let found = self.step_object(w, line)?;
            return Ok(found.map(|(k, s, _)| (k, self.blocks.deref(s))));
        };
        let walk = &mut self.walks[w];
        loop {
            let (entry, n) = self.blocks.at(array, walk.pos);
            if walk.pos >= n {
                return Ok(None);
            }
            walk.pos += 1;
            if entry.is_some() {
                return Ok(entry);
            }
        }
    }

    /// One step of walk `w` over an object: the next property set on it that the running code
    /// reaches, by its name, with its slot and where it is. Its properties are read as they stand,
    /// so one set since the walk began is met and one unset since is not.
    fn step_object(&mut self, w: usize, line: u32) -> Result<Option<(Key, Slot, At)>, Refusal> {
        let On::Object(o, seen) = self.walks[w].on else {
            unreachable!("a walk over an object")
        };
        let now = self.blocks.object_dynamic(o);
        if seen.is_some() && now != seen {
            return Err(Refusal::at(PROPS_MOVED, line));
        }
        self.walks[w].on = On::Object(o, now);
        loop {
            let pos = self.walks[w].pos;
            let (entry, n) = self.blocks.prop_at(o, pos);
            if pos >= n {
                return Ok(None);
            }
            self.walks[w].pos += 1;
            let declared = self.blocks.class_of(o).props.len();
            let Some((k, s)) = entry else {
                continue;
            };
            if pos < declared {
                if self.reaches_prop(o, pos) {
                    return Ok(Some((k, s, At::Declared(o, pos as u32))));
                }
                continue;
            }
            let Key::Str(name) = k else {
                unreachable!("a property's name")
            };
            // One made by a name the code reaches a declared one by is the declared one's shadow.
            let class = self.blocks.class_of(o);
            if (0..declared)
                .any(|i| *class.props[i] == *self.blocks.bytes(name) && self.reaches_prop(o, i))
            {
                continue;
            }
            return Ok(Some((k, s, At::Prop(o, name))));
        }
    }

    /// One step of the innermost walk, by reference, the next element bound to `value`. Gives
    /// back whether there was one.
    fn step_ref(
        &mut self,
        scope: Home,
        key: Option<&'static [u8]>,
        value: &'static [u8],
        line: u32,
    ) -> Result<bool, Refusal> {
        let Some((k, element)) = self.step_ref_cell(line)? else {
            return Ok(false);
        };
        self.blocks.bind(At::Var(scope, value), element, line)?;
        if let Some(key) = key {
            self.blocks.write(At::Var(scope, key), k.value(), line)?;
        }
        Ok(true)
    }

    /// One step of the innermost walk, by reference: its cell's array read, the walk restarted
    /// where that is another array than the one it was on, and the next element made a cell in
    /// the array made writable; or, over an object, the next property set on it made a cell.
    /// Gives back its key and its cell, with one holder for the caller, if there is one.
    fn step_ref_cell(&mut self, line: u32) -> Result<Option<(Key, CellRef)>, Refusal> {
        let w = self.walks.len() - 1;
        let c = self.walks[w].cell.expect("a walk by reference");
        if let On::Object(o, _) = self.walks[w].on {
            if !matches!(self.blocks.cell_value(c), Value::Object(now) if now == o) {
                return Err(Refusal::at(OBJECT_REPLACED, line));
            }
            let Some((k, _, at)) = self.step_object(w, line)? else {
                return Ok(None);
            };
            if self.guard(at).is_some_and(|g| g.readonly) {
                let mut m = b"Cannot acquire reference to readonly property ".to_vec();
                m.extend_from_slice(&self.prop_shown(at));
                return Err(Refusal::throws(ERROR, m, line));
            }
            let element = self.blocks.cell_at(at, line)?;
            return Ok(Some((k, element)));
        }
        let Value::Array(now) = self.blocks.cell_value(c) else {
            // The walked variable now holds a scalar: PHP warns of it, and the walk ends.
            let held = self.blocks.cell_value(c);
            if !matches!(held, Value::Object(_)) {
                self.not_walked(held, line)?;
                return Ok(None);
            }
            return Err(Refusal::at(NOT_AN_ARRAY_BY_REF, line));
        };
        if self.walks[w].on != On::Array(now) {
            self.walks[w].on = On::Array(now);
            self.walks[w].pos = 0;
        }
        let mut pos = self.walks[w].pos;
        loop {
            let (entry, n) = self.blocks.at(now, pos);
            if pos >= n {
                self.walks[w].pos = pos;
                return Ok(None);
            }
            if entry.is_some() {
                break;
            }
            pos += 1;
        }
        self.walks[w].pos = pos;
        let array = self.writable_in(c, now);
        let pos = self.walks[w].pos;
        self.walks[w].pos += 1;
        let (Some((k, _)), _) = self.blocks.at(array, pos) else {
            unreachable!("a live entry")
        };
        let element = self.blocks.cell_at(At::Elem(array, k), line)?;
        Ok(Some((k, element)))
    }

    /// One place of a list read by value from `container`, with `key`: a null container gives
    /// null, and a key that is not set null, as PHP warns; so does any other scalar, with PHP's
    /// warning.
    fn list_read(&mut self, container: Value, key: Value, line: u32) -> Result<Value, Refusal> {
        match container {
            Value::Array(a) => {
                let k = array_key(&self.blocks, key, "on array", line)?;
                match self.blocks.get(a, k) {
                    Some(v) => Ok(v),
                    None => self.undefined_key(k, line).map(|()| Value::Null),
                }
            }
            Value::Null => Ok(Value::Null),
            Value::Object(o) => Err(self.as_array(o, line)),
            v => {
                let text = format!("Cannot use {} as array", type_name(v));
                self.raise_error(crate::block::E_WARNING, text.as_bytes(), line)?;
                Ok(Value::Null)
            }
        }
    }

    /// The array the source of a list bound by reference holds, cell `c`, made writable in the
    /// cell's home: null and false become an empty array without a word, as PHP makes them. A
    /// string or another scalar is refused, as PHP throws for it.
    fn list_array(&mut self, c: CellRef, line: u32) -> Result<ArrayRef, Refusal> {
        match self.blocks.cell_value(c) {
            Value::Array(a) => Ok(self.writable_in(c, a)),
            Value::Null | Value::Bool(false) => {
                let a = self.blocks.new_array(self.blocks.cell_home(c));
                let old = self.blocks.hold_cell(c, Value::Array(a));
                self.blocks.release_temp(old);
                Ok(a)
            }
            Value::Str(_) => Err(Refusal::throws(
                ERROR,
                "Cannot create references to/from string offsets",
                line,
            )),
            Value::Object(o) => Err(self.as_array(o, line)),
            _ => Err(Refusal::throws(
                ERROR,
                "Cannot use a scalar value as an array",
                line,
            )),
        }
    }

    /// A copy for a write through cell `c` put `new` where `old` was: every walk by reference
    /// on that cell and array goes on in the copy, at the same element.
    fn follow(&mut self, c: CellRef, old: ArrayRef, new: ArrayRef) {
        for w in 0..self.walks.len() {
            let walk = &self.walks[w];
            if walk.cell == Some(c) && walk.on == On::Array(old) {
                let pos = self.blocks.live_before(old, walk.pos);
                self.walks[w].on = On::Array(new);
                self.walks[w].pos = pos;
            }
        }
    }

    /// Array `a`, which cell `c` holds, made writable in the cell's home: copied there where
    /// another holder shares it or it lies in another block, every walk on the cell following
    /// the copy. Gives back the array to write.
    fn writable_in(&mut self, c: CellRef, a: ArrayRef) -> ArrayRef {
        let home = self.blocks.cell_home(c);
        if self.blocks.refs(a) <= 1 && a.home() == home {
            self.blocks.writing(a);
            return a;
        }
        let copy = self.blocks.copy(home, a);
        self.follow(c, a, copy);
        let old = self.blocks.hold_cell(c, Value::Array(copy));
        self.blocks.release_temp(old);
        copy
    }

    /// The static numbered `id` on `page`, where it is set: a function's, the request's; a
    /// top-level one (`top`), the innermost run's of a page.
    fn static_cell(&self, page: &'static Page, id: u32, top: bool) -> Option<CellRef> {
        if top {
            let run = self.page_statics.last().expect("a page's run");
            run.iter().find(|&&(n, _)| n == id).map(|&(_, c)| c)
        } else {
            self.statics.get(&(page_key(page), id)).copied()
        }
    }

    /// Lets a walk go: its array or its object, or its holder of its cell; then the aggregate
    /// it still holds, and the object PHP made for it.
    fn end_walk(&mut self, w: Walk) {
        match (w.cell, w.on) {
            (Some(c), _) => self.blocks.release_cell_temp(c),
            (None, On::Array(a)) => self.blocks.release_temp(Value::Array(a)),
            (None, On::Object(o, _) | On::Iter(o)) => self.blocks.release_temp(Value::Object(o)),
            (None, On::Nothing) => {}
        }
        if let Some(a) = w.aggregate {
            self.blocks.release_temp(a);
        }
        if let Some(k) = w.keeper {
            self.blocks.release_temp(Value::Object(k));
        }
    }

    /// `unset(root[k1]…[kn])`, or of the root itself where there is no key. A key whose bit in
    /// `props` is set names a property: PHP is silent where there is no object to unset it of,
    /// and makes a property that is not there null where the place goes on past it. A variable
    /// not set PHP warns of, but where it is reached by a name, as `$GLOBALS[…]` or `$$name`,
    /// `named`.
    fn unset(
        &mut self,
        root: At,
        keys: &[Value],
        props: u32,
        named: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        if props != 0 {
            return self.unset_through(root, keys, props, named, line);
        }
        if keys.is_empty() {
            // A variable of the request's that no running page's code names leaves its place
            // among them, and one made again comes last.
            let request_var = match root {
                At::Var(Home::REQUEST, var) => Some(var.to_vec()),
                At::Named(Home::REQUEST, k) => Some(self.blocks.global_name(k)),
                _ => None,
            };
            if let Some(name) = request_var
                && self.blocks.var_set(Home::REQUEST, &name)
                && !self.named_by_a_page(&name)
            {
                self.blocks.unlist_global(&name);
            }
            let old = match root {
                At::Var(d, var) => self.blocks.remove_var(d, var),
                At::Named(d, k) => {
                    let name = self.blocks.global_name(k);
                    self.blocks.remove_var(d, &name)
                }
                At::Elem(..) | At::Prop(..) | At::Declared(..) => {
                    return Err(Refusal::at(
                        "unset of a static property, an error PHP throws",
                        line,
                    ));
                }
            };
            if let Some(old) = old {
                self.blocks.release_slot_held(old);
            }
            return Ok(());
        }
        // PHP is silent where the variable or an element on the way holds null or is missing,
        // warns where the variable is not set, and throws or deprecates for anything else.
        match self.value_at(root) {
            None => return self.unset_unset(root, named, line),
            Some(Value::Null) => return Ok(()),
            Some(Value::Array(_)) => {}
            Some(Value::Object(o)) => return Err(self.as_array(o, line)),
            Some(v) => return self.unset_into(v, keys[0], keys.len() == 1, line),
        }
        let mut at = root;
        for (n, k) in keys.iter().enumerate() {
            let arr = self.container(at, Writing::Value, line)?;
            let key = unset_key(&self.blocks, *k, line)?;
            if n + 1 == keys.len() {
                if let Some(old) = self.blocks.remove(arr, key) {
                    self.blocks.release_slot_held(old);
                }
                return Ok(());
            }
            match self.blocks.get(arr, key) {
                None | Some(Value::Null) => return Ok(()),
                Some(Value::Array(_)) => {}
                Some(Value::Object(o)) => return Err(self.as_array(o, line)),
                Some(v) => return self.unset_into(v, keys[n + 1], n + 2 == keys.len(), line),
            }
            at = At::Elem(arr, key);
        }
        Ok(())
    }

    /// What `unset` meets reaching with key `k` into `v`, which is no array, null or object, the
    /// place's last key where `last`: a string's offset and a scalar's are what PHP throws for;
    /// false it deprecates, and keeps.
    fn unset_into(&mut self, v: Value, k: Value, last: bool, line: u32) -> Result<(), Refusal> {
        let what = match v {
            Value::Bool(false) => {
                return self.raise_error(crate::block::E_DEPRECATED, FALSE_TO_ARRAY, line);
            }
            Value::Str(_) if last => "Cannot unset string offsets",
            Value::Str(_) => match k {
                Value::Int(_) => "Cannot use string offset as an array",
                Value::Str(s) => match numeric(self.blocks.bytes(s)) {
                    Numeric::Int(_) => "Cannot use string offset as an array",
                    Numeric::No => "Cannot unset string offsets",
                    _ => {
                        return Err(Refusal::at(
                            "unset through a string's offset that is not an int",
                            line,
                        ));
                    }
                },
                _ => {
                    return Err(Refusal::at(
                        "unset through a string's offset that is not an int",
                        line,
                    ));
                }
            },
            _ => "Cannot unset offset in a non-array variable",
        };
        Err(Refusal::throws(ERROR, what, line))
    }

    /// What `unset` of an offset of the variable at `root`, not set, does: PHP warns of it, but
    /// where it is reached by a name, `named`.
    fn unset_unset(&mut self, root: At, named: bool, line: u32) -> Result<(), Refusal> {
        match root {
            _ if named => Ok(()),
            At::Var(..) if self.root_name(root) != "$this" => {
                self.undefined_variable(root, false, line)
            }
            _ => Err(Refusal::at(
                format!(
                    "unset on an offset of {}, which is not set",
                    self.root_name(root)
                ),
                line,
            )),
        }
    }

    /// `unset` of a place that goes through a property, its keys after the root `keys`, a
    /// property's name where its bit in `props` is set.
    fn unset_through(
        &mut self,
        root: At,
        keys: &[Value],
        props: u32,
        named: bool,
        line: u32,
    ) -> Result<(), Refusal> {
        let mut at = root;
        for (n, &k) in keys.iter().enumerate() {
            let last = n + 1 == keys.len();
            if prop_bit(props, n) == 1 {
                let Some(Value::Object(o)) = self.value_at(at) else {
                    return Ok(());
                };
                let name = self.prop_name(k, line)?;
                let place = self
                    .prop_place(o, name, false, line)?
                    .expect("a property reached");
                if last {
                    self.check_write(place, typed::Reach::Unset, line)?;
                    if self.guard(place).is_some_and(|g| g.readonly && g.set) && self.reopens(place)
                    {
                        self.reopen_unset(place);
                    }
                    if let Some(old) = self.blocks.unset_prop(place) {
                        self.blocks.release_slot_held(old);
                        if matches!(place, At::Declared(..)) && self.blocks.destructor_due() {
                            self.unsetting.push(self.frames.len());
                        }
                    }
                    return Ok(());
                }
                at = place;
                if self.blocks.slot(at).is_none() {
                    // Through a typed property not initialized, `unset` reaches nothing.
                    if self.guard(at).is_some_and(|g| g.ty.is_some()) {
                        if self.hooked(o, name, Hook::Get) {
                            return Err(Refusal::at(UNSET_THROUGH_GET, line));
                        }
                        return Ok(());
                    }
                    if self.guard(at).is_some() {
                        return Err(self.not_initialized(at, line));
                    }
                    return self.blocks.write(at, Value::Null, line);
                }
                continue;
            }
            match self.value_at(at) {
                None if n == 0 => return self.unset_unset(root, named, line),
                None | Some(Value::Null) => return Ok(()),
                Some(Value::Array(_)) => {}
                Some(Value::Object(o)) => return Err(self.as_array(o, line)),
                Some(Value::Str(_))
                    if !last
                        && prop_bit(props, n + 1) == 1
                        && match k {
                            Value::Int(_) => true,
                            Value::Str(s) => {
                                matches!(numeric(self.blocks.bytes(s)), Numeric::Int(_))
                            }
                            _ => false,
                        } =>
                {
                    return self.offset_as_object(at, k, line);
                }
                Some(v) => return self.unset_into(v, k, last, line),
            }
            let arr = self.container(at, Writing::Value, line)?;
            let key = unset_key(&self.blocks, k, line)?;
            if last {
                if let Some(old) = self.blocks.remove(arr, key) {
                    self.blocks.release_slot_held(old);
                }
                return Ok(());
            }
            at = At::Elem(arr, key);
        }
        Ok(())
    }

    fn unary(&mut self, op: UnOp, a: Value, line: u32) -> Result<Value, Refusal> {
        let bl = &self.blocks;
        Ok(match op {
            UnOp::Not => Value::Bool(!truthy(bl, a, line)?),
            // PHP takes `-x` and `+x` as `x * -1` and `x * 1`.
            UnOp::Neg => match operands(bl, BinOp::Mul, a, Value::Int(-1), line)?.0 {
                Num::Int(i) => i
                    .checked_neg()
                    .map_or(Value::Float(-(i as f64)), Value::Int),
                Num::Float(x) => Value::Float(-x),
            },
            UnOp::Plus => operands(bl, BinOp::Mul, a, Value::Int(1), line)?.0.value(),
            UnOp::BitNot => match a {
                Value::Str(s) => {
                    let bytes = bl.bytes(s).iter().map(|b| !b).collect();
                    Value::Str(self.blocks.adopt(self.blocks.current_block(), bytes))
                }
                Value::Int(_) | Value::Float(_) => Value::Int(!to_int_operand(bl, a, line)?),
                v => {
                    let mut m = b"Cannot perform bitwise not on ".to_vec();
                    m.extend(value_shown(bl, v));
                    return Err(Refusal::throws(TYPE_ERROR, m, line));
                }
            },
            UnOp::Silence => unreachable!("@ is its own instructions"),
        })
    }

    /// `a . b` whose string goes back into the variable `a` was read from: as [`Self::binary`]
    /// joins them, in a growing buffer, as `.=` joins them.
    fn concat_onto(&mut self, a: Value, b: Value, line: u32) -> Result<Value, Refusal> {
        let pieces = [
            text_piece(&self.blocks, a, line)?,
            text_piece(&self.blocks, b, line)?,
        ];
        let d = self.blocks.current_block();
        Ok(Value::Str(self.blocks.concat_onto(d, &pieces, line)?))
    }

    fn binary(&mut self, op: BinOp, a: Value, b: Value, line: u32) -> Result<Value, Refusal> {
        let bl = &self.blocks;
        Ok(match op {
            BinOp::Add => match (a, b) {
                (Value::Array(x), Value::Array(y)) => {
                    let r = self.blocks.copy_apart(self.blocks.current_block(), x);
                    self.blocks.union_into(r, y, line)?;
                    Value::Array(r)
                }
                _ => {
                    let (x, y) = operands(bl, op, a, b, line)?;
                    arith(bl, op, x, y, line)?
                }
            },
            BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Pow => {
                let (x, y) = operands(bl, op, a, b, line)?;
                arith(bl, op, x, y, line)?
            }
            BinOp::Mod => {
                let (x, y) = int_operands(bl, op, a, b, line)?;
                if y == 0 {
                    return Err(Refusal::throws(DIVISION_BY_ZERO, "Modulo by zero", line));
                }
                Value::Int(x.wrapping_rem(y))
            }
            BinOp::Concat => {
                let pieces = [
                    text_piece(&self.blocks, a, line)?,
                    text_piece(&self.blocks, b, line)?,
                ];
                Value::Str(
                    self.blocks
                        .concat(self.blocks.current_block(), &pieces, false, line)?,
                )
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => match (a, b) {
                (Value::Str(x), Value::Str(y)) => {
                    let (x, y) = (bl.bytes(x), bl.bytes(y));
                    let bytes = bytewise(op, x, y);
                    Value::Str(self.blocks.adopt(self.blocks.current_block(), bytes))
                }
                _ => {
                    let (x, y) = int_operands(bl, op, a, b, line)?;
                    Value::Int(match op {
                        BinOp::BitAnd => x & y,
                        BinOp::BitOr => x | y,
                        _ => x ^ y,
                    })
                }
            },
            BinOp::ShiftLeft | BinOp::ShiftRight => {
                let (x, y) = int_operands(bl, op, a, b, line)?;
                if y < 0 {
                    return Err(Refusal::throws(
                        ARITHMETIC_ERROR,
                        "Bit shift by negative number",
                        line,
                    ));
                }
                Value::Int(match (op, y) {
                    (BinOp::ShiftLeft, 64..) => 0,
                    (BinOp::ShiftLeft, _) => x.wrapping_shl(y as u32),
                    (_, 64..) => x >> 63,
                    _ => x >> y,
                })
            }
            BinOp::Equal => Value::Bool(loose_equal(bl, a, b, line)?),
            BinOp::NotEqual => Value::Bool(!loose_equal(bl, a, b, line)?),
            BinOp::Identical => Value::Bool(identical(bl, a, b, line)?),
            BinOp::NotIdentical => Value::Bool(!identical(bl, a, b, line)?),
            BinOp::Less => Value::Bool(compare(bl, a, b, line)? == Some(std::cmp::Ordering::Less)),
            BinOp::LessOrEqual => Value::Bool(matches!(
                compare(bl, a, b, line)?,
                Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
            )),
            BinOp::Greater => {
                Value::Bool(compare(bl, b, a, line)? == Some(std::cmp::Ordering::Less))
            }
            BinOp::GreaterOrEqual => Value::Bool(matches!(
                compare(bl, b, a, line)?,
                Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
            )),
            BinOp::Spaceship => Value::Int(spaceship(bl, a, b, line)?),
            BinOp::Xor => Value::Bool(truthy(bl, a, line)? ^ truthy(bl, b, line)?),
            BinOp::And | BinOp::Or => unreachable!("compiled to jumps"),
        })
    }

    /// `sleep(seconds)` and `usleep(microseconds)`: PHP's own functions that wait. Each pushes
    /// what it gives back (0, and null) and hands the wait to the host; a sleep of no time is
    /// no wait. `uniqid()` pushes its answer and waits a microsecond after it.
    fn wait(&mut self, key: &[u8], argc: usize, line: u32) -> Result<Option<Wait>, Refusal> {
        if key == b"uniqid" {
            let args = self.stack.split_off(self.stack.len() - argc);
            let r = builtins::uniqid(&mut self.blocks, &args, line);
            for a in args {
                self.blocks.release_temp(a);
            }
            self.stack.push(r?);
            return Ok(Some(Wait::Sleep(Duration::from_micros(1))));
        }
        let micros_per = if key == b"sleep" { 1_000_000 } else { 1 };
        let name = String::from_utf8_lossy(key);
        if argc != 1 {
            return Err(Refusal::at(format!("{name}() with {argc} arguments"), line));
        }
        let v = self.pop();
        self.blocks.release_temp(v);
        let Value::Int(n) = v else {
            return Err(Refusal::at(
                format!("{name}() given something other than an int"),
                line,
            ));
        };
        let micros = u64::try_from(n)
            .ok()
            .and_then(|n| n.checked_mul(micros_per))
            .ok_or_else(|| Refusal::at(format!("{name}() given a negative time"), line))?;
        self.stack.push(if key == b"sleep" {
            Value::Int(0)
        } else {
            Value::Null
        });
        Ok((micros > 0).then(|| Wait::Sleep(Duration::from_micros(micros))))
    }

    /// The function `key` names, found before its call's arguments run: the page's own, or one of
    /// PHP's whp has. The built-ins that take a variable by reference that whp does not run are
    /// refused here. A name no function has PHP throws for, by its name as `spelled`.
    fn find(&self, key: &'static [u8], spelled: &[u8], line: u32) -> Result<Callee, Refusal> {
        if let Some(&(page, func)) = self.functions.get(key) {
            return Ok(Callee::Own(page, func));
        }
        // A function `disable_functions` names is gone for the process, as one PHP never had.
        if self.process_settings().disabled(key) {
            let mut m = b"Call to undefined function ".to_vec();
            m.extend_from_slice(spelled.strip_prefix(b"\\").unwrap_or(spelled));
            m.extend_from_slice(b"()");
            return Err(Refusal::throws(ERROR, m, line));
        }
        if let Some(n) = self.plugin_function(key) {
            return Ok(Callee::Plugin(n));
        }
        if let Some(w) = lazy::WhpFn::named(key) {
            return Ok(Callee::Whp(w));
        }
        if key == crate::plugin::RESERVED && self.in_plugin_page() {
            return Ok(Callee::PluginMethod);
        }
        if let Some(why) = crate::extensions::lacking_function(key) {
            return Err(Refusal::at(why, line));
        }
        if let Some(found) = self.loader_call(key, spelled, line) {
            return found;
        }
        if builtins::waits(key) {
            return Ok(Callee::Waits);
        }
        if key == b"gc_collect_cycles" {
            return Ok(Callee::Collect);
        }
        match key {
            b"get_called_class" => return Ok(Callee::CalledClass),
            b"func_num_args" => return Ok(Callee::NumArgs),
            b"func_get_args" => return Ok(Callee::GetArgs),
            b"is_callable" => return Ok(Callee::IsCallable),
            b"call_user_func" | b"call_user_func_array" => {
                return Err(Refusal::at(
                    format!(
                        "{}() called other than by its name with its arguments written",
                        String::from_utf8_lossy(key)
                    ),
                    line,
                ));
            }
            b"constant" => return Ok(Callee::Constant(false)),
            b"defined" => return Ok(Callee::Constant(true)),
            b"define" => return Ok(Callee::Define),
            b"function_exists" => return Ok(Callee::FunctionExists),
            b"extension_loaded" => return Ok(Callee::Extensions(extensions::Ask::Loaded)),
            b"get_loaded_extensions" => return Ok(Callee::Extensions(extensions::Ask::List)),
            b"get_extension_funcs" => return Ok(Callee::Extensions(extensions::Ask::Functions)),
            b"phpversion" => return Ok(Callee::Extensions(extensions::Ask::Version)),
            b"iterator_to_array" => return Ok(Callee::Iterate(true)),
            b"iterator_count" => return Ok(Callee::Iterate(false)),
            _ => {}
        }
        if let Some(ask) = errors::ask(key) {
            return Ok(Callee::Errors(ask));
        }
        if let Some(ask) = settings::ask(key) {
            return Ok(Callee::Settings(ask));
        }
        if let Some(b) = builtins::find_by_ref(key) {
            return Ok(Callee::ByRef(b, key));
        }
        if let Some(b) = callbacks::Back::named(key) {
            return Ok(Callee::Back(b));
        }
        if let Some(h) = callbacks::Handlers::named(key) {
            return Ok(Callee::Handlers(h));
        }
        if builtins::by_reference(key) {
            return Err(Refusal::at(
                format!(
                    "references, which {}() takes its variable by",
                    String::from_utf8_lossy(key)
                ),
                line,
            ));
        }
        if let Some(b) = builtins::find_by_class(key) {
            return Ok(Callee::Classes(b));
        }
        #[cfg(feature = "count")]
        if self.blocks.memory_answers() {
            match key {
                b"memory_get_usage" => return Ok(Callee::Builtin(builtins::memory_counted)),
                b"memory_get_peak_usage" => {
                    return Ok(Callee::Builtin(builtins::memory_peak_counted));
                }
                _ => {}
            }
        }
        match builtins::find(key) {
            Some(b) => Ok(Callee::Builtin(b)),
            None if !builtins::php_has(key) => {
                let mut m = b"Call to undefined function ".to_vec();
                m.extend_from_slice(spelled.strip_prefix(b"\\").unwrap_or(spelled));
                m.extend_from_slice(b"()");
                Err(Refusal::throws(ERROR, m, line))
            }
            None => Err(Refusal::at(builtins::lacks_function(key), line)),
        }
    }

    /// Whether the function the innermost running call found takes position `n` by reference.
    fn takes_ref(&self, n: u32) -> bool {
        let Some(n) = self.at_of(n) else {
            return false;
        };
        let p = self.pending.last().expect("a found call");
        // `call_user_func()` passes its arguments by value.
        if p.by_value {
            return false;
        }
        match p.callee {
            Callee::Own(_, func)
            | Callee::Method(_, func)
            | Callee::Static { func, .. }
            | Callee::Closure(_, func, _) => match func.by_ref.get(n as usize) {
                Some(&r) if !(func.variadic && n as usize + 1 >= func.params.len()) => r,
                _ => func.variadic && func.by_ref.last() == Some(&true),
            },
            Callee::ByRef(b, _) => b.takes(n),
            Callee::Back(b) => b.takes(n),
            _ => false,
        }
    }

    /// The argument at position `n` that is the place `$var[k1]…[kn]`: where the function takes
    /// it by reference, its path made for a write and its slot's cell kept for the call, a null
    /// standing in its place on the stack; otherwise its value, read as an expression reads it.
    /// An element of an `ArrayAccess` object is none: its `offsetGet` is called for it.
    fn arg(
        &mut self,
        scope: Home,
        n: u32,
        (var, path, keys): (&'static [u8], Path, &[Value]),
        line: u32,
    ) -> Result<Option<Value>, Refusal> {
        if self.takes_ref(n) {
            let slot = self.place_of(scope, var, path, keys, Writing::Ref, line)?;
            let c = self.blocks.cell_at(slot, line)?;
            let n = self.at_of(n).unwrap_or(n);
            let call = self.pending.last_mut().expect("a found call");
            call.cells.push((n, c));
            return Ok(Some(Value::Null));
        }
        if path.append {
            return Err(Refusal::at("[] outside an assignment", line));
        }
        let all = keys;
        let (root, keys) = self.root(scope, var, path, keys, line)?;
        let mut v = match self.value_at(root) {
            Some(v) => v,
            None if matches!(root, At::Var(..) | At::Named(..))
                && (path.root != Root::Var || var != b"this") =>
            {
                self.undefined_variable(root, matches!(path.root, Root::Globals), line)?;
                Value::Null
            }
            None => {
                return Err(Refusal::at(
                    format!("reading {}, which is not set", self.root_name(root)),
                    line,
                ));
            }
        };
        for (i, &k) in keys.iter().enumerate() {
            self.held_step_warned(i)?;
            if let Some(o) = self.own_object(v, b"arrayaccess") {
                if i + 1 < keys.len() {
                    return Err(Refusal::at(drive::THROUGH, line));
                }
                // PHP calls `offsetGet` once the handler has taken what reading the key raised.
                if self.handler_first() {
                    for &k in all {
                        self.dup(k);
                    }
                    self.hold_own(o, k);
                    return Ok(None);
                }
                self.own_arg(o, k, line)?;
                return Ok(None);
            }
            // An offset of an object whose class answers for its members is the class's answer,
            // what follows read from it.
            if let Some(o) = self.answering(v) {
                let got = self.answer_dim(o, k, Offset::Read, line)?;
                let mut w = got;
                for &k in &keys[i + 1..] {
                    w = match self.element(w, k, Read::Loud, line) {
                        Ok(w) => w,
                        Err(r) => {
                            self.blocks.release_temp(got);
                            return Err(r);
                        }
                    };
                }
                if i + 1 < keys.len() {
                    self.blocks.share(w);
                    self.blocks.release_temp(got);
                }
                return Ok(Some(w));
            }
            v = self.element(v, k, Read::Loud, line)?;
        }
        self.blocks.share(v);
        Ok(Some(v))
    }

    /// Pushes the frame of a call of `func`, its arguments on the stack from `at`, each bound to
    /// its parameter, by reference where `cells` holds its cell; a method's `$this` is bound to
    /// `this`, which the frame holds, and `called` is the class `static` names in it.
    #[allow(clippy::too_many_arguments)]
    fn enter(
        &mut self,
        page: &'static Page,
        func: &'static Function,
        at: usize,
        cells: Vec<(u32, CellRef)>,
        want_ref: bool,
        (this, called): (Option<ObjRef>, Option<&'static Class>),
        laid: Option<sent::Settled>,
        line: u32,
    ) -> Result<(), Refusal> {
        let (gaps, extras) = laid.map_or((Vec::new(), Vec::new()), |s| (s.gaps, s.extras));
        let argc = self.stack.len() - at - extras.len();
        // A comparison callback whp checks calls only code that is silent.
        if self.checking_above(self.frames.len()) && !self.silent_code(page, func, &mut Vec::new())
        {
            return Err(Refusal::at(callbacks::NOT_SILENT, line));
        }
        let too_few = (argc < func.required).then(|| self.too_few(func, argc, line));
        let caller = self.frames.last().map(|f| f.page);
        // A built-in calling a callable back passes its arguments as code outside strict mode.
        let by_builtin = self.entering.by_builtin;
        let strict = caller.is_some_and(|p| p.strict) && !by_builtin;
        self.calls += 1;
        self.live_calls += 1;
        self.blocks.push_call(self.calls);
        // The variables hold the parameters; the arguments past them take places of their own.
        // A generator's frame is kept whole, a place for every value its code makes.
        let temps = match func.generator {
            true => func.code.kept_temps,
            false => func.code.temps,
        };
        self.blocks.call_frame(crate::block::frame_memory(
            argc.saturating_sub(func.params.len()),
            func.code.vars.len(),
            temps as usize,
        ));
        let scope = self.blocks.current_block();
        // A closure's call holds the closure while it runs.
        let entering = std::mem::take(&mut self.entering);
        if let Some((o, _)) = entering.closure {
            self.blocks.enter_closure(o);
            self.blocks.share(Value::Object(o));
        }
        if let Some(o) = this {
            self.blocks.share(Value::Object(o));
            self.blocks.set_var(scope, b"this", Value::Object(o));
        }
        // The arguments past those a function names, which `func_get_args()` and a trace give,
        // held until the call returns.
        let mut extra_args = Vec::new();
        // A variadic parameter collects the arguments from its position on, then those passed by
        // a name no parameter has, under their names.
        let fixed = func.params.len() - usize::from(func.variadic);
        let collected = func.variadic.then(|| self.blocks.new_array(scope));
        let mut cells = cells.into_iter().peekable();
        for n in 0..argc {
            let arg = self.stack[at + n];
            let cell = cells.next_if(|&(i, _)| i as usize == n).map(|(_, c)| c);
            // A parameter passed nothing stands unset, for its default.
            if gaps.contains(&(n as u32)) {
                continue;
            }
            if n >= fixed
                && let Some(a) = collected
            {
                match cell {
                    Some(c) => self.blocks.push_ref(a, c, line)?,
                    None => {
                        self.blocks.push(a, arg, line)?;
                    }
                }
                continue;
            }
            match (func.params.get(n), cell) {
                (Some(&p), Some(c)) => {
                    self.blocks
                        .bind(At::Var(scope, &page.names[p as usize]), c, line)?;
                }
                (Some(&p), None) => {
                    self.blocks.set_var(scope, &page.names[p as usize], arg);
                }
                (None, Some(c)) => self.blocks.release_cell(c),
                (None, None) => {
                    let v = self.blocks.settle(arg, scope);
                    extra_args.push(v);
                }
            }
        }
        if let Some((o, _)) = entering.closure {
            self.bind_captures(o, page, func, scope, line)?;
        }
        if let Some(a) = collected {
            for (k, n) in extras.iter().zip(at + argc..) {
                let v = self.stack[n];
                self.blocks.set(a, Key::Str(*k), v, line)?;
            }
            let name = &page.names[func.params[fixed] as usize];
            self.blocks.set_var(scope, name, Value::Array(a));
        }
        self.stack.truncate(at);
        let (base, walks) = (self.stack.len(), self.walks.len());
        self.frames.push(Frame {
            page,
            code: &func.code,
            pc: 0,
            scope,
            base,
            walks,
            kind: FrameKind::Function,
            want_ref,
            run: 0,
            leaving: false,
            kept: None,
            unwinding: false,
            unwound: false,
            returning: false,
            inner: Inner::No,
            class: match entering.closure {
                Some((_, scope)) => scope,
                None => func.class_at.map(|i| &page.classes[i as usize]),
            },
            called,
            hook: None,
            func: Some((func, argc as u32)),
            included: None,
            marks: self.marks(),
            strict_call: strict,
            unseen: None,
            user_call: entering.user_call,
            closure: entering.closure.map(|(o, _)| o),
            generating: None,
        });
        if !extra_args.is_empty() {
            self.extra_args.push((self.frames.len(), extra_args));
        }
        // Each argument is converted to its parameter's type, in the mode of the call, in order;
        // PHP throws inside the call, at the first parameter not taking its argument, then at the
        // parameter left out, in the page that declares it.
        let from = match by_builtin {
            true => &b""[..],
            false => caller.map_or(&b""[..], |p| &p.path[..]),
        };
        // A parameter passed nothing that has no default PHP throws for first.
        if let Some(&g) = gaps.iter().find(|&&g| (g as usize) < func.required) {
            let n = g as usize;
            let m = format!(
                "{}(): Argument #{} (${}) not passed",
                func.shown(),
                n + 1,
                String::from_utf8_lossy(&page.names[func.params[n] as usize])
            );
            let r = Refusal::throws(b"ArgumentCountError", m, func.lines[n]);
            self.throw_named(r, None, func.lines[n])?;
            return Ok(());
        }
        if self.typed_args(page, func, (scope, argc), strict, (from, line), &gaps)? {
            return Ok(());
        }
        if let Some(r) = too_few {
            self.throw_named(r, None, func.lines[argc])?;
        }
        Ok(())
    }

    /// Calls the function the innermost running call found, with its `argc` arguments on the
    /// stack; a method's object lies under them, and stays there where `keep`. A parameter taken
    /// by reference is bound to its argument's cell. Where `want_ref`, the caller takes a cell
    /// the call returns by reference.
    fn call(
        &mut self,
        key: &'static [u8],
        argc: usize,
        want_ref: bool,
        keep: bool,
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        let at = self.stack.len() - argc;
        let Pending {
            callee,
            cells,
            sent,
            by_value,
            of_value,
            frame,
            user_call,
            ..
        } = self.pending.pop().expect("a found call");
        let laid = sent.and_then(|s| s.settled);
        if by_value {
            self.by_value_fits(callee, argc, line)?;
        }
        self.entering.frame = frame;
        // A call `call_user_func()` makes is one of PHP's built-ins calling back.
        if user_call {
            self.entering.user_call = true;
            self.entering.by_builtin = true;
        }
        let raised = self.nulls_raised(at);
        let laid_or_value = laid.is_some() || of_value;
        self.entering.noted = Some(self.blocks.noted_len());
        let misfit = self.misfit_thrown(key, callee, at, &cells, laid_or_value, raised, line);
        if !matches!(misfit, Ok(false)) {
            self.entering = closures::Entering::default();
        }
        if misfit? {
            return Ok(None);
        }
        self.entering.of_value = of_value;
        let called = self.call_found(callee, key, (at, argc), cells, laid, (want_ref, keep), line);
        self.entering = closures::Entering::default();
        for (_, v) in std::mem::take(&mut self.given) {
            self.blocks.release_temp(v);
        }
        called
    }

    /// Whether the error handler takes a message the built-in's call about to end met, taking its
    /// arguments or running, past the first `noted` the conversions met as it began running.
    fn met_handled(&self, noted: usize) -> bool {
        let from = self.entering.noted.map_or(noted, |n| n.min(noted));
        self.blocks.noted_len() > from && self.handles(self.blocks.noted_levels(from))
    }

    /// What the call of the built-in `key`, a frame of its own, met taking its arguments and
    /// running, past the first `noted` the conversions met as it began running, raised inside it
    /// where the error handler takes it: PHP's trace shows the call beside the handler, given
    /// `shown`.
    fn met_inside(
        &mut self,
        key: &'static [u8],
        shown: &[Value],
        noted: usize,
    ) -> Result<(), Refusal> {
        if self.met_handled(noted) {
            let from = self.entering.noted.map_or(noted, |n| n.min(noted));
            self.raise_noted_inside(from, (key, shown))?;
        }
        Ok(())
    }

    /// Writes the text `piece` an `echo` or a `print` made, after what making it raised; where
    /// the error handler takes what it raised, once the handler has been called, as PHP makes the
    /// text, calling the handler, then writes it.
    fn echo_out(&mut self, piece: Piece, sink: &mut dyn Write, line: u32) -> Result<(), Refusal> {
        if self.blocks.noted_len() > 0 && self.handles(self.blocks.noted_levels(0)) {
            let bytes = match &piece {
                Piece::Str(s) => self.blocks.bytes(*s).to_vec(),
                Piece::Text(t) => t.bytes().to_vec(),
            };
            self.write_after_handler(bytes);
            self.put_raised(sink, line)?;
            return Ok(());
        }
        // What the conversion raised goes out before the text.
        self.put_raised(sink, line)?;
        emit(&self.blocks, &mut self.out_bytes, sink, piece, line)?;
        self.wrote();
        Ok(())
    }

    /// The arguments `args` of the built-in's call about to be made, as PHP's trace shows them:
    /// each it takes converted as it was given.
    fn as_given(&self, args: &[Value]) -> Vec<Value> {
        let mut shown = args.to_vec();
        for &(n, v) in &self.given {
            if let Some(s) = shown.get_mut(n) {
                *s = v;
            }
        }
        shown
    }

    /// Makes the call of what was found, `callee`, as [`Machine::call`] makes it.
    #[allow(clippy::too_many_arguments)]
    fn call_found(
        &mut self,
        callee: Callee,
        key: &'static [u8],
        (at, argc): (usize, usize),
        cells: Vec<(u32, CellRef)>,
        laid: Option<sent::Settled>,
        (want_ref, keep): (bool, bool),
        line: u32,
    ) -> Result<Option<Wait>, Refusal> {
        match callee {
            Callee::Closure(page, func, o) => {
                let c = *self.blocks.closure(o).expect("a closure");
                let this = match c.this_at().and_then(|n| self.blocks.closure_slot(o, n)) {
                    Some(Slot::Val(Value::Object(t))) => Some(t),
                    _ => None,
                };
                self.entering.closure = Some((o, c.scope));
                self.enter(
                    page,
                    func,
                    at,
                    cells,
                    want_ref,
                    (this, c.called),
                    laid,
                    line,
                )?;
                if !keep {
                    // The call's frame holds the closure now; the stack lets go of it.
                    let base = self.stack.remove(at - 1);
                    self.blocks.release_temp(base);
                    self.frame().base -= 1;
                }
                Ok(None)
            }
            Callee::ClosureOwn(own) => self.closure_own(own, at, keep, line),
            Callee::GeneratorOwn(m) => {
                self.generator_call(m, at, line)?;
                Ok(None)
            }
            Callee::GetArgs => {
                if !self.args_misasked(b"func_get_args", (at, argc), line)? {
                    self.func_get_args(argc, line)?;
                }
                Ok(None)
            }
            Callee::IsCallable => {
                let args: Vec<Value> = self.stack.split_off(at);
                let r = self.is_callable(&args, line);
                for a in args {
                    self.blocks.release_temp(a);
                }
                self.stack.push(r?);
                Ok(None)
            }
            Callee::Own(page, func) => {
                self.enter(page, func, at, cells, want_ref, (None, None), laid, line)?;
                Ok(None)
            }
            Callee::Static {
                page,
                func,
                this,
                called,
            } => {
                self.enter(
                    page,
                    func,
                    at,
                    cells,
                    want_ref,
                    (this, Some(called)),
                    laid,
                    line,
                )?;
                Ok(None)
            }
            Callee::CalledClass => {
                if argc != 0 {
                    return Err(Refusal::at(
                        format!("get_called_class() with {argc} arguments, an error PHP throws"),
                        line,
                    ));
                }
                let Some(c) = self.frames.last().and_then(|f| f.called) else {
                    return Err(Refusal::at(
                        "get_called_class() outside a class, an error PHP throws",
                        line,
                    ));
                };
                self.stack.push(Value::Str(Str::Page(&c.name)));
                Ok(None)
            }
            Callee::NumArgs => {
                if self.args_misasked(b"func_num_args", (at, argc), line)? {
                    return Ok(None);
                }
                if argc != 0 {
                    return Err(Refusal::at(
                        format!("func_num_args() with {argc} arguments, an error PHP throws"),
                        line,
                    ));
                }
                let Some(f) = self.frames.last() else {
                    return Err(closures::unframed("func_num_args", line));
                };
                match (f.kind, f.func) {
                    (FrameKind::Function, Some((_, n))) => self.stack.push(Value::Int(n as i64)),
                    (FrameKind::Main, _) => {
                        let r = Refusal::throws(
                            ERROR,
                            "func_num_args() must be called from a function context",
                            line,
                        );
                        self.throw_named(r, Some((None, key, &[])), line)?;
                    }
                    _ => {
                        return Err(Refusal::at(
                            "func_num_args() outside a function's own code",
                            line,
                        ));
                    }
                }
                Ok(None)
            }
            Callee::Extensions(ask) => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let r = self.extensions_answer(ask, &args, line);
                for a in args {
                    self.blocks.release_temp(a);
                }
                self.stack.push(r?);
                Ok(None)
            }
            Callee::Settings(ask) => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let r = self.settings_answer(ask, &args, line);
                for a in args {
                    self.blocks.release_temp(a);
                }
                self.stack.push(r?);
                Ok(None)
            }
            Callee::Errors(ask) => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let r = match self.errors_answer(ask, key, &args, line) {
                    // What PHP throws, it throws inside the call, which its trace shows.
                    Err(r) if r.thrown.is_some() => self
                        .throw_named(r, Some((None, key, &args)), line)
                        .map(|()| None),
                    // So is the fatal error it raises.
                    Err(r) if r.fatal.is_some() => {
                        Err(self.fatal_traced(r, Some((None, key, &args)), line))
                    }
                    r => r,
                };
                for a in args {
                    self.blocks.release_temp(a);
                }
                match r? {
                    Some(errors::Answered::Value(v)) => self.stack.push(v),
                    // `error_log()` to a file: its value is pushed once the host has appended.
                    Some(errors::Answered::Wait(w)) => return Ok(Some(w)),
                    None => {}
                }
                Ok(None)
            }
            Callee::FunctionExists => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let r = match args[..] {
                    [Value::Str(s)] => {
                        let bytes = self.blocks.bytes(s);
                        let key = bytes
                            .strip_prefix(b"\\")
                            .unwrap_or(bytes)
                            .to_ascii_lowercase();
                        Ok(Value::Bool(self.function_exists(&key)))
                    }
                    _ => Err(Refusal::at(
                        "function_exists() given other than one string",
                        line,
                    )),
                };
                for a in args {
                    self.blocks.release_temp(a);
                }
                self.stack.push(r?);
                Ok(None)
            }
            Callee::Constant(_) | Callee::Define => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let r = match callee {
                    Callee::Constant(defined) => self.constant_named(&args, defined, line),
                    _ => self.define(&args, line),
                };
                let r = match r {
                    Err(r) if r.thrown.is_some() => {
                        self.throw_named(r, Some((None, key, &args)), line)?;
                        for a in args {
                            self.blocks.release_temp(a);
                        }
                        return Ok(None);
                    }
                    r => r,
                };
                for a in args {
                    self.blocks.release_temp(a);
                }
                self.stack.push(r?);
                Ok(None)
            }
            Callee::Method(page, func) => {
                let Value::Object(o) = self.stack[at - 1] else {
                    unreachable!("a method's object")
                };
                let class = self.blocks.class_of(o);
                let this = (!func.is_static).then_some(o);
                self.enter(
                    page,
                    func,
                    at,
                    cells,
                    want_ref,
                    (this, Some(class)),
                    laid,
                    line,
                )?;
                if !keep {
                    // The call's frame holds the object now; the stack lets go of it.
                    let base = self.stack.remove(at - 1);
                    self.blocks.release_temp(base);
                    self.frame().base -= 1;
                }
                Ok(None)
            }
            Callee::Hooked {
                page,
                func,
                name,
                this,
                called,
                under,
            } => {
                for (_, c) in cells {
                    self.blocks.release_cell(c);
                }
                let mut args = self.stack.split_off(at);
                let extras = laid.map_or(Vec::new(), |s| s.extras);
                let named = args.split_off(args.len() - extras.len());
                let a = self.blocks.new_array(self.blocks.current_block());
                for v in args {
                    self.blocks.push(a, v, line)?;
                }
                for (k, v) in extras.into_iter().zip(named) {
                    self.blocks.set(a, Key::Str(k), v, line)?;
                }
                self.stack.push(Value::Str(name));
                self.stack.push(Value::Array(a));
                self.enter(
                    page,
                    func,
                    at,
                    Vec::new(),
                    want_ref,
                    (this, Some(called)),
                    None,
                    line,
                )?;
                if under && !keep {
                    let base = self.stack.remove(at - 1);
                    self.blocks.release_temp(base);
                    self.frame().base -= 1;
                }
                Ok(None)
            }
            Callee::NoCtor => {
                for (_, c) in cells {
                    self.blocks.release_cell(c);
                }
                for v in self.stack.split_off(at) {
                    self.blocks.release_temp(v);
                }
                self.stack.push(Value::Null);
                Ok(None)
            }
            Callee::Enum(call, class) => {
                self.enum_call(call, class, at, line)?;
                Ok(None)
            }
            Callee::Waits => self.wait(key, argc, line),
            Callee::Plugin(n) => {
                for (_, c) in cells {
                    self.blocks.release_cell(c);
                }
                self.plugin_call(n, at, line)
            }
            Callee::PluginMethod => {
                for (_, c) in cells {
                    self.blocks.release_cell(c);
                }
                self.plugin_method_call(at, line)
            }
            Callee::Added(addition, method) => {
                for (_, c) in cells {
                    self.blocks.release_cell(c);
                }
                self.added_call((addition, method), at, keep, line)
            }
            Callee::Collect => {
                if argc != 0 {
                    return Err(Refusal::at(
                        format!("gc_collect_cycles() with {argc} arguments"),
                        line,
                    ));
                }
                self.begin_collection(true, line)?;
                Ok(None)
            }
            Callee::Iterate(to_array) => {
                self.collect(to_array, at, line)?;
                Ok(None)
            }
            Callee::Back(b) => self.back_begins(b, at, cells, line),
            Callee::Whp(w) => self.whp_call(w, at, cells, line),
            Callee::WhpApply(c) => {
                for (_, cell) in cells {
                    self.blocks.release_cell_temp(cell);
                }
                self.whp_apply(c, at, keep, line)?;
                Ok(None)
            }
            Callee::Handlers(h) => {
                self.handlers_call(h, at, line)?;
                Ok(None)
            }
            // `count()` (and `sizeof()`) of a `Countable` object is its `count()`.
            Callee::Builtin(_)
                if matches!(key, b"count" | b"sizeof")
                    && argc > 0
                    && self.own_count(at, line)? =>
            {
                Ok(None)
            }
            Callee::Builtin(builtin) => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                self.printed.clear();
                // What `var_dump` and `print_r` show of a closure, a generator, an object whose
                // class answers for its members, or an object of the base's with a
                // `__debugInfo`, is made before they run.
                let shows = matches!(key, b"var_dump" | b"print_r")
                    && (self.blocks.has_closures()
                        || self.blocks.has_generators()
                        || self.plugins.is_some_and(|h| h.answers_any())
                        || self.blocks.has_states());
                if shows && let Err(r) = self.show_closures(&args, line) {
                    self.blocks.unshow_closures();
                    return Err(r);
                }
                let noted = self.blocks.noted_len();
                let ran = builtin(&mut self.blocks, &args, &mut self.printed, line);
                if shows {
                    self.blocks.unshow_closures();
                }
                if key == b"array_key_exists"
                    && ran.is_ok()
                    && self.blocks.noted_len() > noted
                    && self.handles(self.blocks.noted_levels(noted))
                    && !matches!(args.get(1), Some(&Value::Array(a)) if self.blocks.kept_with_code(a))
                {
                    return Err(Refusal::at(READ_KEY_HANDLED, line));
                }
                // A `sprintf()` PHP compiles as an instruction of its own is no frame of its own.
                let inline = self.sprintf_inline(key);
                let framed = (laid.is_some()
                    || self.entering.of_value
                    || self.entering.user_call
                    || self.framed_builtin(key, argc))
                    && inline != Some(true);
                // Its trace shows what it was given.
                let shown = self.as_given(&args);
                let r = match ran {
                    Ok(r) => r,
                    Err(r) if r.thrown.is_some() => {
                        if inline == Some(false) {
                            return Err(Refusal::at(SPRINTF_UNSURE, line));
                        }
                        let inside = framed.then_some((None, key, &shown[..]));
                        self.throw_named(r, inside, line)?;
                        for a in args {
                            self.blocks.release_temp(a);
                        }
                        return Ok(None);
                    }
                    // A fatal error PHP raises inside the call shows the call in its trace.
                    Err(r) if r.fatal.is_some() => {
                        return Err(self.fatal_traced(r, Some((None, key, &shown[..])), line));
                    }
                    Err(r) => return Err(r),
                };
                // What the call met, taking its arguments and running, is raised inside it, which
                // PHP's trace shows beside the error handler called for it, where the call is a
                // frame of its own.
                if inline == Some(false) && self.met_handled(noted) {
                    return Err(Refusal::at(SPRINTF_UNSURE, line));
                }
                if framed {
                    self.met_inside(key, &shown, noted)?;
                }
                // A call PHP makes as a call ends where PHP looks at its clock.
                if (laid.is_some() || builtins::framed(key, argc))
                    && let Some(up) = self.time_up(Some((None, key, &shown[..])), line)
                {
                    return Err(up);
                }
                self.unsure_if_empty(r, &args);
                for a in args {
                    self.blocks.release_temp(a);
                }
                self.stack.push(r);
                Ok(None)
            }
            Callee::Classes(builtin) => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.opcache_asks(key, &args, line)?;
                // `property_exists` of an object whose class answers for its members asks the
                // class of a property it does not declare.
                if key == b"property_exists"
                    && let [obj, Value::Str(s)] = args[..]
                    && let Some(o) = self.answering(obj)
                {
                    let name = self.blocks.bytes(s).to_vec();
                    let found = match self.blocks.class_of(o).declared(&name) {
                        Some(_) => true,
                        None => self.answer_exists(o, &name, line)?,
                    };
                    self.stack.truncate(at);
                    for a in args {
                        self.blocks.release_temp(a);
                    }
                    self.stack.push(Value::Bool(found));
                    return Ok(None);
                }
                self.stack.truncate(at);
                self.printed.clear();
                let classes = &self.classes;
                let find = |key: &[u8]| -> Option<&'static Class> {
                    match classes.get(key) {
                        Some(&(c, _, _)) => Some(c),
                        None if key == b"stdclass" => Some(&STD_CLASS),
                        None => crate::throwables::class(key),
                    }
                };
                let scope = self.frames.last().and_then(|f| f.class);
                let at = builtins::ClassesAt {
                    find: &find,
                    scope,
                    declared: &self.declared,
                };
                let r = match builtin(&mut self.blocks, &at, &args, line) {
                    Ok(r) => r,
                    Err(r) if r.thrown.is_some() => {
                        let framed = laid.is_some()
                            || self.entering.of_value
                            || self.framed_builtin(key, argc);
                        let inside = framed.then_some((None, key, &args[..]));
                        self.throw_named(r, inside, line)?;
                        for a in args {
                            self.blocks.release_temp(a);
                        }
                        return Ok(None);
                    }
                    Err(r) => return Err(r),
                };
                self.unsure_if_empty(r, &args);
                for a in args {
                    self.blocks.release_temp(a);
                }
                self.stack.push(r);
                Ok(None)
            }
            Callee::ByRef(builtins::ByRef::Out { at: p, run }, _) => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let cell = cells.iter().find(|&&(n, _)| n == p).map(|&(_, c)| c);
                let let_go = |m: &mut Self, args: Vec<Value>| {
                    if let Some(c) = cell {
                        m.blocks.release_cell_temp(c);
                    }
                    for a in args {
                        m.blocks.release_temp(a);
                    }
                };
                let noted = self.blocks.noted_len();
                let ran = run(&mut self.blocks, &args, line);
                // The trace shows the variable the call took by reference as it stands.
                let mut shown = self.as_given(&args);
                if let (Some(c), Some(s)) = (cell, shown.get_mut(p as usize)) {
                    *s = self.blocks.cell_value(c);
                }
                let (r, out) = match ran {
                    Ok(r) => r,
                    Err(r) if r.thrown.is_some() => {
                        self.throw_named(r, Some((None, key, &shown)), line)?;
                        let_go(self, args);
                        return Ok(None);
                    }
                    Err(r) => return Err(r),
                };
                // What it met is raised inside it, before it writes the variable.
                self.met_inside(key, &shown, noted)?;
                if let Some(c) = cell {
                    if self.blocks.typed_cell(c) {
                        self.blocks.release_temp(r);
                        return Err(Refusal::at(
                            format!(
                                "{}() writing through a reference a typed property holds",
                                String::from_utf8_lossy(key)
                            ),
                            line,
                        ));
                    }
                    let old = self.blocks.hold_cell(c, out);
                    self.blocks.release(old);
                }
                self.unsure_if_empty(r, &args);
                let_go(self, args);
                self.stack.push(r);
                Ok(None)
            }
            Callee::ByRef(builtins::ByRef::Refs { run, .. }, _) => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let noted = self.blocks.noted_len();
                let ran = run(&mut self.blocks, &args, &cells, line);
                // The trace shows each variable the call took by reference as it stands.
                let mut shown = self.as_given(&args);
                for &(n, c) in &cells {
                    if let Some(s) = shown.get_mut(n as usize) {
                        *s = self.blocks.cell_value(c);
                    }
                }
                if ran.is_ok() {
                    self.met_inside(key, &shown, noted)?;
                }
                let r = match ran {
                    Ok(r) => r,
                    Err(r) if r.thrown.is_some() => {
                        self.throw_named(r, Some((None, key, &shown)), line)?;
                        for &(_, c) in &cells {
                            self.blocks.release_cell_temp(c);
                        }
                        for a in args {
                            self.blocks.release_temp(a);
                        }
                        return Ok(None);
                    }
                    Err(r) => return Err(r),
                };
                for &(_, c) in &cells {
                    self.blocks.release_cell_temp(c);
                }
                for a in args {
                    self.blocks.release_temp(a);
                }
                self.stack.push(r);
                Ok(None)
            }
            Callee::ByRef(builtin, _) => {
                let args: Vec<Value> = self.stack[at..].to_vec();
                self.stack.truncate(at);
                let name = String::from_utf8_lossy(key);
                let Some(&(_, c)) = cells.first() else {
                    return Err(Refusal::at(format!("{name}() with 0 arguments"), line));
                };
                let ran = match builtin {
                    builtins::ByRef::Cell(run) => {
                        let noted = self.blocks.noted_len();
                        let ran = run(&mut self.blocks, c, &args, line);
                        if ran.is_ok()
                            && self.blocks.noted_len() > noted
                            && self.handles(self.blocks.noted_levels(noted))
                        {
                            return Err(Refusal::at(SETTYPE_HANDLED, line));
                        }
                        ran
                    }
                    builtins::ByRef::Array { run, reorders } => {
                        let Value::Array(a) = self.blocks.cell_value(c) else {
                            return Err(Refusal::at(
                                format!("{name}() given something other than an array"),
                                line,
                            ));
                        };
                        if reorders && self.walks.iter().any(|w| w.cell == Some(c)) {
                            return Err(Refusal::at(REORDERING_A_WALK, line));
                        }
                        let a = self.writable_in(c, a);
                        run(&mut self.blocks, a, &args, line)
                    }
                    builtins::ByRef::Out { .. } | builtins::ByRef::Refs { .. } => {
                        unreachable!("taken above")
                    }
                };
                let r = match ran {
                    Ok(r) => r,
                    Err(r) if r.thrown.is_some() => {
                        // The trace shows the variable the call took by reference as it stands.
                        let mut shown = args.clone();
                        if let Some(s) = shown.first_mut() {
                            *s = self.blocks.cell_value(c);
                        }
                        self.throw_named(r, Some((None, key, &shown)), line)?;
                        self.blocks.release_cell_temp(c);
                        for a in args {
                            self.blocks.release_temp(a);
                        }
                        return Ok(None);
                    }
                    Err(r) => return Err(r),
                };
                self.blocks.release_cell_temp(c);
                for a in args {
                    self.blocks.release_temp(a);
                }
                self.stack.push(r);
                Ok(None)
            }
        }
    }

    /// Leaves a function that returns by reference with the value on top of its stack, which is
    /// no variable: PHP returns it in a reference of its own, and notices. A notice the error
    /// handler takes calls it inside the function, and the return runs again once it has
    /// returned.
    fn return_temp(&mut self, line: u32) -> Result<Flow, Refusal> {
        let here = (self.frames.len(), self.frames.last().expect("a frame").pc);
        let again = self.noticed_returns.last() == Some(&here);
        self.noticed_returns.retain(|r| r.0 < here.0);
        if !again {
            let waits = self.handles(errors::E_NOTICE);
            self.raise_error(
                errors::E_NOTICE,
                b"Only variable references should be returned by reference",
                line,
            )?;
            if waits {
                self.noticed_returns.push(here);
                self.frame().pc -= 1;
                return Ok(Flow::Go);
            }
        }
        let v = self.top();
        self.blocks.share(v);
        let c = self.blocks.new_cell_in(v, self.blocks.current_block());
        self.ret(Some(c), line)
    }

    /// `return`, the instruction just taken: what the frame's loops and expressions hold goes
    /// before the frame does, one by one while it still runs, so a destructor that falls due then
    /// runs inside it, at the return, which is taken again once it has run; then
    /// [`Machine::ret`]. A throw out of such a destructor is the try statements' that hold the
    /// loop: none of those inside it, where `return` has left them, and so none of the frame's
    /// where the loop is around every try statement the return is in.
    fn return_op(&mut self, line: u32) -> Result<Flow, Refusal> {
        let f = *self.frames.last().expect("a frame");
        self.frame().returning = false;
        let at = f.pc.saturating_sub(1) as u32;
        let around = f.code.tries.iter().filter(|t| t.holds(at));
        // The bases of the innermost and of the outermost try statement the return is in.
        let (inner, outer) = around.fold((None, None), |(_, o), t| (Some(t), o.or(Some(t))));
        loop {
            // The innermost of what the frame holds: an operand under the value returned, or
            // else a walk.
            let (stack_at, walk_at) = (self.stack.len() - 1 - f.base, self.walks.len() - f.walks);
            let operand = stack_at > 0;
            if !operand && walk_at == 0 {
                break;
            }
            let held = |t: &crate::compile::TryRegion| match operand {
                true => stack_at > t.stack as usize,
                false => walk_at > t.walks as usize,
            };
            if operand {
                let v = self.pop();
                let left = self.pop();
                self.stack.push(v);
                self.blocks.release_temp(left);
            } else {
                let w = self.walks.pop().expect("a walk");
                self.end_walk(w);
            }
            if !self.blocks.destructor_due() {
                continue;
            }
            match (inner, outer) {
                (Some(i), Some(o)) if !held(i) => match held(o) {
                    true => return Err(Refusal::at(LOOP_AROUND_TRY, line)),
                    false => self.frame().returning = true,
                },
                _ => {}
            }
            self.frame().pc -= 1;
            return Ok(Flow::Go);
        }
        self.ret(None, line)
    }

    /// Leaves the current frame with the value on top of its stack, and `cell` where it returns
    /// by reference, with one holder. A caller that takes the cell is handed it, moved home to the
    /// caller's block, with its value as the call's; any other is given the value. A call's
    /// variables are let go first, one by one, and the call goes once every destructor that fell
    /// due on the way has run ([`Machine::leave`]). Gives back whether the request goes on.
    fn ret(&mut self, cell: Option<CellRef>, line: u32) -> Result<Flow, Refusal> {
        let v = self.pop();
        let f = *self.frames.last().expect("a frame");
        if matches!(f.kind, FrameKind::Main | FrameKind::Include) {
            self.frames.pop();
        }
        while self.stack.len() > f.base {
            let left = self.pop();
            self.blocks.release_temp(left);
        }
        while self.walks.len() > f.walks {
            let w = self.walks.pop().expect("a walk");
            self.end_walk(w);
        }
        if matches!(f.kind, FrameKind::Main | FrameKind::Include) {
            // A run of a page ends: its top-level statics go with it.
            for (_, c) in self.page_statics.pop().expect("a page's run") {
                self.blocks.release_cell(c);
            }
            if f.kind == FrameKind::Include {
                self.include_ends(f.page);
            }
            if f.kind == FrameKind::Main || self.frames.is_empty() {
                // The request's end runs once no frame is left, after the page
                // `auto_append_file` names where the entry page ended by its own end.
                self.blocks.release_temp(v);
                self.end_at = Some((f.page, line));
                self.append_due = f.kind == FrameKind::Main && self.append.is_some();
                return Ok(Flow::Go);
            }
            if f.included.is_none() && self.prepending {
                // The prepended page ended: the entry page begins.
                self.blocks.release_temp(v);
                self.prepending = false;
                self.entry_begins()?;
                return Ok(Flow::Go);
            }
            self.stack.push(v);
            return Ok(Flow::Go);
        }
        let mut kept = None;
        let v = match cell {
            Some(c) if f.want_ref => {
                self.blocks.settle_cell(c, self.blocks.caller());
                kept = Some(c);
                self.blocks.release_temp(v);
                let v = self.blocks.cell_value(c);
                self.blocks.share(v);
                v
            }
            Some(c) => {
                self.blocks.release_cell(c);
                v
            }
            None => v,
        };
        // A value the caller throws away (its next instruction pops it) is let go before the
        // call's variables, as PHP does: the caller is given null in its place.
        // A destructor the request's end runs has no caller.
        let caller = self.frames.len().checked_sub(2).map(|n| self.frames[n]);
        // A generator's value is what `getReturn()` gives, kept.
        let v = if f.kind == FrameKind::Function
            && f.inner == Inner::No
            && f.generating.is_none()
            && kept.is_none()
            && caller.is_some_and(|c| matches!(c.code.ops.get(c.pc), Some(Op::Pop)))
        {
            self.blocks.release_temp(v);
            Value::Null
        } else {
            v
        };
        // The call's variables are let go one by one: those its code names, in the order the
        // compiler gave, then those it made by a name made while it ran, in the order made, then
        // a method's `$this`. A release that makes a destructor due leaves the ones after it owed
        // until the destructor has run.
        self.opcache_lets_go(&f, line)?;
        let this = self.blocks.remove_var(f.scope, b"this");
        for &n in &f.code.vars {
            if let Some(s) = self.blocks.remove_var(f.scope, &f.page.names[n as usize]) {
                self.blocks.release_slot_held(s);
            }
        }
        for name in self.blocks.take_named(f.scope) {
            if let Some(s) = self.blocks.remove_var(f.scope, &name) {
                self.blocks.release_slot_held(s);
            }
        }
        if self.blocks.vars_hold_object(f.scope) {
            return Err(Refusal::at(UNKNOWN_ORDER, line));
        }
        self.blocks.release_vars(f.scope);
        self.release_extra_args(self.frames.len());
        // A destructor's `$this` goes without a word to PHP's collector; a method's is let go as
        // a variable is.
        if let Some(this) = this {
            match f.kind {
                FrameKind::Destructor | FrameKind::Collected => self.blocks.release_slot_temp(this),
                _ => self.blocks.release_slot_held(this),
            }
        }
        self.stack.push(v);
        let frame = self.frame();
        frame.leaving = true;
        frame.kept = kept;
        Ok(Flow::Go)
    }

    /// The end of a returning call, once its variables are let go and no destructor is due: its
    /// block goes, with what it gives back settled into the caller's. A destructor's value is let
    /// go, and then the queue lets go of its object; any other call's caller is given its value.
    fn leave(&mut self) -> Result<Flow, Refusal> {
        let throwing = self.throw_here();
        let f = self.frames.pop().expect("a frame");
        let v = self.pop();
        self.live_calls -= 1;
        if f.generating.is_some() {
            // A generator's frame has returned: the generator ends, keeping its value.
            let line = f.code.lines[f.pc.saturating_sub(1)];
            if throwing {
                self.blocks.release_temp(v);
                self.generator_left(&f, None, true, line)?;
                return self.throw_left(line);
            }
            self.generator_left(&f, Some(v), false, line)?;
            return Ok(Flow::Go);
        }
        if throwing {
            // A destructor its variables' release ran threw: the throw goes on from its caller.
            let line = f.code.lines[f.pc.saturating_sub(1)];
            return self.left_throwing(f, v, line);
        }
        let v = self.blocks.pop_call(v);
        self.call_gone(&f);
        match f.kind {
            FrameKind::Destructor => {
                self.blocks.release_temp(v);
                let (o, owed) = self.dying.pop().expect("a running destructor");
                self.blocks.after_destructor(o, owed);
                return Ok(Flow::Go);
            }
            FrameKind::Collected => {
                self.blocks.release_temp(v);
                self.blocks.collection_destructor_ends();
                return Ok(Flow::Go);
            }
            _ => {}
        }
        if f.inner == Inner::Drop {
            self.blocks.release_temp(v);
            return Ok(Flow::Go);
        }
        self.returned = f.kept;
        self.stack.push(v);
        Ok(Flow::Go)
    }

    /// Begins a cycle collection, PHP's own (due now) or `gc_collect_cycles()`'s (`manual`): its
    /// destructors run as frames, then it ends ([`Machine::collection_step`]). One with nothing to
    /// collect gives `gc_collect_cycles()` 0 at once.
    fn begin_collection(&mut self, manual: bool, line: u32) -> Result<Flow, Refusal> {
        let walking = !self.walks.is_empty();
        match self.blocks.collect_begin(manual, walking) {
            Err(what) => Err(Refusal::at(what, line)),
            Ok(None) => {
                if manual {
                    self.stack.push(Value::Int(0));
                }
                Ok(Flow::Go)
            }
            Ok(Some(dtors)) => {
                self.collection = Some(Collection {
                    dtors,
                    next: 0,
                    base: self.frames.len(),
                    manual,
                });
                Ok(Flow::Go)
            }
        }
    }

    /// The next step of the cycle collection running, once its last destructor has gone: the next
    /// destructor, or its end, which `gc_collect_cycles()` is given the count of.
    fn collection_step(&mut self, line: u32) -> Result<Flow, Refusal> {
        self.blocks.collection_turn_ends();
        let c = self.collection.as_mut().expect("a collection");
        if let Some(&o) = c.dtors.get(c.next) {
            c.next += 1;
            match self.blocks.collection_turn(o) {
                crate::block::Turn::Gone => return Ok(Flow::Go),
                // A generator is closed, as its last holder's going closes it, what it holds let
                // go in a free's order.
                crate::block::Turn::Close => {
                    if self.blocks.generator_closes(o) {
                        return Err(Refusal::at(crate::block::COLLECTED_FINALLY, line));
                    }
                    if !self.finished(o) {
                        self.blocks.collection_closes(o);
                    }
                    return Ok(Flow::Go);
                }
                crate::block::Turn::Destruct => {}
            }
            let class = self.blocks.class_of(o);
            let (page, func) = self.func_at(class, class.dtor.expect("a class with a destructor"));
            self.blocks.collection_destructor_begins();
            self.enter(
                page,
                func,
                self.stack.len(),
                Vec::new(),
                false,
                (Some(o), Some(class)),
                None,
                line,
            )?;
            self.frame().kind = FrameKind::Collected;
            return Ok(Flow::Go);
        }
        let c = self.collection.take().expect("a collection");
        let n = self
            .blocks
            .collect_finish()
            .map_err(|what| Refusal::at(what, line))?;
        if c.manual {
            self.stack.push(Value::Int(n));
        }
        Ok(Flow::Go)
    }

    /// Runs the destructor of `o`, whose last holder went: a call of its class's `__destruct`
    /// with `$this` bound to it, in a frame like any other. The queue keeps its holder of `o`,
    /// and `owed`, the releases owed after it, until the call has gone.
    fn destruct(&mut self, o: ObjRef, owed: Owed, line: u32) -> Result<(), Refusal> {
        // A generator's close runs as a destructor does.
        if self.blocks.generator(o).is_some() {
            return self.close_generator(o, owed, line);
        }
        let class = self.blocks.class_of(o);
        // A destructor the running code may not reach is not called and the object goes: PHP
        // throws for it where code is running, the code a returning call goes back to for the
        // call's own variables, the throwable made before the object goes; it warns once no code
        // is running.
        if let Some(m) = class.method(b"__destruct")
            && m.vis != crate::parse::Visibility::Public
        {
            let n = self.frames.len();
            let back = self.frames.last().is_some_and(|f| f.leaving) && n > 1;
            let (scope, line) = match back {
                true => {
                    let f = &self.frames[n - 2];
                    (f.class, f.code.lines[f.pc.saturating_sub(1)])
                }
                false => (self.scope_class(), line),
            };
            let find = |k: &[u8]| self.declared_class(k);
            if !crate::family::reaches(&find, scope, m.vis, &m.owner, &m.root) {
                let mut s = b"Call to ".to_vec();
                s.extend_from_slice(match m.vis {
                    crate::parse::Visibility::Private => b"private ",
                    _ => b"protected ",
                });
                s.extend_from_slice(&class.name);
                s.extend_from_slice(b"::");
                s.extend_from_slice(&m.name);
                s.extend_from_slice(b"() from ");
                match scope {
                    Some(c) => {
                        s.extend_from_slice(b"scope ");
                        s.extend_from_slice(&c.name);
                    }
                    None => s.extend_from_slice(b"global scope"),
                }
                if n == 0 {
                    self.blocks.after_destructor(o, owed);
                    s.extend_from_slice(b" during shutdown ignored");
                    return self.raise_error(errors::E_WARNING, &s, line);
                }
                let thrown = self.throw_named(Refusal::throws(ERROR, s, line), None, line);
                if back && thrown.is_ok() {
                    self.throw_goes_back();
                }
                self.blocks.after_destructor(o, owed);
                return thrown;
            }
        }
        let (page, func) = self.func_at(class, class.dtor.expect("a class with a destructor"));
        self.dying.push((o, owed));
        self.enter(
            page,
            func,
            self.stack.len(),
            Vec::new(),
            false,
            (Some(o), Some(class)),
            None,
            line,
        )?;
        self.frame().kind = FrameKind::Destructor;
        Ok(())
    }

    /// The end of a top-level run of an included page: those of its names it listed among the
    /// request's variables that it left unset are taken off the list again, so one made later
    /// comes last.
    fn include_ends(&mut self, page: &'static Page) {
        let names = self.include_names.pop().expect("an include's run");
        self.opcache_include_ends(page, &names);
        self.blocks.unlist_unset_globals(names);
    }

    /// What `exit` makes of the value it was given: a string goes to the page and the status is
    /// 0, an int or a bool is the status, kept as the process keeps it, its low byte.
    fn exit_status(&mut self, v: Value, sink: &mut dyn Write, line: u32) -> Result<u8, Refusal> {
        Ok(match v {
            // A string is printed, and the status stays what it was: 255 after a fatal error or
            // a throwable no frame caught.
            Value::Str(s) => {
                emit(&self.blocks, &mut self.out_bytes, sink, Piece::Str(s), line)?;
                self.wrote();
                self.status
            }
            Value::Int(i) => i as u8,
            Value::Bool(b) => b as u8,
            // A float with a fraction truncated, with PHP's deprecation.
            Value::Float(x) if crate::value::INT_RANGE.contains(&x) => {
                let i = crate::value::implicit_int(&self.blocks, x, line);
                self.put_raised(sink, line)?;
                i as u8
            }
            Value::Float(_) => {
                return Err(Refusal::at(
                    "exit() given a float outside the int range",
                    line,
                ));
            }
            Value::Null => {
                return Err(Refusal::at("exit() given null, which PHP deprecates", line));
            }
            _ => {
                return Err(Refusal::at(
                    "exit() given something other than an int or a string, an error PHP throws",
                    line,
                ));
            }
        })
    }

    /// `exit`, at `line` of `page`: the request ends with `status`. Every frame is unwound, the
    /// innermost first, and then the request's end runs; an `exit` in a shutdown function ends
    /// the shutdown functions, and one once the walk over the request's variables has begun stops
    /// it, no destructor running after the unwinding. `finally` does not run.
    fn exit(&mut self, status: u8, page: &'static Page, line: u32) {
        self.status = status;
        self.drop_throws();
        self.blocks.gc_ends();
        self.end_at = Some((page, line));
        if self.ending.is_some() {
            self.stopped = true;
        } else if self.shutting {
            self.end_shutdowns();
        }
        self.give_up_unframed();
        for f in &mut self.frames {
            f.unwinding = true;
        }
        for p in std::mem::take(&mut self.pending) {
            for (_, c) in p.cells {
                self.blocks.release_cell_temp(c);
            }
        }
        for c in std::mem::take(&mut self.lists) {
            self.blocks.release_cell_temp(c);
        }
        if let Some(c) = self.returned.take() {
            self.blocks.release_cell_temp(c);
        }
    }

    /// One step of `exit`'s unwinding of the innermost frame. First what it holds is let go: its
    /// operand stack from the bottom, its walks, and a call's variables in the order a return lets
    /// them go, each destructor that falls due running before the next release. A page's run keeps
    /// its variables, which are the request's, and its statics, for the request's end. Then the
    /// frame goes.
    fn unwind(&mut self) -> Result<Flow, Refusal> {
        let f = *self.frames.last().expect("a frame");
        let line = f.code.lines[f.pc.saturating_sub(1)];
        if !f.unwound {
            let frame = self.frame();
            frame.unwound = true;
            frame.kept = None;
            let held: Vec<Value> = self.stack.drain(f.base..).collect();
            for v in held {
                self.blocks.release(v);
            }
            while self.walks.len() > f.walks {
                let w = self.walks.pop().expect("a walk");
                self.end_walk(w);
            }
            if let Some(c) = f.kept {
                self.blocks.release_cell(c);
            }
            if matches!(
                f.kind,
                FrameKind::Function | FrameKind::Destructor | FrameKind::Collected
            ) {
                self.opcache_lets_go(&f, line)?;
                let this = self.blocks.remove_var(f.scope, b"this");
                for &n in &f.code.vars {
                    if let Some(s) = self.blocks.remove_var(f.scope, &f.page.names[n as usize]) {
                        self.blocks.release_slot(s);
                    }
                }
                for name in self.blocks.take_named(f.scope) {
                    if let Some(s) = self.blocks.remove_var(f.scope, &name) {
                        self.blocks.release_slot(s);
                    }
                }
                if self.blocks.vars_hold_object(f.scope) {
                    return Err(Refusal::at(UNKNOWN_ORDER, line));
                }
                self.blocks.release_vars(f.scope);
                self.release_extra_args(self.frames.len());
                if let Some(this) = this {
                    self.blocks.release_slot(this);
                }
            }
            return Ok(Flow::Go);
        }
        self.frames.pop();
        // The calls the machine was making for the frame's instructions go with it.
        while self
            .drives
            .last()
            .is_some_and(|d| d.base > self.frames.len())
        {
            self.give_up_drive();
        }
        match f.kind {
            FrameKind::Main => {}
            FrameKind::Include => self.include_ends(f.page),
            FrameKind::Function if f.generating.is_some() => {
                self.live_calls -= 1;
                self.generator_left(&f, None, true, line)?;
            }
            FrameKind::Function | FrameKind::Destructor | FrameKind::Collected => {
                self.live_calls -= 1;
                let v = self.blocks.pop_call(Value::Null);
                self.blocks.release(v);
                self.call_gone(&f);
                if f.kind == FrameKind::Destructor {
                    let (o, owed) = self.dying.pop().expect("a running destructor");
                    self.blocks.after_destructor(o, owed);
                }
            }
        }
        Ok(Flow::Go)
    }

    /// One step of the request's end, once no frame is left. First the shutdown functions run,
    /// in the order registered, those registered meanwhile among them. Then the request's
    /// variables are walked from the last back, and each holding an object nothing else holds is
    /// released; a variable holding anything else, an object held twice or a reference among
    /// them, is passed over. The walk repeats while it releases something. Then every object
    /// still alive has its destructor run, by id, freeing nothing itself. Then what is left goes
    /// with no destructor run.
    fn end_step(&mut self, line: u32) -> Result<Flow, Refusal> {
        if self.ended {
            return Ok(Flow::Done);
        }
        if self.stopped {
            return Ok(self.finish());
        }
        // The frames a fatal error left are all given up.
        self.fatal_given_up();
        if self.ending.is_none() && self.shut < self.shutdowns.len() {
            return self.shutdown_next(line);
        }
        match self.ending.take() {
            None => {
                self.opcache_request_ends(line)?;
                self.blocks.at_the_end();
                let names = self.blocks.globals_order();
                self.ending = Some(Ending::Walk {
                    next: names.len(),
                    names,
                    released: false,
                });
            }
            Some(Ending::Walk {
                names,
                mut next,
                mut released,
            }) => {
                while next > 0 {
                    next -= 1;
                    if self.blocks.release_sole_object(&names[next]) {
                        released = true;
                        break;
                    }
                }
                // A walk that released something is taken again, over the variables then, once
                // the destructors it made due have run.
                self.ending = if next > 0 {
                    Some(Ending::Walk {
                        names,
                        next,
                        released,
                    })
                } else if released {
                    None
                } else {
                    self.blocks.new_places_only();
                    Some(Ending::Objects(0))
                };
            }
            Some(Ending::Objects(from)) => match self.blocks.next_destructor(from) {
                Some((at, o, owed)) => {
                    self.ending = Some(Ending::Objects(at + 1));
                    self.destruct(o, owed, line)?;
                }
                None => return Ok(self.finish()),
            },
        }
        Ok(Flow::Go)
    }

    /// The last of the request's end: the pages' statics still kept and the request's variables
    /// are let go, and no destructor runs again.
    fn finish(&mut self) -> Flow {
        self.ended = true;
        self.ending = None;
        self.blocks.stop_destructors();
        self.handlers_released();
        for run in std::mem::take(&mut self.page_statics) {
            for (_, c) in run {
                self.blocks.release_cell(c);
            }
        }
        self.release_handlers();
        for o in std::mem::take(&mut self.fatal_kept) {
            self.blocks.release_temp(Value::Object(o));
        }
        if let Some(t) = self.fatal_trace.take() {
            self.blocks.release_temp(t);
        }
        self.blocks.release_at_the_end();
        Flow::Done
    }
}

/// What PHP throws for a class, an interface or a trait, `kind`, that no one declared, by its
/// name as written: `Class "C" not found`.
fn not_found(kind: &[u8], spelled: &[u8]) -> Vec<u8> {
    let mut m = kind.to_vec();
    m.extend_from_slice(b" \"");
    m.extend_from_slice(spelled);
    m.extend_from_slice(b"\" not found");
    m
}
