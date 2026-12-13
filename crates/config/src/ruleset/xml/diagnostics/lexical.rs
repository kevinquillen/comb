//! Verified lexical error recovery; no entity resolver or execution is available.
use super::{Position, XmlDiagnostic, name, valid_char, whitespace};
use quick_xml::{events::attributes::Attribute, name::QName};
use std::borrow::Cow;

/// Append a bounded diagnostic at an original-source byte boundary.
/// Returns None on the message bound or an invalid/retreating UTF-8 boundary.
pub(super) fn emit(
    cursor: &mut Position<'_>,
    output: &mut Vec<XmlDiagnostic>,
    offset: usize,
    message: impl Into<String>,
) -> Option<()> {
    if output.len() >= 100 {
        return None;
    }
    let (line, column) = cursor.advance(offset)?;
    output.push(XmlDiagnostic {
        fatal: true,
        line,
        column,
        message: message.into(),
    });
    Some(())
}

/// Consume only the unqualified ASCII name subset used by this recovery path.
fn scan_name(source: &[u8], start: usize) -> Option<usize> {
    let mut end = start;
    while source
        .get(end)
        .is_some_and(|b| b.is_ascii_alphanumeric() || b"_.-".contains(b))
    {
        end += 1;
    }
    name(source.get(start..end)?)?;
    if source.get(end) == Some(&b':') {
        return None;
    }
    Some(end)
}

/// Consume a complete QName for attributes; entity-reference grammar stays separate.
fn scan_attribute_name(source: &[u8], start: usize) -> Option<usize> {
    let rest = source.get(start..)?;
    let end = start
        + rest
            .iter()
            .position(|b| whitespace(*b) || b"=<>/'\"".contains(b))
            .unwrap_or(rest.len());
    name(source.get(start..end)?)?;
    Some(end)
}

/// Skip lexical XML whitespace without normalizing its original bytes.
fn space(source: &[u8], mut at: usize) -> usize {
    while source.get(at).is_some_and(|b| whitespace(*b)) {
        at += 1;
    }
    at
}

/// Reference recovery retains the stopping point and libxml's zero-value attribute failure.
pub(super) struct Reference {
    pub end: usize,
    pub zero: bool,
}

/// Observe predefined, undefined, unfinished and numeric references as data only.
/// Unverified numeric syntax and namespace-bearing names remain unmapped.
pub(super) fn reference(
    source: &[u8],
    start: usize,
    cursor: &mut Position<'_>,
    output: &mut Vec<XmlDiagnostic>,
) -> Option<Reference> {
    let mut at = start.checked_add(1)?;
    if source.get(at) == Some(&b'#') {
        at += 1;
        let hexadecimal = source.get(at) == Some(&b'x');
        if hexadecimal {
            at += 1;
        }
        let digits = at;
        let mut value = 0u64;
        while let Some(digit) = source
            .get(at)
            .and_then(|b| char::from(*b).to_digit(if hexadecimal { 16 } else { 10 }))
        {
            value = value
                .saturating_mul(if hexadecimal { 16 } else { 10 })
                .saturating_add(u64::from(digit));
            at += 1;
        }
        if at == digits && source.get(at) == Some(&b';') {
            return None;
        }
        if source.get(at) != Some(&b';') {
            if at != digits {
                return None;
            }
            emit(
                cursor,
                output,
                at,
                if hexadecimal {
                    "CharRef: invalid hexadecimal value"
                } else {
                    "CharRef: invalid decimal value"
                },
            )?;
            emit(
                cursor,
                output,
                at,
                "xmlParseCharRef: invalid xmlChar value 0",
            )?;
            return Some(Reference {
                end: at,
                zero: true,
            });
        }
        at += 1;
        if value > 0x10ffff {
            emit(
                cursor,
                output,
                at,
                "xmlParseCharRef: character reference out of bounds",
            )?;
        } else if !u32::try_from(value)
            .ok()
            .and_then(char::from_u32)
            .is_some_and(valid_char)
        {
            emit(
                cursor,
                output,
                at,
                format!("xmlParseCharRef: invalid xmlChar value {value}"),
            )?;
        }
        return Some(Reference {
            end: at,
            zero: value == 0,
        });
    }
    let Some(end) = scan_name(source, at) else {
        if source.get(at).is_some_and(|b| *b >= 128 || *b == b':') {
            return None;
        }
        emit(cursor, output, at, "xmlParseEntityRef: no name")?;
        return Some(Reference {
            end: at,
            zero: false,
        });
    };
    let identifier = std::str::from_utf8(source.get(at..end)?).ok()?;
    at = end;
    if source.get(at) != Some(&b';') {
        emit(cursor, output, at, "EntityRef: expecting ';'")?;
    } else {
        at += 1;
        if !matches!(identifier, "amp" | "lt" | "gt" | "apos" | "quot") {
            emit(
                cursor,
                output,
                at,
                format!("Entity '{identifier}' not defined"),
            )?;
        }
    }
    Some(Reference {
        end: at,
        zero: false,
    })
}

/// Mark a fatal attribute construct, deferring final tag detail until name checks.
fn construct(
    cursor: &mut Position<'_>,
    output: &mut Vec<XmlDiagnostic>,
    offset: usize,
    recovery: &mut AttributeRecovery<'_>,
) -> Option<()> {
    emit(cursor, output, offset, "attributes construct error")?;
    recovery.end = offset;
    recovery.unfinished = true;
    Some(())
}

/// Append a nonfatal namespace warning; collection requires a separate fatal error.
pub(super) fn warning(
    cursor: &mut Position<'_>,
    output: &mut Vec<XmlDiagnostic>,
    offset: usize,
    message: String,
) -> Option<()> {
    emit(cursor, output, offset, message)?;
    output.last_mut()?.fatal = false;
    Some(())
}

/// Emit deferred unfinished-tag detail after ordered raw/expanded-name issues.
pub(super) fn finish(
    tag: &str,
    recovery: &AttributeRecovery<'_>,
    cursor: &mut Position<'_>,
    output: &mut Vec<XmlDiagnostic>,
) -> Option<()> {
    if recovery.unfinished {
        emit(
            cursor,
            output,
            recovery.end,
            format!(
                "Couldn't find end of Start Tag {} line {}",
                super::local_name(tag),
                recovery.line
            ),
        )?;
    }
    Some(())
}

/// Completed attributes and fatal stopping state from one bounded lexical pass.
/// Raw values stay borrowed; only namespace declarations need XML decoding.
pub(super) struct AttributeRecovery<'a> {
    pub attributes: Vec<Attribute<'a>>,
    pub stopped: bool,
    pub failed_namespace: bool,
    pub line: usize,
    pub end: usize,
    pub unfinished: bool,
}

/// Recover attribute diagnostics over one original start-tag range.
/// Retain completed lexical attributes alongside the observed stopping point.
/// Failed declarations remain explicit so namespace preflight cannot infer bindings.
pub(super) fn attributes<'a>(
    source: &'a [u8],
    before: usize,
    after: usize,
    tag: &str,
    cursor: &mut Position<'_>,
    output: &mut Vec<XmlDiagnostic>,
) -> Option<AttributeRecovery<'a>> {
    let (line, _) = cursor.advance(before)?;
    let mut at = before.checked_add(1 + tag.len())?;
    let mut recovery = AttributeRecovery {
        attributes: Vec::new(),
        stopped: false,
        failed_namespace: false,
        line,
        end: before,
        unfinished: false,
    };
    loop {
        at = space(source, at);
        if at >= after {
            if !recovery.attributes.is_empty() {
                construct(cursor, output, at, &mut recovery)?;
                recovery.stopped = true;
                return Some(recovery);
            }
            recovery.end = at;
            recovery.unfinished = true;
            recovery.stopped = true;
            return Some(recovery);
        }
        if source.get(at) == Some(&b'>') || source.get(at..at + 2) == Some(b"/>") {
            break;
        }
        let end = scan_attribute_name(source, at)?;
        let key = std::str::from_utf8(source.get(at..end)?).ok()?;
        let namespace = key == "xmlns" || key.starts_with("xmlns:");
        at = space(source, end);
        if source.get(at) != Some(&b'=') {
            recovery.failed_namespace |= namespace;
            emit(
                cursor,
                output,
                at,
                format!(
                    "Specification mandates value for attribute {}",
                    super::local_name(key)
                ),
            )?;
            if source.get(at) == Some(&b'>') || source.get(at..at + 2) == Some(b"/>") {
                continue;
            }
            construct(cursor, output, at, &mut recovery)?;
            recovery.stopped = true;
            return Some(recovery);
        }
        at = space(source, at + 1);
        let quote = source.get(at).copied();
        if !matches!(quote, Some(b'\'' | b'"')) {
            recovery.failed_namespace |= namespace;
            emit(cursor, output, at, "AttValue: \" or ' expected")?;
            if source.get(at) == Some(&b'>') || source.get(at..at + 2) == Some(b"/>") {
                continue;
            }
            construct(cursor, output, at, &mut recovery)?;
            recovery.stopped = true;
            return Some(recovery);
        }
        at += 1;
        let value_start = at;
        while at < after && source.get(at).copied() != quote {
            match source[at] {
                b'<' => emit(
                    cursor,
                    output,
                    at,
                    "Unescaped '<' not allowed in attributes values",
                )?,
                b'&' => {
                    let result = reference(source, at, cursor, output)?;
                    at = result.end;
                    if result.zero {
                        recovery.failed_namespace |= namespace;
                        construct(cursor, output, at, &mut recovery)?;
                        recovery.stopped = true;
                        return Some(recovery);
                    }
                    continue;
                }
                _ => (),
            }
            at += 1;
        }
        if at >= after {
            recovery.failed_namespace |= namespace;
            emit(cursor, output, after, "AttValue: ' expected")?;
            construct(cursor, output, after, &mut recovery)?;
            recovery.stopped = true;
            return Some(recovery);
        }
        if recovery.attributes.len() >= super::super::MAX_NODES {
            return None;
        }
        recovery.attributes.push(Attribute {
            key: QName(key.as_bytes()),
            value: Cow::Borrowed(source.get(value_start..at)?),
        });
        at += 1;
        super::namespaces::declaration_warning(recovery.attributes.last()?, at, cursor, output)?;
        if source
            .get(at)
            .is_some_and(|b| !whitespace(*b) && !b"/>".contains(b))
        {
            construct(cursor, output, at, &mut recovery)?;
            recovery.stopped = true;
            return Some(recovery);
        }
    }
    recovery.end = at;
    Some(recovery)
}

/// Parse a fully quoted declaration value in the otherwise supported UTF-8 grammar.
fn declaration_value<'a>(source: &'a [u8], at: &mut usize, key: &[u8]) -> Option<&'a [u8]> {
    if source.get(*at..*at + key.len())? != key {
        return None;
    }
    *at = space(source, *at + key.len());
    if source.get(*at) != Some(&b'=') {
        return None;
    }
    *at = space(source, *at + 1);
    let quote = *source.get(*at)?;
    if !matches!(quote, b'\'' | b'"') {
        return None;
    }
    *at += 1;
    let start = *at;
    while source.get(*at).is_some_and(|b| *b != quote) {
        *at += 1;
    }
    let value = source.get(start..*at)?;
    source.get(*at)?;
    *at = space(source, *at + 1);
    Some(value)
}

/// Handle supported declarations and verified ordering/duplicate-setting failures.
/// Alternate versions, encodings and unverified declaration syntax stay unmapped.
pub(super) fn declaration(
    source: &[u8],
    before: usize,
    after: usize,
    cursor: &mut Position<'_>,
    output: &mut Vec<XmlDiagnostic>,
) -> Option<bool> {
    let mut at = before + 5;
    let bom = usize::from(source.starts_with(b"\xef\xbb\xbf")) * 3;
    if before != bom || !source.get(at).is_some_and(|b| whitespace(*b)) {
        emit(
            cursor,
            output,
            at,
            "XML declaration allowed only at the start of the document",
        )?;
        return Some(true);
    }
    at = space(source, at);
    if source.get(at..at + 7) == Some(b"version") {
        if declaration_value(source, &mut at, b"version")? != b"1.0" {
            return None;
        }
    } else {
        emit(
            cursor,
            output,
            at,
            "Malformed declaration expecting version",
        )?;
        emit(cursor, output, at, "Blank needed here")?;
    }
    if source.get(at..at + 8) == Some(b"encoding")
        && !declaration_value(source, &mut at, b"encoding")?.eq_ignore_ascii_case(b"UTF-8")
    {
        return None;
    }
    if source.get(at..at + 10) == Some(b"standalone")
        && !matches!(
            declaration_value(source, &mut at, b"standalone")?,
            b"yes" | b"no"
        )
    {
        return None;
    }
    if source.get(at..at + 2) == Some(b"?>") && at + 2 == after {
        return Some(false);
    }
    emit(cursor, output, at, "parsing XML declaration: '?>' expected")?;
    Some(true)
}

/// Recover verified EOF lexical failures; returns an optional closing tag to compare.
pub(super) fn unfinished(
    source: &[u8],
    before: usize,
    cursor: &mut Position<'_>,
    output: &mut Vec<XmlDiagnostic>,
    stack: &[super::OpenTag],
    namespace_work: &mut usize,
) -> Option<Option<String>> {
    let rest = source.get(before..)?;
    if let Some(body) = rest.strip_prefix(b"<!--") {
        if body.windows(2).any(|b| b == b"--") {
            return None;
        }
        emit(cursor, output, source.len(), "Comment not terminated")?;
    } else if let Some(body) = rest.strip_prefix(b"<![CDATA[") {
        let body = std::str::from_utf8(body).ok()?;
        let count = body.chars().count();
        let message = if count < 2 {
            "Unregistered error message".into()
        } else {
            let prefix: String = body.chars().take(count - 2).collect();
            let preview = prefix.get(..prefix.len().min(50))?;
            format!("CData section not finished\n{preview}")
                .trim_end_matches(['\r', '\n'])
                .to_owned()
        };
        emit(cursor, output, source.len(), message)?;
    } else if rest.starts_with(b"</") {
        let end = scan_attribute_name(source, before + 2)?;
        let closing = std::str::from_utf8(source.get(before + 2..end)?).ok()?;
        super::namespaces::bound(closing, &std::collections::BTreeMap::new(), stack)?;
        if space(source, end) != source.len() {
            return None;
        }
        emit(cursor, output, source.len(), "expected '>'")?;
        return Some(Some(
            std::str::from_utf8(source.get(before + 2..end)?)
                .ok()?
                .to_owned(),
        ));
    } else if rest.starts_with(b"<") && !rest.starts_with(b"<?") && !rest.starts_with(b"<!") {
        let end = scan_attribute_name(source, before + 1)?;
        let tag = std::str::from_utf8(source.get(before + 1..end)?).ok()?;
        let recovery = attributes(source, before, source.len(), tag, cursor, output)?;
        super::namespaces::declarations(tag, &recovery, stack, namespace_work, cursor, output)?;
    } else {
        return None;
    }
    Some(None)
}
