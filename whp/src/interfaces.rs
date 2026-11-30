// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PHP's own interfaces that whp runs: `Traversable`, `Iterator`, `IteratorAggregate`,
//! `ArrayAccess`, `Countable`, `Stringable`, `JsonSerializable`, and the random extension's
//! `Random\Engine` and `Random\CryptoSafeEngine`. A class implements them as it implements one the
//! page declares, and the machine calls their methods at PHP's moments: `[]` on an `ArrayAccess`
//! object, `foreach` over a `Traversable` one, `count()` of a `Countable` one, an object with
//! `__toString` where it is written as text, and `jsonSerialize()` where `json_encode` reaches a
//! `JsonSerializable` one.

use crate::compile::Returns;

/// A method of one of PHP's interfaces: its name, the parameters it takes, and its return type,
/// which a class's own method should declare too.
pub struct OwnMethod {
    pub name: &'static [u8],
    pub key: &'static [u8],
    pub params: usize,
    pub returns: Returns,
}

/// One of PHP's interfaces: its lowercased name and its name as PHP writes it, the interfaces it
/// extends by lowercased name, and its methods in PHP's order.
pub struct OwnInterface {
    pub key: &'static [u8],
    pub name: &'static [u8],
    pub extends: &'static [&'static [u8]],
    pub methods: &'static [OwnMethod],
}

const fn m(name: &'static [u8], key: &'static [u8], params: usize, returns: Returns) -> OwnMethod {
    OwnMethod {
        name,
        key,
        params,
        returns,
    }
}

/// PHP's interfaces whp runs.
pub static OWN: &[OwnInterface] = &[
    OwnInterface {
        key: b"traversable",
        name: b"Traversable",
        extends: &[],
        methods: &[],
    },
    OwnInterface {
        key: b"iterator",
        name: b"Iterator",
        extends: &[b"traversable"],
        methods: &[
            m(b"current", b"current", 0, Returns::Mixed),
            m(b"next", b"next", 0, Returns::Void),
            m(b"key", b"key", 0, Returns::Mixed),
            m(b"valid", b"valid", 0, Returns::Bool),
            m(b"rewind", b"rewind", 0, Returns::Void),
        ],
    },
    OwnInterface {
        key: b"iteratoraggregate",
        name: b"IteratorAggregate",
        extends: &[b"traversable"],
        methods: &[m(
            b"getIterator",
            b"getiterator",
            0,
            Returns::Iface(b"traversable"),
        )],
    },
    OwnInterface {
        key: b"arrayaccess",
        name: b"ArrayAccess",
        extends: &[],
        methods: &[
            m(b"offsetExists", b"offsetexists", 1, Returns::Bool),
            m(b"offsetGet", b"offsetget", 1, Returns::Mixed),
            m(b"offsetSet", b"offsetset", 2, Returns::Void),
            m(b"offsetUnset", b"offsetunset", 1, Returns::Void),
        ],
    },
    OwnInterface {
        key: b"countable",
        name: b"Countable",
        extends: &[],
        methods: &[m(b"count", b"count", 0, Returns::Int)],
    },
    OwnInterface {
        key: b"stringable",
        name: b"Stringable",
        extends: &[],
        methods: &[m(b"__toString", b"__tostring", 0, Returns::Str)],
    },
    OwnInterface {
        key: b"jsonserializable",
        name: b"JsonSerializable",
        extends: &[],
        methods: &[m(b"jsonSerialize", b"jsonserialize", 0, Returns::Mixed)],
    },
    OwnInterface {
        key: b"random\\engine",
        name: b"Random\\Engine",
        extends: &[],
        methods: &[m(b"generate", b"generate", 0, Returns::Str)],
    },
    OwnInterface {
        key: b"random\\cryptosafeengine",
        name: b"Random\\CryptoSafeEngine",
        extends: &[b"random\\engine"],
        methods: &[],
    },
];

/// The interface of PHP's that whp runs, by its lowercased name.
pub fn own(key: &[u8]) -> Option<&'static OwnInterface> {
    OWN.iter().find(|i| *i.key == *key)
}

/// The place in [`OWN`] of the interface `key` names, lowercased.
pub fn own_at(key: &[u8]) -> Option<usize> {
    OWN.iter().position(|i| *i.key == *key)
}

/// A return type of a method of PHP's interfaces, as PHP's messages print it.
pub fn returns_shown(returns: Returns) -> &'static [u8] {
    match returns {
        Returns::Untyped | Returns::WillChange => b"",
        Returns::Mixed => b"mixed",
        Returns::Void => b"void",
        Returns::Bool => b"bool",
        Returns::Int => b"int",
        Returns::Str => b"string",
        Returns::Iface(k) => own(k).map_or(k, |i| i.name),
    }
}

/// The method of PHP's interfaces that `key`, lowercased, names, with the return type a method of
/// a class that declares one may give it: the interface's own, any but `void` where theirs is
/// `mixed`, or, for `getIterator`, an interface that extends `Traversable`.
pub fn fits_own_return(key: &[u8], returns: Returns) -> bool {
    OWN.iter().flat_map(|i| i.methods).any(|m| {
        *m.key == *key
            && (m.returns == returns
                || (m.returns == Returns::Mixed
                    && matches!(
                        returns,
                        Returns::Bool | Returns::Int | Returns::Str | Returns::Iface(_)
                    ))
                || (*key == *b"getiterator"
                    && matches!(returns, Returns::Iface(b"iterator" | b"iteratoraggregate"))))
    })
}

/// What a return type written as `name` is, where it is one whp checks: `mixed`, `void`, `bool`,
/// `int`, `string`, or one of PHP's interfaces that `foreach` walks.
pub fn returns_of(name: &[u8]) -> Option<Returns> {
    let name = name
        .strip_prefix(b"\\")
        .unwrap_or(name)
        .to_ascii_lowercase();
    Some(match name.as_slice() {
        b"mixed" => Returns::Mixed,
        b"void" => Returns::Void,
        b"bool" => Returns::Bool,
        b"int" => Returns::Int,
        b"string" => Returns::Str,
        b"traversable" => Returns::Iface(b"traversable"),
        b"iterator" => Returns::Iface(b"iterator"),
        b"iteratoraggregate" => Returns::Iface(b"iteratoraggregate"),
        _ => return None,
    })
}
