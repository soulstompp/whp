// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! PostgreSQL's values as `pdo_pgsql` gives them, written by whp from the binary form sqlx reads:
//! the integers and `oid` as ints, the floats as the double nearest the server's text, a boolean
//! as a bool, and every other type as the text PostgreSQL writes for it under the session's
//! settings.

use sqlx::TypeInfo;
use sqlx::postgres::{PgTypeInfo, PgTypeKind};

use crate::driver::Cell;

/// The type OIDs whp writes.
pub(crate) mod oid {
    pub const BOOL: u32 = 16;
    pub const BYTEA: u32 = 17;
    pub const CHAR: u32 = 18;
    pub const NAME: u32 = 19;
    pub const INT8: u32 = 20;
    pub const INT2: u32 = 21;
    pub const INT4: u32 = 23;
    pub const TEXT: u32 = 25;
    pub const OID: u32 = 26;
    pub const JSON: u32 = 114;
    pub const XML: u32 = 142;
    pub const POINT: u32 = 600;
    pub const CIDR: u32 = 650;
    pub const FLOAT4: u32 = 700;
    pub const FLOAT8: u32 = 701;
    pub const UNKNOWN: u32 = 705;
    pub const MONEY: u32 = 790;
    pub const INET: u32 = 869;
    pub const BPCHAR: u32 = 1042;
    pub const VARCHAR: u32 = 1043;
    pub const DATE: u32 = 1082;
    pub const TIME: u32 = 1083;
    pub const TIMESTAMP: u32 = 1114;
    pub const TIMESTAMPTZ: u32 = 1184;
    pub const INTERVAL: u32 = 1186;
    pub const TIMETZ: u32 = 1266;
    pub const BIT: u32 = 1560;
    pub const VARBIT: u32 = 1562;
    pub const NUMERIC: u32 = 1700;
    pub const UUID: u32 = 2950;
    pub const REGTYPE: u32 = 2206;
    pub const JSONB: u32 = 3802;
}

/// The session's settings a value's text follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Session {
    pub time_zone: String,
    pub date_style: String,
    pub interval_style: String,
    pub extra_float_digits: i32,
    pub lc_monetary: String,
}

impl Session {
    /// The query that reads them, in their order.
    pub const QUERY: &'static str = "select current_setting('TimeZone'), current_setting('DateStyle'), \
         current_setting('IntervalStyle'), current_setting('extra_float_digits'), current_setting('lc_monetary')";
}

/// What whp does not write: the type, or the setting it does not write under, by name.
pub(crate) type Unwritten = String;

/// What a type is as whp writes its values.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Kind {
    /// One of the types of [`oid`].
    Base(u32),
    /// An enum's label.
    Enum,
    /// An array of the kind.
    Array(Box<Kind>),
}

/// The kind of `info`, or what whp does not write of it.
pub(crate) fn kind(info: &PgTypeInfo) -> Result<Kind, Unwritten> {
    match info.kind() {
        PgTypeKind::Enum(_) => return Ok(Kind::Enum),
        PgTypeKind::Array(elem) => return Ok(Kind::Array(Box::new(kind(elem)?))),
        _ => {}
    }
    let o = info.oid().map(|o| o.0).unwrap_or(0);
    use oid::*;
    match o {
        BOOL | BYTEA | CHAR | NAME | INT8 | INT2 | INT4 | TEXT | OID | JSON | XML | POINT
        | CIDR | FLOAT4 | FLOAT8 | UNKNOWN | MONEY | INET | BPCHAR | VARCHAR | DATE | TIME
        | TIMESTAMP | TIMESTAMPTZ | INTERVAL | TIMETZ | BIT | VARBIT | NUMERIC | UUID | JSONB
        | REGTYPE => Ok(Kind::Base(o)),
        _ => Err(format!(
            "a PostgreSQL column of type {}",
            info.name().to_ascii_lowercase()
        )),
    }
}

impl Kind {
    /// Whether its text follows the session's settings.
    pub fn follows_session(&self) -> bool {
        use oid::*;
        match self {
            Kind::Base(o) => matches!(
                *o,
                FLOAT4
                    | FLOAT8
                    | POINT
                    | MONEY
                    | DATE
                    | TIME
                    | TIMETZ
                    | TIMESTAMP
                    | TIMESTAMPTZ
                    | INTERVAL
            ),
            Kind::Enum => false,
            Kind::Array(k) => k.follows_session(),
        }
    }
}

/// The value of `bytes`, of kind `kind`, as PDO gives it.
pub(crate) fn cell(kind: &Kind, bytes: &[u8], s: Option<&Session>) -> Result<Cell, Unwritten> {
    use oid::*;
    let short = || {
        format!(
            "a PostgreSQL value shorter than its type: {} bytes",
            bytes.len()
        )
    };
    Ok(match kind {
        Kind::Base(INT2) => {
            Cell::Int(i16::from_be_bytes(bytes.try_into().map_err(|_| short())?).into())
        }
        Kind::Base(INT4) => {
            Cell::Int(i32::from_be_bytes(bytes.try_into().map_err(|_| short())?).into())
        }
        Kind::Base(INT8) => Cell::Int(i64::from_be_bytes(bytes.try_into().map_err(|_| short())?)),
        Kind::Base(OID) => {
            Cell::Int(u32::from_be_bytes(bytes.try_into().map_err(|_| short())?).into())
        }
        Kind::Base(BOOL) => Cell::Bool(bytes.first().is_some_and(|&b| b != 0)),
        Kind::Base(BYTEA) => {
            return Err("a PostgreSQL bytea value, which PHP gives as a stream".into());
        }
        Kind::Base(FLOAT4 | FLOAT8) => {
            let t = text(kind, bytes, s)?;
            Cell::Real(read_float(&t))
        }
        _ => Cell::Text(text(kind, bytes, s)?.into_bytes()),
    })
}

/// A float's text read as PHP reads it.
fn read_float(t: &str) -> f64 {
    match t {
        "NaN" => f64::NAN,
        "Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ => t.parse().unwrap_or(0.0),
    }
}

fn be<const N: usize>(b: &[u8], at: usize) -> Result<[u8; N], Unwritten> {
    b.get(at..at + N)
        .and_then(|s| s.try_into().ok())
        .ok_or_else(|| format!("a PostgreSQL value cut short at byte {at}"))
}

fn i16_at(b: &[u8], at: usize) -> Result<i16, Unwritten> {
    Ok(i16::from_be_bytes(be(b, at)?))
}

fn i32_at(b: &[u8], at: usize) -> Result<i32, Unwritten> {
    Ok(i32::from_be_bytes(be(b, at)?))
}

fn i64_at(b: &[u8], at: usize) -> Result<i64, Unwritten> {
    Ok(i64::from_be_bytes(be(b, at)?))
}

fn session(s: Option<&Session>) -> Result<&Session, Unwritten> {
    s.ok_or_else(|| "a PostgreSQL value whose text follows settings whp did not read".to_string())
}

/// The text PostgreSQL writes for `bytes` of kind `kind` under the session `s`.
pub(crate) fn text(kind: &Kind, bytes: &[u8], s: Option<&Session>) -> Result<String, Unwritten> {
    use oid::*;
    let utf8 = |b: &[u8]| {
        String::from_utf8(b.to_vec()).map_err(|_| "a PostgreSQL text that is not UTF-8".to_string())
    };
    match kind {
        Kind::Enum => utf8(bytes),
        Kind::Array(elem) => array(elem, bytes, s),
        Kind::Base(o) => match *o {
            TEXT | VARCHAR | BPCHAR | NAME | UNKNOWN | JSON | XML => utf8(bytes),
            JSONB => match bytes.split_first() {
                Some((1, rest)) => utf8(rest),
                _ => Err("a PostgreSQL jsonb value of a version whp does not read".into()),
            },
            CHAR => match bytes.first() {
                None => Ok(String::new()),
                Some(&b) if b < 0x80 => Ok(char::from(b).to_string()),
                Some(&b) => Ok(format!("\\{b:03o}")),
            },
            BOOL => Ok(if bytes.first().is_some_and(|&b| b != 0) {
                "t"
            } else {
                "f"
            }
            .into()),
            INT2 => Ok(i16_at(bytes, 0)?.to_string()),
            INT4 => Ok(i32_at(bytes, 0)?.to_string()),
            INT8 => Ok(i64_at(bytes, 0)?.to_string()),
            OID => Ok(u32::from_be_bytes(be(bytes, 0)?).to_string()),
            FLOAT4 => Ok(float4(
                f32::from_be_bytes(be(bytes, 0)?),
                session(s)?.extra_float_digits,
            )),
            FLOAT8 => Ok(float8(
                f64::from_be_bytes(be(bytes, 0)?),
                session(s)?.extra_float_digits,
            )),
            POINT => {
                let d = session(s)?.extra_float_digits;
                let x = f64::from_be_bytes(be(bytes, 0)?);
                let y = f64::from_be_bytes(be(bytes, 8)?);
                Ok(format!("({},{})", float8(x, d), float8(y, d)))
            }
            NUMERIC => numeric(bytes),
            UUID => uuid(bytes),
            INET | CIDR => inet(bytes),
            MONEY => money(i64_at(bytes, 0)?, session(s)?),
            BIT | VARBIT => bits(bytes),
            DATE => {
                iso(session(s)?)?;
                Ok(date(i32_at(bytes, 0)?))
            }
            TIME => {
                iso(session(s)?)?;
                Ok(clock(i64_at(bytes, 0)?))
            }
            TIMETZ => {
                iso(session(s)?)?;
                Ok(format!(
                    "{}{}",
                    clock(i64_at(bytes, 0)?),
                    zone(-i32_at(bytes, 8)?)
                ))
            }
            TIMESTAMP => {
                iso(session(s)?)?;
                Ok(timestamp(i64_at(bytes, 0)?, None))
            }
            TIMESTAMPTZ => {
                let s = session(s)?;
                iso(s)?;
                if !matches!(s.time_zone.as_str(), "UTC" | "Etc/UTC") {
                    return Err(format!(
                        "a PostgreSQL timestamptz under the session's TimeZone {}, whose rules whp does not hold",
                        s.time_zone
                    ));
                }
                Ok(timestamp(i64_at(bytes, 0)?, Some(0)))
            }
            INTERVAL => {
                let s = session(s)?;
                if s.interval_style != "postgres" {
                    return Err(format!(
                        "a PostgreSQL interval under the session's IntervalStyle {}",
                        s.interval_style
                    ));
                }
                Ok(interval(
                    i64_at(bytes, 0)?,
                    i32_at(bytes, 8)?,
                    i32_at(bytes, 12)?,
                ))
            }
            BYTEA => Err("a PostgreSQL bytea value, which PHP gives as a stream".into()),
            other => Err(format!(
                "a PostgreSQL value of the type whose OID is {other}"
            )),
        },
    }
}

/// Refused where the session's dates are not written in the ISO style.
fn iso(s: &Session) -> Result<(), Unwritten> {
    match s.date_style.split(',').next().map(str::trim) {
        Some("ISO") => Ok(()),
        _ => Err(format!(
            "a PostgreSQL date or time under the session's DateStyle {}",
            s.date_style
        )),
    }
}

/// A float8's text under `extra_float_digits` `digits`.
pub(crate) fn float8(x: f64, digits: i32) -> String {
    float(x, digits, 15, |x| format!("{x:e}"))
}

/// A float4's text under `extra_float_digits` `digits`.
pub(crate) fn float4(x: f32, digits: i32) -> String {
    float(f64::from(x), digits, 6, |_| format!("{x:e}"))
}

/// A float's text: the fewest digits that read back where `digits` is above 0, else `base` plus
/// `digits` of them, in the form `%g` writes.
fn float(x: f64, digits: i32, base: i32, shortest: impl Fn(f64) -> String) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if digits > 0 {
        let sci = shortest(x);
        let (mantissa, exp) = sci.split_once('e').expect("Rust's exponent form");
        let exp: i32 = exp.parse().expect("an exponent");
        let (neg, mantissa) = match mantissa.strip_prefix('-') {
            Some(m) => (true, m),
            None => (false, mantissa),
        };
        let ds: String = mantissa.chars().filter(char::is_ascii_digit).collect();
        let body = if x == 0.0 {
            "0".to_string()
        } else if exp < -4 || exp >= base {
            exponent_form(&ds, exp)
        } else {
            fixed_form(&ds, exp)
        };
        return format!("{}{body}", if neg { "-" } else { "" });
    }
    let p = (base + digits).max(1) as usize;
    let sci = format!("{:.*e}", p - 1, x);
    let (mantissa, exp) = sci.split_once('e').expect("Rust's exponent form");
    let exp: i32 = exp.parse().expect("an exponent");
    let (neg, mantissa) = match mantissa.strip_prefix('-') {
        Some(m) => (true, m),
        None => (false, mantissa),
    };
    let ds: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let ds = ds.trim_end_matches('0');
    let ds = if ds.is_empty() { "0" } else { ds };
    let body = if x == 0.0 {
        "0".to_string()
    } else if exp < -4 || exp >= p as i32 {
        exponent_form(ds, exp)
    } else {
        fixed_form(ds, exp)
    };
    format!("{}{body}", if neg { "-" } else { "" })
}

/// Digits `ds` (the first before the point) at decimal exponent `exp`, as `d.ddde+XX`.
fn exponent_form(ds: &str, exp: i32) -> String {
    let (first, rest) = ds.split_at(1);
    let rest = if rest.is_empty() {
        String::new()
    } else {
        format!(".{rest}")
    };
    let sign = if exp < 0 { '-' } else { '+' };
    format!("{first}{rest}e{sign}{:02}", exp.abs())
}

/// Digits `ds` at decimal exponent `exp`, written without an exponent.
fn fixed_form(ds: &str, exp: i32) -> String {
    if exp < 0 {
        return format!("0.{}{ds}", "0".repeat((-exp - 1) as usize));
    }
    let int = exp as usize + 1;
    if ds.len() <= int {
        format!("{ds}{}", "0".repeat(int - ds.len()))
    } else {
        format!("{}.{}", &ds[..int], &ds[int..])
    }
}

/// A numeric's text: its digits at its scale.
fn numeric(b: &[u8]) -> Result<String, Unwritten> {
    let ndigits = i16_at(b, 0)?;
    let weight = i16_at(b, 2)?;
    let sign = u16::from_be_bytes(be(b, 4)?);
    let dscale = i16_at(b, 6)?;
    match sign {
        0xC000 => return Ok("NaN".into()),
        0xD000 => return Ok("Infinity".into()),
        0xF000 => return Ok("-Infinity".into()),
        0x0000 | 0x4000 => {}
        _ => return Err(format!("a PostgreSQL numeric of sign {sign:#x}")),
    }
    let digits = (0..ndigits.max(0) as usize)
        .map(|i| i16_at(b, 8 + 2 * i))
        .collect::<Result<Vec<_>, _>>()?;
    let group = |i: i32| -> i16 {
        usize::try_from(i)
            .ok()
            .and_then(|i| digits.get(i))
            .copied()
            .unwrap_or(0)
    };
    let mut out = String::new();
    if sign == 0x4000 {
        out.push('-');
    }
    if weight < 0 {
        out.push('0');
    } else {
        for i in 0..=i32::from(weight) {
            if i == 0 {
                out.push_str(&group(i).to_string());
            } else {
                out.push_str(&format!("{:04}", group(i)));
            }
        }
    }
    if dscale > 0 {
        out.push('.');
        let mut frac = String::new();
        let mut i = i32::from(weight) + 1;
        while frac.len() < dscale as usize {
            frac.push_str(&format!("{:04}", group(i)));
            i += 1;
        }
        frac.truncate(dscale as usize);
        out.push_str(&frac);
    }
    Ok(out)
}

fn uuid(b: &[u8]) -> Result<String, Unwritten> {
    let b: [u8; 16] = be(b, 0)?;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    ))
}

/// An inet's or cidr's text.
fn inet(b: &[u8]) -> Result<String, Unwritten> {
    let [family, bits, is_cidr, n]: [u8; 4] = be(b, 0)?;
    let addr = b
        .get(4..4 + usize::from(n))
        .ok_or("a PostgreSQL inet cut short")?;
    let (text, max) = match (family, addr.len()) {
        (2, 4) => (
            format!("{}.{}.{}.{}", addr[0], addr[1], addr[2], addr[3]),
            32,
        ),
        (3, 16) => (ipv6(addr), 128),
        _ => return Err(format!("a PostgreSQL inet of family {family}")),
    };
    Ok(if is_cidr != 0 || bits != max {
        format!("{text}/{bits}")
    } else {
        text
    })
}

/// An IPv6 address as text: its groups in hexadecimal, the longest run of two or more zero
/// groups, the first of the longest, written `::`, and an IPv4 address mapped or compatible
/// written in its dotted form.
fn ipv6(a: &[u8]) -> String {
    let g: Vec<u16> = a
        .chunks(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect();
    let v4 = |a: &[u8]| format!("{}.{}.{}.{}", a[12], a[13], a[14], a[15]);
    if g[..5].iter().all(|&x| x == 0) && g[5] == 0xffff {
        return format!("::ffff:{}", v4(a));
    }
    if g[..6].iter().all(|&x| x == 0) && g[6] != 0 {
        return format!("::{}", v4(a));
    }
    let (mut best, mut best_len) = (usize::MAX, 0);
    let mut i = 0;
    while i < 8 {
        if g[i] == 0 {
            let len = g[i..].iter().take_while(|&&x| x == 0).count();
            if len > best_len {
                (best, best_len) = (i, len);
            }
            i += len;
        } else {
            i += 1;
        }
    }
    let hex = |s: &[u16]| {
        s.iter()
            .map(|x| format!("{x:x}"))
            .collect::<Vec<_>>()
            .join(":")
    };
    if best_len < 2 {
        return hex(&g);
    }
    format!("{}::{}", hex(&g[..best]), hex(&g[best + best_len..]))
}

/// A money's text under `lc_monetary`, where it is the C locale.
fn money(cents: i64, s: &Session) -> Result<String, Unwritten> {
    if !matches!(s.lc_monetary.as_str(), "C" | "C.UTF-8" | "C.utf8" | "POSIX") {
        return Err(format!(
            "a PostgreSQL money value under lc_monetary {}",
            s.lc_monetary
        ));
    }
    let n = cents.unsigned_abs();
    let (whole, frac) = (n / 100, n % 100);
    let digits = whole.to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    Ok(format!(
        "{}${grouped}.{frac:02}",
        if cents < 0 { "-" } else { "" }
    ))
}

fn bits(b: &[u8]) -> Result<String, Unwritten> {
    let len =
        usize::try_from(i32_at(b, 0)?).map_err(|_| "a PostgreSQL bit string of negative length")?;
    let data = &b[4..];
    Ok((0..len)
        .map(|i| {
            if data.get(i / 8).is_some_and(|&x| x & (0x80 >> (i % 8)) != 0) {
                '1'
            } else {
                '0'
            }
        })
        .collect())
}

/// The Julian day of 2000-01-01, PostgreSQL's epoch.
const EPOCH_JDATE: i64 = 2_451_545;
const USECS_PER_DAY: i64 = 86_400_000_000;

/// The year, month and day of Julian day `jd`.
fn civil(jd: i64) -> (i64, u32, u32) {
    let a = jd + 32044;
    let b = (4 * a + 3).div_euclid(146_097);
    let c = a - (146_097 * b).div_euclid(4);
    let d = (4 * c + 3).div_euclid(1461);
    let e = c - (1461 * d).div_euclid(4);
    let m = (5 * e + 2).div_euclid(153);
    let day = e - (153 * m + 2).div_euclid(5) + 1;
    let month = m + 3 - 12 * m.div_euclid(10);
    let year = 100 * b + d - 4800 + m.div_euclid(10);
    (year, month as u32, day as u32)
}

/// A date's text, its era after it where it is before the common era.
fn ymd(year: i64, month: u32, day: u32) -> (String, bool) {
    let bc = year <= 0;
    let y = if bc { 1 - year } else { year };
    (format!("{y:04}-{month:02}-{day:02}"), bc)
}

fn date(days: i32) -> String {
    match days {
        i32::MAX => "infinity".into(),
        i32::MIN => "-infinity".into(),
        d => {
            let (y, m, dd) = civil(EPOCH_JDATE + i64::from(d));
            let (t, bc) = ymd(y, m, dd);
            if bc { format!("{t} BC") } else { t }
        }
    }
}

/// Seconds and microseconds, as `SS` and its fraction with no trailing zeros.
fn seconds(sec: i64, usec: i64) -> String {
    if usec == 0 {
        return format!("{sec:02}");
    }
    let f = format!("{usec:06}");
    format!("{sec:02}.{}", f.trim_end_matches('0'))
}

/// A time of day in microseconds, as `HH:MM:SS`.
fn clock(us: i64) -> String {
    let (h, rest) = (us / 3_600_000_000, us % 3_600_000_000);
    let (m, rest) = (rest / 60_000_000, rest % 60_000_000);
    format!(
        "{h:02}:{m:02}:{}",
        seconds(rest / 1_000_000, rest % 1_000_000)
    )
}

/// A zone's offset east of UTC in seconds, as `+HH`, `+HH:MM` or `+HH:MM:SS`.
fn zone(east: i32) -> String {
    let sign = if east < 0 { '-' } else { '+' };
    let a = east.unsigned_abs();
    let (h, m, s) = (a / 3600, a / 60 % 60, a % 60);
    match (m, s) {
        (0, 0) => format!("{sign}{h:02}"),
        (_, 0) => format!("{sign}{h:02}:{m:02}"),
        _ => format!("{sign}{h:02}:{m:02}:{s:02}"),
    }
}

/// A timestamp in microseconds from PostgreSQL's epoch, with the zone `east` of UTC it is
/// written in where it has one.
fn timestamp(us: i64, east: Option<i32>) -> String {
    match us {
        i64::MAX => return "infinity".into(),
        i64::MIN => return "-infinity".into(),
        _ => {}
    }
    let local = us + i64::from(east.unwrap_or(0)) * 1_000_000;
    let (days, time) = (
        local.div_euclid(USECS_PER_DAY),
        local.rem_euclid(USECS_PER_DAY),
    );
    let (y, m, d) = civil(EPOCH_JDATE + days);
    let (t, bc) = ymd(y, m, d);
    let mut out = format!("{t} {}", clock(time));
    if let Some(e) = east {
        out.push_str(&zone(e));
    }
    if bc {
        out.push_str(" BC");
    }
    out
}

/// An interval's text in the `postgres` style.
fn interval(us: i64, days: i32, months: i32) -> String {
    let (year, mon) = (months / 12, months % 12);
    let mut out = String::new();
    let mut zero = true;
    let mut before = false;
    for (v, unit) in [
        (i64::from(year), "year"),
        (i64::from(mon), "mon"),
        (i64::from(days), "day"),
    ] {
        if v == 0 {
            continue;
        }
        let plural = if v != 1 { "s" } else { "" };
        let plus = if before && v > 0 { "+" } else { "" };
        out.push_str(&format!(
            "{}{plus}{v} {unit}{plural}",
            if zero { "" } else { " " }
        ));
        before = v < 0;
        zero = false;
    }
    let (h, rest) = (us / 3_600_000_000, us % 3_600_000_000);
    let (m, rest) = (rest / 60_000_000, rest % 60_000_000);
    let (s, f) = (rest / 1_000_000, rest % 1_000_000);
    if zero || us != 0 {
        let minus = us < 0;
        let sign = if minus {
            "-"
        } else if before {
            "+"
        } else {
            ""
        };
        out.push_str(&format!(
            "{}{sign}{:02}:{:02}:{}",
            if zero { "" } else { " " },
            h.unsigned_abs(),
            m.unsigned_abs(),
            seconds(s.abs(), f.abs())
        ));
    }
    out
}

/// Whether an array's element must be quoted.
fn quoted(t: &str) -> bool {
    t.is_empty()
        || t.eq_ignore_ascii_case("NULL")
        || t.bytes().any(|b| {
            matches!(
                b,
                b'"' | b'\\' | b'{' | b'}' | b',' | b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c
            )
        })
}

/// An array's text: its elements of kind `elem` in braces, each dimension's bounds before them
/// where a lower bound is not 1.
fn array(elem: &Kind, b: &[u8], s: Option<&Session>) -> Result<String, Unwritten> {
    let ndim = usize::try_from(i32_at(b, 0)?).map_err(|_| "a PostgreSQL array of negative rank")?;
    if ndim == 0 {
        return Ok("{}".into());
    }
    let mut dims = Vec::with_capacity(ndim);
    for d in 0..ndim {
        dims.push((i32_at(b, 12 + 8 * d)?, i32_at(b, 16 + 8 * d)?));
    }
    let mut at = 12 + 8 * ndim;
    let mut elems = Vec::new();
    let total: usize = dims.iter().map(|&(n, _)| n.max(0) as usize).product();
    for _ in 0..total {
        let len = i32_at(b, at)?;
        at += 4;
        if len < 0 {
            elems.push("NULL".to_string());
            continue;
        }
        let data = b
            .get(at..at + len as usize)
            .ok_or("a PostgreSQL array cut short")?;
        at += len as usize;
        let t = text(elem, data, s)?;
        elems.push(if quoted(&t) {
            format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""))
        } else {
            t
        });
    }
    let mut out = String::new();
    if dims.iter().any(|&(_, lb)| lb != 1) {
        for &(n, lb) in &dims {
            out.push_str(&format!("[{lb}:{}]", lb + n - 1));
        }
        out.push('=');
    }
    let mut next = elems.into_iter();
    nest(&dims, &mut next, &mut out);
    Ok(out)
}

fn nest(dims: &[(i32, i32)], elems: &mut impl Iterator<Item = String>, out: &mut String) {
    out.push('{');
    for i in 0..dims[0].0 {
        if i > 0 {
            out.push(',');
        }
        if dims.len() == 1 {
            out.push_str(&elems.next().unwrap_or_default());
        } else {
            nest(&dims[1..], elems, out);
        }
    }
    out.push('}');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_are_written_in_postgresql_s_forms() {
        assert_eq!(float8(0.1 + 0.2, 1), "0.30000000000000004");
        assert_eq!(float8(0.1 + 0.2, 0), "0.3");
        assert_eq!(float8(100.0, 1), "100");
        assert_eq!(float8(-0.0, 1), "-0");
        assert_eq!(float4(0.1, 1), "0.1");
        assert_eq!(float8(f64::NAN, 1), "NaN");
    }

    #[test]
    fn numbers_dates_and_times_are_written_as_postgresql_writes_them() {
        // 1.50: one digit group 1, a second 5000, weight 0, scale 2.
        let n = [0, 2, 0, 0, 0, 0, 0, 2, 0, 1, 0x13, 0x88];
        assert_eq!(numeric(&n).unwrap(), "1.50");
        assert_eq!(date(0), "2000-01-01");
        assert_eq!(date(9798), "2026-10-29");
        assert_eq!(clock(49_506_500_000), "13:45:06.5");
        assert_eq!(zone(19_800), "+05:30");
        assert_eq!(
            interval(14_706_700_000, 3, 14),
            "1 year 2 mons 3 days 04:05:06.7"
        );
        assert_eq!(interval(0, -1, 0), "-1 days");
        assert_eq!(interval(0, 0, 0), "00:00:00");
    }
}
