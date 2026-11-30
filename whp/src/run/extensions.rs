// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What a page learns of the extensions loaded: whp's own truth, the base's twelve in PHP's
//! order, then the plugins its host compiled in, in the host's order, then PHP's server's own
//! under `whp serve`. Nothing is loaded at run time: `dl()` is refused by name on the command
//! line and is no function under `whp serve`, as under PHP's server.

use super::*;
use crate::extensions::{self as ext, Where};

/// What a page asks of the extensions loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ask {
    /// `extension_loaded($name)`.
    Loaded,
    /// `get_loaded_extensions($zend)`.
    List,
    /// `get_extension_funcs($name)`.
    Functions,
    /// `phpversion($name)`.
    Version,
}

/// What `dl()` is refused as on the command line.
const DL: &str = "dl(): whp loads nothing at run time; its plugins are compiled in";

/// One extension loaded, as a page learns of it.
struct Loaded {
    name: &'static str,
    version: &'static str,
    functions: Vec<&'static str>,
}

impl<S: Store + ?Sized> Machine<'_, S> {
    /// Whether the request is served by `whp serve`.
    pub(super) fn is_served(&self) -> bool {
        matches!(self.host, Host::Served(_))
    }

    /// The extensions loaded, in the order PHP lists them.
    fn extensions_loaded(&self) -> Vec<Loaded> {
        let served = self.is_served();
        let of = |e: &'static ext::Ext| Loaded {
            name: e.name,
            version: e.version,
            functions: e
                .functions
                .iter()
                .filter(|(_, at)| at.there(served))
                .map(|&(f, _)| f)
                .collect(),
        };
        let mut all: Vec<Loaded> = ext::base().map(of).collect();
        if let Some(h) = self.plugins {
            all.extend(h.installed().map(|e| {
                Loaded {
                    name: e.name(),
                    version: e.version(),
                    functions: e
                        .functions()
                        .iter()
                        .map(|f| f.name.trim_start_matches('\\'))
                        .collect(),
                }
            }));
        }
        if served {
            all.push(of(ext::server()));
        }
        // A function `disable_functions` names is gone from its extension's list.
        let process = self.process_settings();
        for e in &mut all {
            e.functions
                .retain(|f| !process.disabled(f.to_ascii_lowercase().as_bytes()));
        }
        all
    }

    /// A call of the lowercased name `key` that the loading of extensions decides: `dl()`, and
    /// the functions PHP's server alone has.
    pub(super) fn loader_call(
        &self,
        key: &[u8],
        spelled: &[u8],
        line: u32,
    ) -> Option<Result<Callee, Refusal>> {
        let served = self.is_served();
        if key == b"dl" {
            if !served {
                return Some(Err(Refusal::at(DL, line)));
            }
            let mut m = b"Call to undefined function ".to_vec();
            m.extend_from_slice(spelled.strip_prefix(b"\\").unwrap_or(spelled));
            m.extend_from_slice(b"()");
            return Some(Err(Refusal::throws(ERROR, m, line)));
        }
        match ext::of_function(key) {
            Some((_, _, Where::Server)) if served => {
                Some(Err(Refusal::at(builtins::lacks_function(key), line)))
            }
            _ => None,
        }
    }

    /// `function_exists()` of the lowercased name `key`, by whp's own truth: a function of an
    /// extension whp lacks is none.
    pub(super) fn function_exists(&self, key: &[u8]) -> bool {
        if self.functions.contains_key(key) {
            return true;
        }
        // A function `disable_functions` names is gone for the process.
        if self.process_settings().disabled(key) {
            return false;
        }
        if self.plugin_function(key).is_some() || super::lazy::key(key).is_some() {
            return true;
        }
        if ext::lacking_function(key).is_some() {
            return false;
        }
        let served = self.is_served();
        if let Some((_, _, at)) = ext::of_function(key) {
            return at.there(served);
        }
        builtins::php_has(key)
    }

    /// The answer to `ask`, given `args`.
    pub(super) fn extensions_answer(
        &mut self,
        ask: Ask,
        args: &[Value],
        line: u32,
    ) -> Result<Value, Refusal> {
        let name = match ask {
            Ask::List => None,
            Ask::Version if matches!(args, [] | [Value::Null]) => None,
            _ => match args {
                [Value::Str(s)] => Some(self.blocks.bytes(*s).to_vec()),
                _ => {
                    return Err(Refusal::at(
                        format!("{}() given other than one string", ask_name(ask)),
                        line,
                    ));
                }
            },
        };
        let loaded = self.extensions_loaded();
        let find = |n: &[u8]| {
            loaded
                .iter()
                .find(|e| e.name.as_bytes().eq_ignore_ascii_case(n))
        };
        Ok(match ask {
            Ask::Loaded => Value::Bool(find(name.as_deref().expect("a name")).is_some()),
            Ask::List => {
                let zend = match args {
                    [] => false,
                    [Value::Bool(b)] => *b,
                    _ => {
                        return Err(Refusal::at(
                            "get_loaded_extensions() given other than one bool",
                            line,
                        ));
                    }
                };
                let names: Vec<&'static str> = match zend {
                    true => ext::base().filter(|e| e.zend).map(|e| e.name).collect(),
                    false => loaded.iter().map(|e| e.name).collect(),
                };
                self.names_array(&names, line)?
            }
            Ask::Functions => match find(name.as_deref().expect("a name")) {
                Some(e) if !e.functions.is_empty() => self.names_array(&e.functions, line)?,
                _ => Value::Bool(false),
            },
            Ask::Version => match name {
                None => match builtins::php_constant(b"PHP_VERSION", self.is_served()) {
                    Some(Ok(builtins::PhpValue::Str(v))) => Value::Str(Str::Page(v)),
                    _ => unreachable!("PHP_VERSION, a string"),
                },
                Some(n) => match find(&n) {
                    Some(e) => Value::Str(Str::Page(e.version.as_bytes())),
                    None => Value::Bool(false),
                },
            },
        })
    }

    /// A list of names, as a page's array.
    fn names_array(&mut self, names: &[&'static str], line: u32) -> Result<Value, Refusal> {
        let a = self.blocks.new_array(self.blocks.current_block());
        for n in names {
            self.blocks
                .push(a, Value::Str(Str::Page(n.as_bytes())), line)?;
        }
        Ok(Value::Array(a))
    }
}

/// The function `ask` is.
fn ask_name(ask: Ask) -> &'static str {
    match ask {
        Ask::Loaded => "extension_loaded",
        Ask::List => "get_loaded_extensions",
        Ask::Functions => "get_extension_funcs",
        Ask::Version => "phpversion",
    }
}
