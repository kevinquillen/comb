//! Conservative namespace preflight for diagnostic recovery, never XML acceptance.
use super::OpenTag;
use quick_xml::{XmlVersion, events::BytesStart};
use std::collections::BTreeMap;

const XML_URI: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_URI: &str = "http://www.w3.org/2000/xmlns/";

/// Admit a conservative absolute URI subset and the built-in XML namespace URI.
/// Authority, paths, query strings and escapes require separate warning/recovery
/// evidence; these forms remain parser metadata without mapped diagnostics here.
fn uri(value: &str) -> bool {
    if value == XML_URI {
        return true;
    }
    let Some((scheme, rest)) = value.split_once(':') else {
        return false;
    };
    if !scheme
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        || !scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b))
        || rest.is_empty()
    {
        return false;
    }
    rest.bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"-._~:".contains(&byte))
}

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

/// Retain warning-free bindings and reject ambiguous expanded-attribute duplicates.
/// Malformed attribute syntax in namespace contexts stays unmapped; lexical-only
/// recovery without namespaces retains its independently verified behavior.
pub(super) fn declarations(
    token: &BytesStart<'_>,
    stack: &[OpenTag],
    work: &mut usize,
) -> Option<BTreeMap<String, String>> {
    let mut local = BTreeMap::new();
    if !token.as_ref().contains(&b':')
        && !token.as_ref().windows(5).any(|value| value == b"xmlns")
        && stack.iter().all(|tag| tag.declarations.is_empty())
    {
        return Some(local);
    }
    let mut attributes = Vec::new();
    for attribute in token.attributes().with_checks(false) {
        *work = work.checked_add(1)?;
        if *work > super::super::MAX_NODES {
            return None;
        }
        let attribute = attribute.ok()?;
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
                || (!value.is_empty() && !uri(&value))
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
    bound(super::name(token.name().as_ref())?, &local, stack)?;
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
