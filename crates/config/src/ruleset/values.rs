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
    pub fn append(&mut self, value: Value) -> Result<(), super::properties::Error> {
        if self.exhausted {
            return Err(super::properties::Error::AppendOverflow);
        }
        self.insert(Key::Integer(self.next.unwrap_or(0)), value);
        Ok(())
    }
}

/// Trim only PHP's default trim bytes, then coerce empty/boolean/null strings.
/// Numeric strings, form feed and non-ASCII whitespace remain strings.
pub(super) fn scalar(bytes: &[u8]) -> Value {
    let trim = |b: &u8| matches!(*b, b' ' | b'\t' | b'\r' | b'\n' | 0 | 0x0b);
    let start = bytes.iter().position(|b| !trim(b)).unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|b| !trim(b))
        .map_or(start, |i| i + 1);
    let bytes = &bytes[start..end];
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
