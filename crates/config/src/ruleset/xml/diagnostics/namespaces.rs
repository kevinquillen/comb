//! Conservative namespace preflight for diagnostic recovery, never XML acceptance.
use super::OpenTag;
use quick_xml::XmlVersion;
use std::collections::BTreeMap;

const XML_URI: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_URI: &str = "http://www.w3.org/2000/xmlns/";
mod uri;

/// Resolve a prefix from the current declarations or bounded ancestor frames.
fn binding<'a>(
    prefix: &str,
    local: &'a BTreeMap<String, String>,
    stack: &'a [OpenTag],
) -> Option<&'a str> {
    if prefix == "xml" {
        return Some(XML_URI);
    }
    local.get(prefix).map(String::as_str).or_else(|| {
        stack
            .iter()
            .rev()
            .find_map(|tag| tag.declarations.get(prefix).map(String::as_str))
    })
}

/// Reject unresolved/reserved prefixes before claiming a complete error sequence.
pub(super) fn bound(name: &str, local: &BTreeMap<String, String>, stack: &[OpenTag]) -> Option<()> {
    if let Some((prefix, _)) = name.split_once(':') {
        if prefix == "xmlns" {
            return None;
        }
        binding(prefix, local, stack)?;
    }
    Some(())
}

/// Resolve declarations completed by lexical recovery before a fatal construct.
/// Failed declaration values and namespace warnings keep the whole list unmapped.
pub(super) fn declarations(
    name: &str,
    recovery: &super::lexical::AttributeRecovery<'_>,
    stack: &[OpenTag],
    work: &mut usize,
) -> Option<BTreeMap<String, String>> {
    if recovery.failed_namespace {
        return None;
    }
    let mut local = BTreeMap::new();
    if !name.contains(':')
        && recovery.attributes.iter().all(|attribute| {
            attribute.key.as_ref() != b"xmlns" && !attribute.key.as_ref().contains(&b':')
        })
        && stack.iter().all(|tag| tag.declarations.is_empty())
    {
        return Some(local);
    }
    let mut attributes = Vec::new();
    for attribute in &recovery.attributes {
        *work = work.checked_add(1)?;
        if *work > super::super::MAX_NODES {
            return None;
        }
        let key = super::name(attribute.key.as_ref())?.to_owned();
        let prefix = if key == "xmlns" {
            Some("")
        } else {
            key.strip_prefix("xmlns:")
        };
        if let Some(prefix) = prefix {
            let value = attribute
                .normalized_value(XmlVersion::Explicit1_0)
                .ok()?
                .into_owned();
            if prefix == "xmlns"
                || (value.is_empty() && !prefix.is_empty())
                || (!value.is_empty() && !uri::valid(&value))
                || (prefix == "xml" && value != XML_URI)
                || (prefix != "xml" && value == XML_URI)
                || value == XMLNS_URI
                || local.insert(prefix.to_owned(), value).is_some()
            {
                return None;
            }
        } else {
            attributes.push(key);
        }
    }
    bound(name, &local, stack)?;
    let mut expanded = BTreeMap::new();
    for key in &attributes {
        if let Some((prefix, suffix)) = key.split_once(':') {
            let uri = binding(prefix, &local, stack)?;
            if prefix == "xmlns" {
                return None;
            }
            if let Some(previous) = expanded.insert((uri, suffix), key)
                && previous != key
            {
                return None;
            }
        }
    }
    Some(local)
}
