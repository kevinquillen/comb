//! Lossless namespace attribute metadata without schema or entity resolution.
use super::{Context, Error, ErrorKind, Frame, MAX_NODES};
use quick_xml::{XmlVersion, events::BytesStart};
use std::collections::{BTreeMap, BTreeSet};

const XML_URI: &[u8] = b"http://www.w3.org/XML/1998/namespace";
const XMLNS_URI: &[u8] = b"http://www.w3.org/2000/xmlns/";

/// Scoped prefix presence for qualified XML names, not directive lookup.
/// Counts avoid cloning ancestor URI maps; actual names/URIs stay in the model.
#[derive(Default)]
pub(super) struct Scope {
    prefixes: BTreeMap<Vec<u8>, usize>,
    attributes: usize,
}
impl Scope {
    /// Report cumulative metadata work, including already closed elements.
    pub fn total(&self) -> usize {
        self.attributes
    }

    /// Admit the built-in xml prefix or an in-scope declaration.
    fn contains(&self, prefix: &[u8]) -> bool {
        prefix == b"xml" || self.prefixes.contains_key(prefix)
    }

    /// Enter declarations after complete validation of the current start tag.
    pub fn enter(&mut self, frame: &Frame) {
        self.attributes += frame.node.namespace_attributes.len();
        for prefix in &frame.declarations {
            *self.prefixes.entry(prefix.clone()).or_default() += 1;
        }
    }

    /// Restore the parent's prefix scope; a missing counter is an internal failure.
    pub fn leave(&mut self, frame: &Frame) -> Option<()> {
        for prefix in &frame.declarations {
            let count = self.prefixes.get_mut(prefix)?;
            *count = count.checked_sub(1)?;
            if *count == 0 {
                self.prefixes.remove(prefix);
            }
        }
        Some(())
    }
}

/// XML 1.0 Fifth Edition NameStartChar ranges, excluding the namespace colon.
/// Unicode character categories alone would accept a different name grammar.
fn name_start(character: char) -> bool {
    matches!(character,
        'A'..='Z' | '_' | 'a'..='z'
        | '\u{c0}'..='\u{d6}' | '\u{d8}'..='\u{f6}' | '\u{f8}'..='\u{2ff}'
        | '\u{370}'..='\u{37d}' | '\u{37f}'..='\u{1fff}'
        | '\u{200c}'..='\u{200d}' | '\u{2070}'..='\u{218f}'
        | '\u{2c00}'..='\u{2fef}' | '\u{3001}'..='\u{d7ff}'
        | '\u{f900}'..='\u{fdcf}' | '\u{fdf0}'..='\u{fffd}'
        | '\u{10000}'..='\u{effff}')
}

/// Validate a UTF-8 NCName with distinct initial and continuation characters.
/// Matching retains exact code points without Unicode normalization.
pub(super) fn ncname(value: &[u8]) -> bool {
    let Ok(value) = std::str::from_utf8(value) else {
        return false;
    };
    let mut characters = value.chars();
    characters.next().is_some_and(name_start)
        && characters.all(|character| {
            name_start(character)
                || matches!(character,
            '-' | '.' | '0'..='9' | '\u{b7}' | '\u{300}'..='\u{36f}'
            | '\u{203f}'..='\u{2040}')
        })
}

/// Validate an element QName against its own declarations and ancestor scope.
/// URI identity does not turn a prefixed child into an ordinary directive.
pub(super) fn validate_element(
    context: &Context<'_>,
    name: &[u8],
    local: &BTreeSet<Vec<u8>>,
    parent: &Scope,
    offset: usize,
) -> Result<(), Error> {
    let Some(at) = name.iter().position(|byte| *byte == b':') else {
        return if ncname(name) {
            Ok(())
        } else {
            Err(context.error(ErrorKind::Malformed, offset, "invalid XML element name"))
        };
    };
    let (prefix, suffix) = (&name[..at], &name[at + 1..]);
    if !ncname(prefix) || !ncname(suffix) {
        return Err(context.error(
            ErrorKind::Malformed,
            offset,
            "invalid XML qualified element name",
        ));
    }
    if prefix != b"xmlns" && (local.contains(prefix) || parent.contains(prefix)) {
        return Ok(());
    }
    Err(context.error(
        ErrorKind::Unsupported,
        offset,
        "unbound or reserved XML element prefix",
    ))
}

/// Ordinary attributes on inert subtrees still obey XML's unqualified name grammar.
pub(super) fn validate_unqualified(
    context: &Context<'_>,
    name: &[u8],
    offset: usize,
) -> Result<(), Error> {
    if ncname(name) {
        Ok(())
    } else {
        Err(context.error(ErrorKind::Malformed, offset, "invalid XML attribute name"))
    }
}

/// Identify declaration and qualified attributes before ordinary PHPCS settings.
pub(super) fn is_metadata(name: &[u8]) -> bool {
    name == b"xmlns" || name.contains(&b':')
}

/// Validate all declarations before attributes, independent of source order.
/// Default declarations remain metadata; invalid/reserved bindings fail explicitly.
pub(super) fn declarations(
    context: &Context<'_>,
    token: &BytesStart<'_>,
    offset: usize,
    scope: &Scope,
) -> Result<BTreeSet<Vec<u8>>, Error> {
    let mut result = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for attribute in token.attributes().with_checks(false) {
        let attribute = attribute.map_err(|e| context.error(ErrorKind::Malformed, offset, e))?;
        if !seen.insert(attribute.key.as_ref().to_vec()) {
            return Err(context.error(ErrorKind::Malformed, offset, "duplicate XML attribute"));
        }
        if seen.len() > MAX_NODES {
            return Err(context.error(
                ErrorKind::ResourceLimit,
                offset,
                "XML attribute count limit exceeded",
            ));
        }
        let prefix = if attribute.key.as_ref() == b"xmlns" {
            b"".as_slice()
        } else if let Some(prefix) = attribute.key.as_ref().strip_prefix(b"xmlns:") {
            prefix
        } else {
            continue;
        };
        let uri = attribute
            .normalized_value(XmlVersion::Explicit1_0)
            .map_err(|e| context.error(ErrorKind::Malformed, offset, e))?;
        let uri = uri.as_bytes();
        if !prefix.is_empty() && !ncname(prefix) {
            return Err(context.error(
                ErrorKind::Malformed,
                offset,
                "invalid XML namespace prefix",
            ));
        }
        if prefix == b"xmlns"
            || (!prefix.is_empty() && uri.is_empty())
            || (prefix == b"xml" && uri != XML_URI)
            || (prefix != b"xml" && uri == XML_URI)
            || uri == XMLNS_URI
        {
            return Err(context.error(
                ErrorKind::Unsupported,
                offset,
                "unsupported XML namespace declaration",
            ));
        }
        result.insert(prefix.to_vec());
        if result.len().saturating_add(scope.total()) > MAX_NODES {
            return Err(context.error(
                ErrorKind::ResourceLimit,
                offset,
                "XML namespace attribute limit exceeded",
            ));
        }
    }
    Ok(result)
}

/// Require an explicit or built-in binding without interpreting qualified values.
/// An attribute prefix never turns its local name into an unqualified PHPCS option.
pub(super) fn validate_attribute(
    context: &Context<'_>,
    name: &[u8],
    local: &BTreeSet<Vec<u8>>,
    parent: &Scope,
    offset: usize,
) -> Result<(), Error> {
    if name == b"xmlns" {
        return Ok(());
    }
    let Some(at) = name.iter().position(|b| *b == b':') else {
        return Err(context.error(
            ErrorKind::Unsupported,
            offset,
            "unsupported default XML namespace",
        ));
    };
    let (prefix, suffix) = (&name[..at], &name[at + 1..]);
    if !ncname(prefix) || !ncname(suffix) {
        return Err(context.error(
            ErrorKind::Malformed,
            offset,
            "invalid XML qualified attribute name",
        ));
    }
    if prefix == b"xmlns" || local.contains(prefix) || parent.contains(prefix) {
        return Ok(());
    }
    Err(context.error(
        if prefix == b"xsi" {
            ErrorKind::Malformed
        } else {
            ErrorKind::Unsupported
        },
        offset,
        "unbound XML attribute prefix",
    ))
}

#[cfg(test)]
mod tests {
    use super::ncname;

    /// Continuation-only characters cannot start a name, and separators/invalid
    /// UTF-8 must not become accepted through character decoding.
    #[test]
    fn unicode_names_keep_initial_character_and_encoding_constraints() {
        for suffix in ["\u{b7}", "\u{300}", "\u{36f}", "\u{203f}", "\u{2040}"] {
            assert!(!ncname(suffix.as_bytes()));
            assert!(ncname(format!("a{suffix}").as_bytes()));
        }
        for value in ["", "a:b", "1name", "-name", "a b", "\u{e000}", "\u{f0000}"] {
            assert!(!ncname(value.as_bytes()), "{value:?}");
        }
        assert!(!ncname(&[0xed, 0xa0, 0x80]));
        assert!(ncname("规则".as_bytes()));
        assert!(ncname("\u{10000}".as_bytes()));
    }
}
