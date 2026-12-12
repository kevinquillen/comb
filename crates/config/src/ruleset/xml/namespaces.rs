//! Lossless namespace attribute metadata without schema or entity resolution.
use super::{Context, Error, ErrorKind, Frame, MAX_NODES};
use quick_xml::{XmlVersion, events::BytesStart};
use std::collections::{BTreeMap, BTreeSet};

const XML_URI: &[u8] = b"http://www.w3.org/XML/1998/namespace";
const XMLNS_URI: &[u8] = b"http://www.w3.org/2000/xmlns/";

/// Scoped prefix presence for opaque qualified attributes, not directive lookup.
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

/// Keep the verified unqualified ASCII prefix/local-name subset explicit.
fn ncname(value: &[u8]) -> bool {
    value
        .first()
        .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
        && value
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(b))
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
        if (!prefix.is_empty() && !ncname(prefix))
            || prefix == b"xmlns"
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
            ErrorKind::Unsupported,
            offset,
            "unsupported XML qualified attribute name",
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
