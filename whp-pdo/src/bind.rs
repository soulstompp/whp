// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PDO's binding: the parameters a page binds to a statement, by value or by its variable, and
//! the columns it binds to its variables, each with its type; what PDO makes of a value as it
//! binds it, what SQLite's driver binds it as when the statement runs, and what a fetch writes
//! to a bound column's variable.

use whp::Refusal;
use whp::plugin::{Data, Kept, Stop};

use crate::driver::Bind;

pub(crate) const PARAM_NULL: i64 = 0;
pub(crate) const PARAM_INT: i64 = 1;
pub(crate) const PARAM_STR: i64 = 2;
pub(crate) const PARAM_LOB: i64 = 3;
pub(crate) const PARAM_STMT: i64 = 4;
pub(crate) const PARAM_BOOL: i64 = 5;

/// A binding's type as PDO keeps it, in a C `int`.
pub(crate) fn kept_type(ty: i64) -> i64 {
    i64::from(ty as i32)
}

/// A binding's type without its flags (`PDO::PARAM_INPUT_OUTPUT` and the rest).
pub(crate) fn base(ty: i64) -> i64 {
    i64::from(ty as i32 as u32 & 0xffff)
}

/// What a parameter is bound by: its place, counted from 0, or its name, written with its `:`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Key {
    Position(i64),
    Name(String),
}

/// What a parameter holds: a value of its own (`bindValue`, `execute([…])`), or the page's
/// variable, read each time the statement runs (`bindParam`).
#[derive(Debug)]
pub(crate) enum Held {
    Value(Data),
    Var(Kept),
}

/// A parameter bound: its key, what it holds, its type, and the place the engine gave it, -1
/// until the statement runs where it is bound by name.
#[derive(Debug)]
pub(crate) struct Bound {
    pub key: Key,
    pub held: Held,
    pub ty: i64,
    pub paramno: i64,
}

/// What a column is bound by: its place, counted from 0, or its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum At {
    Index(i64),
    Name(Vec<u8>),
}

/// A column bound to the page's variable, with its type.
#[derive(Debug)]
pub(crate) struct Column {
    pub at: At,
    pub var: Kept,
    pub ty: i64,
}

/// What a value bound to a parameter, `d`, cannot be: an array, which PHP converts with a
/// warning, or an object.
fn scalar(d: &Data) -> Result<(), Stop> {
    match d {
        Data::Null | Data::Bool(_) | Data::Int(_) | Data::Float(_) | Data::Bytes(_) => Ok(()),
        Data::Map(_) | Data::List(_) => Err(Refusal::at(
            "an array bound to a statement's parameter, which PHP warns is converted to \"Array\"",
            0,
        )
        .into()),
        _ => Err(Refusal::at("an object bound to a statement's parameter", 0).into()),
    }
}

/// What PDO makes of a value as it binds it under type `ty`, with the length `max_len`: a
/// string under `PDO::PARAM_STR` where no length is given, an int for a bool under
/// `PDO::PARAM_INT`, a bool for an int under `PDO::PARAM_BOOL`; none where it keeps it as it is.
pub(crate) fn at_bind(ty: i64, max_len: i64, d: &Data) -> Result<Option<Data>, Stop> {
    scalar(d)?;
    Ok(match (base(ty), d) {
        (_, Data::Null) => None,
        (PARAM_STR, Data::Bytes(_)) => None,
        (PARAM_STR, d) if max_len <= 0 => Some(Data::Bytes(text(d))),
        (PARAM_INT, Data::Bool(b)) => Some(Data::Int(i64::from(*b))),
        (PARAM_BOOL, Data::Int(i)) => Some(Data::Bool(*i != 0)),
        _ => None,
    })
}

/// What SQLite's driver binds a parameter as when its statement runs: none for
/// `PDO::PARAM_STMT`, on which the run fails; and what it makes of the value on the way, which
/// PHP converts in its place, where it changes it.
pub(crate) fn at_run(ty: i64, d: &Data) -> Result<Option<(Bind, Option<Data>)>, Stop> {
    scalar(d)?;
    let ty = base(ty);
    if ty == PARAM_STMT {
        return Ok(None);
    }
    if d.is_null() || ty == PARAM_NULL {
        return Ok(Some((Bind::Null, None)));
    }
    Ok(Some(match ty {
        PARAM_INT | PARAM_BOOL => {
            let i = int(d)?;
            let made = (!matches!(d, Data::Int(_))).then_some(Data::Int(i));
            (Bind::Int(i), made)
        }
        PARAM_LOB => {
            let b = text(d);
            let made = (!matches!(d, Data::Bytes(_))).then(|| Data::Bytes(b.clone()));
            (Bind::Blob(b), made)
        }
        _ => {
            let b = text(d);
            let made = (!matches!(d, Data::Bytes(_))).then(|| Data::Bytes(b.clone()));
            let s = String::from_utf8(b).map_err(|_| {
                Stop::from(Refusal::at(
                    "a string that is not UTF-8 bound as SQLite text",
                    0,
                ))
            })?;
            (Bind::Text(s), made)
        }
    }))
}

/// What a fetch writes to a column's variable bound under type `ty`, of the value `d` the column
/// gives: an int, a bool or a string, null kept null, and null under `PDO::PARAM_NULL`.
pub(crate) fn column(ty: i64, d: Data) -> Result<Data, Stop> {
    if d.is_null() {
        return Ok(d);
    }
    Ok(match base(ty) {
        PARAM_NULL => Data::Null,
        PARAM_INT => Data::Int(int(&d)?),
        PARAM_BOOL => Data::Bool(truth(&d)),
        PARAM_STR => Data::Bytes(text(&d)),
        PARAM_LOB => {
            return Err(Refusal::at(
                "a column bound as PDO::PARAM_LOB, which PHP fetches as a stream",
                0,
            )
            .into());
        }
        _ => d,
    })
}

/// A scalar as PHP gives it as a string.
fn text(d: &Data) -> Vec<u8> {
    whp::plugin::text(d).unwrap_or_default()
}

/// A scalar as PHP gives it as a bool.
fn truth(d: &Data) -> bool {
    match d {
        Data::Bool(b) => *b,
        Data::Int(i) => *i != 0,
        Data::Float(x) => *x != 0.0,
        Data::Bytes(b) => !(b.is_empty() || b.as_slice() == b"0"),
        _ => false,
    }
}

/// What a float is as an int where PHP truncates it: refused where it is not a finite number an
/// int holds.
fn float_int(x: f64) -> Result<i64, Stop> {
    const TOP: f64 = 9_223_372_036_854_775_808.0;
    match x.is_finite() && (-TOP..TOP).contains(&x) {
        true => Ok(x.trunc() as i64),
        false => Err(Refusal::at("a float an int does not hold, converted to an int", 0).into()),
    }
}

/// A scalar as PHP converts it to an int: a string by its leading number, its whole digits
/// alone kept to an int's range, a float's truncated.
fn int(d: &Data) -> Result<i64, Stop> {
    match d {
        Data::Int(i) => Ok(*i),
        Data::Bool(b) => Ok(i64::from(*b)),
        Data::Float(x) => float_int(*x),
        Data::Bytes(b) => string_int(b),
        _ => Ok(0),
    }
}

/// A string as PHP converts it to an int.
fn string_int(b: &[u8]) -> Result<i64, Stop> {
    let s = &b[b
        .iter()
        .take_while(|c| b" \t\n\r\x0b\x0c".contains(c))
        .count()..];
    let mut i = usize::from(matches!(s.first(), Some(b'+' | b'-')));
    let digits = s[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    i += digits;
    let mut float = false;
    let mut fraction = 0;
    if s.get(i) == Some(&b'.') {
        fraction = s[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
        if digits + fraction > 0 {
            float = true;
            i += 1 + fraction;
        }
    }
    if digits + fraction == 0 {
        return Ok(0);
    }
    if matches!(s.get(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        j += usize::from(matches!(s.get(j), Some(b'+' | b'-')));
        let exp = s[j..].iter().take_while(|c| c.is_ascii_digit()).count();
        if exp > 0 {
            float = true;
            i = j + exp;
        }
    }
    let number = std::str::from_utf8(&s[..i]).unwrap_or("0");
    if float {
        return float_int(number.parse::<f64>().unwrap_or(0.0));
    }
    let negative = s[0] == b'-';
    let mut n: i64 = 0;
    for c in number.bytes().filter(u8::is_ascii_digit) {
        let d = i64::from(c - b'0');
        n = match negative {
            true => n.saturating_mul(10).saturating_sub(d),
            false => n.saturating_mul(10).saturating_add(d),
        };
    }
    Ok(n)
}

/// `debugDumpParams()`'s text: the statement as the page wrote it, and each parameter bound, in
/// the order PDO keeps them.
pub(crate) fn dump(query: &[u8], params: &[Bound]) -> Vec<u8> {
    let mut out = format!("SQL: [{}] ", query.len()).into_bytes();
    out.extend_from_slice(query);
    out.extend_from_slice(format!("\nParams:  {}\n", params.len()).as_bytes());
    for p in params {
        let name = match &p.key {
            Key::Position(n) => {
                out.extend_from_slice(format!("Key: Position #{n}:\n").as_bytes());
                ""
            }
            Key::Name(name) => {
                out.extend_from_slice(format!("Key: Name: [{}] {name}\n", name.len()).as_bytes());
                name.as_str()
            }
        };
        out.extend_from_slice(
            format!(
                "paramno={}\nname=[{}] \"{name}\"\nis_param=1\nparam_type={}\n",
                p.paramno,
                name.len(),
                p.ty
            )
            .as_bytes(),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_string_converts_to_an_int_by_its_leading_number() {
        let int = |s: &str| string_int(s.as_bytes()).unwrap();
        assert_eq!(int("12abc"), 12);
        assert_eq!(int(" 12"), 12);
        assert_eq!(int("1.9"), 1);
        assert_eq!(int("0x1A"), 0);
        assert_eq!(int("1e3"), 1000);
        assert_eq!(int("-1.5e1"), -15);
        assert_eq!(int("9223372036854775808"), i64::MAX);
        assert_eq!(int(".5"), 0);
        assert_eq!(int("5."), 5);
        assert_eq!(int("abc"), 0);
        assert_eq!(int(""), 0);
        assert_eq!(int("-"), 0);
    }
}
