// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What a page asks of the settings, and what it sets: the process's settings as its files and
//! flags gave them, under the request's own changes, which go with the request. A setting whp
//! does not honour yet may be set only to what means PHP's default; where PHP prints a warning,
//! the call is refused by name.

use super::*;
use crate::ini::{self, Process, SetAnswer, Way};

/// What a page asks of the settings, or sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ask {
    /// `ini_get($name)`.
    Get,
    /// `ini_set($name, $value)`, or `ini_alter`, by the name it was called by.
    Set(&'static str),
    /// `ini_restore($name)`.
    Restore,
    /// `ini_get_all($extension, $details)`.
    All,
    /// `get_cfg_var($name)`.
    Cfg,
    /// `ini_parse_quantity($text)`.
    Quantity,
    /// `php_ini_loaded_file()`.
    Loaded,
    /// `php_ini_scanned_files()`.
    Scanned,
    /// `get_include_path()`.
    GetPath,
    /// `set_include_path($path)`.
    SetPath,
    /// `error_reporting($level)`.
    Reporting,
}

/// Where `display_errors` shows an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Display {
    /// Nowhere.
    Off,
    /// In the page.
    Stdout,
    /// On stderr, unless `html_errors` puts it in the page.
    Stderr,
}

/// The scheme of a stream wrapper's path, `scheme://` or `data:`, which PHP opens through the
/// wrapper rather than as a file, and `allow_url_include` governs for an include.
pub(super) fn stream_scheme(path: &[u8]) -> Option<&[u8]> {
    if path.len() >= 5 && path[..5].eq_ignore_ascii_case(b"data:") {
        return Some(&path[..4]);
    }
    let end = path.windows(3).position(|w| w == b"://")?;
    let scheme = &path[..end];
    let named = scheme.len() > 1
        && scheme
            .iter()
            .all(|&c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'-' | b'.'));
    named.then_some(scheme)
}

/// The setting function of the lowercased name `key`, if it is one.
pub(crate) fn ask(key: &[u8]) -> Option<Ask> {
    Some(match key {
        b"ini_get" => Ask::Get,
        b"ini_set" => Ask::Set("ini_set"),
        b"ini_alter" => Ask::Set("ini_alter"),
        b"ini_restore" => Ask::Restore,
        b"ini_get_all" => Ask::All,
        b"get_cfg_var" => Ask::Cfg,
        b"ini_parse_quantity" => Ask::Quantity,
        b"php_ini_loaded_file" => Ask::Loaded,
        b"php_ini_scanned_files" => Ask::Scanned,
        b"get_include_path" => Ask::GetPath,
        b"set_include_path" => Ask::SetPath,
        b"error_reporting" => Ask::Reporting,
        _ => return None,
    })
}

/// The function `ask` is, by name.
fn ask_name(ask: Ask) -> &'static str {
    match ask {
        Ask::Get => "ini_get",
        Ask::Set(name) => name,
        Ask::Restore => "ini_restore",
        Ask::All => "ini_get_all",
        Ask::Cfg => "get_cfg_var",
        Ask::Quantity => "ini_parse_quantity",
        Ask::Loaded => "php_ini_loaded_file",
        Ask::Scanned => "php_ini_scanned_files",
        Ask::GetPath => "get_include_path",
        Ask::SetPath => "set_include_path",
        Ask::Reporting => "error_reporting",
    }
}

/// What whp refuses a page asking for the setting `name` of an extension it does not have as.
fn others(f: &str, name: &[u8], ext: &str) -> String {
    format!(
        "{f}() of {}, a setting of {ext}, an extension whp does not have",
        String::from_utf8_lossy(name)
    )
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// The settings of the process the request runs in.
    fn process(&self) -> &'static Process {
        match self.process {
            Some(p) => p,
            None if self.is_served() => Process::of_php(Way::Serve),
            None => Process::of_php(Way::Run),
        }
    }

    /// The settings of the process the request runs in, as the rest of the machine reads them.
    pub(super) fn process_settings(&self) -> &'static Process {
        self.process()
    }

    /// The value the request has for the base's setting at `i`.
    fn setting_now(&self, i: usize) -> Option<&[u8]> {
        match self.local.get(&i) {
            Some(v) => v.as_deref(),
            None => self.process().value(i),
        }
    }

    /// The value the request has for the base's setting `name`.
    pub(super) fn setting(&self, name: &[u8]) -> Option<&[u8]> {
        let i = ini::index_of(name).expect("a setting of the base");
        self.setting_now(i)
    }

    /// The base's setting `name` read as C's `strtol` reads it, as PHP reads a number setting.
    pub(super) fn setting_int(&self, name: &[u8]) -> i64 {
        ini::leading_int(self.setting(name).unwrap_or_default())
    }

    /// The base's setting `name` read as PHP reads a boolean setting.
    pub(super) fn setting_on(&self, name: &[u8]) -> bool {
        ini::on(self.setting(name).unwrap_or_default())
    }

    /// Whether `error_reporting` reports errors of `level` now; with no value, every level.
    pub(super) fn reported(&self, level: i64) -> bool {
        self.level() & level != 0
    }

    /// Where `display_errors` shows an error now.
    pub(super) fn display_errors(&self) -> Display {
        let v = self.setting(b"display_errors").unwrap_or_default();
        match v.to_ascii_lowercase().as_slice() {
            b"on" | b"yes" | b"true" | b"stdout" => Display::Stdout,
            b"stderr" => Display::Stderr,
            _ => match ini::leading_int(v) {
                0 => Display::Off,
                2 => Display::Stderr,
                _ => Display::Stdout,
            },
        }
    }

    /// Whether PHP's server's output buffer may hold some of the page, unsent: under
    /// `output_buffering`, once any of it is written.
    pub(super) fn buffer_may_hold(&self) -> bool {
        self.is_served()
            && self.process().quantity(b"output_buffering").unwrap_or(0) > 0
            && self.out_bytes > 0
    }

    /// Whether PHP's server has sent the response's head by now: once any of the page has gone
    /// out, or under `output_buffering` once the bytes its buffer holds reach the buffer's size,
    /// and never while one of no size holds them.
    pub(super) fn headers_sent(&self) -> bool {
        match self.process().quantity(b"output_buffering").unwrap_or(0) {
            ..=0 => self.out_bytes > 0,
            1 => false,
            n => self.out_bytes >= n as u64,
        }
    }

    /// The `Content-type` PHP's server sends now, as `default_mimetype` and `default_charset`
    /// say: the charset after a text type; none for no type.
    pub(super) fn content_type(&self) -> Option<Vec<u8>> {
        let mime = self.setting(b"default_mimetype").unwrap_or_default();
        if mime.is_empty() {
            return None;
        }
        let charset = self.setting(b"default_charset").unwrap_or_default();
        let mut t = mime.to_vec();
        if mime.len() >= 5 && mime[..5].eq_ignore_ascii_case(b"text/") && !charset.is_empty() {
            t.extend_from_slice(b"; charset=");
            t.extend_from_slice(charset);
        }
        Some(t)
    }

    /// Notes, after the page wrote, the head PHP's server sent with the bytes that took it past
    /// its output buffer, the first time they do.
    pub(super) fn wrote(&mut self) {
        if self.head.is_none() && self.is_served() && self.headers_sent() {
            self.head = Some(self.content_type());
        }
    }

    /// The entry page begins: the superglobals it names are made, its names join the request's,
    /// what PHP said as it compiled it is raised, and its declarations are made, as PHP compiles
    /// it, after the page `auto_prepend_file` names where there is one.
    pub(super) fn entry_begins(&mut self) -> Result<(), Refusal> {
        let entry = self.frames[0].page;
        self.superglobals_of(entry)?;
        // The request's variables are walked at its end in the order they were made, the
        // superglobals first, then the entry page's in the order its code first names them,
        // then those made while it runs.
        self.blocks
            .list_globals(entry.main.vars.iter().map(|&n| &*entry.names[n as usize]));
        self.opcache_begins(entry, true)?;
        self.compiled_says(entry, 0)
            .and_then(|()| self.declare(entry, 0, 0))
            .map_err(|r| r.in_file(&entry.path))
    }

    /// The page `auto_prepend_file` names, before the entry page, or the page `auto_append_file`
    /// names, after it: found as `include` finds it, run in the request's own scope as a page of
    /// its own. A wait where the store has not kept it.
    pub(super) fn around_step(&mut self) -> Result<Option<Wait>, Refusal> {
        let path: &'static [u8] = match (self.prepend, self.append_due) {
            (Some(p), _) => p,
            (None, true) => self.append.expect("an append due"),
            (None, false) => return Ok(None),
        };
        let include_path = self.setting(b"include_path").unwrap_or_default().to_vec();
        let cwd = self.cwd.to_vec();
        let page = match self.loaded.take() {
            Some(page) => page,
            None => match self.store.kept_on(path, &cwd, &cwd, &include_path) {
                Some(page) => page,
                None => {
                    self.waiting_at = Some((&self.frames_page().path, 0));
                    return Ok(Some(Wait::Page {
                        path: path.to_vec(),
                        from_dir: cwd.clone(),
                        cwd,
                        include_path,
                    }));
                }
            },
        };
        if self.prepend.take().is_some() {
            self.prepending = true;
        } else {
            self.append_due = false;
            self.append = None;
        }
        self.included.insert(&page.path);
        self.runs += 1;
        self.opcache_begins(page, false)?;
        self.included_says(page, 0)
            .map_err(|r| r.in_file(&page.path))?;
        self.declare(page, self.runs, 0)?;
        let (base, walks) = (self.stack.len(), self.walks.len());
        self.frames.push(Frame {
            page,
            code: &page.main,
            pc: 0,
            scope: Home::REQUEST,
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
            class: None,
            called: None,
            hook: None,
            func: None,
            included: None,
            marks: self.marks(),
            strict_call: false,
            unseen: None,
            user_call: false,
            closure: None,
            generating: None,
        });
        self.page_statics.push(Vec::new());
        self.superglobals_of(page)?;
        let names = page.main.vars.iter().map(|&n| &*page.names[n as usize]);
        let names = self.blocks.list_globals(names);
        self.include_names.push(names);
        Ok(None)
    }

    /// The page the request waits on a page for: the last that ran, or the entry page.
    fn frames_page(&self) -> &'static Page {
        match self.frames.last() {
            Some(f) => f.page,
            None => self.entry.expect("a request started"),
        }
    }

    /// Reads into the request's blocks the settings what they write is written by: as the
    /// request begins, and after each change it makes.
    pub(super) fn settings_read(&mut self) {
        self.blocks.precision = self.setting_int(b"precision");
        self.blocks.serialize_precision = self.setting_int(b"serialize_precision");
        self.blocks.charset = self
            .setting(b"default_charset")
            .unwrap_or_default()
            .to_vec();
        self.html_errors = self.setting_on(b"html_errors");
        self.memory_limit_read();
        // A PCRE limit below PHP's default is one a match may reach, as PCRE counts it.
        let lowered = |name: &[u8]| {
            let default = ini::setting(name)
                .and_then(|s| s.default())
                .and_then(ini::quantity)
                .expect("a PCRE limit's default");
            ini::quantity(self.setting(name).unwrap_or_default()).is_none_or(|n| n < default)
        };
        self.blocks.pcre_lowered = if lowered(b"pcre.backtrack_limit") {
            Some("pcre.backtrack_limit")
        } else if lowered(b"pcre.recursion_limit") {
            Some("pcre.recursion_limit")
        } else {
            None
        };
    }

    /// The base's setting `name` set to `value` for the request, as `assert_options()` sets it:
    /// with no answer of `ini_set`'s.
    pub(super) fn set_for_request(&mut self, name: &[u8], value: Vec<u8>) {
        let i = ini::index_of(name).expect("a setting of the base");
        self.local.insert(i, Some(value));
        self.blocks.memory_settings_changed();
        self.settings_read();
    }

    /// A page's string of `bytes`.
    pub(super) fn string(&mut self, bytes: &[u8]) -> Value {
        let d = self.blocks.current_block();
        Value::Str(self.blocks.adopt(d, bytes.to_vec()))
    }

    /// A setting's value as a page reads it: `null` where it has none.
    fn setting_value(&mut self, v: Option<Vec<u8>>) -> Value {
        match v {
            Some(v) => self.string(&v),
            None => Value::Null,
        }
    }

    /// The name a setting function was given, which must be a string.
    fn setting_name(&self, ask: Ask, v: Value, line: u32) -> Result<Vec<u8>, Refusal> {
        match v {
            Value::Str(s) => Ok(self.blocks.bytes(s).to_vec()),
            _ => Err(Refusal::at(
                format!("{}() given a name other than a string", ask_name(ask)),
                line,
            )),
        }
    }

    /// The text `ini_set` stores of a value: a string as it is, a number as echo writes it, `true`
    /// as `1`, `false` and `null` as nothing.
    fn setting_text(&self, ask: Ask, v: Value, line: u32) -> Result<Vec<u8>, Refusal> {
        match v {
            Value::Str(s) => Ok(self.blocks.bytes(s).to_vec()),
            Value::Null | Value::Bool(false) => Ok(Vec::new()),
            Value::Bool(true) => Ok(b"1".to_vec()),
            Value::Int(_) | Value::Float(_) => match text_piece(&self.blocks, v, line)? {
                Piece::Text(t) => Ok(t.bytes().to_vec()),
                Piece::Str(s) => Ok(self.blocks.bytes(s).to_vec()),
            },
            _ => Err(Refusal::at(
                format!(
                    "{}() given {}, which PHP throws for",
                    ask_name(ask),
                    type_name(v)
                ),
                line,
            )),
        }
    }

    /// Sets the base's setting at `i` to `value` for the request, as `ini_set` does: the value
    /// it had before, `false` where PHP keeps the one it had; refused where PHP warns, where whp
    /// has not read PHP's answer, and where whp does not honour the setting at that value yet.
    fn set_setting(
        &mut self,
        f: &str,
        i: usize,
        value: Vec<u8>,
        line: u32,
    ) -> Result<Value, Refusal> {
        let s = &ini::settings()[i];
        let current = self.setting_now(i).map(<[u8]>::to_vec);
        let shown = String::from_utf8_lossy(&value).into_owned();
        // `memory_limit` is held against whp's count of the memory PHP has in use.
        if s.name() == "memory_limit" {
            if let Some(v) = self.set_memory_limit(f, &value, current.as_deref(), line)? {
                return Ok(v);
            }
            self.local.insert(i, Some(value));
            self.blocks.memory_settings_changed();
            self.settings_read();
            return Ok(self.string(&current.unwrap_or_default()));
        }
        // `zend.assertions` is changed to or from a value below 0, which compiles assertions out,
        // only by the process's files and flags.
        let (new, old) = (
            ini::leading_int(&value),
            ini::leading_int(current.as_deref().unwrap_or_default()),
        );
        if s.name() == "zend.assertions" && (new < 0 || old < 0) && new != old {
            self.raise_error(
                errors::E_WARNING,
                b"zend.assertions may be completely enabled or disabled only in php.ini",
                line,
            )?;
            return Ok(Value::Bool(false));
        }
        // An `assert.*` setting set to mean other than its default, PHP deprecates, and takes.
        let deprecated = ini::assert_deprecated(s.name(), &value);
        if deprecated {
            let said = format!("{f}(): {} INI setting is deprecated", s.name());
            self.raise_error(errors::E_DEPRECATED, said.as_bytes(), line)?;
        }
        let answer = match ini::set_answer(s, self.process().way(), &value, current.as_deref()) {
            SetAnswer::Warns | SetAnswer::Unread if deprecated => SetAnswer::Takes,
            answer => answer,
        };
        match answer {
            SetAnswer::False => return Ok(Value::Bool(false)),
            SetAnswer::Warns => {
                return Err(Refusal::at(
                    format!("{f}() of {} to {shown:?}, which PHP warns about", s.name()),
                    line,
                ));
            }
            SetAnswer::Takes | SetAnswer::Unread => {}
        }
        if let Some(why) = ini::refused(s, self.process().way(), Some(&value)) {
            return Err(Refusal::at(why, line));
        }
        if answer == SetAnswer::Unread {
            return Err(Refusal::at(
                format!(
                    "{f}() of {} to {shown:?}, a value whp has not read PHP's answer for",
                    s.name()
                ),
                line,
            ));
        }
        // PHP's compiler writes the floats of the page's constant expressions as text at the
        // precision it compiles at, which whp does not follow expression by expression.
        if s.name() == "precision" && ini::leading_int(&value) != self.process().int(b"precision") {
            return Err(Refusal::at(
                format!(
                    "{f}() of precision to {shown:?} while the page runs, where PHP has written \
                     its constant floats as text at the precision it was compiled at"
                ),
                line,
            ));
        }
        // PHP counts the page's time again from where `max_execution_time` is set.
        if s.name() == "max_execution_time" {
            self.time_limit_set(ini::leading_int(&value));
        }
        self.local.insert(i, Some(value));
        self.blocks.memory_settings_changed();
        if s.name() == "error_reporting" {
            self.level_written();
        }
        self.settings_read();
        Ok(self.string(&current.unwrap_or_default()))
    }

    /// `ini_get_all($ext, $details)` for the base's extension `ext`, lowercased: each of its
    /// settings by name, with its value at the start, its value now and its access, or its value
    /// now alone.
    fn all_settings(&mut self, ext: &[u8], details: bool, line: u32) -> Result<Value, Refusal> {
        let all: Vec<(usize, &'static ini::Setting)> = ini::of_extension(ext).collect();
        let a = self.blocks.new_array(self.blocks.current_block());
        for (i, s) in all {
            let now = self.setting_now(i).map(<[u8]>::to_vec);
            let value = if details {
                let start = self.process().value(i).map(<[u8]>::to_vec);
                let d = self.blocks.new_array(self.blocks.current_block());
                let g = self.setting_value(start);
                self.blocks
                    .set(d, Key::Str(Str::Page(b"global_value")), g, line)?;
                let l = self.setting_value(now);
                self.blocks
                    .set(d, Key::Str(Str::Page(b"local_value")), l, line)?;
                self.blocks.set(
                    d,
                    Key::Str(Str::Page(b"access")),
                    Value::Int(i64::from(s.access().bits())),
                    line,
                )?;
                Value::Array(d)
            } else {
                self.setting_value(now)
            };
            self.blocks
                .set(a, Key::Str(Str::Page(s.name().as_bytes())), value, line)?;
        }
        Ok(Value::Array(a))
    }

    /// The answer to `ask`, given `args`.
    pub(super) fn settings_answer(
        &mut self,
        ask: Ask,
        args: &[Value],
        line: u32,
    ) -> Result<Value, Refusal> {
        let f = ask_name(ask);
        let (min, max) = match ask {
            Ask::Get | Ask::Restore | Ask::Cfg | Ask::Quantity | Ask::SetPath => (1, 1),
            Ask::Set(_) => (2, 2),
            Ask::All => (0, 2),
            Ask::Loaded | Ask::Scanned | Ask::GetPath => (0, 0),
            Ask::Reporting => (0, 1),
        };
        if args.len() < min || args.len() > max {
            return Err(Refusal::at(
                format!("{f}() with {} arguments, an error PHP throws", args.len()),
                line,
            ));
        }
        match ask {
            Ask::Get => {
                let name = self.setting_name(ask, args[0], line)?;
                match ini::index_of(&name) {
                    Some(i) => {
                        let gc = (&name[..] == b"zend.enable_gc")
                            .then(|| self.blocks.gc_setting())
                            .flatten();
                        let v = gc
                            .unwrap_or(self.setting_now(i).unwrap_or_default())
                            .to_vec();
                        Ok(self.string(&v))
                    }
                    None => match ini::others_setting(&name) {
                        Some(ext) => Err(Refusal::at(others(f, &name, ext), line)),
                        None => Ok(Value::Bool(false)),
                    },
                }
            }
            Ask::Set(_) => {
                let name = self.setting_name(ask, args[0], line)?;
                let value = self.setting_text(ask, args[1], line)?;
                match ini::index_of(&name) {
                    Some(i) => self.set_setting(f, i, value, line),
                    None => match ini::others_setting(&name) {
                        Some(ext) => Err(Refusal::at(others(f, &name, ext), line)),
                        None => Ok(Value::Bool(false)),
                    },
                }
            }
            Ask::Restore => {
                let name = self.setting_name(ask, args[0], line)?;
                match ini::index_of(&name) {
                    Some(i) => {
                        self.local.remove(&i);
                        if name == b"error_reporting" {
                            self.level_written();
                        }
                        self.settings_read();
                        Ok(Value::Null)
                    }
                    None => match ini::others_setting(&name) {
                        Some(ext) => Err(Refusal::at(others(f, &name, ext), line)),
                        None => Ok(Value::Null),
                    },
                }
            }
            Ask::All => {
                let ext = match args.first() {
                    None | Some(Value::Null) => None,
                    Some(&v) => Some(self.setting_name(ask, v, line)?),
                };
                let details = match args.get(1) {
                    None => true,
                    Some(Value::Bool(b)) => *b,
                    Some(_) => {
                        return Err(Refusal::at(
                            "ini_get_all() given details other than a bool",
                            line,
                        ));
                    }
                };
                let Some(ext) = ext.filter(|e| e.as_slice() != b"core") else {
                    return Err(Refusal::at(
                        "ini_get_all() of every extension, which lists the settings of \
                         extensions whp does not have",
                        line,
                    ));
                };
                let base = crate::extensions::base()
                    .any(|e| e.name.to_ascii_lowercase().as_bytes() == ext.as_slice());
                if base {
                    return self.all_settings(&ext, details, line);
                }
                let why = if ini::others_extension(&ext) {
                    "an extension whp does not have"
                } else {
                    "which PHP warns about"
                };
                Err(Refusal::at(
                    format!("ini_get_all() of {}, {why}", String::from_utf8_lossy(&ext)),
                    line,
                ))
            }
            Ask::Cfg => {
                let name = self.setting_name(ask, args[0], line)?;
                match self.process().config().get(&name) {
                    None => Ok(Value::Bool(false)),
                    Some(ini::Cfg::Value(v)) => Ok(Value::Str(Str::Page(v))),
                    Some(ini::Cfg::Array(items)) => {
                        let a = self.blocks.new_array(self.blocks.current_block());
                        for (k, v) in items {
                            let key = match k {
                                ini::Key::Int(n) => Key::Int(*n),
                                ini::Key::Str(s) => Key::Str(Str::Page(s)),
                            };
                            self.blocks.set(a, key, Value::Str(Str::Page(v)), line)?;
                        }
                        Ok(Value::Array(a))
                    }
                }
            }
            Ask::Quantity => {
                let text = self.setting_name(ask, args[0], line)?;
                match ini::quantity(&text) {
                    Some(n) => Ok(Value::Int(n)),
                    None => Err(Refusal::at(
                        format!(
                            "ini_parse_quantity() of {:?}, which PHP warns about",
                            String::from_utf8_lossy(&text)
                        ),
                        line,
                    )),
                }
            }
            Ask::Loaded => Ok(match self.process().loaded() {
                Some(p) => Value::Str(Str::Page(p)),
                None => Value::Bool(false),
            }),
            Ask::Scanned => {
                let files = self.process().scanned();
                if files.is_empty() {
                    return Ok(Value::Bool(false));
                }
                let mut list = Vec::new();
                for (n, file) in files.iter().enumerate() {
                    if n > 0 {
                        list.extend_from_slice(b",\n");
                    }
                    list.extend_from_slice(file);
                }
                list.push(b'\n');
                Ok(self.string(&list))
            }
            Ask::GetPath => {
                let i = ini::index_of(b"include_path").expect("include_path, a setting");
                let v = self.setting_now(i).unwrap_or_default().to_vec();
                Ok(self.string(&v))
            }
            Ask::SetPath => {
                let path = self.setting_name(ask, args[0], line)?;
                if path.is_empty() {
                    return Ok(Value::Bool(false));
                }
                let i = ini::index_of(b"include_path").expect("include_path, a setting");
                self.set_setting(f, i, path, line)
            }
            Ask::Reporting => {
                let i = ini::index_of(b"error_reporting").expect("error_reporting, a setting");
                // Inside an `@`, the level it set.
                let now = self.level();
                let level = match args.first() {
                    None | Some(Value::Null) => return Ok(Value::Int(now)),
                    Some(Value::Int(n)) => *n,
                    Some(Value::Bool(b)) => i64::from(*b),
                    Some(&Value::Str(s)) => {
                        let text = self.blocks.bytes(s);
                        let digits = text.strip_prefix(b"-").unwrap_or(text);
                        if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
                            return Err(Refusal::at(
                                "error_reporting() given a string other than a whole number",
                                line,
                            ));
                        }
                        ini::leading_int(text)
                    }
                    Some(_) => {
                        return Err(Refusal::at(
                            "error_reporting() given other than a whole number",
                            line,
                        ));
                    }
                };
                // The setting is written only where the level changes.
                if level != now {
                    self.set_setting(f, i, level.to_string().into_bytes(), line)?;
                }
                Ok(Value::Int(now))
            }
        }
    }
}
