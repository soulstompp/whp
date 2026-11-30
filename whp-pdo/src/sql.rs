// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What PDO reads of a statement's text before the driver has it: where its first statement
//! ends, and its parameters, each by the place SQLite gives it, as SQLite's own grammar reads
//! them: outside string literals, quoted names and comments.

/// A statement's parameters: the name of each place that has one (`:a`, `@a`, `$a`), by place,
/// counted from 1, and how many places it has.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Params {
    /// The named parameters, each with its place.
    pub names: Vec<(String, usize)>,
    /// The number of places: the highest place any parameter takes.
    pub count: usize,
}

impl Params {
    /// The place of the parameter named `name`, written with its leading character.
    pub fn place(&self, name: &str) -> Option<usize> {
        self.names.iter().find(|(n, _)| n == name).map(|&(_, p)| p)
    }
}

/// What the text holds, read token by token: its first statement's end, and its parameters.
pub(crate) struct Read {
    /// The first statement with each parameter written as the numbered one of its place (`?2`
    /// for `:a` or `?` at place 2), which is how sqlx's SQLite driver binds them.
    pub numbered: String,
    /// Whether the first statement holds anything but spaces and comments.
    pub empty: bool,
    pub params: Params,
}

fn word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

/// Reads `sql`: its first statement and that statement's parameters.
pub(crate) fn read(sql: &str) -> Read {
    let s = sql.as_bytes();
    let mut i = 0;
    let mut params = Params::default();
    let mut words: Vec<String> = Vec::new();
    let mut empty = true;
    let mut end = s.len();
    let mut numbered = String::with_capacity(sql.len());
    let mut copied = 0;
    while i < s.len() {
        let b = s[i];
        match b {
            b'\'' | b'"' | b'`' => {
                empty = false;
                i = quoted(s, i, b);
            }
            b'[' => {
                empty = false;
                i = s[i..]
                    .iter()
                    .position(|&c| c == b']')
                    .map_or(s.len(), |p| i + p + 1);
            }
            b'-' if s.get(i + 1) == Some(&b'-') => {
                i = s[i..]
                    .iter()
                    .position(|&c| c == b'\n')
                    .map_or(s.len(), |p| i + p + 1);
            }
            b'/' if s.get(i + 1) == Some(&b'*') => {
                i = s[i + 2..]
                    .windows(2)
                    .position(|w| w == b"*/")
                    .map_or(s.len(), |p| i + 2 + p + 2);
            }
            b';' => {
                // A trigger's body holds statements of its own, ended by `END`.
                let trigger = in_trigger(&words);
                if !trigger || words.last().is_some_and(|w| w.eq_ignore_ascii_case("end")) {
                    end = i;
                    break;
                }
                i += 1;
            }
            b'?' => {
                empty = false;
                let start = i + 1;
                let mut j = start;
                while j < s.len() && s[j].is_ascii_digit() {
                    j += 1;
                }
                let place = match j > start {
                    true => sql[start..j].parse::<usize>().unwrap_or(usize::MAX),
                    false => params.count + 1,
                };
                params.count = params.count.max(place);
                numbered.push_str(&sql[copied..i]);
                numbered.push_str(&format!("?{place}"));
                copied = j;
                i = j;
            }
            b':' | b'@' | b'$' => {
                empty = false;
                let mut j = i + 1;
                while j < s.len() && word_char(s[j]) {
                    j += 1;
                }
                if j > i + 1 {
                    let name = sql[i..j].to_string();
                    let place = match params.place(&name) {
                        Some(p) => p,
                        None => {
                            params.count += 1;
                            params.names.push((name, params.count));
                            params.count
                        }
                    };
                    numbered.push_str(&sql[copied..i]);
                    numbered.push_str(&format!("?{place}"));
                    copied = j;
                }
                i = j.max(i + 1);
            }
            _ if word_char(b) => {
                empty = false;
                let mut j = i;
                while j < s.len() && word_char(s[j]) {
                    j += 1;
                }
                words.push(sql[i..j].to_string());
                i = j;
            }
            _ if b.is_ascii_whitespace() => i += 1,
            _ => {
                empty = false;
                i += 1;
            }
        }
    }
    numbered.push_str(&sql[copied.min(end)..end]);
    Read {
        numbered,
        empty,
        params,
    }
}

/// The place past the literal or quoted name opened by `q` at `i`, a doubled `q` inside it.
fn quoted(s: &[u8], i: usize, q: u8) -> usize {
    let mut j = i + 1;
    while j < s.len() {
        if s[j] == q {
            if s.get(j + 1) == Some(&q) {
                j += 2;
                continue;
            }
            return j + 1;
        }
        j += 1;
    }
    s.len()
}

/// Whether the words so far begin a `CREATE [TEMP] TRIGGER`.
fn in_trigger(words: &[String]) -> bool {
    let is = |n: usize, w: &str| words.get(n).is_some_and(|x| x.eq_ignore_ascii_case(w));
    is(0, "create")
        && (is(1, "trigger") || ((is(1, "temp") || is(1, "temporary")) && is(2, "trigger")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_statement_ends_at_its_semicolon() {
        assert_eq!(read("select 1; select 2").numbered, "select 1");
        assert_eq!(read("select ';'; x").numbered, "select ';'");
        assert_eq!(read("select 1 -- ;\n, 2").numbered, "select 1 -- ;\n, 2");
        let t = "create trigger t after insert on a begin insert into b values (1); end";
        assert_eq!(read(&format!("{t}; select 1")).numbered, t);
        assert!(read("  ;").empty);
        assert!(read("/* x */ ;").empty);
    }

    #[test]
    fn parameters_take_sqlite_s_places() {
        let p = read("select ?, :a, ?, :a, ?5, @b").params;
        assert_eq!(p.count, 6);
        assert_eq!(p.place(":a"), Some(2));
        assert_eq!(p.place("@b"), Some(6));
        let p = read("select '?', \":x\", 1 /* :y */").params;
        assert_eq!(p.count, 0);
        assert_eq!(read("select ?1, ?1").params.count, 1);
        assert_eq!(read("select :a, ?, :a; x").numbered, "select ?1, ?2, ?1");
    }
}
