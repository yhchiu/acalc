//! Display formatting: significant digits, digit grouping, and scientific notation.

use bigdecimal::BigDecimal;
use num_traits::Zero;

use super::num::{order_of, round_decimal, CalcNum};

#[derive(Clone, Copy, Debug)]
pub struct FormatOpts {
    pub sig_digits: usize,
    pub grouping: bool,
    /// Force scientific notation (the F-E key).
    pub scientific: bool,
}

pub fn format_number(n: &CalcNum, opts: FormatOpts) -> String {
    let sig = opts.sig_digits.max(1);
    if n.is_zero() {
        return if opts.scientific {
            "0e+0".to_string()
        } else {
            "0".to_string()
        };
    }
    let neg = n.is_negative();
    let bd = n.abs().to_bigdecimal(sig as u64 + 6);
    let rounded = round_decimal(&bd, sig as u64);
    if rounded.is_zero() {
        return if opts.scientific {
            "0e+0".to_string()
        } else {
            "0".to_string()
        };
    }
    let ord = order_of(&rounded);
    let use_sci = opts.scientific || ord >= sig as i64 || ord < -6;
    let body = if use_sci {
        format_sci(&rounded.abs(), ord)
    } else {
        format_plain(&rounded.abs(), opts.grouping)
    };
    if neg {
        format!("-{body}")
    } else {
        body
    }
}

fn format_plain(d: &BigDecimal, grouping: bool) -> String {
    let text = d.normalized().to_plain_string();
    let rest = text.strip_prefix('-').unwrap_or(&text);
    let (int_part, frac) = if let Some((a, b)) = rest.split_once('.') {
        (a, b.trim_end_matches('0'))
    } else {
        (rest, "")
    };
    let int_part = if int_part.is_empty() { "0" } else { int_part };
    let grouped = if grouping {
        group_digits(int_part)
    } else {
        int_part.to_string()
    };
    if frac.is_empty() {
        grouped
    } else {
        format!("{grouped}.{frac}")
    }
}

fn format_sci(d: &BigDecimal, order: i64) -> String {
    let norm = d.normalized();
    let (digits, _) = norm.as_bigint_and_exponent();
    let digs = digits.magnitude().to_str_radix(10);
    let mut mant = String::new();
    mant.push(digs.chars().next().unwrap_or('0'));
    let rest = digs.get(1..).unwrap_or("").trim_end_matches('0');
    if !rest.is_empty() {
        mant.push('.');
        mant.push_str(rest);
    }
    format!("{mant}e{order:+}")
}

fn group_digits(int_part: &str) -> String {
    let mut out = String::new();
    for (i, c) in int_part.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> CalcNum {
        CalcNum::parse(s).unwrap()
    }

    fn show(n: &CalcNum, sig: usize, grouping: bool, scientific: bool) -> String {
        format_number(
            n,
            FormatOpts {
                sig_digits: sig,
                grouping,
                scientific,
            },
        )
    }

    #[test]
    fn formats_point_one_plus_point_two() {
        let sum = n("0.1").add(&n("0.2")).unwrap();
        assert_eq!(show(&sum, 16, false, false), "0.3");
    }

    #[test]
    fn formats_one_third_and_times_three() {
        let third = n("1").div(&n("3")).unwrap();
        assert_eq!(show(&third, 16, false, false), "0.3333333333333333");
        let back = third.mul(&n("3")).unwrap();
        assert_eq!(show(&back, 16, false, false), "1");
        assert_eq!(show(&back, 32, false, false), "1");
    }

    #[test]
    fn grouping_and_sign() {
        assert_eq!(show(&n("1234567.89"), 16, true, false), "1,234,567.89");
        assert_eq!(show(&n("-1234567.5"), 16, true, false), "-1,234,567.5");
        assert_eq!(show(&n("1000"), 16, true, false), "1,000");
        assert_eq!(show(&n("-0.5"), 16, true, false), "-0.5");
    }

    #[test]
    fn scientific_notation() {
        assert_eq!(show(&n("1234.5"), 16, false, true), "1.2345e+3");
        assert_eq!(show(&n("0.000000123"), 16, false, false), "1.23e-7");
        assert_eq!(show(&n("10000000000000000"), 16, false, false), "1e+16");
        assert_eq!(show(&n("1"), 16, false, true), "1e+0");
        assert_eq!(show(&n("0"), 16, false, true), "0e+0");
        assert_eq!(show(&n("-12345"), 8, false, true), "-1.2345e+4");
    }

    #[test]
    fn trims_trailing_zeros() {
        assert_eq!(show(&n("1.5000"), 16, false, false), "1.5");
        assert_eq!(show(&n("10.0"), 16, false, false), "10");
    }
}
