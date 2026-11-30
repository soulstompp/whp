// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A throwable as text: its trace, a line a frame, as `getTraceAsString()` gives it; the
//! throwable with its trace and the chain of those before it, as its `__toString()` gives it; and
//! a throwable no frame caught, as PHP prints it on the command line and under its server.

use super::*;
use crate::builtins::{case_name, is_enum};
use crate::throwables;

/// What a TypeError's message holds where it names the call it was given in.
const CALLED_IN: &[u8] = b", called in ";

/// The most bytes `zend.exception_string_param_max_len` lets a trace show of a string argument.
const MOST_SHOWN: i64 = 1_000_000;

/// How PHP escapes an error's message for `html_errors`: `ENT_COMPAT | ENT_SUBSTITUTE`.
const HTML_ERRORS: i64 = 2 | 8;

/// A trace's string argument, cut to its first `shown` bytes and written in single quotes: a
/// byte that is not printable as its escape, a backslash doubled.
fn string_arg(s: &[u8], shown: usize, out: &mut Vec<u8>) {
    out.push(b'\'');
    for &c in &s[..s.len().min(shown)] {
        match c {
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            0x0b => out.extend_from_slice(b"\\v"),
            0x0c => out.extend_from_slice(b"\\f"),
            0x1b => out.extend_from_slice(b"\\e"),
            b'\\' => out.extend_from_slice(b"\\\\"),
            0x20..0x7f => out.push(c),
            _ => {
                const HEX: &[u8; 16] = b"0123456789ABCDEF";
                out.extend_from_slice(&[
                    b'\\',
                    b'x',
                    HEX[(c >> 4) as usize],
                    HEX[(c & 15) as usize],
                ]);
            }
        }
    }
    if s.len() > shown {
        out.extend_from_slice(b"...");
    }
    out.push(b'\'');
}

/// A trace's argument as the trace shows it, a string cut to its first `shown` bytes and a float
/// at the request's precision.
pub(super) fn arg(b: &Blocks, v: Value, shown: usize, out: &mut Vec<u8>) {
    match v {
        Value::Null => out.extend_from_slice(b"NULL"),
        Value::Bool(true) => out.extend_from_slice(b"true"),
        Value::Bool(false) => out.extend_from_slice(b"false"),
        Value::Int(i) => out.extend_from_slice(i.to_string().as_bytes()),
        Value::Float(x) => {
            let start = out.len();
            crate::print::at_precision(x, b.precision, out);
            if x.is_finite() && !out[start..].iter().any(|&c| c == b'.' || c == b'E') {
                out.extend_from_slice(b".0");
            }
        }
        Value::Str(s) => string_arg(b.bytes(s), shown, out),
        Value::Array(_) => out.extend_from_slice(b"Array"),
        Value::Object(o) if is_enum(b, o) => {
            out.extend_from_slice(&b.class_of(o).name);
            out.extend_from_slice(b"::");
            out.extend_from_slice(case_name(b, o));
        }
        Value::Object(o) => {
            out.extend_from_slice(b"Object(");
            out.extend_from_slice(&b.class_of(o).name);
            out.push(b')');
        }
    }
}

/// `s` as PHP's HTML form of a message writes it: `&`, `"`, `<` and `>` as entities, and each
/// piece that is not UTF-8 as U+FFFD: a byte that cannot begin a character, or one that can with
/// the continuation bytes after it, as many as it takes, where they are too few or the whole
/// names no character.
pub(super) fn html(s: &[u8], out: &mut Vec<u8>) {
    const BAD: &[u8] = "\u{fffd}".as_bytes();
    let cont = |c: u8| (0x80..0xc0).contains(&c);
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let n = match c {
            0..0x80 => 1,
            0xc2..0xe0 => 2,
            0xe0..0xf0 => 3,
            0xf0..0xf5 => 4,
            _ => 0,
        };
        if n == 0 {
            out.extend_from_slice(BAD);
            i += 1;
            continue;
        }
        if n == 1 {
            match c {
                b'&' => out.extend_from_slice(b"&amp;"),
                b'"' => out.extend_from_slice(b"&quot;"),
                b'<' => out.extend_from_slice(b"&lt;"),
                b'>' => out.extend_from_slice(b"&gt;"),
                _ => out.push(c),
            }
            i += 1;
            continue;
        }
        let tail = s[i + 1..]
            .iter()
            .take(n - 1)
            .take_while(|&&t| cont(t))
            .count();
        let piece = &s[i..i + 1 + tail];
        match std::str::from_utf8(piece) {
            Ok(_) if tail == n - 1 => out.extend_from_slice(piece),
            _ => out.extend_from_slice(BAD),
        }
        i += 1 + tail;
    }
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// The value of one of a throwable's own properties, by its place.
    pub(super) fn own_prop(&self, o: ObjRef, at: u32) -> Value {
        self.blocks
            .slot(At::Declared(o, at))
            .map_or(Value::Null, |s| self.blocks.deref(s))
    }

    /// The message of throwable `o` as text, as `getMessage()` gives it.
    pub(super) fn message_text(&self, o: ObjRef, line: u32) -> Result<Vec<u8>, Refusal> {
        Ok(
            match text_piece(&self.blocks, self.own_prop(o, throwables::MESSAGE), line)? {
                Piece::Str(s) => self.blocks.bytes(s).to_vec(),
                Piece::Text(t) => t.bytes().to_vec(),
            },
        )
    }

    /// The bytes of a string a trace or a message shows, as `zend.exception_string_param_max_len`
    /// holds it now: those past them are written `...`.
    pub(super) fn shown_string(&self) -> usize {
        self.setting_int(b"zend.exception_string_param_max_len")
            .clamp(0, MOST_SHOWN) as usize
    }

    /// The trace of throwable `o` as `getTraceAsString()` gives it: a line a frame, the innermost
    /// first, `{main}` last.
    pub(super) fn trace_text(&self, o: ObjRef, out: &mut Vec<u8>) {
        let shown = self.shown_string();
        let b = &self.blocks;
        let frames = match self.own_prop(o, throwables::TRACE) {
            Value::Array(a) => b.entries(a),
            _ => Vec::new(),
        };
        let field = |e: ArrayRef, k: &'static [u8]| b.get(e, Key::Str(Str::Page(k)));
        let mut n = 0;
        for (_, entry) in frames {
            let Value::Array(e) = entry else { continue };
            out.push(b'#');
            out.extend_from_slice(n.to_string().as_bytes());
            out.push(b' ');
            n += 1;
            match (field(e, b"file"), field(e, b"line")) {
                (Some(Value::Str(f)), Some(Value::Int(l))) => {
                    out.extend_from_slice(b.bytes(f));
                    out.push(b'(');
                    out.extend_from_slice(l.to_string().as_bytes());
                    out.extend_from_slice(b"): ");
                }
                _ => out.extend_from_slice(b"[internal function]: "),
            }
            if let (Some(Value::Str(c)), Some(Value::Str(t))) =
                (field(e, b"class"), field(e, b"type"))
            {
                out.extend_from_slice(b.bytes(c));
                out.extend_from_slice(b.bytes(t));
            }
            if let Some(Value::Str(f)) = field(e, b"function") {
                out.extend_from_slice(b.bytes(f));
            }
            out.push(b'(');
            if let Some(Value::Array(args)) = field(e, b"args") {
                for (i, (k, v)) in b.entries(args).into_iter().enumerate() {
                    if i > 0 {
                        out.extend_from_slice(b", ");
                    }
                    // An argument passed by a name no parameter has shows under it.
                    if let Key::Str(name) = k {
                        out.extend_from_slice(b.bytes(name));
                        out.extend_from_slice(b": ");
                    }
                    arg(b, v, shown, out);
                }
            }
            out.extend_from_slice(b")\n");
        }
        out.push(b'#');
        out.extend_from_slice(n.to_string().as_bytes());
        out.extend_from_slice(b" {main}");
    }

    /// Throwable `o` as PHP's own `__toString()` gives it: each in its chain of previous
    /// throwables, the innermost first, as its class, its message, its file and line and its
    /// trace, each after the first headed `Next`.
    pub(super) fn throwable_text(
        &self,
        o: ObjRef,
        out: &mut Vec<u8>,
        line: u32,
    ) -> Result<(), Refusal> {
        let mut chain = Vec::new();
        let mut at = Some(o);
        while let Some(x) = at {
            if chain.contains(&x) {
                break;
            }
            chain.push(x);
            at = match self.own_prop(x, throwables::PREVIOUS) {
                Value::Object(p) => Some(p),
                _ => None,
            };
        }
        for (i, &x) in chain.iter().rev().enumerate() {
            if i > 0 {
                out.extend_from_slice(b"\n\nNext ");
            }
            let b = &self.blocks;
            out.extend_from_slice(&b.class_of(x).name);
            let message = self.message_text(x, line)?;
            if !message.is_empty() {
                out.extend_from_slice(b": ");
                out.extend_from_slice(&message);
            }
            // A TypeError naming the call it was given in names where it is defined after it.
            let find = |k: &[u8]| self.declared_class(k);
            let defined = message.windows(CALLED_IN.len()).any(|w| w == CALLED_IN)
                && crate::family::is_a(&find, b.class_of(x), b"typeerror");
            out.extend_from_slice(if defined {
                b" and defined in "
            } else {
                b" in "
            });
            if let Value::Str(f) = self.own_prop(x, throwables::FILE) {
                out.extend_from_slice(b.bytes(f));
            }
            out.push(b':');
            if let Value::Int(l) = self.own_prop(x, throwables::LINE) {
                out.extend_from_slice(l.to_string().as_bytes());
            }
            out.extend_from_slice(b"\nStack trace:\n");
            self.trace_text(x, out);
        }
        Ok(())
    }

    /// The file and line uncaught throwable `o` names: an empty file, as a constructor may set
    /// it, PHP's error names as `Unknown`.
    pub(super) fn uncaught_at(&self, o: ObjRef) -> (Vec<u8>, Option<i64>) {
        let b = &self.blocks;
        let file = match self.own_prop(o, throwables::FILE) {
            Value::Str(f) if !b.bytes(f).is_empty() => b.bytes(f).to_vec(),
            _ => b"Unknown".to_vec(),
        };
        let line = match self.own_prop(o, throwables::LINE) {
            Value::Int(l) => Some(l),
            _ => None,
        };
        (file, line)
    }

    /// What PHP prints for throwable `o`, uncaught, given its text, in `form`, with the file and
    /// line it was made at.
    pub(super) fn uncaught_text(&self, o: ObjRef, text: &[u8], form: Form) -> Vec<u8> {
        let (file, line) = self.uncaught_at(o);
        let line = line.map_or_else(String::new, |l| l.to_string());
        let mut out = Vec::new();
        let plain = |head: &[u8], out: &mut Vec<u8>| {
            out.extend_from_slice(head);
            out.extend_from_slice(text);
            out.extend_from_slice(b"\n  thrown in ");
            out.extend_from_slice(&file);
            out.extend_from_slice(b" on line ");
            out.extend_from_slice(line.as_bytes());
        };
        match form {
            Form::Html => {
                out.extend_from_slice(b"<br />\n<b>Fatal error</b>:  Uncaught ");
                // The message is written in `default_charset`: as UTF-8 unless it names another
                // charset PHP reads.
                let cs = &self.blocks.charset;
                let utf8 = cs.is_empty() || cs.eq_ignore_ascii_case(b"utf-8");
                match crate::strings::htmlspecialchars(text, HTML_ERRORS, cs, true) {
                    Ok(escaped) if !utf8 => out.extend_from_slice(&escaped),
                    _ => html(text, &mut out),
                }
                out.extend_from_slice(b"\n  thrown in <b>");
                out.extend_from_slice(&file);
                out.extend_from_slice(b"</b> on line <b>");
                out.extend_from_slice(line.as_bytes());
                out.extend_from_slice(b"</b><br />\n");
            }
            Form::Plain => {
                plain(b"\nFatal error: Uncaught ", &mut out);
                out.push(b'\n');
            }
            Form::Stderr => {
                plain(b"Fatal error: Uncaught ", &mut out);
                out.push(b'\n');
            }
            Form::Logged => {
                plain(b"PHP Fatal error:  Uncaught ", &mut out);
                out.push(b'\n');
            }
        }
        out
    }
}

/// The forms PHP writes an error in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    /// Shown in the page, under `html_errors`.
    Html,
    /// Shown in the page, as text.
    Plain,
    /// Shown on stderr, where `display_errors` says so and `html_errors` is off.
    Stderr,
    /// Logged, as `log_errors` logs it on stderr.
    Logged,
}
