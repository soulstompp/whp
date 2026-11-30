// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's throwables: `Throwable`, `Exception`, `Error` and the classes PHP derives from them,
//! written as a page of PHP that every request has. Where PHP's own code does what a page cannot
//! write, the page calls one of whp's own steps ([`Intrinsic`]), which only this page may name. A
//! class a page declares extends them as it extends one of its own. PHP's own classes that hold
//! state of whp's own are the base's (`crate::base`).

use std::sync::LazyLock;

use crate::compile::{Class, Page, compile_prelude};

/// The page of PHP's throwables, and of PHP's own classes that hold nothing of whp's beside them:
/// the random extension's throwables and enum, `RoundingMode`, and `SensitiveParameterValue`,
/// which stands in a trace for an argument PHP hides and shows nothing of it.
const SOURCE: &str = r#"<?php
namespace {
interface Throwable extends Stringable {}
class Exception implements Stringable, Throwable {
    protected $message = "";
    private string $string = "";
    protected $code = 0;
    protected string $file = "";
    protected int $line = 0;
    private array $trace = [];
    private ?Throwable $previous = null;
    public function __construct($message = "", $code = 0, $previous = null) {
        $given = __whp_argc();
        $message = __whp_string($message, 1);
        $code = __whp_int($code, 2);
        $previous = __whp_previous($previous, 3);
        if ($given > 0) {
            $this->message = $message;
        }
        if ($code !== 0) {
            $this->code = $code;
        }
        if ($previous !== null) {
            $this->previous = $previous;
        }
    }
    public function __wakeup() {}
    final public function getMessage() { return __whp_message(); }
    final public function getCode() { return $this->code; }
    final public function getFile() { return $this->file; }
    final public function getLine() { return $this->line; }
    final public function getTrace() { return $this->trace; }
    final public function getPrevious() { return $this->previous; }
    final public function getTraceAsString() { return __whp_trace_text(); }
    public function __toString() { return __whp_text(); }
}
class Error implements Stringable, Throwable {
    protected $message = "";
    private string $string = "";
    protected $code = 0;
    protected string $file = "";
    protected int $line = 0;
    private array $trace = [];
    private ?Throwable $previous = null;
    public function __construct($message = "", $code = 0, $previous = null) {
        $given = __whp_argc();
        $message = __whp_string($message, 1);
        $code = __whp_int($code, 2);
        $previous = __whp_previous($previous, 3);
        if ($given > 0) {
            $this->message = $message;
        }
        if ($code !== 0) {
            $this->code = $code;
        }
        if ($previous !== null) {
            $this->previous = $previous;
        }
    }
    public function __wakeup() {}
    final public function getMessage() { return __whp_message(); }
    final public function getCode() { return $this->code; }
    final public function getFile() { return $this->file; }
    final public function getLine() { return $this->line; }
    final public function getTrace() { return $this->trace; }
    final public function getPrevious() { return $this->previous; }
    final public function getTraceAsString() { return __whp_trace_text(); }
    public function __toString() { return __whp_text(); }
}
class ErrorException extends Exception {
    protected int $severity = 1;
    public function __construct($message = "", $code = 0, $severity = 1, $filename = null, $line = null, $previous = null) {
        $given = __whp_argc();
        $message = __whp_string($message, 1);
        $code = __whp_int($code, 2);
        $severity = __whp_int($severity, 3);
        $filename = __whp_nullable_string($filename, 4);
        $line = __whp_nullable_int($line, 5);
        $previous = __whp_previous($previous, 6);
        if ($given > 0) {
            $this->message = $message;
        }
        if ($code !== 0) {
            $this->code = $code;
        }
        $this->severity = $severity;
        if ($filename !== null) {
            $this->file = $filename;
            $this->line = 0;
        }
        if ($line !== null) {
            $this->line = $line;
        }
        if ($previous !== null) {
            __whp_set_previous($previous);
        }
    }
    final public function getSeverity() { return $this->severity; }
}
class LogicException extends Exception {}
class BadFunctionCallException extends LogicException {}
class BadMethodCallException extends BadFunctionCallException {}
class DomainException extends LogicException {}
class InvalidArgumentException extends LogicException {}
class LengthException extends LogicException {}
class OutOfRangeException extends LogicException {}
class RuntimeException extends Exception {}
class OutOfBoundsException extends RuntimeException {}
class OverflowException extends RuntimeException {}
class RangeException extends RuntimeException {}
class UnderflowException extends RuntimeException {}
class UnexpectedValueException extends RuntimeException {}
class JsonException extends Exception {}
class ClosedGeneratorException extends Exception {}
class TypeError extends Error {}
class ArgumentCountError extends TypeError {}
class ValueError extends Error {}
class ArithmeticError extends Error {}
class DivisionByZeroError extends ArithmeticError {}
class UnhandledMatchError extends Error {}
class AssertionError extends Error {}
enum RoundingMode {
    case HalfAwayFromZero;
    case HalfTowardsZero;
    case HalfEven;
    case HalfOdd;
    case TowardsZero;
    case AwayFromZero;
    case NegativeInfinity;
    case PositiveInfinity;
}
final readonly class SensitiveParameterValue {
    public function __construct($value = null) { __whp_hidden(); }
    public function getValue() { return __whp_hidden(); }
}
}
namespace Random {
class RandomError extends \Error {}
class BrokenRandomEngineError extends RandomError {}
class RandomException extends \Exception {}
enum IntervalBoundary {
    case ClosedOpen;
    case ClosedClosed;
    case OpenClosed;
    case OpenOpen;
}
}
"#;

/// One of whp's own steps that the page of throwables calls by name: each takes one value and
/// gives one, as PHP's own code would; a conversion also takes its parameter's position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intrinsic {
    /// A `string` parameter's argument, converted as PHP converts it outside strict types.
    Str,
    /// An `int` parameter's.
    Int,
    /// A `?string` parameter's.
    NullableStr,
    /// A `?int` parameter's.
    NullableInt,
    /// A `?Throwable` parameter's.
    Previous,
    /// A throwable's trace as text.
    TraceText,
    /// A throwable as text, with its trace and the throwables before it.
    Text,
    /// A throwable's message, as text.
    Message,
    /// How many arguments the call running was given.
    Argc,
    /// The value a `SensitiveParameterValue` hides, which whp does not keep: refused.
    Hidden,
    /// The previous throwable of the running method's object set: one of the root's own
    /// properties, which a class below it cannot reach.
    SetPrevious,
}

impl Intrinsic {
    /// The step a call in the page of throwables names, by its lowercased name.
    pub fn named(key: &[u8]) -> Option<Self> {
        Some(match key {
            b"__whp_string" => Intrinsic::Str,
            b"__whp_int" => Intrinsic::Int,
            b"__whp_nullable_string" => Intrinsic::NullableStr,
            b"__whp_nullable_int" => Intrinsic::NullableInt,
            b"__whp_previous" => Intrinsic::Previous,
            b"__whp_trace_text" => Intrinsic::TraceText,
            b"__whp_text" => Intrinsic::Text,
            b"__whp_message" => Intrinsic::Message,
            b"__whp_argc" => Intrinsic::Argc,
            b"__whp_hidden" => Intrinsic::Hidden,
            b"__whp_set_previous" => Intrinsic::SetPrevious,
            _ => return None,
        })
    }

    /// How many arguments it takes.
    pub fn argc(self) -> usize {
        match self {
            Intrinsic::TraceText
            | Intrinsic::Text
            | Intrinsic::Message
            | Intrinsic::Argc
            | Intrinsic::Hidden => 0,
            Intrinsic::SetPrevious => 1,
            _ => 2,
        }
    }
}

static PAGE: LazyLock<Page> = LazyLock::new(|| {
    compile_prelude(SOURCE.as_bytes()).unwrap_or_else(|r| panic!("PHP's throwables: {r}"))
});

/// The page of PHP's throwables, compiled at its first use.
pub fn page() -> &'static Page {
    &PAGE
}

/// The throwable class a lowercased name names, if it is one of PHP's that whp has.
pub fn class(key: &[u8]) -> Option<&'static Class> {
    page().classes.iter().find(|c| *c.key == *key)
}

/// The place among the page's classes of the throwable class a lowercased name names.
pub fn class_at(key: &[u8]) -> Option<usize> {
    page().classes.iter().position(|c| *c.key == *key)
}

/// Whether `class` is one of the page of throwables' own.
pub fn is_own(class: &Class) -> bool {
    page().classes.iter().any(|c| std::ptr::eq(c, class))
}

/// The parameters PHP hides in a trace, as `sensitive.txt` lists them: the function or
/// `class::method` lowercased, and the parameter's position.
static SENSITIVE: LazyLock<Vec<(&'static [u8], usize)>> = LazyLock::new(|| {
    include_str!("sensitive.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let (name, at) = l.split_once('\t').expect("a name and a position");
            (name.as_bytes(), at.parse().expect("a position"))
        })
        .collect()
});

/// Whether PHP hides the argument at position `at` of a call to its function or method `name`,
/// lowercased (`class::method` for a method), showing a `SensitiveParameterValue` in its place.
pub fn sensitive(name: &[u8], at: usize) -> bool {
    SENSITIVE.iter().any(|&(n, p)| n == name && p == at)
}

/// Whether objects of `class` are throwables.
pub fn is_throwable(class: &Class) -> bool {
    class
        .kin
        .interfaces
        .iter()
        .any(|(k, _)| **k == *b"throwable")
}

/// The places of a throwable's message, and of the properties PHP fills itself: its file, its
/// line, its trace and the throwable before it. Every throwable has its root's properties first,
/// in this order.
pub const MESSAGE: u32 = 0;
/// The place of the text PHP's own `__toString` keeps of the throwable it last wrote.
pub const STRING: u32 = 1;
pub const CODE: u32 = 2;
pub const FILE: u32 = 3;
pub const LINE: u32 = 4;
pub const TRACE: u32 = 5;
pub const PREVIOUS: u32 = 6;
