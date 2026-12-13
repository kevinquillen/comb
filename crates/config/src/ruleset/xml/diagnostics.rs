//! Verified libxml diagnostic recovery without changing native XML acceptance.
use super::{MAX_DEPTH, MAX_NODES, valid_char, whitespace};
use crate::ruleset::XmlDiagnostic;
use quick_xml::{Reader, events::Event};

mod lexical;
mod namespaces;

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
        fatal: true,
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
    /// Match libxml's recovery after an illegal three-byte CDATA terminator.
    /// It consumes the three bytes but charges two columns until the next LF.
    fn cdata_terminator(&mut self, offset: usize) -> Option<()> {
        self.advance(offset.checked_add(3)?)?;
        self.column = self.column.checked_sub(1)?;
        Some(())
    }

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
    declarations: std::collections::BTreeMap<String, String>,
}

/// Validate Unicode QNames without deciding their namespace binding or semantics.
fn name(bytes: &[u8]) -> Option<&str> {
    let name = std::str::from_utf8(bytes).ok()?;
    if name.split(':').count() > 2
        || !name
            .split(':')
            .all(|part| super::namespaces::ncname(part.as_bytes()))
    {
        return None;
    }
    Some(name)
}

/// Libxml displays opening element local names, including premature-EOF context.
fn local_name(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// Render verified document-start, tag, attribute and lexical failures.
/// Unverified lexical and namespace failures stay explicitly unmapped.
/// Recovery is bounded and never changes the parser's acceptance or native detail.
pub(super) fn collect(source: &[u8]) -> Vec<XmlDiagnostic> {
    if let Some(detail) = document_start_diagnostic(source) {
        return vec![detail];
    }
    structural(source)
        .filter(|details| details.iter().any(|detail| detail.fatal))
        .unwrap_or_default()
}

/// Construct a non-validating lexical reader for bounded diagnostic recovery.
/// The original parser remains responsible for deciding acceptance.
fn recovery_reader(source: &[u8]) -> Reader<&[u8]> {
    let mut reader = Reader::from_reader(source);
    reader.config_mut().check_end_names = false;
    reader.config_mut().allow_unmatched_ends = true;
    reader.config_mut().check_comments = true;
    reader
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
    let mut base = bom_bytes;
    let mut reader = recovery_reader(source);
    let mut stack: Vec<OpenTag> = Vec::new();
    let mut seen_root = false;
    let mut diagnostics = Vec::new();
    let mut namespace_work = 0;
    for _ in 0..MAX_NODES {
        let before = reader.buffer_position() as usize + base;
        let (line, column) = cursor.advance(before)?;
        let event = match reader.read_event() {
            Ok(event) => event,
            Err(_) => {
                let rest = source.get(before..)?;
                if stack.is_empty()
                    && seen_root
                    && !rest.starts_with(b"<!--")
                    && !rest.starts_with(b"<?")
                {
                    lexical::emit(
                        &mut cursor,
                        &mut diagnostics,
                        before,
                        "Extra content at the end of the document",
                    )?;
                    return Some(diagnostics);
                }
                if rest.starts_with(b"&") && !stack.is_empty() {
                    let reference =
                        lexical::reference(source, before, &mut cursor, &mut diagnostics)?;
                    if reference.end <= before
                        || source.get(reference.end..)?.starts_with(b"\xef\xbb\xbf")
                    {
                        return None;
                    }
                    base = reference.end;
                    reader = recovery_reader(source.get(base..)?);
                    continue;
                }
                if let Some(closing) = lexical::unfinished(
                    source,
                    before,
                    &mut cursor,
                    &mut diagnostics,
                    &stack,
                    &mut namespace_work,
                )? {
                    let opening = stack.pop()?;
                    if opening.name != closing {
                        lexical::emit(
                            &mut cursor,
                            &mut diagnostics,
                            source.len(),
                            format!(
                                "Opening and ending tag mismatch: {} line {} and {}",
                                local_name(&opening.name),
                                opening.line,
                                if opening.name.contains(':') {
                                    local_name(&closing)
                                } else {
                                    &closing
                                }
                            ),
                        )?;
                    }
                }
                return Some(diagnostics);
            }
        };
        let after = reader.buffer_position() as usize + base;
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
                    fatal: true,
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
                let attributes = lexical::attributes(
                    source,
                    before,
                    after,
                    &tag_name,
                    &mut cursor,
                    &mut diagnostics,
                )?;
                let declarations = namespaces::declarations(
                    &tag_name,
                    &attributes,
                    &stack,
                    &mut namespace_work,
                    &mut cursor,
                    &mut diagnostics,
                )?;
                if attributes.stopped {
                    return Some(diagnostics);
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
                        declarations,
                    });
                }
            }
            Event::End(token) => {
                let closing = name(token.name().as_ref())?.to_owned();
                namespaces::bound(&closing, &std::collections::BTreeMap::new(), &stack)?;
                let opening = stack.pop()?;
                if opening.name != closing {
                    let (line, column) = cursor.advance(after)?;
                    diagnostics.push(XmlDiagnostic {
                        fatal: true,
                        line,
                        column,
                        message: format!(
                            "Opening and ending tag mismatch: {} line {} and {}",
                            local_name(&opening.name),
                            opening.line,
                            if opening.name.contains(':') {
                                local_name(&closing)
                            } else {
                                &closing
                            }
                        ),
                    });
                }
            }
            Event::Text(value) => {
                if !seen_root && value.as_ref().iter().any(|b| !whitespace(*b)) {
                    return None;
                }
                for at in value
                    .as_ref()
                    .windows(3)
                    .enumerate()
                    .filter_map(|(at, bytes)| (bytes == b"]]>").then_some(at))
                {
                    lexical::emit(
                        &mut cursor,
                        &mut diagnostics,
                        before + at,
                        "Sequence ']]>' not allowed in content",
                    )?;
                    cursor.cdata_terminator(before + at)?;
                }
            }
            Event::GeneralRef(_) => {
                if stack.is_empty() {
                    return None;
                }
                let reference = lexical::reference(source, before, &mut cursor, &mut diagnostics)?;
                if reference.end < after && source.get(reference.end..after)?.contains(&b'&') {
                    return None;
                }
            }
            Event::Decl(_) => {
                if lexical::declaration(source, before, after, &mut cursor, &mut diagnostics)? {
                    return Some(diagnostics);
                }
            }
            Event::PI(value) if value.target().eq_ignore_ascii_case(b"xml") => {
                lexical::emit(
                    &mut cursor,
                    &mut diagnostics,
                    before + 5,
                    "XML declaration allowed only at the start of the document",
                )?;
                return Some(diagnostics);
            }
            Event::CData(_) if stack.is_empty() => return None,
            Event::Comment(_) | Event::CData(_) => (),
            Event::Eof => {
                if !diagnostics.iter().any(|detail| detail.fatal)
                    && let Some(opening) = stack.last()
                {
                    diagnostics.push(XmlDiagnostic {
                        fatal: true,
                        line,
                        column,
                        message: format!(
                            "Premature end of data in tag {} line {}",
                            local_name(&opening.name),
                            opening.line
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

#[cfg(test)]
mod tests {
    /// A valid document with namespace warnings must never acquire an invalid-XML list.
    #[test]
    fn warning_only_documents_have_no_fatal_diagnostic_projection() {
        for source in [
            br#"<ruleset xmlns:m="urn:m" xmlns:n="urn:m"><rule m:a="1" n:a="2"/></ruleset>"#
                .as_slice(),
            br#"<ruleset xmlns="relative"/>"#,
            br##"<ruleset xmlns="../rules"><rule xmlns="#child"/></ruleset>"##,
            br#"<ruleset xmlns:m="relative"><m:custom/></ruleset>"#,
        ] {
            assert!(super::collect(source).is_empty());
        }
    }
}
