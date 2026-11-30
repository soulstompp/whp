// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The constants PHP gives every page, with PHP's values, from `constants.txt`, which is
//! generated from the oracle (`ORACLE`) and never edited by hand. whp holds those of the base's
//! extensions; any other is refused by its name.

use std::sync::LazyLock;

use hashbrown::HashMap;

// The extensions of the base, as `get_defined_constants(true)` names them.
use crate::extensions::BASE;

/// A constant's value as PHP gives it.
#[derive(Debug, Clone, PartialEq)]
pub enum PhpValue {
    Int(i64),
    Float(f64),
    Str(Box<[u8]>),
    Bool(bool),
    Null,
    /// A stream PHP's command line opens, which whp does not have.
    Resource,
}

/// One constant of `constants.txt`.
struct Entry {
    name: Box<str>,
    ext: &'static str,
    base: bool,
    /// Its value on PHP's command line, and on its server; none where that one has none.
    cli: Option<PhpValue>,
    server: Option<PhpValue>,
    deprecated: bool,
}

/// Every constant PHP has, by its name.
static TABLE: LazyLock<HashMap<&'static [u8], Entry>> = LazyLock::new(|| {
    let mut t = HashMap::new();
    for line in include_str!("../constants.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let mut f = line.split('\t');
        let (Some(ext), Some(name), Some(cli), Some(server), Some(deprecated)) =
            (f.next(), f.next(), f.next(), f.next(), f.next())
        else {
            panic!("constants.txt: a line of other than five fields: {line}");
        };
        let entry = Entry {
            name: name.into(),
            ext,
            base: BASE.contains(&ext),
            cli: value(cli),
            server: value(server),
            deprecated: deprecated == "deprecated",
        };
        let key: &'static [u8] = name.as_bytes();
        t.insert(key, entry);
    }
    t
});

/// A value as `constants.txt` writes it, none for `-`.
fn value(s: &str) -> Option<PhpValue> {
    let (kind, v) = s.split_once(':').unwrap_or((s, ""));
    let read = match kind {
        "-" => return None,
        "i" => v.parse().ok().map(PhpValue::Int),
        "d" => u64::from_str_radix(v, 16)
            .ok()
            .map(|bits| PhpValue::Float(f64::from_bits(bits))),
        "s" => hex(v).map(|b| PhpValue::Str(b.into())),
        "b" => Some(PhpValue::Bool(v == "1")),
        "n" => Some(PhpValue::Null),
        "r" => Some(PhpValue::Resource),
        _ => None,
    };
    match read {
        Some(v) => Some(v),
        None => panic!("constants.txt: a value whp cannot read: {s}"),
    }
}

/// The bytes hex digits write.
fn hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// Why whp refuses constant `e`, read where `served` says which of PHP's to follow.
fn refused(e: &Entry, served: bool) -> Option<String> {
    if !e.base {
        return Some(crate::extensions::lacking(
            &format!("the constant {}", e.name),
            e.ext,
        ));
    }
    if matches!(&*e.name, "PHP_EXTENSION_DIR" | "PEAR_EXTENSION_DIR") {
        return Some(format!(
            "the constant {}: whp has no directory of extensions; its plugins are compiled in",
            e.name
        ));
    }
    if e.deprecated && php_deprecation(e.name.as_bytes()).is_none() {
        return Some(format!("the constant {}, which PHP 8.5 deprecates", e.name));
    }
    let v = if served { &e.server } else { &e.cli };
    (*v == Some(PhpValue::Resource)).then(|| format!("the constant {}, a resource", e.name))
}

/// The deprecation PHP raises reading the constant `name`, where whp raises it.
pub fn php_deprecation(name: &[u8]) -> Option<&'static str> {
    Some(match name {
        b"ASSERT_ACTIVE" => {
            "Constant ASSERT_ACTIVE is deprecated since 8.3, as assert_options() is deprecated"
        }
        b"ASSERT_CALLBACK" => {
            "Constant ASSERT_CALLBACK is deprecated since 8.3, as assert_options() is deprecated"
        }
        b"ASSERT_BAIL" => {
            "Constant ASSERT_BAIL is deprecated since 8.3, as assert_options() is deprecated"
        }
        b"ASSERT_WARNING" => {
            "Constant ASSERT_WARNING is deprecated since 8.3, as assert_options() is deprecated"
        }
        b"ASSERT_EXCEPTION" => {
            "Constant ASSERT_EXCEPTION is deprecated since 8.3, as assert_options() is deprecated"
        }
        _ => return None,
    })
}

/// The constant PHP has by exactly `name`, on its server where `served`, else on its command
/// line: its value, or why whp refuses it. None where PHP has none by that name there.
pub fn php_constant(name: &[u8], served: bool) -> Option<Result<&'static PhpValue, String>> {
    let e = TABLE.get(name)?;
    let v = if served { &e.server } else { &e.cli };
    let v = v.as_ref()?;
    Some(match refused(e, served) {
        Some(why) => Err(why),
        None => Ok(v),
    })
}

/// Whether PHP has a constant by exactly `name`, on its server where `served`: a constant whp
/// refuses to read counts, one outside the base is refused by its name.
pub fn php_defines(name: &[u8], served: bool) -> Result<bool, String> {
    let Some(e) = TABLE.get(name) else {
        return Ok(false);
    };
    if !e.base {
        return Err(crate::extensions::lacking(
            &format!("the constant {}", e.name),
            e.ext,
        ));
    }
    Ok(if served {
        e.server.is_some()
    } else {
        e.cli.is_some()
    })
}

/// Whether PHP has a constant by exactly `name` of an extension whp lacks, which whp's own
/// truth then has no constant of.
pub fn php_lacks(name: &[u8]) -> bool {
    TABLE.get(name).is_some_and(|e| !e.base)
}

/// Why whp refuses the constant PHP has by exactly `name` wherever it is read, if it does: one
/// outside the base, or one PHP deprecates.
pub fn php_refuses(name: &[u8]) -> Option<String> {
    let e = TABLE.get(name)?;
    if e.base && !e.deprecated {
        return None;
    }
    refused(e, false)
}

/// The value of the constant PHP has by exactly `name` where it gives the same on its command
/// line and on its server and whp reads it: what a page may be compiled with.
pub fn php_folds(name: &[u8]) -> Option<&'static PhpValue> {
    let e = TABLE.get(name)?;
    // A deprecated constant is read where it runs, which raises its deprecation.
    if e.deprecated || refused(e, false).is_some() || refused(e, true).is_some() {
        return None;
    }
    match (&e.cli, &e.server) {
        (Some(c), Some(s)) if same(c, s) => Some(c),
        _ => None,
    }
}

/// Whether two values are one, a float by its bits.
fn same(a: &PhpValue, b: &PhpValue) -> bool {
    match (a, b) {
        (PhpValue::Float(x), PhpValue::Float(y)) => x.to_bits() == y.to_bits(),
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_php_s() {
        assert_eq!(
            php_constant(b"E_ALL", false),
            Some(Ok(&PhpValue::Int(30719)))
        );
        assert_eq!(
            php_folds(b"PHP_EOL"),
            Some(&PhpValue::Str(b"\n".as_slice().into()))
        );
        assert_eq!(
            php_folds(b"PHP_FLOAT_EPSILON"),
            Some(&PhpValue::Float(f64::EPSILON))
        );
        assert_eq!(php_folds(b"PHP_SAPI"), None);
        assert_eq!(
            php_constant(b"PHP_SAPI", true),
            Some(Ok(&PhpValue::Str(b"cli-server".as_slice().into())))
        );
        assert_eq!(php_constant(b"STDIN", true), None);
        assert_eq!(
            php_constant(b"STDIN", false),
            Some(Err("the constant STDIN, a resource".into()))
        );
        assert_eq!(
            php_refuses(b"CURLOPT_URL").as_deref(),
            Some("the constant CURLOPT_URL: the extension curl is not in whp")
        );
        assert_eq!(
            php_refuses(b"E_STRICT"),
            Some("the constant E_STRICT, which PHP 8.5 deprecates".into())
        );
        assert_eq!(php_defines(b"E_STRICT", false), Ok(true));
        assert_eq!(php_constant(b"php_eol", false), None);
    }
}
