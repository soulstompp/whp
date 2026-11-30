// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Which of the base's settings whp honours, which it never reads, and which it refuses away from
//! PHP's default; and what a value means to a setting, so that a value spelled otherwise than
//! PHP's default but meaning the same is taken.

use super::order::{RUN_FORCES, Way};
use super::table::{Reading, Setting, quantity};

/// How whp stands to one of the base's settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// whp reads it as PHP does, wherever whp runs what reads it.
    Honoured,
    /// whp runs nothing that reads it, so any value is taken and reported as given.
    Unread,
    /// whp runs something that reads it and does not yet read it as PHP does: any value that
    /// means other than PHP's default is refused by name.
    Refused,
}

/// The settings whp runs something that reads, and does not yet honour.
const REFUSED: &[&str] = &[
    "arg_separator.input",
    "assert.bail",
    "assert.callback",
    "max_multipart_body_parts",
    "memory_hard_limit_percent",
    "output_handler",
    "register_argc_argv",
    "sys_temp_dir",
    "upload_tmp_dir",
    "xmlrpc_errors",
    "zend.enable_gc",
    "zend.max_allowed_stack_size",
    "zend.multibyte",
    "zend.reserved_stack_size",
    "opcache.enable",
    "opcache.enable_cli",
    "opcache.file_update_protection",
    "opcache.optimization_level",
    "opcache.preload",
];

/// The settings whp reads as PHP does wherever it runs what reads them. A value PHP's answer to
/// was not read, or a change while a page runs that whp does not follow (`precision`,
/// `open_basedir`), is refused where it is given.
const HONOURED: &[&str] = &[
    "allow_url_include",
    "assert.active",
    "assert.exception",
    "assert.warning",
    "auto_append_file",
    "auto_globals_jit",
    "auto_prepend_file",
    "default_charset",
    "default_mimetype",
    "disable_functions",
    "display_errors",
    "display_startup_errors",
    "enable_post_data_reading",
    "error_append_string",
    "error_log",
    "error_prepend_string",
    "error_reporting",
    "fatal_error_backtraces",
    "file_uploads",
    "html_errors",
    "ignore_repeated_errors",
    "ignore_repeated_source",
    "implicit_flush",
    "include_path",
    "log_errors",
    "max_execution_time",
    "max_file_uploads",
    "max_input_nesting_level",
    "max_input_time",
    "max_input_vars",
    "max_memory_limit",
    "memory_limit",
    "open_basedir",
    "output_buffering",
    "post_max_size",
    "precision",
    "request_order",
    "serialize_precision",
    "short_open_tag",
    "upload_max_filesize",
    "variables_order",
    "zend.assertions",
    "zend.exception_ignore_args",
    "zend.exception_string_param_max_len",
];

/// The `assert.*` settings, which PHP 8.5 deprecates, in the order PHP raises their deprecations
/// at startup.
pub(crate) const ASSERT_SETTINGS: [&str; 5] = [
    "assert.active",
    "assert.bail",
    "assert.warning",
    "assert.callback",
    "assert.exception",
];

/// Whether PHP deprecates `value` given to the setting `name`: an `assert.*` setting given a
/// value that means other than its default.
pub(crate) fn assert_deprecated(name: &str, value: &[u8]) -> bool {
    match name {
        "assert.active" | "assert.warning" | "assert.exception" => !on(value),
        "assert.bail" => on(value),
        "assert.callback" => !value.is_empty(),
        _ => false,
    }
}

/// How whp stands to the base's setting `name`.
pub(crate) fn kind_of(name: &str) -> Kind {
    if HONOURED.contains(&name) {
        Kind::Honoured
    } else if REFUSED.contains(&name) {
        Kind::Refused
    } else {
        Kind::Unread
    }
}

/// `E_ALL`, every level PHP reports.
pub(crate) const E_ALL: i64 = 30719;

/// `E_ERROR`, the level of a fatal error, an uncaught throwable among them.
pub(crate) const E_ERROR: i64 = 1;

/// `text` read as C's `strtol` reads it in base 10: blanks, a sign, the digits there are, and 0
/// where there are none; held at the ends of the range past them.
pub(crate) fn leading_int(text: &[u8]) -> i64 {
    let mut s = text;
    while let [c, rest @ ..] = s
        && matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\x0b' | b'\x0c')
    {
        s = rest;
    }
    let negative = s.first() == Some(&b'-');
    if matches!(s.first(), Some(b'-' | b'+')) {
        s = &s[1..];
    }
    let mut n: i64 = 0;
    for d in s.iter().take_while(|c| c.is_ascii_digit()) {
        let d = i64::from(d - b'0');
        n = if negative {
            n.saturating_mul(10).saturating_sub(d)
        } else {
            n.saturating_mul(10).saturating_add(d)
        };
    }
    n
}

/// `text` as PHP reads a boolean setting: `on`, `yes` or `true` in any case, or a whole number
/// other than 0.
pub(crate) fn on(text: &[u8]) -> bool {
    let lower = text.to_ascii_lowercase();
    matches!(lower.as_slice(), b"on" | b"yes" | b"true") || leading_int(text) != 0
}

/// What a value means to a setting, compared with another's.
#[derive(Debug, PartialEq)]
enum Meaning {
    Int(i64),
    Float(f64),
    Bytes(Vec<u8>),
}

/// What `value` means to the setting `s`: `None` is a setting with no value.
fn meaning(s: &Setting, value: Option<&[u8]>) -> Meaning {
    let v = value.unwrap_or_default();
    match s.name() {
        "error_reporting" => Meaning::Int(match value {
            None => E_ALL,
            Some(v) => leading_int(v) & E_ALL,
        }),
        "display_errors" => Meaning::Int(match v.to_ascii_lowercase().as_slice() {
            b"on" | b"yes" | b"true" | b"stdout" => 1,
            b"stderr" => 2,
            _ => leading_int(v),
        }),
        "default_charset" => Meaning::Bytes(v.to_ascii_lowercase()),
        _ => match s.reading() {
            Reading::Boolean => Meaning::Int(i64::from(on(v))),
            Reading::Integer => Meaning::Int(leading_int(v)),
            Reading::Quantity => match quantity(v) {
                Some(n) => Meaning::Int(n),
                None => Meaning::Bytes(v.to_vec()),
            },
            Reading::Float => match std::str::from_utf8(v)
                .ok()
                .and_then(|t| t.trim().parse().ok())
            {
                Some(f) => Meaning::Float(f),
                None => Meaning::Bytes(v.to_vec()),
            },
            Reading::List | Reading::Text => Meaning::Bytes(v.to_vec()),
        },
    }
}

/// The value `s` starts with under `way` when no file or flag gives it one: the command line
/// forces five over PHP's own defaults.
pub(crate) fn way_default(s: &'static Setting, way: Way) -> Option<&'static [u8]> {
    if way == Way::Run
        && let Some((_, v)) = RUN_FORCES.iter().find(|(n, _)| *n == s.name().as_bytes())
    {
        return Some(v);
    }
    s.default()
}

/// Whether `value` means to `s` what PHP's default under `way` means: PHP takes such a value as
/// it takes its default, however it is spelled.
pub(crate) fn means_default(s: &'static Setting, way: Way, value: Option<&[u8]>) -> bool {
    meaning(s, value) == meaning(s, way_default(s, way))
}

/// What whp refuses `s` holding `value` as, under `way`: where whp does not honour `s` yet and
/// `value` means other than PHP's default.
pub(crate) fn refused(s: &'static Setting, way: Way, value: Option<&[u8]>) -> Option<String> {
    if kind_of(s.name()) != Kind::Refused || means_default(s, way, value) {
        return None;
    }
    Some(format!(
        "the setting {} = {:?}, which whp does not honour yet",
        s.name(),
        String::from_utf8_lossy(value.unwrap_or_default())
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ini::{setting, settings};

    #[test]
    fn every_kind_names_a_setting_of_the_base() {
        for name in REFUSED.iter().chain(HONOURED) {
            assert!(setting(name.as_bytes()).is_some(), "{name}");
        }
        assert_eq!(settings().len(), 174);
    }

    #[test]
    fn a_value_is_compared_by_what_it_means() {
        let s = |n: &str| setting(n.as_bytes()).unwrap();
        let same = |n: &str, v: &str, way| means_default(s(n), way, Some(v.as_bytes()));
        assert!(same("memory_limit", "128m", Way::Run));
        assert!(same("memory_limit", "134217728", Way::Run));
        assert!(!same("memory_limit", "64M", Way::Run));
        assert!(same("display_errors", "On", Way::Run));
        assert!(same("display_errors", "stdout", Way::Run));
        assert!(!same("display_errors", "", Way::Run));
        assert!(same("html_errors", "", Way::Run));
        assert!(!same("html_errors", "", Way::Serve));
        assert!(same("short_open_tag", "yes", Way::Run));
        assert!(!same("short_open_tag", "", Way::Run));
        assert!(same("precision", "014", Way::Run));
        assert!(same("error_reporting", "-1", Way::Run));
        assert!(same("error_reporting", "30719", Way::Run));
        assert!(!same("error_reporting", "", Way::Run));
        assert!(!same("error_reporting", "E_ALL", Way::Run));
        assert!(same("default_charset", "utf-8", Way::Serve));
        assert!(same("include_path", ".:/usr/local/lib/php", Way::Run));
        assert!(same("error_reporting", "", Way::Run) == same("error_reporting", "0", Way::Run));
        // A setting whp does not honour yet is refused only away from PHP's default; one it
        // honours or never reads, at every value.
        assert!(refused(s("max_multipart_body_parts"), Way::Run, Some(b"-1")).is_none());
        assert!(refused(s("max_multipart_body_parts"), Way::Run, Some(b"60")).is_some());
        assert!(refused(s("max_input_time"), Way::Serve, Some(b"60")).is_none());
        assert!(refused(s("memory_limit"), Way::Run, Some(b"64M")).is_none());
        assert!(refused(s("precision"), Way::Run, Some(b"4")).is_none());
        assert!(refused(s("display_errors"), Way::Run, Some(b"0")).is_none());
        assert!(refused(s("date.timezone"), Way::Run, Some(b"Europe/Lisbon")).is_none());
        assert!(refused(s("auto_prepend_file"), Way::Run, Some(b"")).is_none());
        assert!(refused(s("error_reporting"), Way::Run, None).is_none());
        assert_eq!(leading_int(b" -12x"), -12);
        assert_eq!(leading_int(b"abc"), 0);
        assert_eq!(leading_int(b"99999999999999999999"), i64::MAX);
    }
}
