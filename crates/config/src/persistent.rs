//! Literal persistent configuration data without interpreting or executing PHP.
use std::collections::BTreeMap;
const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_ENTRIES: usize = 100_000;

/// Ordered string values with PHP array-key identity.
///
/// Numeric keys use canonical signed 64-bit decimal bytes. Other keys and all
/// values retain arbitrary bytes. Replacement preserves position; deletion and
/// reinsertion append at the end. This data layer has no autoloader, runtime-set
/// protection, file lookup/write or CLI effects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Data {
    entries: Vec<(Vec<u8>, Vec<u8>)>,
    indices: BTreeMap<Vec<u8>, usize>,
    bytes: usize,
}

/// An unsupported literal, malformed input or explicit resource bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Unsupported syntax at a zero-based offset into the original source.
    Syntax { offset: usize },
    /// Input/data/output exceeds 8 MiB or entry count exceeds 100,000.
    Limit,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Syntax { offset } => write!(
                f,
                "unsupported or malformed literal configuration at byte {offset}"
            ),
            Self::Limit => f.write_str("persistent configuration resource limit exceeded"),
        }
    }
}
impl std::error::Error for Error {}
impl Data {
    /// Borrow entries in insertion order, with numeric keys in canonical decimal.
    pub fn entries(&self) -> &[(Vec<u8>, Vec<u8>)] {
        &self.entries
    }
    /// Look up a byte key without modifying insertion order.
    pub fn get(&self, key: &[u8]) -> Option<&[u8]> {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_slice())
    }
    /// Update a string value in place; null deletes it. No file or autoloader runs.
    ///
    /// # Errors
    /// Returns Limit without changing the receiver when decoded entries exceed
    /// 8 MiB or 100,000 keys. Encoding separately checks its escaped output size.
    pub fn set(&mut self, key: &[u8], value: Option<&[u8]>) -> Result<(), Error> {
        let old = self.indices.get(key).copied();
        let Some(value) = value else {
            if let Some(index) = old {
                let (key, value) = self.entries.remove(index);
                self.bytes -= key.len() + value.len();
                self.indices.remove(&key);
                for position in self.indices.values_mut() {
                    if *position > index {
                        *position -= 1;
                    }
                }
            }
            return Ok(());
        };
        let previous = old.map_or(0, |index| {
            self.entries[index].0.len() + self.entries[index].1.len()
        });
        let size = self
            .bytes
            .saturating_sub(previous)
            .saturating_add(key.len())
            .saturating_add(value.len());
        if size > MAX_BYTES || (old.is_none() && self.entries.len() == MAX_ENTRIES) {
            return Err(Error::Limit);
        }
        if let Some(index) = old {
            self.entries[index].1 = value.to_vec();
        } else {
            self.indices.insert(key.to_vec(), self.entries.len());
            self.entries.push((key.to_vec(), value.to_vec()));
        }
        self.bytes = size;
        Ok(())
    }
    /// Parse literal CodeSniffer.conf data; never evaluate executable PHP.
    ///
    /// Accepts one phpCodeSnifferConfig assignment to `array (...)` or `[...]`,
    /// explicit string/canonical integer keys and string values. Single-quoted
    /// strings preserve PHP quote/backslash rules. Literal concatenations and
    /// the exact double-quoted NUL token emitted by var_export are supported.
    /// Comments, expressions, scalar/nested values, alternate assignments,
    /// interpolation and trailing statements fail explicitly. A PHP opening tag
    /// is required; the closing tag and its final newline are optional.
    ///
    /// ```
    /// use comb_config::persistent::Data;
    /// let mut data = Data::parse(b"<?php $phpCodeSnifferConfig = ['default_standard'=>'PSR12'];")?;
    /// data.set(b"report_width", Some(b"120"))?;
    /// assert_eq!(Data::parse(&data.encode()?)?, data);
    /// # Ok::<(), comb_config::persistent::Error>(())
    /// ```
    ///
    /// # Errors
    /// Rejects malformed/unsupported syntax with its byte offset. Source size is
    /// bounded to 8 MiB and parsed entry count to 100,000, including duplicates.
    pub fn parse(source: &[u8]) -> Result<Self, Error> {
        if source.len() > MAX_BYTES {
            return Err(Error::Limit);
        }
        Parser { source, at: 0 }.document()
    }
    /// Serialize exactly the string-valued array format emitted by pinned Config.
    ///
    /// # Errors
    /// Returns Limit if the encoded document exceeds the explicit bound.
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let mut output = b"<?php\n $phpCodeSnifferConfig = array (\n".to_vec();
        for (key, value) in &self.entries {
            output.extend_from_slice(b"  ");
            if integer_key(key) {
                output.extend_from_slice(key);
            } else {
                string(key, &mut output);
            }
            output.extend_from_slice(b" => ");
            string(value, &mut output);
            output.extend_from_slice(b",\n");
            if output.len() > MAX_BYTES {
                return Err(Error::Limit);
            }
        }
        output.extend_from_slice(b");\n?>");
        if output.len() > MAX_BYTES {
            return Err(Error::Limit);
        }
        Ok(output)
    }
}

/// Recognize PHP's canonical signed 64-bit array-key spellings.
fn integer_key(key: &[u8]) -> bool {
    std::str::from_utf8(key)
        .ok()
        .and_then(|key| key.parse::<i64>().ok())
        .is_some_and(|number| number.to_string().as_bytes() == key)
}

/// Emit PHP var_export's quote/backslash escaping and NUL concatenation.
fn string(value: &[u8], output: &mut Vec<u8>) {
    output.push(b'\'');
    for byte in value {
        match byte {
            0 => output.extend_from_slice(b"' . \"\\0\" . '"),
            b'\'' | b'\\' => {
                output.push(b'\\');
                output.push(*byte);
            }
            _ => output.push(*byte),
        }
    }
    output.push(b'\'');
}

/// Byte cursor for a finite data grammar, never a PHP interpreter.
struct Parser<'a> {
    source: &'a [u8],
    at: usize,
}
impl Parser<'_> {
    fn error(&self) -> Error {
        Error::Syntax { offset: self.at }
    }
    fn whitespace(&mut self) {
        while self
            .source
            .get(self.at)
            .is_some_and(|b| matches!(b, 9..=13 | 32))
        {
            self.at += 1;
        }
    }
    fn take(&mut self, token: &[u8]) -> bool {
        self.whitespace();
        if self.source[self.at..].starts_with(token) {
            self.at += token.len();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, token: &[u8]) -> Result<(), Error> {
        if self.take(token) {
            Ok(())
        } else {
            Err(self.error())
        }
    }
    fn document(mut self) -> Result<Data, Error> {
        if !self.source.starts_with(b"<?php") {
            return Err(self.error());
        }
        self.at = 5;
        if !self
            .source
            .get(self.at)
            .is_some_and(|b| matches!(b, 9..=13 | 32))
        {
            return Err(self.error());
        }
        self.expect(b"$phpCodeSnifferConfig")?;
        self.expect(b"=")?;
        let close = if self.take(b"[") {
            b"]".as_slice()
        } else {
            self.expect(b"array")?;
            self.expect(b"(")?;
            b")".as_slice()
        };
        let mut data = Data::default();
        let mut entries = 0;
        if !self.take(close) {
            loop {
                entries += 1;
                if entries > MAX_ENTRIES {
                    return Err(Error::Limit);
                }
                self.whitespace();
                let key = if self
                    .source
                    .get(self.at)
                    .is_some_and(|b| *b == b'-' || b.is_ascii_digit())
                {
                    let start = self.at;
                    if self.source.get(self.at) == Some(&b'-') {
                        self.at += 1;
                    }
                    while self.source.get(self.at).is_some_and(u8::is_ascii_digit) {
                        self.at += 1;
                    }
                    let key = &self.source[start..self.at];
                    if !integer_key(key) {
                        return Err(self.error());
                    }
                    key.to_vec()
                } else {
                    self.expression()?
                };
                self.expect(b"=>")?;
                let value = self.expression()?;
                data.set(&key, Some(&value))?;
                if self.take(close) {
                    break;
                }
                self.expect(b",")?;
                if self.take(close) {
                    break;
                }
            }
        }
        self.expect(b";")?;
        self.whitespace();
        if self.source[self.at..].starts_with(b"?>") {
            self.at += 2;
            let tail = &self.source[self.at..];
            if !matches!(tail, b"" | b"\n" | b"\r\n") {
                return Err(self.error());
            }
        } else if self.at != self.source.len() {
            return Err(self.error());
        }
        Ok(data)
    }
    fn expression(&mut self) -> Result<Vec<u8>, Error> {
        let mut value = self.literal()?;
        while self.take(b".") {
            value.extend(self.literal()?);
        }
        Ok(value)
    }
    fn literal(&mut self) -> Result<Vec<u8>, Error> {
        if self.take(b"\"\\0\"") {
            return Ok(vec![0]);
        }
        self.expect(b"'")?;
        let mut value = Vec::new();
        while let Some(byte) = self.source.get(self.at).copied() {
            self.at += 1;
            if byte == b'\'' {
                return Ok(value);
            }
            if byte == b'\\'
                && self
                    .source
                    .get(self.at)
                    .is_some_and(|b| matches!(b, b'\\' | b'\''))
            {
                value.push(self.source[self.at]);
                self.at += 1;
            } else {
                value.push(byte);
            }
        }
        Err(self.error())
    }
}

/// Per-run configuration data with first-runtime-value protection.
/// Runtime changes do not restore already initialized settings or write files.
/// A later unprotected persistent write serializes all current data, including
/// runtime values, matching Config's temporary-data behavior.
///
/// ```
/// use comb_config::persistent::{Data, Runtime};
/// let mut state = Runtime::new(Data::default());
/// assert!(state.set_runtime(b"key", b"first")?);
/// assert!(!state.set(b"key", Some(b"later"))?);
/// assert_eq!(state.data().get(b"key"), Some(b"first".as_slice()));
/// # Ok::<(), comb_config::persistent::Error>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Runtime {
    data: Data,
    protected: std::collections::BTreeSet<Vec<u8>>,
}
impl Runtime {
    /// Start a fresh protection history over loaded literal configuration data.
    pub fn new(data: Data) -> Self {
        Self {
            data,
            protected: Default::default(),
        }
    }
    /// Borrow current data, including runtime values that a later write serializes.
    pub fn data(&self) -> &Data {
        &self.data
    }
    /// Set/delete temporary data unless a runtime value protects the key.
    ///
    /// # Errors
    /// Propagates data resource limits without changing protection or data.
    pub fn set(&mut self, key: &[u8], value: Option<&[u8]>) -> Result<bool, Error> {
        if self.protected.contains(key) {
            return Ok(false);
        }
        self.data.set(key, value)?;
        Ok(true)
    }
    /// Apply --runtime-set: the first value wins and blocks later mutations.
    ///
    /// # Errors
    /// Propagates data resource limits; a failed new key is not protected.
    pub fn set_runtime(&mut self, key: &[u8], value: &[u8]) -> Result<bool, Error> {
        let changed = self.set(key, Some(value))?;
        self.protected.insert(key.to_vec());
        Ok(changed)
    }
}
