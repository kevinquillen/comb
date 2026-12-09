//! Altered Rust translation of PHP 8.5.12's case-sensitive strnatcmp algorithm.
//! Copyright (C) 2000 Martin Pool; modified for PHP by Andrei Zmievski.
//! The complete notice is retained in compatibility/oracle/NATURAL-ORDER-LICENSE.txt.

use std::cmp::Ordering;

/// Compare bytes using C-locale natural order, without integer parsing/overflow.
/// The initial zero skip differs from zero-prefixed runs after a name prefix.
pub(super) fn compare(mut a: &[u8], mut b: &[u8]) -> Ordering {
    if a.is_empty() || b.is_empty() {
        return a.len().cmp(&b.len());
    }
    while a.first() == Some(&b'0') && a.get(1).is_some_and(u8::is_ascii_digit) {
        a = &a[1..];
    }
    while b.first() == Some(&b'0') && b.get(1).is_some_and(u8::is_ascii_digit) {
        b = &b[1..];
    }
    loop {
        a = whitespace(a);
        b = whitespace(b);
        if a.first().is_some_and(u8::is_ascii_digit) && b.first().is_some_and(u8::is_ascii_digit) {
            let left_aligned = a[0] == b'0' || b[0] == b'0';
            let mut bias = Ordering::Equal;
            while a.first().is_some_and(u8::is_ascii_digit)
                && b.first().is_some_and(u8::is_ascii_digit)
            {
                let order = a[0].cmp(&b[0]);
                if left_aligned && order != Ordering::Equal {
                    return order;
                }
                if bias == Ordering::Equal {
                    bias = order;
                }
                a = &a[1..];
                b = &b[1..];
            }
            let digits = a
                .first()
                .is_some_and(u8::is_ascii_digit)
                .cmp(&b.first().is_some_and(u8::is_ascii_digit));
            if digits != Ordering::Equal {
                return digits;
            }
            if !left_aligned && bias != Ordering::Equal {
                return bias;
            }
            if a.is_empty() || b.is_empty() {
                return a.len().cmp(&b.len());
            }
        }
        let order = a
            .first()
            .copied()
            .unwrap_or(0)
            .cmp(&b.first().copied().unwrap_or(0));
        if order != Ordering::Equal {
            return order;
        }
        if a.is_empty() || b.is_empty() {
            return a.len().cmp(&b.len());
        }
        a = &a[1..];
        b = &b[1..];
        if a.is_empty() || b.is_empty() {
            return a.len().cmp(&b.len());
        }
    }
}

/// Match isspace under the oracle's C locale, including vertical tab/form feed.
fn whitespace(mut value: &[u8]) -> &[u8] {
    while value
        .first()
        .is_some_and(|byte| matches!(byte, 9..=13 | 32))
    {
        value = &value[1..];
    }
    value
}

#[cfg(test)]
mod tests {
    use super::compare;
    use std::cmp::Ordering;

    #[test]
    fn zero_runs_whitespace_and_long_numbers_do_not_use_numeric_coercion() {
        for (a, b, expected) in [
            ("0002", "2", Ordering::Equal),
            ("A02", "A2", Ordering::Less),
            (" 02", " 2", Ordering::Less),
            ("A\u{b}2", "A 2", Ordering::Equal),
            ("A", "A ", Ordering::Less),
            ("A ", "A\t", Ordering::Equal),
            (
                "Rule99999999999999999999999",
                "Rule100000000000000000000000",
                Ordering::Less,
            ),
        ] {
            assert_eq!(compare(a.as_bytes(), b.as_bytes()), expected);
            assert_eq!(compare(b.as_bytes(), a.as_bytes()), expected.reverse());
        }
    }
}
