// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Where PHP finds its settings and in what order it applies them: from what a host gives (the
//! flags, `PHPRC`, `PHP_INI_SCAN_DIR`, the way of running) to the files read and the settings
//! that result.
//!
//! One php.ini (`-c` names a file or a directory, else `PHPRC` does; there is no compiled-in
//! file), then each file of each directory `PHP_INI_SCAN_DIR` names, then the values the way of
//! running forces, then every `-d`, later ones over earlier ones. `-n` drops `PHPRC` and the
//! scan, but not `-c`'s file.

use super::kinds::means_default;
use super::read::{Cfg, Config, Ended, read};
use super::table::{Setting, settings};
use crate::Refusal;

/// The way a page is run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// `whp run`, as PHP's command line: its file is `php-cli.ini`, and it forces five values
    /// over every file.
    Run,
    /// `whp serve`, as `php -S`: its file is `php-cli-server.ini`, and it forces nothing.
    Serve,
}

/// The values the command line forces over every file; `-d` still changes them.
pub(crate) const RUN_FORCES: [(&[u8], &[u8]); 5] = [
    (b"html_errors", b"0"),
    (b"implicit_flush", b"1"),
    (b"max_execution_time", b"0"),
    (b"output_buffering", b"0"),
    (b"max_input_time", b"-1"),
];

/// The files a host reads for the settings, so a test can give them from memory.
pub trait Files {
    /// The bytes of the regular file at `path`, links followed; `None` for anything else.
    fn read(&self, path: &[u8]) -> Option<Vec<u8>>;

    /// Whether `path` is a directory, links followed.
    fn is_dir(&self, path: &[u8]) -> bool;

    /// The names of the regular files in the directory `dir`, links followed, in any order.
    fn files_in(&self, dir: &[u8]) -> Vec<Vec<u8>>;

    /// `path` with every link, `.` and `..` resolved, if it names something.
    fn real(&self, path: &[u8]) -> Option<Vec<u8>>;
}

/// What a host gives: its flags, its environment and its way of running.
pub struct Host<'a> {
    /// The way of running.
    pub way: Way,
    /// The working directory, absolute.
    pub cwd: &'a [u8],
    /// `-c`'s file or directory.
    pub c: Option<&'a [u8]>,
    /// `-n`.
    pub n: bool,
    /// Each `-d`'s text, in order.
    pub d: &'a [Vec<u8>],
    /// The environment: `PHPRC`, `PHP_INI_SCAN_DIR`, and every `${NAME}` a file reads.
    pub env: &'a dyn Fn(&[u8]) -> Option<Vec<u8>>,
}

/// What the files and flags gave the process.
#[derive(Debug)]
pub struct Startup {
    /// The php.ini read, as `php_ini_loaded_file` names it.
    pub loaded: Option<Vec<u8>>,
    /// The scanned files read without an error, as `php_ini_scanned_files` lists them.
    pub scanned: Vec<Vec<u8>>,
    /// What every name was given, as `get_cfg_var` reads it.
    pub config: Config,
    /// Each base setting's value, in the table's order (`None` where PHP holds none).
    pub settings: Vec<(&'static Setting, Option<Vec<u8>>)>,
    /// The lines PHP writes to stderr while it reads its files.
    pub stderr: Vec<String>,
    /// The settings given a value PHP deprecates, in the order PHP raises their deprecations.
    pub deprecated: Vec<&'static str>,
}

impl Startup {
    /// The base setting `name`'s value.
    pub fn get(&self, name: &[u8]) -> Option<Option<&[u8]>> {
        self.settings
            .iter()
            .find(|(s, _)| s.name().as_bytes() == name)
            .map(|(_, v)| v.as_deref())
    }
}

/// `path` from `cwd`, `.`, `..` and repeated slashes taken out by its text alone.
fn absolute(cwd: &[u8], path: &[u8]) -> Vec<u8> {
    let joined = if path.starts_with(b"/") {
        path.to_vec()
    } else {
        let mut j = cwd.to_vec();
        j.push(b'/');
        j.extend_from_slice(path);
        j
    };
    let mut parts: Vec<&[u8]> = Vec::new();
    for part in joined.split(|c| *c == b'/') {
        match part {
            b"" | b"." => {}
            b".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    let mut out = Vec::new();
    for p in parts {
        out.push(b'/');
        out.extend_from_slice(p);
    }
    if out.is_empty() {
        out.push(b'/');
    }
    out
}

fn join(dir: &[u8], name: &[u8]) -> Vec<u8> {
    let mut p = dir.to_vec();
    if !p.ends_with(b"/") {
        p.push(b'/');
    }
    p.extend_from_slice(name);
    p
}

/// The php.ini `named` names (a file, or a directory holding the way of running's file or
/// `php.ini`), as PHP names it, and its bytes.
fn php_ini(host: &Host<'_>, files: &dyn Files, named: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let abs = absolute(host.cwd, named);
    if files.is_dir(&abs) {
        let own: &[u8] = match host.way {
            Way::Run => b"php-cli.ini",
            Way::Serve => b"php-cli-server.ini",
        };
        [own, b"php.ini"].iter().find_map(|name| {
            let path = join(&abs, name);
            files.read(&path).map(|bytes| (path, bytes))
        })
    } else {
        let bytes = files.read(&abs)?;
        Some((files.real(&abs).unwrap_or(abs), bytes))
    }
}

/// A `-d` as the command line writes it into the settings: `name=value`, the value in double
/// quotes unless it is empty or starts with a letter, a digit or a quote; `name=1` for a name
/// alone.
fn d_line(text: &[u8]) -> Vec<u8> {
    let Some(eq) = text.iter().position(|c| *c == b'=') else {
        let mut line = text.to_vec();
        line.extend_from_slice(b"=1");
        return line;
    };
    let (name, value) = (&text[..eq], &text[eq + 1..]);
    let mut line = name.to_vec();
    line.push(b'=');
    let bare = value
        .first()
        .is_none_or(|c| c.is_ascii_alphanumeric() || *c == b'"' || *c == b'\'');
    if bare {
        line.extend_from_slice(value);
    } else {
        line.push(b'"');
        line.extend_from_slice(value);
        line.push(b'"');
    }
    line
}

/// Reads one file into `config`, writing PHP's message for a syntax error to `stderr`; whether
/// it read to its end.
fn read_file(
    bytes: &[u8],
    path: &[u8],
    env: &dyn Fn(&[u8]) -> Option<Vec<u8>>,
    config: &mut Config,
    stderr: &mut Vec<String>,
) -> Result<bool, Refusal> {
    config.reading(path, true);
    match read(bytes, env, config).map_err(|r| r.in_file(path))? {
        Ended::Whole | Ended::Early => Ok(true),
        Ended::Error(e) => {
            stderr.push(format!(
                "PHP:  syntax error, {} in {} on line {}",
                e.message,
                String::from_utf8_lossy(path),
                e.line
            ));
            Ok(false)
        }
    }
}

/// `r` placed where `name` was last given: its file and line, or `-d`.
pub(crate) fn given_at(r: Refusal, config: &Config, name: &[u8]) -> Refusal {
    match config.origin(name) {
        Some((from, line)) if r.file.is_empty() => Refusal {
            line,
            ..r.in_file(from)
        },
        _ => r,
    }
}

/// The settings a process starts with, from what the host gives, read as PHP reads them; a
/// value or a line whp does not read as PHP does is refused, before anything runs.
pub fn start(host: &Host<'_>, files: &dyn Files) -> Result<Startup, Refusal> {
    let env = host.env;
    let mut config = Config::default();
    let mut stderr = Vec::new();
    config.set(b"display_errors", b"1".to_vec());

    let named = match host.c {
        Some(c) => Some(c.to_vec()),
        None if !host.n => env(b"PHPRC").filter(|v| !v.is_empty()),
        None => None,
    };
    let mut loaded = None;
    if let Some((path, bytes)) = named.and_then(|n| php_ini(host, files, &n)) {
        read_file(&bytes, &path, env, &mut config, &mut stderr)?;
        config.set(b"cfg_file_path", path.clone());
        loaded = Some(path);
    }

    let mut scanned = Vec::new();
    if !host.n {
        let dirs = env(b"PHP_INI_SCAN_DIR").unwrap_or_default();
        for dir in dirs.split(|c| *c == b':').filter(|d| !d.is_empty()) {
            let mut names: Vec<Vec<u8>> = files
                .files_in(&absolute(host.cwd, dir))
                .into_iter()
                .filter(|n| n.ends_with(b".ini"))
                .collect();
            names.sort();
            for name in names {
                let path = join(dir, &name);
                let Some(bytes) = files.read(&absolute(host.cwd, &path)) else {
                    continue;
                };
                if read_file(&bytes, &path, env, &mut config, &mut stderr)? {
                    scanned.push(path);
                }
            }
        }
    }

    if host.way == Way::Run {
        for (name, value) in RUN_FORCES {
            config.set(name, value.to_vec());
        }
    }

    config.reading(b"-d", false);
    for d in host.d {
        let line = d_line(d);
        let malformed = || {
            Refusal::at(
                format!(
                    "-d {}, which PHP reads as malformed",
                    String::from_utf8_lossy(d)
                ),
                0,
            )
            .in_file(b"-d")
        };
        if read(&line, env, &mut config).map_err(|r| r.in_file(b"-d"))? != Ended::Whole {
            return Err(malformed());
        }
    }

    for name in [&b"extension"[..], b"zend_extension"] {
        if config.get(name).is_some() {
            let r = Refusal::at(
                format!(
                    "{}=: whp loads nothing at run time; its plugins are compiled in",
                    String::from_utf8_lossy(name)
                ),
                0,
            );
            return Err(given_at(r, &config, name));
        }
    }

    let mut values = Vec::new();
    for s in settings() {
        let name = s.name().as_bytes();
        let value = match config.get(name) {
            None => s.default().map(<[u8]>::to_vec),
            // A value spelled otherwise than PHP's default, but meaning it, PHP takes as it is.
            Some(Cfg::Value(v)) if s.answer(v).is_none() && means_default(s, host.way, Some(v)) => {
                Some(v.clone())
            }
            // An `assert.*` setting given a value meaning other than its default PHP keeps, and
            // deprecates.
            Some(Cfg::Value(v)) if super::kinds::assert_deprecated(s.name(), v) => Some(v.clone()),
            Some(Cfg::Value(v)) => s.take(v).map_err(|r| given_at(r, &config, name))?,
            Some(Cfg::Array(_)) => {
                let r = Refusal::at(
                    format!(
                        "the setting {} given an array, which PHP cannot read (it runs out of \
                         memory)",
                        s.name()
                    ),
                    0,
                );
                return Err(given_at(r, &config, name));
            }
        };
        values.push((s, value));
    }
    let deprecated = super::kinds::ASSERT_SETTINGS
        .into_iter()
        .filter(|name| match config.get(name.as_bytes()) {
            Some(Cfg::Value(v)) => super::kinds::assert_deprecated(name, v),
            _ => false,
        })
        .collect();

    Ok(Startup {
        loaded,
        scanned,
        config,
        settings: values,
        stderr,
        deprecated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(absolute(b"/w", b"o/../o/d2/"), b"/w/o/d2");
        assert_eq!(absolute(b"/w", b"/x//y/./z"), b"/x/y/z");
        assert_eq!(join(b"/a/", b"b.ini"), b"/a/b.ini");
        assert_eq!(join(b"/a//", b"b.ini"), b"/a//b.ini");
    }

    #[test]
    fn d_lines() {
        assert_eq!(d_line(b"x"), b"x=1");
        assert_eq!(d_line(b"x=(1"), b"x=\"(1\"");
        assert_eq!(d_line(b"x=on"), b"x=on");
        assert_eq!(d_line(b"x="), b"x=");
        assert_eq!(d_line(b"x='a'"), b"x='a'");
    }
}
