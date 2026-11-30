// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The settings of one process: what its files and flags gave it, checked once at startup, and
//! read by every request it runs. A request's own changes are its own and go with it; nothing a
//! page sets reaches the process.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use super::kinds::{means_default, refused};
use super::order::{Files, Host, Startup, Way, given_at, start};
use super::read::Config;
use super::table::{Access, Answer, Setting, quantity, settings};
use crate::Refusal;

/// The directives PHP no longer has that stop it at startup where they are given on, read off
/// the oracle.
const REMOVED: [&str; 12] = [
    "allow_call_time_pass_reference",
    "asp_tags",
    "define_syslog_variables",
    "highlight.bg",
    "magic_quotes_gpc",
    "magic_quotes_runtime",
    "magic_quotes_sybase",
    "register_globals",
    "register_long_arrays",
    "safe_mode",
    "safe_mode_gid",
    "zend.ze1_compatibility_mode",
];

/// The settings a process runs its requests with.
#[derive(Debug)]
pub struct Process {
    way: Way,
    values: Vec<Option<Vec<u8>>>,
    loaded: Option<Vec<u8>>,
    scanned: Vec<Vec<u8>>,
    config: Config,
    /// The functions `disable_functions` names, as written: gone for the process.
    disabled: HashSet<Vec<u8>>,
    /// The settings given a value PHP deprecates at startup, in the order PHP raises them.
    deprecated: Vec<&'static str>,
    /// The warnings PHP raises as the process starts, each its text.
    startup: Vec<Vec<u8>>,
}

impl Process {
    /// The settings `startup` gave a process running pages `way`; a setting whp does not honour
    /// yet, given a value that means other than PHP's default, is refused by name, where its
    /// file or `-d` gave it.
    pub fn new(startup: Startup, way: Way) -> Result<Process, Refusal> {
        let mut values = Vec::with_capacity(startup.settings.len());
        for (s, value) in startup.settings {
            if let Some(why) = refused(s, way, value.as_deref()) {
                return Err(given_at(
                    Refusal::at(why, 0),
                    &startup.config,
                    s.name().as_bytes(),
                ));
            }
            values.push(value);
        }
        // A directive PHP no longer has, given on, stops PHP before it starts.
        for name in REMOVED {
            if let Some(super::read::Cfg::Value(v)) = startup.config.get(name.as_bytes())
                && !matches!(&v[..], b"" | b"0")
            {
                let why = format!(
                    "the setting {name} = {:?}, a directive PHP no longer has, which stops PHP at \
                     startup",
                    String::from_utf8_lossy(v)
                );
                return Err(given_at(
                    Refusal::at(why, 0),
                    &startup.config,
                    name.as_bytes(),
                ));
            }
        }
        // PHP's server raises them once, as it starts, where no page sees them.
        if way == Way::Serve
            && let Some(name) = startup.deprecated.first()
        {
            let why = format!("the setting {name}, which PHP's server deprecates as it starts");
            return Err(given_at(
                Refusal::at(why, 0),
                &startup.config,
                name.as_bytes(),
            ));
        }
        let mut process = Process {
            way,
            values,
            loaded: startup.loaded,
            scanned: startup.scanned,
            config: startup.config,
            disabled: HashSet::new(),
            deprecated: startup.deprecated,
            startup: Vec::new(),
        };
        // The names a comma or a space parts, each as written: one in another case than a
        // function's own disables nothing. `exit` and `die` cannot be disabled, and PHP warns of
        // each at startup, naming the list from that name on.
        let list = process
            .get(b"disable_functions")
            .unwrap_or_default()
            .to_vec();
        let mut at = 0;
        for name in list.split(|&b| matches!(b, b',' | b' ')) {
            if matches!(name, b"exit" | b"die") {
                let warned = [&b"Cannot disable function "[..], &list[at..], b"()"].concat();
                process.startup.push(warned);
            } else if !name.is_empty() {
                process.disabled.insert(name.to_vec());
            }
            at += name.len() + 1;
        }
        if way == Way::Serve && !process.startup.is_empty() {
            let why = "disable_functions naming exit or die, which PHP's server warns of on its \
                       console at startup";
            return Err(given_at(
                Refusal::at(why, 0),
                &process.config,
                b"disable_functions",
            ));
        }
        if let Some((name, why)) = process.memory_warns() {
            return Err(given_at(
                Refusal::at(why, 0),
                &process.config,
                name.as_bytes(),
            ));
        }
        Ok(process)
    }

    /// Where PHP warns at startup about `memory_limit` or `max_memory_limit`, and keeps another
    /// value than the one given: the setting and what whp refuses it as.
    fn memory_warns(&self) -> Option<(&'static str, String)> {
        let warns = |name: &'static str, v: &[u8], why: &str| {
            Some((
                name,
                format!(
                    "the setting {name} = {:?}, {why}, which PHP warns about at startup",
                    String::from_utf8_lossy(v)
                ),
            ))
        };
        let chunk = crate::block::CHUNK as i64;
        let limit = self.get(b"memory_limit").unwrap_or_default();
        let l = match quantity(limit) {
            None => return warns("memory_limit", limit, "a quantity PHP does not read"),
            Some(-1) => -1,
            Some(n) if n < 0 => return warns("memory_limit", limit, "a quantity out of range"),
            Some(n) if n < chunk => {
                return warns("memory_limit", limit, "below the memory PHP has in use");
            }
            Some(n) => n,
        };
        let most = self.get(b"max_memory_limit").unwrap_or_default();
        match quantity(most) {
            None => warns("max_memory_limit", most, "a quantity PHP does not read"),
            Some(-1) => None,
            Some(m) if m < chunk => {
                warns("max_memory_limit", most, "below the memory PHP has in use")
            }
            Some(m) if l == -1 || l > m => warns("memory_limit", limit, "past max_memory_limit"),
            Some(_) => None,
        }
    }

    /// The settings given a value PHP deprecates at startup, in the order PHP raises them.
    pub fn deprecated(&self) -> &[&'static str] {
        &self.deprecated
    }

    /// Whether `disable_functions` names the function of the lowercased name `key`.
    pub fn disabled(&self, key: &[u8]) -> bool {
        self.disabled.contains(key)
    }

    /// The warnings PHP raises as the process starts, in their order: in no file, before the
    /// first request.
    pub fn startup_warnings(&self) -> &[Vec<u8>] {
        &self.startup
    }

    /// The settings of a process given no file and no flag, as PHP starts with no php.ini.
    pub fn of_php(way: Way) -> &'static Process {
        static RUN: OnceLock<Process> = OnceLock::new();
        static SERVE: OnceLock<Process> = OnceLock::new();
        let cell = match way {
            Way::Run => &RUN,
            Way::Serve => &SERVE,
        };
        cell.get_or_init(|| {
            let host = Host {
                way,
                cwd: b"/",
                c: None,
                n: true,
                d: &[],
                env: &|_| None,
            };
            let startup = start(&host, &Nothing).expect("PHP's own defaults");
            Process::new(startup, way).expect("PHP's own defaults")
        })
    }

    /// The way the process runs its pages.
    pub fn way(&self) -> Way {
        self.way
    }

    /// The value the process gives the base's setting at `i` among [`settings`].
    pub(crate) fn value(&self, i: usize) -> Option<&[u8]> {
        self.values[i].as_deref()
    }

    /// The value the process gives the base's setting `name`.
    pub fn get(&self, name: &[u8]) -> Option<&[u8]> {
        let i = super::table::index_of(name).expect("a setting of the base");
        self.value(i)
    }

    /// The base's setting `name` read as PHP reads a boolean setting.
    pub fn on(&self, name: &[u8]) -> bool {
        super::kinds::on(self.get(name).unwrap_or_default())
    }

    /// The base's setting `name` read as PHP reads a number setting, as C's `strtol` reads it.
    pub fn int(&self, name: &[u8]) -> i64 {
        super::kinds::leading_int(self.get(name).unwrap_or_default())
    }

    /// The base's setting `name` read as PHP reads a quantity, `K`, `M` or `G` after it; none
    /// where it reads as none.
    pub fn quantity(&self, name: &[u8]) -> Option<i64> {
        quantity(self.get(name).unwrap_or_default())
    }

    /// What the files and flags gave each name, as `get_cfg_var` reads it.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// The php.ini read, as `php_ini_loaded_file` names it.
    pub fn loaded(&self) -> Option<&[u8]> {
        self.loaded.as_deref()
    }

    /// The scanned files read, as `php_ini_scanned_files` lists them.
    pub fn scanned(&self) -> &[Vec<u8>] {
        &self.scanned
    }
}

/// No file at all.
struct Nothing;

impl Files for Nothing {
    fn read(&self, _: &[u8]) -> Option<Vec<u8>> {
        None
    }
    fn is_dir(&self, _: &[u8]) -> bool {
        false
    }
    fn files_in(&self, _: &[u8]) -> Vec<Vec<u8>> {
        Vec::new()
    }
    fn real(&self, _: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

/// What PHP answers `ini_set` of a base setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetAnswer {
    /// It takes the value, and returns the one before.
    Takes,
    /// It returns `false`, silently, and keeps the value it had.
    False,
    /// It prints a warning.
    Warns,
    /// An answer whp has not read off the oracle.
    Unread,
}

/// What PHP answers `ini_set` of `s` to `value` where it holds `current`, under `way`.
pub(crate) fn set_answer(
    s: &'static Setting,
    way: Way,
    value: &[u8],
    current: Option<&[u8]>,
) -> SetAnswer {
    if !s.access().allows(Access::USER) {
        return SetAnswer::False;
    }
    let below_zero = |v: Option<&[u8]>| super::kinds::leading_int(v.unwrap_or_default()) < 0;
    match s.name() {
        "opcache.enable" | "opcache.jit" => return SetAnswer::Warns,
        "opcache.jit_debug" if quantity(value) != Some(0) => return SetAnswer::Warns,
        "zend.assertions"
            if (below_zero(Some(value)) || below_zero(current))
                && super::kinds::leading_int(value)
                    != super::kinds::leading_int(current.unwrap_or_default()) =>
        {
            return SetAnswer::Warns;
        }
        "zend.script_encoding" if value.is_empty() => return SetAnswer::False,
        "open_basedir" => return SetAnswer::Unread,
        _ => {}
    }
    match s.answer(value) {
        Some(Answer::Kept) => SetAnswer::Takes,
        Some(Answer::Warns) => SetAnswer::Warns,
        // A value spelled otherwise than PHP's default, but meaning it, PHP takes as it is.
        None if means_default(s, way, Some(value)) => SetAnswer::Takes,
        // A value out of these settings' range PHP turns down at startup and at `ini_set` alike.
        Some(Answer::Default)
            if matches!(
                s.name(),
                "precision" | "serialize_precision" | "zend.exception_string_param_max_len"
            ) =>
        {
            SetAnswer::False
        }
        Some(Answer::Default) | None => SetAnswer::Unread,
    }
}

/// The extension whp does not have whose setting `name` is, where PHP has one by that name.
pub(crate) fn others_setting(name: &[u8]) -> Option<&'static str> {
    others().get(name).copied()
}

/// Whether `ext`, lowercased as `ini_get_all` takes it, is an extension PHP loads that whp does
/// not have.
pub(crate) fn others_extension(ext: &[u8]) -> bool {
    others()
        .values()
        .any(|e| e.to_ascii_lowercase().as_bytes() == ext)
}

fn others() -> &'static HashMap<&'static [u8], &'static str> {
    static OTHERS: OnceLock<HashMap<&'static [u8], &'static str>> = OnceLock::new();
    OTHERS.get_or_init(|| {
        include_str!("others.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| {
                let (ext, name) = l.split_once('\t').expect("others.txt: extension, name");
                (name.as_bytes(), ext)
            })
            .collect()
    })
}

/// The base's settings of the extension `ext`, lowercased as `ini_get_all` takes it, in the
/// order PHP lists them.
pub(crate) fn of_extension(ext: &[u8]) -> impl Iterator<Item = (usize, &'static Setting)> + '_ {
    settings()
        .iter()
        .enumerate()
        .filter(move |(_, s)| s.extension().to_ascii_lowercase().as_bytes() == ext)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ini::setting;

    #[test]
    fn php_s_own_defaults_are_taken() {
        let run = Process::of_php(Way::Run);
        let i = super::super::table::index_of(b"html_errors").unwrap();
        assert_eq!(run.value(i), Some(&b"0"[..]));
        assert_eq!(Process::of_php(Way::Serve).value(i), Some(&b"1"[..]));
        assert!(run.loaded().is_none());
    }

    #[test]
    fn the_other_extensions_settings_are_named() {
        assert_eq!(others_setting(b"session.name"), Some("session"));
        assert_eq!(others_setting(b"precision"), None);
        assert!(others_extension(b"phar"));
        assert!(!others_extension(b"Phar"));
        assert!(!others_extension(b"date"));
    }

    #[test]
    fn ini_set_answers_as_the_oracle_does() {
        let s = |n: &str| setting(n.as_bytes()).unwrap();
        let run = Way::Run;
        assert_eq!(
            set_answer(s("post_max_size"), run, b"1M", None),
            SetAnswer::False
        );
        let tz = s("date.timezone");
        assert_eq!(
            set_answer(tz, run, b"Europe/Lisbon", None),
            SetAnswer::Takes
        );
        let za = s("zend.assertions");
        assert_eq!(set_answer(za, run, b"-1", Some(b"1")), SetAnswer::Warns);
        assert_eq!(set_answer(za, run, b"0", Some(b"1")), SetAnswer::Takes);
        assert_eq!(
            set_answer(s("opcache.jit"), run, b"tracing", None),
            SetAnswer::Warns
        );
        assert_eq!(
            set_answer(s("memory_limit"), run, b"128m", None),
            SetAnswer::Takes
        );
        assert_eq!(
            set_answer(s("memory_limit"), run, b"77M", None),
            SetAnswer::Takes
        );
        assert_eq!(
            set_answer(s("memory_limit"), run, b"1M", None),
            SetAnswer::Warns
        );
    }
}
