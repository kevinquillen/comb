//! Verified libxml diagnostic recovery without changing native XML acceptance.
use super::{MAX_DEPTH, MAX_NODES, valid_char, whitespace};
use crate::ruleset::XmlDiagnostic;
use quick_xml::{Reader, XmlVersion, events::Event};

/// Classify only libxml's initial missing-tag errors over valid UTF-8/XML bytes.
/// The optional BOM has no column width. Initial whitespace advances lines only
/// on LF, including a preceding CR in the old column, as pinned libxml reports.
fn document_start_diagnostic(source: &[u8]) -> Option<XmlDiagnostic> {
    let text = std::str::from_utf8(source).ok()?;
    if !text.chars().all(valid_char) {
        return None;
    }
    let content = source.strip_prefix(b"\xef\xbb\xbf").unwrap_or(source);
    let mut line = 1;
    let mut column = 1;
    for byte in content {
        if !whitespace(*byte) {
            if *byte == b'<' {
                return None;
            }
            break;
        }
        if *byte == b'\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    Some(XmlDiagnostic {
        line,
        column,
        message: if source.is_empty() {
            "Document is empty"
        } else {
            "Start tag expected, '<' not found"
        }
        .into(),
    })
}

/// Track libxml's raw LF line breaks and Unicode-scalar columns incrementally.
/// BOM bytes are excluded; CR and tabs each occupy one column in these errors.
struct Position<'a> {
    source: &'a str,
    offset: usize,
    line: usize,
    column: usize,
}
impl Position<'_> {
    /// Advance to a token boundary without rescanning already observed input.
    fn advance(&mut self, offset: usize) -> Option<(usize, usize)> {
        for character in self.source.get(self.offset..offset)?.chars() {
            if character == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
        self.offset = offset;
        Some((self.line, self.column))
    }
}

/// An opening tag retained for mismatch names and premature-EOF context.
struct OpenTag {
    name: String,
    line: usize,
}

/// Restrict recovery to unqualified ASCII XML names; namespaces stay unmapped.
fn name(bytes: &[u8]) -> Option<&str> {
    let (first, rest) = bytes.split_first()?;
    if !first.is_ascii_alphabetic() && *first != b'_' {
        return None;
    }
    if !rest
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(b))
    {
        return None;
    }
    std::str::from_utf8(bytes).ok()
}

/// Render only verified document-start or complete-token structural failures.
/// Syntax, attribute, entity, declaration and namespace failures stay unmapped.
/// Recovery is bounded and never changes the parser's acceptance or native detail.
pub(super) fn collect(source: &[u8]) -> Vec<XmlDiagnostic> {
    if let Some(detail) = document_start_diagnostic(source) {
        return vec![detail];
    }
    structural(source).unwrap_or_default()
}

/// Recover tag-stack errors over otherwise verified lexical tokens.
/// A mismatch pops one opener; an EOF adds detail only if no prior error exists.
/// Libxml message separators are LF even when the caller's header uses CRLF.
fn structural(source: &[u8]) -> Option<Vec<XmlDiagnostic>> {
    let text = std::str::from_utf8(source).ok()?;
    if !text.chars().all(valid_char) {
        return None;
    }
    let bom_bytes = usize::from(source.starts_with(b"\xef\xbb\xbf")) * 3;
    let mut cursor = Position {
        source: text,
        offset: bom_bytes,
        line: 1,
        column: 1,
    };
    let mut reader = Reader::from_reader(source);
    reader.config_mut().check_end_names = false;
    reader.config_mut().allow_unmatched_ends = true;
    reader.config_mut().check_comments = true;
    let mut stack: Vec<OpenTag> = Vec::new();
    let mut seen_root = false;
    let mut diagnostics = Vec::new();
    for _ in 0..MAX_NODES {
        let before = reader.buffer_position() as usize + bom_bytes;
        let event = reader.read_event().ok()?;
        let after = reader.buffer_position() as usize + bom_bytes;
        let (line, column) = cursor.advance(before)?;
        if stack.is_empty() && seen_root {
            let extra = match &event {
                Event::Eof | Event::Comment(_) | Event::PI(_) => None,
                Event::Text(value) => value
                    .as_ref()
                    .iter()
                    .position(|b| !whitespace(*b))
                    .map(|at| before + at),
                _ => Some(before),
            };
            if let Some(offset) = extra {
                let (line, column) = cursor.advance(offset)?;
                if diagnostics.len() >= 100 {
                    return None;
                }
                diagnostics.push(XmlDiagnostic {
                    line,
                    column,
                    message: "Extra content at the end of the document".into(),
                });
                return Some(diagnostics);
            }
        }
        match event {
            Event::Start(token) | Event::Empty(token) => {
                let tag_name = name(token.name().as_ref())?.to_owned();
                for attribute in token.attributes() {
                    let attribute = attribute.ok()?;
                    name(attribute.key.as_ref())?;
                    if attribute.value.as_ref().contains(&b'<') {
                        return None;
                    }
                    let value = attribute
                        .decoded_and_normalized_value(XmlVersion::Explicit1_0, reader.decoder())
                        .ok()?;
                    if !value.chars().all(valid_char) {
                        return None;
                    }
                }
                seen_root = true;
                let empty = source.get(after.checked_sub(2)?..after) == Some(b"/>");
                if !empty {
                    if stack.len() >= MAX_DEPTH {
                        return None;
                    }
                    stack.push(OpenTag {
                        name: tag_name,
                        line,
                    });
                }
            }
            Event::End(token) => {
                let closing = name(token.name().as_ref())?.to_owned();
                let opening = stack.pop()?;
                if opening.name != closing {
                    let (line, column) = cursor.advance(after)?;
                    diagnostics.push(XmlDiagnostic {
                        line,
                        column,
                        message: format!(
                            "Opening and ending tag mismatch: {} line {} and {}",
                            opening.name, opening.line, closing
                        ),
                    });
                }
            }
            Event::Text(value) => {
                if (!seen_root && value.as_ref().iter().any(|b| !whitespace(*b)))
                    || value.as_ref().windows(3).any(|w| w == b"]]>")
                {
                    return None;
                }
            }
            Event::GeneralRef(value) => {
                if stack.is_empty() {
                    return None;
                }
                let lexical = format!("&{};", std::str::from_utf8(value.as_ref()).ok()?);
                let decoded = quick_xml::escape::unescape(&lexical).ok()?;
                if !decoded.chars().all(valid_char) {
                    return None;
                }
            }
            Event::CData(_) if stack.is_empty() => return None,
            Event::Comment(_) | Event::CData(_) => (),
            Event::Eof => {
                if diagnostics.is_empty()
                    && let Some(opening) = stack.last()
                {
                    diagnostics.push(XmlDiagnostic {
                        line,
                        column,
                        message: format!(
                            "Premature end of data in tag {} line {}",
                            opening.name, opening.line
                        ),
                    });
                }
                return Some(diagnostics);
            }
            _ => return None,
        }
        cursor.advance(after)?;
        if diagnostics.len() > 100 {
            return None;
        }
    }
    None
}
