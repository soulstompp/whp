// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's extensions as its stock image registers them, from `extensions.txt`, which is generated
//! from the oracle (`ORACLE`) and never edited by hand: each with its version, its functions and
//! its classes, in PHP's order, on the command line and under PHP's server. whp has the base's
//! twelve; a function, a class or a constant of any other is refused by its name and its
//! extension's.

use std::sync::LazyLock;

use hashbrown::HashMap;

/// The extensions of the base, by name, in PHP's order.
pub const BASE: [&str; 12] = [
    "Core",
    "date",
    "lexbor",
    "pcre",
    "uri",
    "json",
    "hash",
    "SPL",
    "Zend OPcache",
    "standard",
    "random",
    "Reflection",
];

/// Where PHP has an extension or a function: on its command line and its server both, or on one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    Both,
    CommandLine,
    Server,
}

impl Where {
    /// Whether it is there on PHP's server where `served`, else on its command line.
    pub fn there(self, served: bool) -> bool {
        match self {
            Where::Both => true,
            Where::CommandLine => !served,
            Where::Server => served,
        }
    }

    fn read(s: &str) -> Where {
        match s {
            "-" => Where::Both,
            "cli" => Where::CommandLine,
            "server" => Where::Server,
            _ => panic!("extensions.txt: a place whp cannot read: {s}"),
        }
    }
}

/// One of PHP's extensions.
#[derive(Debug)]
pub struct Ext {
    pub name: &'static str,
    pub version: &'static str,
    /// Whether PHP lists it among its Zend extensions too.
    pub zend: bool,
    pub at: Where,
    /// Its functions, in PHP's order.
    pub functions: Vec<(&'static str, Where)>,
    /// Its classes, interfaces and traits, in PHP's order.
    pub classes: Vec<&'static str>,
}

impl Ext {
    /// Whether it is one of the base's.
    pub fn base(&self) -> bool {
        BASE.contains(&self.name)
    }
}

/// Every extension of the stock image, in PHP's order, and by lowercased name the extension of
/// each function and of each class.
struct Table {
    exts: Vec<Ext>,
    functions: HashMap<Box<[u8]>, (usize, usize)>,
    /// Why whp refuses each function and each class of an extension outside the base.
    lacking_functions: HashMap<Box<[u8]>, String>,
    lacking_classes: HashMap<Box<[u8]>, String>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    let mut exts: Vec<Ext> = Vec::new();
    for line in include_str!("extensions.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let f: Vec<&'static str> = line.split('\t').collect();
        match f[..] {
            ["e", name, version, zend, at] => exts.push(Ext {
                name,
                version,
                zend: zend == "zend",
                at: Where::read(at),
                functions: Vec::new(),
                classes: Vec::new(),
            }),
            ["f", ext, name, at] if exts.last().is_some_and(|e| e.name == ext) => {
                exts.last_mut()
                    .expect("an extension")
                    .functions
                    .push((name, Where::read(at)));
            }
            ["c", ext, name, _] if exts.last().is_some_and(|e| e.name == ext) => {
                exts.last_mut().expect("an extension").classes.push(name);
            }
            _ => panic!("extensions.txt: a line whp cannot read: {line}"),
        }
    }
    let mut functions = HashMap::new();
    let mut lacking_functions = HashMap::new();
    let mut lacking_classes = HashMap::new();
    for (e, ext) in exts.iter().enumerate() {
        for (n, (f, _)) in ext.functions.iter().enumerate() {
            let key: Box<[u8]> = f.to_ascii_lowercase().into_bytes().into();
            if !ext.base() {
                lacking_functions.insert(key.clone(), lacking(&format!("{f}()"), ext.name));
            }
            functions.insert(key, (e, n));
        }
        for c in &ext.classes {
            if !ext.base() {
                let key: Box<[u8]> = c.to_ascii_lowercase().into_bytes().into();
                lacking_classes.insert(key, lacking(c, ext.name));
            }
        }
    }
    Table {
        exts,
        functions,
        lacking_functions,
        lacking_classes,
    }
});

/// The base's extensions, in PHP's order.
pub fn base() -> impl Iterator<Item = &'static Ext> {
    TABLE.exts.iter().filter(|e| e.base())
}

/// PHP's server's own extension, which it has after those compiled in.
pub fn server() -> &'static Ext {
    TABLE
        .exts
        .iter()
        .find(|e| e.at == Where::Server)
        .expect("PHP's server's extension")
}

/// The extension of the function of lowercased name `key`, with the function's name as PHP
/// writes it, where PHP has one by that name.
pub fn of_function(key: &[u8]) -> Option<(&'static Ext, &'static str, Where)> {
    let &(e, n) = TABLE.functions.get(key)?;
    let ext = &TABLE.exts[e];
    let (name, at) = ext.functions[n];
    Some((ext, name, at))
}

/// What whp refuses a name of an extension outside the base as: the name, and its extension.
pub fn lacking(name: &str, ext: &str) -> String {
    format!(
        "{name}: the extension {} is not in whp",
        ext.to_ascii_lowercase()
    )
}

/// Why whp refuses the function of lowercased name `key`, where it is of an extension outside
/// the base.
pub fn lacking_function(key: &[u8]) -> Option<&'static str> {
    TABLE.lacking_functions.get(key).map(String::as_str)
}

/// Whether the class of lowercased name `key` is one of an extension of the base's.
pub fn base_class(key: &[u8]) -> bool {
    base().any(|e| {
        e.classes
            .iter()
            .any(|c| c.as_bytes().eq_ignore_ascii_case(key))
    })
}

/// Why whp refuses the class of lowercased name `key`, where it is of an extension outside the
/// base.
pub fn lacking_class(key: &[u8]) -> Option<&'static str> {
    TABLE.lacking_classes.get(key).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_is_twelve_in_php_s_order() {
        let names: Vec<&str> = base().map(|e| e.name).collect();
        assert_eq!(names, BASE);
        assert!(base().all(|e| e.version == "8.5.13" && e.at == Where::Both));
        let funcs: usize = base().map(|e| e.functions.len()).sum();
        assert_eq!(funcs, 723 + 3);
    }

    #[test]
    fn names_find_their_extensions() {
        assert_eq!(of_function(b"strlen").map(|f| f.0.name), Some("Core"));
        assert_eq!(
            lacking_class(b"pdo"),
            Some("PDO: the extension pdo is not in whp")
        );
        assert_eq!(lacking_class(b"stdclass"), None);
        assert_eq!(
            lacking_function(b"mb_strlen"),
            Some("mb_strlen(): the extension mbstring is not in whp")
        );
        assert_eq!(
            lacking_class(b"pdo\\sqlite"),
            Some("Pdo\\Sqlite: the extension pdo_sqlite is not in whp")
        );
        assert_eq!(lacking_class(b"arrayiterator"), None);
        assert_eq!((server().name, server().functions.len()), ("cli_server", 0));
    }
}
