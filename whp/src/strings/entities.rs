// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `htmlentities`, `htmlspecialchars`, `html_entity_decode` and `get_html_translation_table`
//! over the tables `entities.txt` holds, each read off PHP itself.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::Fault;

/// The four document types the flags name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Doctype {
    Html401,
    Xml1,
    Xhtml,
    Html5,
}

impl Doctype {
    fn index(self) -> usize {
        self as usize
    }
}

/// What the flags of the entity functions say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EntityFlags {
    /// `"` is written and read as an entity.
    pub double: bool,
    /// `'` is written and read as an entity.
    pub single: bool,
    /// `ENT_IGNORE`: a sequence that is no character is dropped.
    pub ignore: bool,
    /// `ENT_SUBSTITUTE`: a sequence that is no character is written as U+FFFD.
    pub substitute: bool,
    /// `ENT_DISALLOWED`: a character the document type does not allow is written as U+FFFD.
    pub disallowed: bool,
    /// The document type.
    pub doctype: Doctype,
}

impl EntityFlags {
    /// The flags as PHP's integer gives them.
    pub(crate) fn from_bits(flags: i64) -> Self {
        EntityFlags {
            double: flags & 2 != 0,
            single: flags & 1 != 0,
            ignore: flags & 4 != 0,
            substitute: flags & 8 != 0,
            disallowed: flags & 128 != 0,
            doctype: match flags >> 4 & 3 {
                0 => Doctype::Html401,
                1 => Doctype::Xml1,
                2 => Doctype::Xhtml,
                _ => Doctype::Html5,
            },
        }
    }
}

/// A charset the entity functions take, by its place in the tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Charset(usize);

/// The table `get_html_translation_table` gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Table {
    /// `HTML_SPECIALCHARS`.
    Special,
    /// `HTML_ENTITIES`.
    Entities,
}

impl Table {
    /// The table PHP's integer names: 0 is `HTML_SPECIALCHARS`, any other `HTML_ENTITIES`.
    pub(crate) fn from_int(table: i64) -> Self {
        if table == 0 {
            Table::Special
        } else {
            Table::Entities
        }
    }
}

/// One charset's tables.
struct Set {
    name: String,
    utf8: bool,
    /// One byte a character; else UTF-8 or a charset of several bytes a character.
    single: bool,
    /// Per document type: `HTML_ENTITIES`' table and `HTML_SPECIALCHARS`'.
    entities: [Entities; 4],
    special: [Entities; 4],
    /// Per document type: whether `ENT_DISALLOWED` replaces a byte, for `htmlspecialchars` and
    /// for `htmlentities`.
    disallowed_special: [[bool; 256]; 4],
    disallowed_entity: [[bool; 256]; 4],
    /// The bytes each code point a reference names decodes to, where the charset is not UTF-8;
    /// in a charset of one byte a character, each byte's code point, where a reference names it.
    bytes: HashMap<u32, Vec<u8>>,
    code_points: [Option<u32>; 256],
}

/// One translation table: each character's entity, in PHP's order, and each character's place
/// by the bytes that write it.
#[derive(Default)]
struct Entities {
    order: Vec<(Vec<u8>, Vec<u8>)>,
    lookup: HashMap<Vec<u8>, usize>,
}

impl Entities {
    fn push(&mut self, key: Vec<u8>, entity: Vec<u8>) {
        self.lookup.insert(key.clone(), self.order.len());
        self.order.push((key, entity));
    }

    fn get(&self, key: &[u8]) -> Option<&[u8]> {
        self.lookup.get(key).map(|&i| self.order[i].1.as_slice())
    }
}

/// Everything `entities.txt` holds.
struct Tables {
    version: String,
    /// Each name PHP takes for a charset, in small letters, and the charset.
    names: HashMap<Vec<u8>, usize>,
    sets: Vec<Set>,
    /// Per document type: the code points a numeric reference decodes to, and those
    /// `ENT_DISALLOWED` replaces, as ranges.
    numeric: [Vec<(u32, u32)>; 4],
    disallowed: [Vec<(u32, u32)>; 4],
    /// Per document type: the numeric references left as they are where PHP does not encode
    /// twice, without `ENT_DISALLOWED` and with it, as ranges.
    kept: [Vec<(u32, u32)>; 4],
    kept_allowed: [Vec<(u32, u32)>; 4],
    /// Per document type: each entity name it decodes, and the UTF-8 it decodes to.
    decode: [HashMap<Vec<u8>, Vec<u8>>; 4],
    /// The longest name tried whole: a name not in a table past it is refused.
    tried: usize,
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex in entities.txt"))
        .collect()
}

fn ranges(words: &[&str]) -> Vec<(u32, u32)> {
    words
        .iter()
        .filter(|r| !r.is_empty())
        .map(|r| {
            let (a, b) = r.split_once('-').expect("a range in entities.txt");
            (
                u32::from_str_radix(a, 16).expect("hex"),
                u32::from_str_radix(b, 16).expect("hex"),
            )
        })
        .collect()
}

fn byte_set(words: &[&str]) -> [bool; 256] {
    let mut set = [false; 256];
    for (a, b) in ranges(words) {
        for x in a..=b {
            set[x as usize] = true;
        }
    }
    set
}

fn doctype_of(word: &str) -> usize {
    match word {
        "0" => 0,
        "16" => 1,
        "32" => 2,
        "48" => 3,
        _ => panic!("a document type in entities.txt"),
    }
}

static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let mut t = Tables {
        version: String::new(),
        names: HashMap::new(),
        sets: Vec::new(),
        numeric: Default::default(),
        disallowed: Default::default(),
        kept: Default::default(),
        kept_allowed: Default::default(),
        decode: Default::default(),
        tried: 0,
    };
    let mut by_name: HashMap<String, usize> = HashMap::new();
    for line in include_str!("entities.txt").lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split(' ').collect();
        let mut set = |name: &str, t: &mut Tables| -> usize {
            *by_name.entry(name.to_string()).or_insert_with(|| {
                t.sets.push(Set {
                    name: name.to_string(),
                    utf8: name == "UTF-8",
                    single: false,
                    entities: Default::default(),
                    special: Default::default(),
                    disallowed_special: [[false; 256]; 4],
                    disallowed_entity: [[false; 256]; 4],
                    bytes: HashMap::new(),
                    code_points: [None; 256],
                });
                t.sets.len() - 1
            })
        };
        match w[0] {
            "version" => t.version = w[1].to_string(),
            "tried" => t.tried = w[1].parse().expect("a length"),
            "charset" => {
                let i = set(w[2], &mut t);
                t.names.insert(unhex(w[1]), i);
            }
            "single" => {
                let i = set(w[1], &mut t);
                t.sets[i].single = true;
            }
            "table" => {
                let i = set(w[1], &mut t);
                t.sets[i].entities[doctype_of(w[2])].push(unhex(w[3]), unhex(w[4]));
            }
            "special" => {
                let i = set(w[1], &mut t);
                t.sets[i].special[doctype_of(w[2])].push(unhex(w[3]), unhex(w[4]));
            }
            "numeric" => t.numeric[doctype_of(w[1])] = ranges(&w[2..]),
            "disallowed" => t.disallowed[doctype_of(w[1])] = ranges(&w[2..]),
            "kept" => t.kept[doctype_of(w[1])] = ranges(&w[2..]),
            "kept-allowed" => t.kept_allowed[doctype_of(w[1])] = ranges(&w[2..]),
            "disallowed-bytes" => {
                let i = set(w[1], &mut t);
                t.sets[i].disallowed_special[doctype_of(w[2])] = byte_set(&w[3..]);
            }
            "disallowed-entity-bytes" => {
                let i = set(w[1], &mut t);
                t.sets[i].disallowed_entity[doctype_of(w[2])] = byte_set(&w[3..]);
            }
            "bytes" => {
                let i = set(w[1], &mut t);
                for pair in w[2..].iter().filter(|p| !p.is_empty()) {
                    let (cp, b) = pair.split_once(':').expect("a pair in entities.txt");
                    if b != "?" {
                        let (cp, b) = (u32::from_str_radix(cp, 16).expect("hex"), unhex(b));
                        if let [one] = b[..] {
                            t.sets[i].code_points[one as usize] = Some(cp);
                        }
                        t.sets[i].bytes.insert(cp, b);
                    }
                }
            }
            "name" => {
                t.decode[doctype_of(w[1])].insert(w[2].as_bytes().to_vec(), unhex(w[3]));
            }
            other => panic!("a line of entities.txt: {other}"),
        }
    }
    assert!(t.sets[0].utf8, "UTF-8 first in entities.txt");
    t
});

/// The PHP whose answers the tables hold.
pub(crate) fn version() -> &'static str {
    &TABLES.version
}

/// The charset PHP takes by `name`, matched without regard to case; the empty name is
/// `default_charset`'s, which the caller gives as UTF-8 where it is unset. A name PHP does not
/// take is the warning it prints.
pub(crate) fn charset(name: &[u8], function: &str) -> Result<Charset, Fault> {
    let name = if name.is_empty() { &b"utf-8"[..] } else { name };
    TABLES
        .names
        .get(&name.to_ascii_lowercase())
        .map(|&i| Charset(i))
        .ok_or_else(|| Fault::Warns(format!("{function}() with a charset PHP does not support")))
}

fn in_ranges(r: &[(u32, u32)], cp: u32) -> bool {
    r.iter().any(|&(a, b)| (a..=b).contains(&cp))
}

/// Whether a byte follows a lead byte in UTF-8.
fn trail(c: u8) -> bool {
    (0x80..=0xbf).contains(&c)
}

/// Whether a byte may start a character of UTF-8.
fn lead(c: u8) -> bool {
    c < 0x80 || (0xc2..=0xf4).contains(&c)
}

/// How many bytes the character at the start of `s` takes, as PHP reads UTF-8, its code point,
/// and whether they are a character. Its lead byte says how many bytes it should have. Where one
/// of them does not follow a lead byte, the bytes that are not a character end before the first
/// byte that may start one; where all follow but they write no character, they are all taken.
fn utf8_at(s: &[u8]) -> (usize, u32, bool) {
    let len = match s[0] {
        0x00..=0x7f => return (1, u32::from(s[0]), true),
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return (1, 0, false),
    };
    for k in 1..len {
        if s.get(k).is_none_or(|&c| !trail(c)) {
            let taken = (1..len)
                .find(|&j| s.get(j).is_none_or(|&c| lead(c)))
                .unwrap_or(len);
            return (taken.min(s.len()), 0, false);
        }
    }
    match std::str::from_utf8(&s[..len]) {
        Ok(c) => (len, c.chars().next().map_or(0, u32::from), true),
        Err(_) => (len, 0, false),
    }
}

/// Whether `&` at the start of `s` opens a reference PHP leaves as it is where it does not
/// encode twice, and how many bytes the reference takes: a name the document type decodes, or a
/// number PHP keeps under these flags. A name past the names tried whole and in no table is
/// refused.
fn reference_at(s: &[u8], flags: EntityFlags) -> Result<Option<usize>, Fault> {
    let t = &*TABLES;
    let d = flags.doctype.index();
    let kept = if flags.disallowed {
        &t.kept_allowed[d]
    } else {
        &t.kept[d]
    };
    if s.get(1) == Some(&b'#') {
        let hex = matches!(s.get(2), Some(b'x' | b'X'));
        let from = if hex { 3 } else { 2 };
        let digits = s[from.min(s.len())..]
            .iter()
            .take_while(|c| {
                if hex {
                    c.is_ascii_hexdigit()
                } else {
                    c.is_ascii_digit()
                }
            })
            .count();
        if digits == 0 || s.get(from + digits) != Some(&b';') {
            return Ok(None);
        }
        let v = numeric_value(&s[from..from + digits], hex);
        return Ok(v
            .filter(|&cp| in_ranges(kept, cp))
            .map(|_| from + digits + 1));
    }
    let n = s[1..]
        .iter()
        .take_while(|c| c.is_ascii_alphanumeric())
        .count();
    if n == 0 || s.get(1 + n) != Some(&b';') {
        return Ok(None);
    }
    let name = &s[1..1 + n];
    if t.decode[d].contains_key(name) {
        return Ok(Some(n + 2));
    }
    if n > t.tried {
        return Err(unknown_name());
    }
    Ok(None)
}

fn unknown_name() -> Fault {
    Fault::Refused("an entity name longer than the names whp's table holds whole".into())
}

/// A reference's number, where it is a code point at all.
fn numeric_value(digits: &[u8], hex: bool) -> Option<u32> {
    let radix = if hex { 16 } else { 10 };
    let mut v: u64 = 0;
    for &c in digits {
        v = v * radix + u64::from((c as char).to_digit(radix as u32)?);
        if v > 0x10FFFF {
            return None;
        }
    }
    Some(v as u32)
}

/// `htmlspecialchars` and `htmlentities`: the string with each character the table names
/// written as its entity, `all` the whole table and otherwise only `& " ' < >`.
fn escape(
    s: &[u8],
    flags: EntityFlags,
    cs: Charset,
    double_encode: bool,
    all: bool,
) -> Result<Vec<u8>, Fault> {
    let t = &*TABLES;
    let set = &t.sets[cs.0];
    let d = flags.doctype.index();
    if !set.utf8 && !set.single {
        return Err(if all {
            Fault::Warns("htmlentities() in a charset of several bytes a character".into())
        } else {
            Fault::Refused("htmlspecialchars() in a charset of several bytes a character".into())
        });
    }
    let replacement: &[u8] = if set.utf8 {
        "\u{FFFD}".as_bytes()
    } else {
        b"&#xFFFD;"
    };
    let mut out = Vec::with_capacity(s.len() + s.len() / 8);
    let mut i = 0;
    while i < s.len() {
        let (n, cp, ok) = if set.utf8 {
            utf8_at(&s[i..])
        } else {
            (1, 0, true)
        };
        if !ok {
            if flags.ignore {
            } else if flags.substitute {
                out.extend_from_slice(replacement);
            } else {
                return Ok(Vec::new());
            }
            i += n;
            continue;
        }
        let c = s[i];
        if n == 1 && c == b'&' {
            if !double_encode && let Some(len) = reference_at(&s[i..], flags)? {
                out.extend_from_slice(&s[i..i + len]);
                i += len;
                continue;
            }
            out.extend_from_slice(b"&amp;");
            i += 1;
            continue;
        }
        if n == 1 && ((c == b'"' && !flags.double) || (c == b'\'' && !flags.single)) {
            out.push(c);
            i += 1;
            continue;
        }
        let table = if all {
            &set.entities[d]
        } else {
            &set.special[d]
        };
        // A pair of code points with an entity of its own is written as that one.
        if all && set.utf8 && i + n < s.len() {
            let (m, _, ok2) = utf8_at(&s[i + n..]);
            if ok2 && let Some(entity) = table.get(&s[i..i + n + m]) {
                out.extend_from_slice(entity);
                i += n + m;
                continue;
            }
        }
        if all && !set.utf8 && i + 1 < s.len() {
            let (a, b) = (
                set.code_points[s[i] as usize],
                set.code_points[s[i + 1] as usize],
            );
            if let (Some(a), Some(b)) = (a, b) {
                let mut pair = Vec::new();
                encode_cp(&t.sets[0], a, &mut pair);
                encode_cp(&t.sets[0], b, &mut pair);
                if let Some(entity) = t.sets[0].entities[d].get(&pair) {
                    out.extend_from_slice(entity);
                    i += 2;
                    continue;
                }
            }
        }
        if let Some(entity) = table.get(&s[i..i + n]) {
            out.extend_from_slice(entity);
            i += n;
            continue;
        }
        if flags.disallowed {
            let refused = if set.utf8 {
                in_ranges(&t.disallowed[d], cp)
            } else if all {
                set.disallowed_entity[d][c as usize]
            } else {
                set.disallowed_special[d][c as usize]
            };
            if refused {
                out.extend_from_slice(replacement);
                i += n;
                continue;
            }
        }
        out.extend_from_slice(&s[i..i + n]);
        i += n;
    }
    Ok(out)
}

/// `htmlentities($string, $flags, $encoding, $double_encode)`. A charset of several bytes a
/// character is the notice PHP prints; the empty string is given back before the charset is
/// read.
pub(crate) fn htmlentities(
    s: &[u8],
    flags: i64,
    encoding: &[u8],
    double_encode: bool,
) -> Result<Vec<u8>, Fault> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    let cs = charset(encoding, "htmlentities")?;
    escape(s, EntityFlags::from_bits(flags), cs, double_encode, true)
}

/// `htmlspecialchars($string, $flags, $encoding, $double_encode)`, for UTF-8 and the charsets of
/// one byte a character; the empty string is given back before the charset is read.
pub(crate) fn htmlspecialchars(
    s: &[u8],
    flags: i64,
    encoding: &[u8],
    double_encode: bool,
) -> Result<Vec<u8>, Fault> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    let cs = charset(encoding, "htmlspecialchars")?;
    escape(s, EntityFlags::from_bits(flags), cs, double_encode, false)
}

/// The bytes that write code point `cp` in the charset, if it has it.
fn encode_cp(set: &Set, cp: u32, out: &mut Vec<u8>) -> bool {
    if set.utf8 {
        match char::from_u32(cp) {
            Some(c) => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                true
            }
            None => false,
        }
    } else if let Some(b) = set.bytes.get(&cp) {
        out.extend_from_slice(b);
        true
    } else {
        false
    }
}

/// `html_entity_decode($string, $flags, $encoding)`: each reference the document type knows,
/// and the charset holds, as its character. A string with no `&` is given back before the
/// charset is read.
pub(crate) fn html_entity_decode(s: &[u8], flags: i64, encoding: &[u8]) -> Result<Vec<u8>, Fault> {
    if !s.contains(&b'&') {
        return Ok(s.to_vec());
    }
    let t = &*TABLES;
    let flags = EntityFlags::from_bits(flags);
    let set = &t.sets[charset(encoding, "html_entity_decode")?.0];
    let d = flags.doctype.index();
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i] != b'&' {
            out.push(s[i]);
            i += 1;
            continue;
        }
        match decode_at(&s[i..], flags, set, d, &mut out)? {
            Some(n) => i += n,
            None => {
                out.push(b'&');
                i += 1;
            }
        }
    }
    Ok(out)
}

/// The reference at the start of `s` decoded onto `out`, and how many bytes it took; none where
/// it is left as it is.
fn decode_at(
    s: &[u8],
    flags: EntityFlags,
    set: &Set,
    d: usize,
    out: &mut Vec<u8>,
) -> Result<Option<usize>, Fault> {
    let t = &*TABLES;
    let quoted = |cp: u32| {
        (cp == u32::from(b'"') && !flags.double) || (cp == u32::from(b'\'') && !flags.single)
    };
    let mark = out.len();
    if s.get(1) == Some(&b'#') {
        let hex = matches!(s.get(2), Some(b'x' | b'X'));
        let from = if hex { 3 } else { 2 };
        let digits = s[from.min(s.len())..]
            .iter()
            .take_while(|c| {
                if hex {
                    c.is_ascii_hexdigit()
                } else {
                    c.is_ascii_digit()
                }
            })
            .count();
        if digits == 0 || s.get(from + digits) != Some(&b';') {
            return Ok(None);
        }
        let Some(cp) = numeric_value(&s[from..from + digits], hex) else {
            return Ok(None);
        };
        if !in_ranges(&t.numeric[d], cp) || quoted(cp) || !encode_cp(set, cp, out) {
            out.truncate(mark);
            return Ok(None);
        }
        return Ok(Some(from + digits + 1));
    }
    let n = s[1..]
        .iter()
        .take_while(|c| c.is_ascii_alphanumeric())
        .count();
    if n == 0 || s.get(1 + n) != Some(&b';') {
        return Ok(None);
    }
    let name = &s[1..1 + n];
    let Some(utf8) = t.decode[d].get(name) else {
        if n > t.tried {
            return Err(unknown_name());
        }
        return Ok(None);
    };
    let text = std::str::from_utf8(utf8).expect("UTF-8 in entities.txt");
    for c in text.chars() {
        if quoted(u32::from(c)) || !encode_cp(set, u32::from(c), out) {
            out.truncate(mark);
            return Ok(None);
        }
    }
    Ok(Some(n + 2))
}

/// `get_html_translation_table($table, $flags, $encoding)`: each character and its entity, in
/// PHP's order.
pub(crate) fn translation_table(table: Table, flags: i64, cs: Charset) -> Vec<(Vec<u8>, Vec<u8>)> {
    let flags = EntityFlags::from_bits(flags);
    let set = &TABLES.sets[cs.0];
    let d = flags.doctype.index();
    let entities = if table == Table::Entities {
        &set.entities[d]
    } else {
        &set.special[d]
    };
    entities
        .order
        .iter()
        .filter(|(k, _)| match k.as_slice() {
            b"\"" => flags.double,
            b"'" => flags.single,
            _ => true,
        })
        .cloned()
        .collect()
}

/// The charset's name as PHP's tables give it.
pub(crate) fn charset_name(cs: Charset) -> &'static str {
    &TABLES.sets[cs.0].name
}
