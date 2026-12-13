//! Conservative namespace preflight for diagnostic recovery, never XML acceptance.
//! Duplicate classification and relative-URI warnings follow libxml2 2.13.9
//! parser.c, Copyright (C) 1998-2012 Daniel Veillard. Its MIT notice is retained
//! in compatibility/oracle/LIBXML2-LICENSE.txt; no libxml runtime is linked.
use super::OpenTag;
use quick_xml::XmlVersion;
use std::collections::{BTreeMap, BTreeSet};

const XML_URI: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_URI: &str = "http://www.w3.org/2000/xmlns/";
mod uri;

/// Emit a reviewed default-namespace warning at the completed quoted value.
/// Pinned PHPCS does not enable libxml's pedantic prefixed-URI warnings. Lexical
/// recovery calls this before later attributes so warning/error order is retained.
pub(super) fn declaration_warning(
    attribute: &quick_xml::events::attributes::Attribute<'_>,
    end: usize,
    cursor: &mut super::Position<'_>,
    output: &mut Vec<super::XmlDiagnostic>,
) -> Option<()> {
    if attribute.key.as_ref() == b"xmlns" {
        let value = attribute.normalized_value(XmlVersion::Explicit1_0).ok()?;
        if uri::relative(&value) {
            super::lexical::warning(
                cursor,
                output,
                end,
                format!("xmlns: URI {value} is not absolute"),
            )?;
        }
    }
    Some(())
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

/// Resolve declarations completed by lexical recovery before a fatal construct.
/// Failed declarations and unreviewed warning paths keep the whole list unmapped.
/// First compare each expanded name to its original prefix. Libxml performs a
/// second QName pass only after multiple alias errors without a raw duplicate;
/// preserving that condition avoids changing repeated-alias error counts/order.
pub(super) fn declarations(
    name: &str,
    recovery: &super::lexical::AttributeRecovery<'_>,
    stack: &[OpenTag],
    work: &mut usize,
    cursor: &mut super::Position<'_>,
    output: &mut Vec<super::XmlDiagnostic>,
) -> Option<BTreeMap<String, String>> {
    if recovery.failed_namespace {
        return None;
    }
    let mut local = BTreeMap::new();
    let namespace_context = name.contains(':')
        || recovery.attributes.iter().any(|attribute| {
            attribute.key.as_ref() == b"xmlns" || attribute.key.as_ref().contains(&b':')
        })
        || stack.iter().any(|tag| !tag.declarations.is_empty());
    let mut attributes = Vec::new();
    for attribute in &recovery.attributes {
        if namespace_context {
            *work = work.checked_add(1)?;
            if *work > super::super::MAX_NODES {
                return None;
            }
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
                || (!value.is_empty() && !uri::valid(&value) && !uri::relative(&value))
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
    let mut first = BTreeMap::new();
    let mut raw_errors = 0;
    let mut alias_errors = 0;
    for key in &attributes {
        let (prefix, suffix, uri) = if let Some((prefix, suffix)) = key.split_once(':') {
            if prefix == "xmlns" {
                return None;
            }
            (prefix, suffix, Some(binding(prefix, &local, stack)?))
        } else {
            ("", key.as_str(), None)
        };
        match first.entry((uri, suffix)) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(prefix);
            }
            std::collections::btree_map::Entry::Occupied(entry) => {
                if *entry.get() == prefix {
                    super::lexical::emit(
                        cursor,
                        output,
                        recovery.end,
                        format!("Attribute {key} redefined"),
                    )?;
                    raw_errors += 1;
                } else {
                    super::lexical::warning(
                        cursor,
                        output,
                        recovery.end,
                        format!("Namespaced Attribute {suffix} in '{}' redefined", uri?),
                    )?;
                    alias_errors += 1;
                }
            }
        }
    }
    if raw_errors == 0 && alias_errors > 1 {
        let mut raw = BTreeSet::new();
        for key in &attributes {
            if key.contains(':') && !raw.insert(key) {
                super::lexical::emit(
                    cursor,
                    output,
                    recovery.end,
                    format!("Attribute {key} redefined"),
                )?;
            }
        }
    }
    super::lexical::finish(name, recovery, cursor, output)?;
    Some(local)
}
