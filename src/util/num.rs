// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Number helpers: JavaScript-compatible number text, padding, rounding and
//! the single checked float-to-integer conversion.

use crate::limits::MAX_FORMAT_STRING;
use crate::options::Rounding;

/// How the sign of a formatted number is shown (`Intl.NumberFormat`
/// `signDisplay`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SignDisplay {
    /// A minus sign for negative values, including negative zero.
    Auto,
    /// A plus or minus sign on every value.
    Always,
    /// No sign.
    Never,
}

/// The character for decimal digit `d` in a numbering system.
pub(crate) fn digit_char(digits: &[char; 10], d: u8) -> char {
    digits.get(usize::from(d)).copied().unwrap_or('0')
}

/// Luxon `padStart`: a minus sign for negative values, then the absolute
/// value left-padded with zeros to `width` digits, written with `digits`.
pub(crate) fn pad_int(out: &mut String, value: i64, width: usize, digits: &[char; 10]) {
    if value < 0 {
        out.push('-');
    }
    let text = value.unsigned_abs().to_string();
    let width = width.min(MAX_FORMAT_STRING);
    for _ in text.len()..width {
        out.push(digit_char(digits, 0));
    }
    for b in text.bytes() {
        out.push(digit_char(digits, b.wrapping_sub(b'0')));
    }
}

/// Truncates toward zero. `None` for NaN, infinities and anything outside
/// ±9.0e15 (every such integer is exact in an `f64`).
pub(crate) fn f64_to_i64_trunc(v: f64) -> Option<i64> {
    if !v.is_finite() || v.abs() > 9.0e15 {
        return None;
    }
    // Range proof: |v| <= 9.0e15 < 2^63, so the cast cannot saturate or wrap.
    #[allow(clippy::cast_possible_truncation)]
    let out = v.trunc() as i64;
    Some(out)
}

/// Shortest round-trip decimal digits of a finite, non-zero magnitude.
///
/// Returns `(digits, n)` with the value equal to `0.d1d2…dk × 10^n`
/// (the `k` and `n` of ECMAScript `Number::toString`).
fn shortest_digits(abs: f64) -> (Vec<u8>, i32) {
    let text = format!("{abs:e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((text.as_str(), "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let digits: Vec<u8> = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b.wrapping_sub(b'0'))
        .collect();
    // |exponent| <= 324 for every f64, so the addition cannot overflow.
    (digits, exponent.saturating_add(1))
}

fn push_ascii_digits(out: &mut String, digits: &[u8]) {
    for d in digits {
        out.push(char::from(b'0'.wrapping_add(*d)));
    }
}

/// ECMAScript `Number::toString(v)` (radix 10): shortest round-trip digits
/// with JavaScript's rules for when to switch to exponent notation.
pub(crate) fn js_number_to_string(v: f64) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v > 0.0 {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    if v == 0.0 {
        return "0".to_string();
    }
    let mut out = String::new();
    if v < 0.0 {
        out.push('-');
    }
    let (digits, n) = shortest_digits(v.abs());
    let k = i32::try_from(digits.len()).unwrap_or(i32::MAX);
    if k <= n && n <= 21 {
        push_ascii_digits(&mut out, &digits);
        for _ in k..n {
            out.push('0');
        }
    } else if 0 < n && n <= 21 {
        let split = usize::try_from(n).unwrap_or(0);
        let (int_part, frac_part) = digits.split_at_checked(split).unwrap_or((&digits, &[]));
        push_ascii_digits(&mut out, int_part);
        out.push('.');
        push_ascii_digits(&mut out, frac_part);
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        for _ in n..0 {
            out.push('0');
        }
        push_ascii_digits(&mut out, &digits);
    } else {
        let (first, rest) = digits.split_at_checked(1).unwrap_or((&digits, &[]));
        push_ascii_digits(&mut out, first);
        if !rest.is_empty() {
            out.push('.');
            push_ascii_digits(&mut out, rest);
        }
        out.push('e');
        // |n| <= 325, no overflow.
        let e = n.saturating_sub(1);
        out.push(if e < 0 { '-' } else { '+' });
        out.push_str(&e.unsigned_abs().to_string());
    }
    out
}

/// ECMAScript `Number.prototype.toFixed(20)` of a finite magnitude: the
/// exact decimal expansion rounded to 20 fraction digits, ties away from
/// zero. Unlike JavaScript this never switches to exponent notation.
fn to_fixed_20(abs: f64) -> String {
    // 1100 fraction digits hold the exact expansion of every f64 (the
    // smallest subnormal needs 1074), so the rounding below sees the true
    // value. The text is ASCII: digits and one decimal point.
    let exact = format!("{abs:.1100}");
    let (int_part, frac_part) = exact.split_once('.').unwrap_or((exact.as_str(), ""));
    let mut digits: Vec<u8> = int_part.bytes().chain(frac_part.bytes().take(20)).collect();
    let round_up = frac_part.as_bytes().get(20).is_some_and(|d| *d >= b'5');
    if round_up {
        let mut carry = true;
        for d in digits.iter_mut().rev() {
            if *d == b'9' {
                *d = b'0';
            } else {
                *d = d.saturating_add(1);
                carry = false;
                break;
            }
        }
        if carry {
            digits.insert(0, b'1');
        }
    }
    let split = digits.len().saturating_sub(20);
    let mut out = String::new();
    for (i, d) in digits.iter().enumerate() {
        if i == split {
            out.push('.');
        }
        out.push(char::from(*d));
    }
    out
}

/// Plain-decimal text of a finite number, never in exponent notation.
///
/// Equal to `String(v)` in JavaScript when that has no exponent. Otherwise
/// the value with 20 decimals, trailing zeros and a trailing point removed
/// (Luxon's `toFixed(20)` path in `Duration#toISO`), which also covers the
/// large values for which JavaScript itself would print an exponent.
pub(crate) fn js_to_fixed_trimmed(v: f64) -> String {
    let plain = js_number_to_string(v);
    if !v.is_finite() || !plain.contains('e') {
        return plain;
    }
    let fixed = to_fixed_20(v.abs());
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    let sign = if v < 0.0 { "-" } else { "" };
    format!("{sign}{trimmed}")
}

/// JavaScript `Math.round`: nearest integer, ties toward positive infinity.
/// A result of zero keeps the sign of `x`, as in JavaScript
/// (`Math.round(-0.3)` is `-0`); `to_relative` reads past or future from
/// that sign.
pub(crate) fn js_round(x: f64) -> f64 {
    let floor = x.floor();
    let rounded = if x - floor >= 0.5 { floor + 1.0 } else { floor };
    if rounded == 0.0 {
        rounded.copysign(x)
    } else {
        rounded
    }
}

/// Luxon `roundTo(number, digits, rounding)`.
pub(crate) fn round_to(v: f64, digits: u8, mode: Rounding) -> f64 {
    let factor = 10f64.powi(i32::from(digits));
    let scaled = v * factor;
    let rounded = match mode {
        Rounding::Expand => {
            if v > 0.0 {
                scaled.ceil()
            } else {
                scaled.floor()
            }
        }
        Rounding::Trunc => scaled.trunc(),
        Rounding::Round => js_round(scaled),
        Rounding::Floor => scaled.floor(),
        Rounding::Ceil => scaled.ceil(),
    };
    rounded / factor
}

/// Integer and fraction digits of `abs` (finite, non-negative), rounded half
/// away from zero to at most `max_frac` fraction digits, trailing fraction
/// zeros removed. The integer part has at least one digit.
fn round_decimal(abs: f64, max_frac: u8) -> (Vec<u8>, Vec<u8>) {
    if abs == 0.0 {
        return (vec![0], Vec::new());
    }
    let (digits, n) = shortest_digits(abs);
    let mut int_part: Vec<u8> = Vec::new();
    let mut frac_part: Vec<u8> = Vec::new();
    if n <= 0 {
        int_part.push(0);
        // At most 324 leading zeros for the smallest subnormal.
        frac_part.resize(usize::try_from(n.unsigned_abs()).unwrap_or(0), 0);
        frac_part.extend_from_slice(&digits);
    } else {
        let split = usize::try_from(n).unwrap_or(0);
        match digits.split_at_checked(split) {
            Some((i, f)) => {
                int_part.extend_from_slice(i);
                frac_part.extend_from_slice(f);
            }
            None => {
                int_part.extend_from_slice(&digits);
                // At most 309 integer digits for f64::MAX.
                int_part.resize(split, 0);
            }
        }
    }
    let keep = usize::from(max_frac);
    if frac_part.len() > keep {
        let round_up = frac_part.get(keep).is_some_and(|d| *d >= 5);
        frac_part.truncate(keep);
        if round_up {
            let mut carry = true;
            for d in frac_part.iter_mut().rev().chain(int_part.iter_mut().rev()) {
                if !carry {
                    break;
                }
                if *d == 9 {
                    *d = 0;
                } else {
                    *d = d.saturating_add(1);
                    carry = false;
                }
            }
            if carry {
                int_part.insert(0, 1);
            }
        }
    }
    while frac_part.last() == Some(&0) {
        frac_part.pop();
    }
    (int_part, frac_part)
}

/// `Intl.NumberFormat`-like output without grouping: the shortest decimal of
/// `v`, rounded half away from zero to `max_frac` fraction digits, with at
/// least `min_int` integer digits, written with the digits of a numbering
/// system.
pub(crate) fn format_decimal(
    out: &mut String,
    v: f64,
    min_int: usize,
    max_frac: u8,
    sign: SignDisplay,
    digits: &[char; 10],
    decimal_sep: char,
) {
    if !v.is_finite() {
        out.push_str(&js_number_to_string(v));
        return;
    }
    let negative = v.is_sign_negative();
    match sign {
        SignDisplay::Auto => {
            if negative {
                out.push('-');
            }
        }
        SignDisplay::Always => out.push(if negative { '-' } else { '+' }),
        SignDisplay::Never => {}
    }
    let (int_part, frac_part) = round_decimal(v.abs(), max_frac);
    let min_int = min_int.min(MAX_FORMAT_STRING);
    for _ in int_part.len()..min_int {
        out.push(digit_char(digits, 0));
    }
    for d in &int_part {
        out.push(digit_char(digits, *d));
    }
    if !frac_part.is_empty() {
        out.push(decimal_sep);
        for d in &frac_part {
            out.push(digit_char(digits, *d));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LATN: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
    const ARAB: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];

    fn pad(v: i64, w: usize) -> String {
        let mut s = String::new();
        pad_int(&mut s, v, w, &LATN);
        s
    }

    #[test]
    fn pad_int_matches_luxon_pad_start() {
        assert_eq!(pad(5, 2), "05");
        assert_eq!(pad(123, 2), "123");
        assert_eq!(pad(-1, 6), "-000001");
        assert_eq!(pad(0, 4), "0000");
        assert_eq!(pad(0, 0), "0");
        assert_eq!(pad(i64::MIN, 3), "-9223372036854775808");
        assert_eq!(pad(i64::MAX, 3), "9223372036854775807");
        let mut s = String::new();
        pad_int(&mut s, 12, 4, &ARAB);
        assert_eq!(s, "٠٠١٢");
        // The width is capped.
        assert_eq!(pad(1, usize::MAX).len(), MAX_FORMAT_STRING);
    }

    #[test]
    fn float_to_int() {
        assert_eq!(f64_to_i64_trunc(1.9), Some(1));
        assert_eq!(f64_to_i64_trunc(-1.9), Some(-1));
        assert_eq!(f64_to_i64_trunc(-0.0), Some(0));
        assert_eq!(f64_to_i64_trunc(9.0e15), Some(9_000_000_000_000_000));
        assert_eq!(f64_to_i64_trunc(-9.0e15), Some(-9_000_000_000_000_000));
        assert_eq!(f64_to_i64_trunc(9.000000000000002e15), None);
        assert_eq!(f64_to_i64_trunc(f64::NAN), None);
        assert_eq!(f64_to_i64_trunc(f64::INFINITY), None);
        assert_eq!(f64_to_i64_trunc(f64::NEG_INFINITY), None);
        assert_eq!(f64_to_i64_trunc(1e308), None);
        assert_eq!(f64_to_i64_trunc(5e-324), Some(0));
    }

    #[test]
    fn js_number_text() {
        // Expected values are JavaScript `String(x)` results.
        let cases: &[(f64, &str)] = &[
            (0.0, "0"),
            (-0.0, "0"),
            (1.0, "1"),
            (-1.0, "-1"),
            (1.5, "1.5"),
            (0.1, "0.1"),
            (100.0, "100"),
            (1234.5678, "1234.5678"),
            (0.1 + 0.2, "0.30000000000000004"),
            (1.388063524590164, "1.388063524590164"),
            (-296.03333333333336, "-296.03333333333336"),
            (0.9863013698630136, "0.9863013698630136"),
            (9007199254740992.0, "9007199254740992"),
            (1e20, "100000000000000000000"),
            (123456789012345680000.0, "123456789012345680000"),
            (1e21, "1e+21"),
            (1.5e21, "1.5e+21"),
            (1.2345e25, "1.2345e+25"),
            (0.000001, "0.000001"),
            (0.00000123, "0.00000123"),
            (1e-7, "1e-7"),
            (1.5e-7, "1.5e-7"),
            (-1e-7, "-1e-7"),
            (5e-324, "5e-324"),
            (f64::MAX, "1.7976931348623157e+308"),
            (8.64e15, "8640000000000000"),
            (400.0, "400"),
            (13.0, "13"),
            (f64::NAN, "NaN"),
            (f64::INFINITY, "Infinity"),
            (f64::NEG_INFINITY, "-Infinity"),
        ];
        for (v, expected) in cases {
            assert_eq!(js_number_to_string(*v), *expected, "value {v:e}");
        }
    }

    #[test]
    fn fixed_trimmed() {
        assert_eq!(js_to_fixed_trimmed(45.0), "45");
        assert_eq!(js_to_fixed_trimmed(0.006), "0.006");
        assert_eq!(js_to_fixed_trimmed(-1.5), "-1.5");
        assert_eq!(js_to_fixed_trimmed(1e-7), "0.0000001");
        assert_eq!(js_to_fixed_trimmed(1.5e-10), "0.00000000015");
        assert_eq!(js_to_fixed_trimmed(1e-25), "0");
        assert_eq!(js_to_fixed_trimmed(1e21), "1000000000000000000000");
        assert_eq!(js_to_fixed_trimmed(-1e21), "-1000000000000000000000");
        assert_eq!(js_to_fixed_trimmed(0.0), "0");
        assert!(!js_to_fixed_trimmed(f64::MAX).contains('e'));
        assert!(!js_to_fixed_trimmed(5e-324).contains('e'));
        // Exact ties round away from zero, as toFixed does: 2^-21 is
        // 0.000000476837158203125 exactly.
        assert_eq!(
            js_to_fixed_trimmed(2f64.powi(-21)),
            "0.00000047683715820313"
        );
        assert_eq!(
            js_to_fixed_trimmed(-(2f64.powi(-21))),
            "-0.00000047683715820313"
        );
        assert_eq!(js_to_fixed_trimmed(9.9e-7), "0.00000099");
        assert_eq!(js_to_fixed_trimmed(-1e-25), "-0");
        assert_eq!(js_to_fixed_trimmed(5e-324), "0");
        assert_eq!(js_to_fixed_trimmed(1.5e300).len(), 301);
        assert_eq!(js_to_fixed_trimmed(1.2345e25), "12344999999999999704301568");
    }

    #[test]
    fn rounding_modes() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(0.49999999999999994), 0.0);
        assert_eq!(js_round(-0.6), -1.0);
        // Math.round(-0.3) and Math.round(-0.5) are -0; Math.round(0.3) is +0.
        assert!(js_round(-0.3) == 0.0 && js_round(-0.3).is_sign_negative());
        assert!(js_round(-0.5) == 0.0 && js_round(-0.5).is_sign_negative());
        assert!(js_round(-0.0).is_sign_negative());
        assert!(js_round(0.3) == 0.0 && js_round(0.3).is_sign_positive());
        assert!(js_round(0.0).is_sign_positive());
        assert!(round_to(-0.004, 2, Rounding::Round).is_sign_negative());
        assert_eq!(round_to(1.2345, 3, Rounding::Round), 1.235);
        assert_eq!(round_to(1.0005, 3, Rounding::Round), 1.001);
        // 0.5005 * 1000 is 500.49999999999994 in binary, as in JavaScript.
        assert_eq!(round_to(0.5005, 3, Rounding::Round), 0.5);
        assert_eq!(round_to(-1.5, 0, Rounding::Round), -1.0);
        assert_eq!(round_to(1.999, 2, Rounding::Trunc), 1.99);
        assert_eq!(round_to(-1.999, 2, Rounding::Trunc), -1.99);
        assert_eq!(round_to(1.001, 2, Rounding::Expand), 1.01);
        assert_eq!(round_to(-1.001, 2, Rounding::Expand), -1.01);
        assert_eq!(round_to(1.009, 2, Rounding::Floor), 1.0);
        assert_eq!(round_to(-1.001, 2, Rounding::Floor), -1.01);
        assert_eq!(round_to(1.001, 2, Rounding::Ceil), 1.01);
        assert_eq!(round_to(-1.009, 2, Rounding::Ceil), -1.0);
        assert_eq!(round_to(0.0625, 3, Rounding::Round), 0.063);
        assert_eq!(round_to(-0.0625, 3, Rounding::Round), -0.062);
    }

    fn dec(v: f64, min_int: usize, max_frac: u8, sign: SignDisplay) -> String {
        let mut s = String::new();
        format_decimal(&mut s, v, min_int, max_frac, sign, &LATN, '.');
        s
    }

    #[test]
    fn decimal_formatting() {
        assert_eq!(dec(1.0, 1, 3, SignDisplay::Auto), "1");
        assert_eq!(dec(1.5, 1, 3, SignDisplay::Auto), "1.5");
        assert_eq!(dec(0.0625, 1, 3, SignDisplay::Auto), "0.063");
        assert_eq!(dec(-0.0625, 1, 3, SignDisplay::Auto), "-0.063");
        assert_eq!(dec(1.005, 1, 2, SignDisplay::Auto), "1.01");
        assert_eq!(dec(0.9996, 1, 3, SignDisplay::Auto), "1");
        assert_eq!(dec(9.9996, 2, 3, SignDisplay::Auto), "10");
        assert_eq!(dec(99.9996, 1, 3, SignDisplay::Auto), "100");
        assert_eq!(dec(2.0, 3, 3, SignDisplay::Auto), "002");
        assert_eq!(dec(6.0, 2, 0, SignDisplay::Always), "+06");
        assert_eq!(dec(-6.0, 1, 0, SignDisplay::Always), "-6");
        assert_eq!(dec(0.0, 1, 0, SignDisplay::Always), "+0");
        assert_eq!(dec(-6.0, 1, 0, SignDisplay::Never), "6");
        assert_eq!(dec(-0.0, 1, 0, SignDisplay::Auto), "-0");
        assert_eq!(dec(-0.0001, 1, 3, SignDisplay::Auto), "-0");
        assert_eq!(dec(0.0004, 1, 3, SignDisplay::Auto), "0");
        assert_eq!(dec(1234567.891, 1, 3, SignDisplay::Auto), "1234567.891");
        assert_eq!(dec(1e21, 1, 3, SignDisplay::Auto), "1000000000000000000000");
        assert_eq!(dec(5e-324, 1, 3, SignDisplay::Auto), "0");
        assert_eq!(dec(0.5, 1, 0, SignDisplay::Auto), "1");
        assert_eq!(dec(1.5, 1, 0, SignDisplay::Auto), "2");
        assert_eq!(dec(2.5, 1, 0, SignDisplay::Auto), "3");
        assert_eq!(dec(f64::NAN, 1, 0, SignDisplay::Auto), "NaN");
        assert_eq!(dec(f64::MAX, 1, 3, SignDisplay::Auto).len(), 309);
        let mut s = String::new();
        format_decimal(&mut s, 1.5, 2, 3, SignDisplay::Auto, &ARAB, ',');
        assert_eq!(s, "٠١,٥");
    }
}
