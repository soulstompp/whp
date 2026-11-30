// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! Rounding and formatting numbers, as `round`, `number_format`, `sprintf` and `printf` do.

/// How `round` settles a value: exactly halfway, as `PHP_ROUND_HALF_UP` (1) and the other three
/// do, or always one way, as `RoundingMode`'s four directed cases do (5 to 8 as integers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Half away from zero.
    Up,
    /// Half toward zero.
    Down,
    Even,
    Odd,
    /// `RoundingMode::PositiveInfinity`.
    Ceiling,
    /// `RoundingMode::NegativeInfinity`.
    Floor,
    /// `RoundingMode::TowardsZero`.
    TowardZero,
    /// `RoundingMode::AwayFromZero`.
    AwayFromZero,
}

impl Mode {
    pub fn of(n: i64) -> Option<Mode> {
        Some(match n {
            1 => Mode::Up,
            2 => Mode::Down,
            3 => Mode::Even,
            4 => Mode::Odd,
            5 => Mode::Ceiling,
            6 => Mode::Floor,
            7 => Mode::TowardZero,
            8 => Mode::AwayFromZero,
            _ => return None,
        })
    }

    /// The mode a `RoundingMode` case names.
    pub fn named(case: &[u8]) -> Option<Mode> {
        Some(match case {
            b"HalfAwayFromZero" => Mode::Up,
            b"HalfTowardsZero" => Mode::Down,
            b"HalfEven" => Mode::Even,
            b"HalfOdd" => Mode::Odd,
            b"PositiveInfinity" => Mode::Ceiling,
            b"NegativeInfinity" => Mode::Floor,
            b"TowardsZero" => Mode::TowardZero,
            b"AwayFromZero" => Mode::AwayFromZero,
            _ => return None,
        })
    }
}

/// The size of `x` shifted to its place below which `round`'s rule is read off PHP: past it the
/// rule is not known, and none is given.
const ROUNDED_BELOW: f64 = (1u64 << 51) as f64;

/// `x` rounded to `places` decimal places (to the left where negative), each step of the
/// arithmetic a float: the whole number below `x` at that place, and the halfway point above it.
/// None where `x` shifted to its place reaches `ROUNDED_BELOW`.
pub fn round(x: f64, places: i64, mode: Mode) -> Option<f64> {
    if !x.is_finite() || x == 0.0 {
        return Some(x);
    }
    let ax = x.abs();
    // The power of ten as the nearest float to it, as a literal reads, not by repeated products.
    let scale: f64 = format!("1e{}", places.unsigned_abs().min(400))
        .parse()
        .expect("a power of ten");
    let scaled = if places >= 0 { ax * scale } else { ax / scale };
    if scaled >= ROUNDED_BELOW {
        return None;
    }
    let k = scaled.floor();
    let back = |n: f64| if places >= 0 { n / scale } else { n * scale };
    let half = back(k + 0.5);
    let odd = k % 2.0 == 1.0;
    // The directed modes, by whether they take `x`'s size down or up.
    let toward = match mode {
        Mode::TowardZero => Some(true),
        Mode::AwayFromZero => Some(false),
        Mode::Floor => Some(x > 0.0),
        Mode::Ceiling => Some(x < 0.0),
        _ => None,
    };
    let up = match mode {
        Mode::Up => ax >= half,
        Mode::Down => ax > half,
        Mode::Even => ax > half || (ax == half && odd),
        Mode::Odd => ax > half || (ax == half && !odd),
        _ if toward == Some(true) => ax >= back(k + 1.0),
        _ => ax > back(k),
    };
    let r = back(if up { k + 1.0 } else { k });
    Some(r.copysign(x))
}

/// `number_format`: rounded as `round` rounds, its whole part grouped in threes. None where `round`
/// gives none.
pub fn number_format(
    x: f64,
    decimals: i64,
    point: &[u8],
    thousands: &[u8],
    out: &mut Vec<u8>,
) -> Option<()> {
    if x.is_nan() {
        out.extend_from_slice(b"nan");
        return Some(());
    }
    if x.is_infinite() {
        // PHP writes either infinity without its sign.
        out.extend_from_slice(b"inf");
        return Some(());
    }
    let shown = decimals.clamp(0, 400) as usize;
    let r = round(x, decimals, Mode::Up)?;
    let text = format!("{:.*}", shown, r.abs());
    let (whole, frac) = text.split_once('.').unwrap_or((&text, ""));
    // A negative number that rounds to zero is -0.0, which is not below 0: its sign goes, as PHP's does.
    if r < 0.0 {
        out.push(b'-');
    }
    let whole = whole.as_bytes();
    for (n, &d) in whole.iter().enumerate() {
        if n > 0 && (whole.len() - n) % 3 == 0 {
            out.extend_from_slice(thousands);
        }
        out.push(d);
    }
    if shown > 0 {
        out.extend_from_slice(point);
        out.extend_from_slice(frac.as_bytes());
    }
    Some(())
}

/// A float in `%e`'s form: one digit, the point, `precision` digits, and an exponent written
/// unpadded with its sign.
pub fn exponent_form(x: f64, precision: usize, upper: bool) -> String {
    let text = format!("{:.*e}", precision, x.abs());
    let (mantissa, exp) = text.split_once('e').expect("an exponent");
    let exp: i32 = exp.parse().expect("a decimal exponent");
    let e = if upper { 'E' } else { 'e' };
    let sign = if exp < 0 { '-' } else { '+' };
    format!("{mantissa}{e}{sign}{}", exp.unsigned_abs())
}

/// A float in `%g`'s form: `precision` significant digits, trailing zeros dropped, plainly or in
/// the exponent form once the exponent is below -4 or reaches the precision.
pub fn general_form(x: f64, precision: usize, upper: bool) -> String {
    let p = precision.max(1);
    if x == 0.0 {
        return "0".to_string();
    }
    let text = format!("{:.*e}", p - 1, x.abs());
    let (mantissa, exp) = text.split_once('e').expect("an exponent");
    let exp: i32 = exp.parse().expect("a decimal exponent");
    let mut digits: Vec<u8> = mantissa.bytes().filter(|&b| b != b'.').collect();
    while digits.len() > 1 && digits.last() == Some(&b'0') {
        digits.pop();
    }
    let mut out = String::new();
    if exp < -4 || exp >= p as i32 {
        out.push(digits[0] as char);
        out.push('.');
        if digits.len() > 1 {
            out.extend(digits[1..].iter().map(|&d| d as char));
        } else {
            out.push('0');
        }
        out.push(if upper { 'E' } else { 'e' });
        out.push(if exp < 0 { '-' } else { '+' });
        out.push_str(&exp.unsigned_abs().to_string());
    } else if exp >= 0 {
        let whole = exp as usize + 1;
        if digits.len() <= whole {
            out.extend(digits.iter().map(|&d| d as char));
            out.extend(std::iter::repeat_n('0', whole - digits.len()));
        } else {
            out.extend(digits[..whole].iter().map(|&d| d as char));
            out.push('.');
            out.extend(digits[whole..].iter().map(|&d| d as char));
        }
    } else {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', (-exp - 1) as usize));
        out.extend(digits.iter().map(|&d| d as char));
    }
    out
}
