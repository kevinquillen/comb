//! Ordered PHP-compatible declaration values; no expressions or extension code run.

/// PHP integer/string array-key identity, preserving raw string bytes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    Integer(i64),
    Bytes(Vec<u8>),
}
impl Key {
    /// Convert only canonical signed 64-bit integer spellings to integer keys.
    pub fn from_bytes(bytes: &[u8]) -> Self {
        std::str::from_utf8(bytes)
            .ok()
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|v| v.to_string().as_bytes() == bytes)
            .map_or_else(|| Self::Bytes(bytes.to_vec()), Self::Integer)
    }
}

/// Typed declaration values; numeric strings deliberately remain byte strings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Null,
    Boolean(bool),
    Bytes(Vec<u8>),
    Array(Array),
}

/// Ordered keys plus PHP's next append index, including negative-key behavior.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Array {
    entries: Vec<(Key, Value)>,
    next: Option<i64>,
    exhausted: bool,
}
impl Array {
    /// Borrow entries in insertion order; updates must use insert or append.
    pub fn entries(&self) -> &[(Key, Value)] {
        &self.entries
    }

    /// Replace a key in place or append it in insertion order.
    pub fn insert(&mut self, key: Key, value: Value) {
        if let Key::Integer(index) = key
            && !self.exhausted
            && self.next.is_none_or(|next| index >= next)
        {
            self.next = index.checked_add(1);
            self.exhausted = self.next.is_none();
        }
        if let Some(entry) = self.entries.iter_mut().find(|(old, _)| *old == key) {
            entry.1 = value;
        } else {
            self.entries.push((key, value));
        }
    }
    /// Append with the pinned PHP index rule, failing instead of wrapping at INT_MAX.
    ///
    /// # Errors
    ///
    /// Returns AppendOverflow after an INT_MAX key; leaves the array unchanged.
    pub fn append(&mut self, value: Value) -> Result<(), super::rules::Error> {
        if self.exhausted {
            return Err(super::rules::Error::AppendOverflow);
        }
        self.insert(Key::Integer(self.next.unwrap_or(0)), value);
        Ok(())
    }
}

/// Trim only PHP's default trim bytes, then coerce empty/boolean/null strings.
/// Numeric strings, form feed and non-ASCII whitespace remain strings.
pub(super) fn scalar(bytes: &[u8]) -> Value {
    let bytes = trimmed(bytes);
    if bytes.is_empty() || bytes.eq_ignore_ascii_case(b"null") {
        Value::Null
    } else if bytes.eq_ignore_ascii_case(b"true") {
        Value::Boolean(true)
    } else if bytes.eq_ignore_ascii_case(b"false") {
        Value::Boolean(false)
    } else {
        Value::Bytes(bytes.to_vec())
    }
}

/// Parse PHP's numeric string prefix using exact integer magnitude before float conversion.
pub(super) fn integer(value: &[u8]) -> i64 {
    let mut i = 0;
    while i < value.len() && matches!(value[i], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        i += 1;
    }
    let start = i;
    let negative = value.get(i) == Some(&b'-');
    if matches!(value.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    let digits = i;
    while value.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1;
    }
    let mut has_digits = i > digits;
    let mut floating = false;
    if value.get(i) == Some(&b'.') {
        floating = true;
        i += 1;
        let fraction = i;
        while value.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        has_digits |= i > fraction;
    }
    if !has_digits {
        return 0;
    }
    if matches!(value.get(i), Some(b'e' | b'E')) {
        let before = i;
        i += 1;
        if matches!(value.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let exponent = i;
        while value.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == exponent {
            i = before;
        } else {
            floating = true;
        }
    }
    if floating {
        let number = std::str::from_utf8(&value[start..i])
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        return if number.is_finite() { number as i64 } else { 0 };
    }
    let limit = if negative {
        i64::MAX as u64 + 1
    } else {
        i64::MAX as u64
    };
    let magnitude = value[digits..i].iter().fold(0_u64, |n, b| {
        n.saturating_mul(10)
            .saturating_add(u64::from(*b - b'0'))
            .min(limit)
    });
    if negative {
        if magnitude == limit {
            i64::MIN
        } else {
            -(magnitude as i64)
        }
    } else {
        magnitude as i64
    }
}

/// Borrow a string after PHP default trimming, including NUL but not form feed.
pub(super) fn trimmed(bytes: &[u8]) -> &[u8] {
    let trim = |b: &u8| matches!(*b, b' ' | b'\t' | b'\r' | b'\n' | 0 | 0x0b);
    let start = bytes.iter().position(|b| !trim(b)).unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|b| !trim(b))
        .map_or(start, |i| i + 1);
    &bytes[start..end]
}
