// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! The parameters of the built-ins whp has, as PHP 8.5's errors name them, and what PHP throws
//! before a built-in runs: too few or too many arguments, or an argument its parameter does not
//! take, outside strict types.

use crate::Refusal;
use crate::block::Blocks;
use crate::value::{INT_RANGE, Numeric, Value, numeric, stringable};

/// What a parameter takes, as PHP checks it before the built-in runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Takes {
    /// Anything.
    Mixed,
    Int,
    NullInt,
    Float,
    /// `int|float`.
    Num,
    Str,
    NullStr,
    Bool,
    Array,
    /// `Countable|array`.
    Countable,
    /// The array a pointer function moves along: an object is deprecated there.
    Pointer,
    Object,
    /// `object|string`, a class's name or an object.
    ObjOrStr,
    /// An object or the name of a class.
    ObjOrClass,
    /// `Traversable|array`.
    Traversable,
    /// `RoundingMode|int`.
    Rounding,
    /// An array's key.
    Key,
}

use Takes::*;

/// A built-in's parameters, each by its name and what it takes; how many must be given; and
/// whether the last takes any number of arguments.
struct Signature {
    required: usize,
    variadic: bool,
    params: &'static [(&'static str, Takes)],
}

const fn sig(
    required: usize,
    variadic: bool,
    params: &'static [(&'static str, Takes)],
) -> Signature {
    Signature {
        required,
        variadic,
        params,
    }
}

/// The parameters of the built-in of lowercased `name`, as PHP 8.5.13 reflects them.
fn signature(name: &[u8]) -> Option<Signature> {
    Some(match name {
        b"abs" => sig(1, false, &[("num", Num)]),
        b"array_fill" => sig(3, false, &[("start_index", Int), ("count", Int), ("value", Mixed)]),
        b"array_key_exists" => sig(2, false, &[("key", Key), ("array", Array)]),
        b"array_keys" => sig(1, false, &[("array", Array), ("filter_value", Mixed), ("strict", Bool)]),
        b"array_pop" => sig(1, false, &[("array", Array)]),
        b"array_push" => sig(1, true, &[("array", Array), ("values", Mixed)]),
        b"array_reverse" => sig(1, false, &[("array", Array), ("preserve_keys", Bool)]),
        b"array_search" => sig(2, false, &[("needle", Mixed), ("haystack", Array), ("strict", Bool)]),
        b"array_shift" => sig(1, false, &[("array", Array)]),
        b"array_slice" => sig(
            2,
            false,
            &[("array", Array), ("offset", Int), ("length", NullInt), ("preserve_keys", Bool)],
        ),
        b"array_sum" => sig(1, false, &[("array", Array)]),
        b"array_unshift" => sig(1, true, &[("array", Array), ("values", Mixed)]),
        b"array_values" => sig(1, false, &[("array", Array)]),
        b"arsort" => sig(1, false, &[("array", Array), ("flags", Int)]),
        b"asort" => sig(1, false, &[("array", Array), ("flags", Int)]),
        b"boolval" => sig(1, false, &[("value", Mixed)]),
        b"ceil" => sig(1, false, &[("num", Num)]),
        b"chr" => sig(1, false, &[("codepoint", Int)]),
        b"class_exists" => sig(1, false, &[("class", Str), ("autoload", Bool)]),
        b"class_implements" => sig(1, false, &[("object_or_class", ObjOrStr), ("autoload", Bool)]),
        b"class_parents" => sig(1, false, &[("object_or_class", ObjOrStr), ("autoload", Bool)]),
        b"class_uses" => sig(1, false, &[("object_or_class", ObjOrStr), ("autoload", Bool)]),
        b"count" => sig(1, false, &[("value", Countable), ("mode", Int)]),
        b"current" => sig(1, false, &[("array", Pointer)]),
        b"end" => sig(1, false, &[("array", Pointer)]),
        b"enum_exists" => sig(1, false, &[("enum", Str), ("autoload", Bool)]),
        b"explode" => sig(2, false, &[("separator", Str), ("string", Str), ("limit", Int)]),
        b"fdiv" => sig(2, false, &[("num1", Float), ("num2", Float)]),
        b"floatval" => sig(1, false, &[("value", Mixed)]),
        b"floor" => sig(1, false, &[("num", Num)]),
        b"fmod" => sig(2, false, &[("num1", Float), ("num2", Float)]),
        b"gc_disable" | b"gc_enable" | b"gc_enabled" | b"gc_status" | b"get_declared_classes"
        | b"json_last_error" | b"json_last_error_msg" | b"pi" | b"get_called_class"
        | b"gc_collect_cycles" => sig(0, false, &[]),
        b"get_class" => sig(0, false, &[("object", Object)]),
        b"get_class_methods" => sig(1, false, &[("object_or_class", ObjOrClass)]),
        b"get_debug_type" => sig(1, false, &[("value", Mixed)]),
        b"get_object_vars" => sig(1, false, &[("object", Object)]),
        b"get_parent_class" => sig(0, false, &[("object_or_class", ObjOrClass)]),
        b"gettype" => sig(1, false, &[("value", Mixed)]),
        b"htmlspecialchars" => sig(
            1,
            false,
            &[("string", Str), ("flags", Int), ("encoding", NullStr), ("double_encode", Bool)],
        ),
        // `implode` takes its separator and its array in either order, which its checks follow.
        b"implode" => sig(1, false, &[("separator", Mixed), ("array", Mixed)]),
        b"in_array" => sig(2, false, &[("needle", Mixed), ("haystack", Array), ("strict", Bool)]),
        b"intdiv" => sig(2, false, &[("num1", Int), ("num2", Int)]),
        b"interface_exists" => sig(1, false, &[("interface", Str), ("autoload", Bool)]),
        b"intval" => sig(1, false, &[("value", Mixed), ("base", Int)]),
        b"is_a" | b"is_subclass_of" => sig(
            2,
            false,
            &[("object_or_class", Mixed), ("class", Str), ("allow_string", Bool)],
        ),
        b"is_array" | b"is_bool" | b"is_countable" | b"is_float" | b"is_int" | b"is_iterable"
        | b"is_numeric" | b"is_object" | b"is_string" => {
            sig(1, false, &[("value", Mixed)])
        }
        b"is_finite" => sig(1, false, &[("num", Float)]),
        b"json_encode" => sig(1, false, &[("value", Mixed), ("flags", Int), ("depth", Int)]),
        b"key" => sig(1, false, &[("array", Pointer)]),
        b"krsort" => sig(1, false, &[("array", Array), ("flags", Int)]),
        b"ksort" => sig(1, false, &[("array", Array), ("flags", Int)]),
        b"lcfirst" => sig(1, false, &[("string", Str)]),
        b"ltrim" => sig(1, false, &[("string", Str), ("characters", Str)]),
        // One argument alone is the array whose greatest or least value is wanted.
        b"max" | b"min" => sig(1, true, &[("value", Mixed), ("values", Mixed)]),
        b"method_exists" => sig(2, false, &[("object_or_class", ObjOrStr), ("method", Str)]),
        b"next" => sig(1, false, &[("array", Pointer)]),
        b"number_format" => sig(
            1,
            false,
            &[
                ("num", Num),
                ("decimals", Int),
                ("decimal_separator", NullStr),
                ("thousands_separator", NullStr),
            ],
        ),
        b"ord" => sig(1, false, &[("character", Str)]),
        b"pos" => sig(1, false, &[("array", Pointer)]),
        b"prev" => sig(1, false, &[("array", Pointer)]),
        b"printf" | b"sprintf" => sig(1, true, &[("format", Str), ("values", Mixed)]),
        b"print_r" => sig(1, false, &[("value", Mixed), ("return", Bool)]),
        b"property_exists" => sig(2, false, &[("object_or_class", ObjOrStr), ("property", Str)]),
        b"reset" => sig(1, false, &[("array", Pointer)]),
        b"round" => sig(1, false, &[("num", Num), ("precision", Int), ("mode", Rounding)]),
        b"rsort" => sig(1, false, &[("array", Array), ("flags", Int)]),
        b"rtrim" => sig(1, false, &[("string", Str), ("characters", Str)]),
        b"settype" => sig(2, false, &[("var", Mixed), ("type", Str)]),
        b"sort" => sig(1, false, &[("array", Array), ("flags", Int)]),
        b"spl_object_hash" => sig(1, false, &[("object", Object)]),
        b"spl_object_id" => sig(1, false, &[("object", Object)]),
        b"sqrt" => sig(1, false, &[("num", Float)]),
        b"strcmp" => sig(2, false, &[("string1", Str), ("string2", Str)]),
        b"str_contains" => sig(2, false, &[("haystack", Str), ("needle", Str)]),
        b"str_ends_with" => sig(2, false, &[("haystack", Str), ("needle", Str)]),
        b"strlen" => sig(1, false, &[("string", Str)]),
        b"str_pad" => sig(
            2,
            false,
            &[("string", Str), ("length", Int), ("pad_string", Str), ("pad_type", Int)],
        ),
        b"strpos" => sig(2, false, &[("haystack", Str), ("needle", Str), ("offset", Int)]),
        b"str_repeat" => sig(2, false, &[("string", Str), ("times", Int)]),
        b"str_starts_with" => sig(2, false, &[("haystack", Str), ("needle", Str)]),
        b"strtolower" => sig(1, false, &[("string", Str)]),
        b"strtoupper" => sig(1, false, &[("string", Str)]),
        b"strval" => sig(1, false, &[("value", Mixed)]),
        b"substr" => sig(2, false, &[("string", Str), ("offset", Int), ("length", NullInt)]),
        b"trait_exists" => sig(1, false, &[("trait", Str), ("autoload", Bool)]),
        b"trim" => sig(1, false, &[("string", Str), ("characters", Str)]),
        b"ucfirst" => sig(1, false, &[("string", Str)]),
        b"var_dump" => sig(1, true, &[("value", Mixed), ("values", Mixed)]),
        b"var_export" => sig(1, false, &[("value", Mixed), ("return", Bool)]),
        b"constant" => sig(1, false, &[("name", Str)]),
        b"defined" => sig(1, false, &[("constant_name", Str)]),
        b"define" => sig(
            2,
            false,
            &[("constant_name", Str), ("value", Mixed), ("case_insensitive", Bool)],
        ),
        b"function_exists" => sig(1, false, &[("function", Str)]),
        b"iterator_to_array" => sig(1, false, &[("iterator", Traversable), ("preserve_keys", Bool)]),
        b"iterator_count" => sig(1, false, &[("iterator", Traversable)]),
        b"sleep" => sig(1, false, &[("seconds", Int)]),
        b"usleep" => sig(1, false, &[("microseconds", Int)]),
        _ => return None,
    })
}

/// The name of a parameter of the built-in of lowercased `name`, at position `n`.
pub fn param_name(name: &[u8], n: usize) -> Option<&'static str> {
    let s = signature(name)?;
    let last = s.params.len().checked_sub(1)?;
    match s.params.get(n) {
        Some(&(p, _)) => Some(p),
        None if s.variadic => Some(s.params[last].0),
        None => None,
    }
}

/// Whether PHP's trace shows the built-in's own call when it throws: a call of `strlen`, `count`
/// or `get_class` with one argument, of `get_class` with none, and of `array_key_exists` with
/// two, PHP runs as an instruction of its own, with no call in the trace.
pub fn framed(name: &[u8], argc: usize) -> bool {
    !matches!(
        (name, argc),
        (b"strlen" | b"count" | b"get_class", 1) | (b"get_class", 0) | (b"array_key_exists", 2)
    )
}

/// What PHP throws before the built-in of lowercased `name` runs, given `args`, and the position
/// of the argument it throws at (0 for their count): too few or too many arguments, or an
/// argument its parameter does not take. None where they fit as far as PHP checks them here, and
/// where PHP prints a warning or a deprecation for an argument before, or calls an object's
/// `__toString` for one, which the built-in meets as it runs.
pub fn misfit(b: &Blocks, name: &[u8], args: &[Value], line: u32) -> Option<(usize, Refusal)> {
    let s = signature(name)?;
    let shown = String::from_utf8_lossy(name);
    let given = args.len();
    let most = s.params.len();
    if given < s.required || (!s.variadic && given > most) {
        let (how, n) = match (given < s.required, s.required == most && !s.variadic) {
            (_, true) => ("exactly", s.required),
            (true, false) => ("at least", s.required),
            (false, false) => ("at most", most),
        };
        let plural = if n == 1 { "" } else { "s" };
        let m = format!("{shown}() expects {how} {n} argument{plural}, {given} given");
        return Some((0, Refusal::throws(ARGUMENT_COUNT_ERROR, m, line)));
    }
    if name == b"implode" {
        return imploded(b, args, line);
    }
    for (n, &v) in args.iter().enumerate() {
        let (pname, mut takes) = match s.params.get(n) {
            Some(&p) => p,
            None => s.params[most - 1],
        };
        if matches!(name, b"max" | b"min") && given == 1 {
            takes = Array;
        }
        let wrong = match fit(b, v, takes) {
            Fit::Takes => continue,
            Fit::Before => return None,
            Fit::Wrong => v,
        };
        let what = given_name(b, wrong);
        let at = n + 1;
        let m = match takes {
            Key => {
                format!("Cannot access offset of type {} on array", type_of(b, wrong))
            }
            ObjOrClass => format!(
                "{shown}(): Argument #{at} (${pname}) must be an object or a valid class name, {what} given"
            ),
            t => format!(
                "{shown}(): Argument #{at} (${pname}) must be of type {}, {what} given",
                type_text(t)
            ),
        };
        return Some((n, Refusal::throws(TYPE_ERROR, m, line)));
    }
    None
}

/// The position of the first argument of `args` the built-in of lowercased `name` takes only by
/// converting it, which strict types do not: a scalar of another kind than its parameter's, an
/// int to a float aside, or null where it takes none. The first, where whp has no signature of
/// the built-in.
pub fn strict_misfit(b: &Blocks, name: &[u8], args: &[Value]) -> Option<usize> {
    use Value as V;
    let Some(s) = signature(name) else {
        return (!args.is_empty()).then_some(0);
    };
    let most = s.params.len();
    args.iter().enumerate().position(|(n, &v)| {
        let Some(&(_, takes)) = s.params.get(n).or(s.params.get(most.wrapping_sub(1))) else {
            return false;
        };
        match (takes, v) {
            (Int | NullInt | Rounding, V::Int(_)) => false,
            (NullInt | NullStr, V::Null) => false,
            (Float | Num, V::Int(_) | V::Float(_)) => false,
            (Str | NullStr, V::Str(_)) => false,
            (Bool, V::Bool(_)) => false,
            (Rounding, V::Object(_)) => false,
            (Int | NullInt | Rounding | Float | Num | Str | NullStr | Bool, _) => true,
            (t, v) => !matches!(fit(b, v, t), Fit::Takes),
        }
    })
}

/// `implode`'s checks: one argument must be the array; of two, the separator is a string, or
/// an array where the other is not one.
fn imploded(b: &Blocks, args: &[Value], line: u32) -> Option<(usize, Refusal)> {
    const ONE: &str = "implode(): If argument #1 ($separator) is of type string, argument #2 ($array) must be of type array, null given";
    let thrown = |n: usize, m: String| Some((n, Refusal::throws(TYPE_ERROR, m, line)));
    match *args {
        [Value::Array(_)] => None,
        [_] => thrown(0, ONE.to_string()),
        [Value::Array(_), Value::Array(_)] => thrown(
            0,
            "implode(): Argument #1 ($separator) must be of type string, array given".to_string(),
        ),
        [Value::Array(_), _] => None,
        [sep, arr] => {
            match sep {
                Value::Null => return None,
                Value::Float(x) if x.is_nan() => return None,
                Value::Object(o) if stringable(b, o) => return None,
                Value::Object(_) => {
                    let m = format!(
                        "implode(): Argument #1 ($separator) must be of type string, {} given",
                        given_name(b, sep)
                    );
                    return thrown(0, m);
                }
                _ => {}
            }
            match arr {
                Value::Array(_) => None,
                Value::Null => thrown(1, ONE.to_string()),
                v => thrown(
                    1,
                    format!(
                        "implode(): Argument #2 ($array) must be of type ?array, {} given",
                        given_name(b, v)
                    ),
                ),
            }
        }
        _ => None,
    }
}

/// How an argument meets its parameter: taken, met by a warning, a deprecation or a
/// `__toString` PHP runs first, or not taken.
enum Fit {
    Takes,
    Before,
    Wrong,
}

/// How `v` meets a parameter that takes `t`, outside strict types.
fn fit(b: &Blocks, v: Value, t: Takes) -> Fit {
    use Value as V;
    let class_has = |o, key: &[u8]| b.class_of(o).kin.interfaces.iter().any(|(k, _)| **k == *key);
    match (t, v) {
        (Mixed, _) => Fit::Takes,
        (NullInt | NullStr, V::Null) => Fit::Takes,
        (Int | NullInt | Rounding, V::Bool(_) | V::Int(_)) => Fit::Takes,
        (Int | NullInt | Rounding, V::Float(x)) => match x.is_finite() && INT_RANGE.contains(&x) {
            true if x.fract() == 0.0 => Fit::Takes,
            true => Fit::Before,
            false => Fit::Wrong,
        },
        (Int | NullInt | Rounding, V::Str(s)) => match numeric(b.bytes(s)) {
            Numeric::Int(_) => Fit::Takes,
            Numeric::Float(x) if x.is_finite() && INT_RANGE.contains(&x) && x.fract() == 0.0 => {
                Fit::Takes
            }
            Numeric::Float(_) => Fit::Before,
            Numeric::Leading | Numeric::No => Fit::Wrong,
        },
        (Float | Num, V::Bool(_) | V::Int(_) | V::Float(_)) => Fit::Takes,
        (Float | Num, V::Str(s)) => match numeric(b.bytes(s)) {
            Numeric::Int(_) | Numeric::Float(_) => Fit::Takes,
            Numeric::Leading | Numeric::No => Fit::Wrong,
        },
        (Str | NullStr, V::Float(x)) if x.is_nan() => Fit::Before,
        (Str | NullStr, V::Bool(_) | V::Int(_) | V::Float(_) | V::Str(_)) => Fit::Takes,
        (Str | NullStr, V::Object(o)) if stringable(b, o) => Fit::Before,
        (Bool, V::Float(x)) if x.is_nan() => Fit::Before,
        (Bool, V::Bool(_) | V::Int(_) | V::Float(_) | V::Str(_)) => Fit::Takes,
        (Int | Float | Num | Str | Bool | Rounding, V::Null) => Fit::Before,
        (Int | NullInt | Float | Num | Str | NullStr | Bool | Rounding, V::Array(_) | V::Object(_)) => {
            Fit::Wrong
        }
        (Array | Countable | Pointer | Traversable, V::Array(_)) => Fit::Takes,
        (Countable, V::Object(o)) if class_has(o, b"countable") => Fit::Takes,
        (Traversable, V::Object(o)) if class_has(o, b"traversable") => Fit::Takes,
        (Pointer, V::Object(_)) => Fit::Before,
        (Array | Countable | Pointer | Traversable, _) => Fit::Wrong,
        (Object | ObjOrStr | ObjOrClass, V::Object(_)) => Fit::Takes,
        (ObjOrStr, V::Str(_)) => Fit::Takes,
        (ObjOrClass, V::Str(_)) => Fit::Before,
        (Object | ObjOrStr | ObjOrClass, _) => Fit::Wrong,
        (Key, V::Array(_) | V::Object(_)) => Fit::Wrong,
        (Key, V::Null | V::Float(_)) => Fit::Before,
        (Key, _) => Fit::Takes,
    }
}

/// A parameter's type as PHP's errors write it.
fn type_text(t: Takes) -> &'static str {
    match t {
        Int => "int",
        NullInt => "?int",
        Float => "float",
        Num => "int|float",
        Str => "string",
        NullStr => "?string",
        Bool => "bool",
        Array | Pointer => "array",
        Countable => "Countable|array",
        Object => "object",
        ObjOrStr => "object|string",
        Traversable => "Traversable|array",
        Rounding => "RoundingMode|int",
        Mixed | ObjOrClass | Key => "mixed",
    }
}

/// A value's type as PHP's errors name what was given: an object by its class, and `true` and
/// `false` by their value.
fn given_name(b: &Blocks, v: Value) -> String {
    match v {
        Value::Bool(true) => "true".into(),
        Value::Bool(false) => "false".into(),
        v => type_of(b, v),
    }
}

/// A value's type as PHP names it in an error: an object by its class.
fn type_of(b: &Blocks, v: Value) -> String {
    match v {
        Value::Object(o) => String::from_utf8_lossy(&b.class_of(o).name).into_owned(),
        v => crate::value::type_name(v).into(),
    }
}

const ARGUMENT_COUNT_ERROR: &[u8] = b"ArgumentCountError";
const TYPE_ERROR: &[u8] = b"TypeError";
