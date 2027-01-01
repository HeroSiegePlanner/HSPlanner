//! One way of writing numbers in every view: a comma between thousands and a dot
//! before decimals, as in the game, whatever language the system speaks.

/// Format a number using the saved `none`, `thousands`, `millions` or `billions` cap.
/// A thousands suffix starts at 10,000; the unit is chosen before rounding.
pub fn compact(value: f64, scale: &str) -> String {
    let cap = match scale {
        "billions" => 3,
        "millions" => 2,
        "thousands" => 1,
        _ => 0,
    };
    let magnitude = value.abs();
    let (unit, suffix) = if magnitude >= 1e9 && cap >= 3 {
        (1e9, "B")
    } else if magnitude >= 1e6 && cap >= 2 {
        (1e6, "M")
    } else if magnitude >= 1e4 && cap >= 1 {
        (1e3, "k")
    } else {
        (1., "")
    };
    let text = number(value / unit, usize::from(!suffix.is_empty()));
    format!("{text}{suffix}")
}

/// Near-equal bounds collapse into the first one.
pub fn compact_range((low, high): (f64, f64), scale: &str) -> String {
    let first = compact(low, scale);
    if (low - high).abs() < 0.5 {
        first
    } else {
        range(&first, &compact(high, scale))
    }
}

/// "12–15", and "-33.4 – -12.3" where the dash would run into a minus.
pub fn range(low: &str, high: &str) -> String {
    if low == high {
        low.to_owned()
    } else if low.starts_with('-') || high.starts_with('-') {
        format!("{low} – {high}")
    } else {
        format!("{low}–{high}")
    }
}

/// Fewer decimals as the value grows, so that ranges fit narrow columns.
pub fn adaptive(value: f64) -> String {
    let digits = match value.abs() {
        v if v >= 100. => 0,
        v if v >= 10. => 1,
        _ => 2,
    };
    number(value, digits)
}

pub fn adaptive_range((low, high): (f64, f64)) -> String {
    range(&adaptive(low), &adaptive(high))
}

/// "+53–64%": both bounds share one sign and one unit.
pub fn signed_stat(value: (f64, f64), is_percent: bool) -> String {
    let sign = if value.0 >= 0. { "+" } else { "" };
    let unit = if is_percent { "%" } else { "" };
    format!("{sign}{}{unit}", adaptive_range(value))
}

/// At most `fraction_digits` decimals, without trailing zeros.
pub fn number(value: f64, fraction_digits: usize) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-∞"
        } else {
            "∞"
        }
        .into();
    }

    let negative = value.is_sign_negative();
    let (integer, fraction) = decimal_parts(value.abs());
    let mut digits = format!("{integer}{fraction}").into_bytes();
    let keep = integer.len() + fraction_digits;
    let discarded = digits.get(keep..).unwrap_or_default();
    let first = discarded.first().copied().unwrap_or(b'0');
    // Plain values use Math.round (ties towards +infinity), whereas scaled
    // values use Intl's halfExpand rounding. Work on the shortest decimal
    // representation to avoid f64 multiplication and ties-to-even formatting.
    let increment = first > b'5'
        || (first == b'5'
            && (fraction_digits > 0 || !negative || discarded[1..].iter().any(|d| *d != b'0')));
    digits.truncate(keep);
    digits.resize(keep, b'0');
    if increment {
        let mut carry = true;
        for digit in digits.iter_mut().rev() {
            if *digit == b'9' {
                *digit = b'0';
            } else {
                *digit += 1;
                carry = false;
                break;
            }
        }
        if carry {
            digits.insert(0, b'1');
        }
    }
    let decimal_position = digits.len() - fraction_digits;
    let (integer, fraction) = digits.split_at(decimal_position);
    let mut output = String::new();
    if negative && digits.iter().any(|digit| *digit != b'0') {
        output.push('-');
    }
    for (index, digit) in integer.iter().enumerate() {
        if index > 0 && (integer.len() - index).is_multiple_of(3) {
            output.push(',');
        }
        output.push(*digit as char);
    }
    let fraction_end = fraction
        .iter()
        .rposition(|digit| *digit != b'0')
        .map_or(0, |index| index + 1);
    if fraction_end > 0 {
        output.push('.');
        output.extend(fraction[..fraction_end].iter().map(|digit| *digit as char));
    }
    output
}

/// Expand a shortest decimal representation without converting through an integer.
/// This also preserves values beyond u64 and very small finite values.
fn decimal_parts(value: f64) -> (String, String) {
    let text = value.to_string();
    let (mantissa, exponent) = text
        .split_once(['e', 'E'])
        .map_or((text.as_str(), 0), |(mantissa, exponent)| {
            (mantissa, exponent.parse::<i32>().unwrap_or(0))
        });
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mut digits = format!("{whole}{fraction}");
    let position = whole.len() as i32 + exponent;
    if position <= 0 {
        return (
            "0".into(),
            format!("{}{digits}", "0".repeat((-position) as usize)),
        );
    }
    let position = position as usize;
    if position >= digits.len() {
        digits.push_str(&"0".repeat(position - digits.len()));
        (digits, String::new())
    } else {
        let fraction = digits.split_off(position);
        (digits, fraction)
    }
}

#[cfg(test)]
mod tests {
    use super::{compact, compact_range, number, range, signed_stat};

    // Frozen outputs of Intl.NumberFormat("en-US") with the reference scales.
    const FIXTURES: &[(f64, &str, &str)] = &[
        (0., "billions", "0"),
        (999.5, "none", "1,000"),
        (9999., "billions", "9,999"),
        (9999.9, "billions", "10,000"),
        (10000., "billions", "10k"),
        (12345., "billions", "12.3k"),
        (-12345., "billions", "-12.3k"),
        (12350., "billions", "12.4k"),
        (-12350., "billions", "-12.4k"),
        (999999.9, "billions", "1,000k"),
        (1e6, "billions", "1M"),
        (2.5e9, "billions", "2.5B"),
        (2.5e9, "millions", "2,500M"),
        (2.5e9, "thousands", "2,500,000k"),
        (12345678., "none", "12,345,678"),
        (-1.5, "none", "-1"),
        (-0.5000000000000001, "none", "-1"),
        (1.25e9, "billions", "1.3B"),
        (-1.25e9, "billions", "-1.3B"),
        (1e25, "none", "10,000,000,000,000,000,000,000,000"),
        (f64::NAN, "billions", "NaN"),
        (f64::NEG_INFINITY, "none", "-∞"),
        (f64::MIN_POSITIVE, "none", "0"),
    ];

    #[test]
    fn large_numbers_match_the_reference_whatever_the_system_speaks() {
        for &(value, scale, text) in FIXTURES {
            assert_eq!(compact(value, scale), text, "{value} {scale}");
        }
    }

    #[test]
    fn a_number_groups_thousands_and_drops_empty_decimals() {
        for (value, digits, text) in [
            (12.5, 1, "12.5"),
            (12., 2, "12"),
            (0.125, 2, "0.13"),
            (1234.5, 2, "1,234.5"),
            (9_860_173.4, 0, "9,860,173"),
            (-0.04, 1, "0"),
            (-0.5, 0, "0"),
            (-33.42, 1, "-33.4"),
        ] {
            assert_eq!(number(value, digits), text, "{value} {digits}");
        }
    }

    #[test]
    fn a_range_keeps_its_dash_apart_from_a_minus() {
        assert_eq!(range("12", "15"), "12–15");
        assert_eq!(range("12", "12"), "12");
        assert_eq!(range("-33.4", "-12.3"), "-33.4 – -12.3");
        assert_eq!(range("-11.9", "9.21"), "-11.9 – 9.21");
    }

    #[test]
    fn a_large_range_that_reads_as_one_number_is_one_number() {
        assert_eq!(compact_range((12345., 67890.), "billions"), "12.3k–67.9k");
        assert_eq!(compact_range((12310., 12340.), "billions"), "12.3k");
        assert_eq!(compact_range((10.49, 10.51), "none"), "10");
        assert_eq!(compact_range((10., 10.5), "none"), "10–11");
    }

    #[test]
    fn a_stat_says_its_sign_and_unit_once_with_fewer_decimals_the_larger_it_is() {
        for (value, is_percent, text) in [
            ((270.44, 350.36), true, "+270–350%"),
            ((61.1, 85.07), false, "+61.1–85.1"),
            ((3.53, 4.), false, "+3.53–4"),
            ((66., 66.), true, "+66%"),
            ((99.996, 100.), false, "+100"),
            ((1_234.5, 2_000.), false, "+1,235–2,000"),
            ((-12., -4.), true, "-12 – -4%"),
        ] {
            assert_eq!(signed_stat(value, is_percent), text);
        }
    }
}
