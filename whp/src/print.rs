// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! The two ways PHP writes a float. Echo's, for `echo`, `print`, interpolation, `.`, `strval`,
//! `(string)`, `implode`, `print_r` and `%s`: fourteen significant digits. The shortest, for
//! `var_dump` and `var_export`: the fewest digits that read back to the same float. Both lay the
//! digits out alike: plainly, or as `1.0E+14` once the decimal exponent is below -4 or reaches the
//! printer's limit.

/// The decimal exponent from which echo's printer writes the exponent form.
const ECHO_LIMIT: i32 = 14;

/// The decimal exponent from which the shortest printer writes the exponent form.
const SHORTEST_LIMIT: i32 = 17;

/// A float as echo writes it.
pub fn echo(x: f64, out: &mut Vec<u8>) {
    if special(x, out) {
        return;
    }
    let text = format!("{:.13e}", x.abs());
    let (mut digits, exp) = split(&text);
    if !(exp == ECHO_LIMIT && tie_kept(x)) {
        trim(&mut digits);
    }
    layout(x < 0.0, &digits, exp, ECHO_LIMIT, out);
}

/// A float as `var_dump` writes it: the fewest digits that read back. Where the float lies exactly
/// halfway between two such numbers, the even one.
pub fn shortest(x: f64, out: &mut Vec<u8>) {
    if special(x, out) {
        return;
    }
    let mut text = format!("{:e}", x.abs());
    let (digits, _) = split(&text);
    let even = format!("{:.*e}", digits.len() - 1, x.abs());
    if even != text && even.parse::<f64>() == Ok(x.abs()) {
        text = even;
    }
    let (mut digits, exp) = split(&text);
    trim(&mut digits);
    layout(x < 0.0, &digits, exp, SHORTEST_LIMIT, out);
}

/// A float as `var_export` writes it: the shortest, with `.0` after a whole number.
pub fn export(x: f64, out: &mut Vec<u8>) {
    let start = out.len();
    shortest(x, out);
    let written = &out[start..];
    if x.is_finite() && !written.iter().any(|&b| b == b'.' || b == b'E') {
        out.extend_from_slice(b".0");
    }
}

/// NAN, the infinities and the zeros, which have no digits to lay out.
fn special(x: f64, out: &mut Vec<u8>) -> bool {
    let text: &[u8] = if x.is_nan() {
        b"NAN"
    } else if x == f64::INFINITY {
        b"INF"
    } else if x == f64::NEG_INFINITY {
        b"-INF"
    } else if x == 0.0 {
        if x.is_sign_negative() { b"-0" } else { b"0" }
    } else {
        return false;
    };
    out.extend_from_slice(text);
    true
}

/// The digits and the decimal exponent of a float Rust wrote in its exponent form.
fn split(text: &str) -> (Vec<u8>, i32) {
    let (mantissa, exp) = text.split_once('e').expect("an exponent");
    let digits = mantissa.bytes().filter(|&b| b != b'.').collect();
    (digits, exp.parse().expect("a decimal exponent"))
}

fn trim(digits: &mut Vec<u8>) {
    while digits.len() > 1 && digits.last() == Some(&b'0') {
        digits.pop();
    }
}

/// Whether echo keeps its trailing zeros: the float lies exactly halfway between two fourteen-digit
/// numbers, and rounded down to the even one.
fn tie_kept(x: f64) -> bool {
    let text = format!("{:.25e}", x.abs());
    let (digits, _) = split(&text);
    digits[14] == b'5'
        && digits[15..].iter().all(|&d| d == b'0')
        && (digits[13] - b'0').is_multiple_of(2)
}

fn layout(negative: bool, digits: &[u8], exp: i32, limit: i32, out: &mut Vec<u8>) {
    if negative {
        out.push(b'-');
    }
    if exp < -4 || exp >= limit {
        out.push(digits[0]);
        out.push(b'.');
        if digits.len() > 1 {
            out.extend_from_slice(&digits[1..]);
        } else {
            out.push(b'0');
        }
        out.push(b'E');
        out.push(if exp < 0 { b'-' } else { b'+' });
        out.extend_from_slice(exp.unsigned_abs().to_string().as_bytes());
    } else if exp >= 0 {
        let whole = exp as usize + 1;
        if digits.len() <= whole {
            out.extend_from_slice(digits);
            out.extend(std::iter::repeat_n(b'0', whole - digits.len()));
        } else {
            out.extend_from_slice(&digits[..whole]);
            out.push(b'.');
            out.extend_from_slice(&digits[whole..]);
        }
    } else {
        out.extend_from_slice(b"0.");
        out.extend(std::iter::repeat_n(b'0', (-exp - 1) as usize));
        out.extend_from_slice(digits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by(f: fn(f64, &mut Vec<u8>), x: f64) -> String {
        let mut out = Vec::new();
        f(x, &mut out);
        String::from_utf8(out).unwrap()
    }

    /// Answers the oracle gave (`BUILD.md`, *Milestone 3*, *Read off the oracle before code*).
    #[test]
    fn echo_writes_what_php_writes() {
        for (x, want) in [
            (0.1 + 0.2, "0.3"),
            (99999999999999.0, "99999999999999"),
            (1e14, "1.0E+14"),
            (0.0001, "0.0001"),
            (0.00001, "1.0E-5"),
            (-0.0, "-0"),
            (3.0, "3"),
            (1.5, "1.5"),
            (100000000000015.0, "1.0000000000002E+14"),
            (100000000000025.0, "1.0000000000002E+14"),
            (100000000000005.0, "1.0000000000000E+14"),
            (100000000000105.0, "1.0000000000010E+14"),
            (200000000000005.0, "2.0000000000000E+14"),
            (100000000000095.0, "1.000000000001E+14"),
            (1000000000000050.0, "1.0E+15"),
            (10000000000000.5, "10000000000000"),
            (f64::INFINITY, "INF"),
            (1e100, "1.0E+100"),
        ] {
            assert_eq!(by(echo, x), want, "{x:e}");
        }
        // One step below the tie rounds to the same digits and loses its zeros.
        assert_eq!(
            by(echo, f64::from_bits(100000000000005f64.to_bits() - 1)),
            "1.0E+14"
        );
    }

    #[test]
    fn the_shortest_reads_back() {
        for (x, want) in [
            (0.1 + 0.2, "0.30000000000000004"),
            (1e16, "10000000000000000"),
            (1e17, "1.0E+17"),
            (3.0, "3"),
            (-0.0, "-0"),
            (1e100, "1.0E+100"),
        ] {
            assert_eq!(by(shortest, x), want, "{x:e}");
        }
        for (x, want) in [
            (3.0, "3.0"),
            (-0.0, "-0.0"),
            (1000000.0, "1000000.0"),
            (1.5, "1.5"),
        ] {
            assert_eq!(by(export, x), want, "{x:e}");
        }
    }
}
