use std::ops::Range;
use std::path::{Path, PathBuf};

use quick_xml::{
    Reader, XmlVersion,
    events::{BytesDecl, BytesStart, Event, attributes::Attributes},
};

use super::{Directive, Document, Error, ErrorKind, Kind, Setting, SettingName, Value};
use crate::Origin;

mod diagnostics;
mod namespaces;

const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_DEPTH: usize = 128;
const MAX_NODES: usize = 100_000;

/// Shared source context; constructing an origin never accesses the filesystem.
struct Context<'a> {
    path: &'a Path,
    source: &'a [u8],
    base: PathBuf,
}

/// An open directive with its original inner offset and locally declared prefixes.
/// Prefix scope ends when the frame closes; URI values remain in node metadata.
struct Frame {
    node: Directive,
    content_start: usize,
    declarations: std::collections::BTreeSet<Vec<u8>>,
}

/// Recognize only XML's four whitespace bytes, not PHP or Unicode whitespace.
fn whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}

/// XML 1.0 allows these Unicode scalar values, including numeric references.
fn valid_char(character: char) -> bool {
    matches!(character, '\t' | '\r' | '\n')
        || (character >= '\u{20}' && character != '\u{fffe}' && character != '\u{ffff}')
}

impl Context<'_> {
    /// Validate declaration order and literal values beyond token well-formedness.
    fn declaration(&self, value: &BytesDecl<'_>, offset: usize) -> Result<(), Error> {
        let text = std::str::from_utf8(value.as_ref())
            .map_err(|error| self.error(ErrorKind::Malformed, offset, error))?;
        let mut previous = 0;
        for attribute in Attributes::new(text, 3) {
            let attribute =
                attribute.map_err(|error| self.error(ErrorKind::Malformed, offset, error))?;
            let order = match attribute.key.as_ref() {
                b"version" => 1,
                b"encoding" => 2,
                b"standalone" => 3,
                _ => {
                    return Err(self.error(
                        ErrorKind::Malformed,
                        offset,
                        "unknown XML declaration setting",
                    ));
                }
            };
            if order <= previous || (previous == 0 && order != 1) {
                return Err(self.error(
                    ErrorKind::Malformed,
                    offset,
                    "invalid XML declaration order",
                ));
            }
            match order {
                1 if attribute.value.as_ref() != b"1.0" => {
                    return Err(self.error(
                        ErrorKind::Unsupported,
                        offset,
                        "only XML 1.0 is supported",
                    ));
                }
                2 if !attribute.value.eq_ignore_ascii_case(b"UTF-8") => {
                    return Err(self.error(
                        ErrorKind::Unsupported,
                        offset,
                        "only UTF-8 XML is implemented",
                    ));
                }
                3 if !matches!(attribute.value.as_ref(), b"yes" | b"no") => {
                    return Err(self.error(
                        ErrorKind::Malformed,
                        offset,
                        "standalone must be yes or no",
                    ));
                }
                _ => (),
            }
            previous = order;
        }
        if previous == 0 {
            return Err(self.error(ErrorKind::Malformed, offset, "missing XML version"));
        }
        Ok(())
    }

    /// Attach a typed failure to its original byte offset.
    fn error(&self, kind: ErrorKind, offset: usize, message: impl ToString) -> Error {
        Error {
            kind,
            path: self.path.into(),
            offset,
            message: message.to_string(),
            diagnostics: if kind == ErrorKind::Malformed {
                diagnostics::collect(self.source)
            } else {
                Vec::new()
            },
        }
    }

    /// Keep the source filename, byte range, and relative-path base together.
    fn origin(&self, bytes: Range<usize>) -> Origin {
        Origin::Ruleset {
            path: self.path.into(),
            bytes,
            relative_base: self.base.clone(),
        }
    }

    /// Validate decoded characters without performing PHP property conversions.
    fn value(&self, text: &str, bytes: Range<usize>) -> Result<Value, Error> {
        if !text.chars().all(valid_char) {
            return Err(self.error(
                ErrorKind::Malformed,
                bytes.start,
                "invalid XML 1.0 character",
            ));
        }
        Ok(Value {
            decoded: text.as_bytes().to_vec(),
            origin: self.origin(bytes),
        })
    }

    /// Advance a lexical cursor over attribute whitespace without rescanning values.
    fn skip_space(&self, cursor: &mut usize) {
        while self
            .source
            .get(*cursor)
            .is_some_and(|byte| whitespace(*byte))
        {
            *cursor += 1;
        }
    }

    /// Read validated token attributes and locate their exact original value ranges.
    ///
    /// quick-xml validates attribute syntax and supplies raw value lengths;
    /// namespace preflight checks duplicates before this ordered pass. The cursor
    /// recovers source spans without acting as another XML parser.
    fn start(
        &self,
        token: &BytesStart<'_>,
        range: Range<usize>,
        scope: &namespaces::Scope,
        root: bool,
        metadata_parent: bool,
    ) -> Result<Frame, Error> {
        let begin = range.start
            + self.source[range.clone()]
                .iter()
                .position(|byte| *byte == b'<')
                .ok_or_else(|| {
                    self.error(
                        ErrorKind::Malformed,
                        range.start,
                        "missing opening delimiter",
                    )
                })?;
        let declarations = namespaces::declarations(self, token, begin, scope)?;
        let name = token.name();
        namespaces::validate_element(self, name.as_ref(), &declarations, scope, begin)?;
        let qualified = name.as_ref().contains(&b':');
        let role = if root {
            token.local_name().as_ref().to_vec()
        } else {
            name.as_ref().to_vec()
        };
        let kind = if metadata_parent || (qualified && !root) {
            Kind::NamespaceMetadata
        } else {
            match role.as_slice() {
                b"ruleset" => Kind::Ruleset,
                b"description" => Kind::Description,
                b"rule" => Kind::Rule,
                b"properties" => Kind::Properties,
                b"property" => Kind::Property,
                b"element" => Kind::Element,
                b"exclude" => Kind::Exclude,
                b"severity" => Kind::Severity,
                b"type" => Kind::MessageType,
                b"message" => Kind::Message,
                b"arg" => Kind::Argument,
                b"config" => Kind::Config,
                b"ini" => Kind::Ini,
                b"file" => Kind::File,
                b"exclude-pattern" => Kind::ExcludePattern,
                b"include-pattern" => Kind::IncludePattern,
                b"autoload" => Kind::Autoload,
                _ => {
                    return Err(self.error(
                        ErrorKind::Unsupported,
                        begin,
                        "unsupported XML directive",
                    ));
                }
            }
        };
        let mut cursor = begin + 1 + token.name().as_ref().len();
        let mut settings = Vec::new();
        let mut namespace_attributes = Vec::new();
        for attribute in token.attributes().with_checks(false) {
            let attribute =
                attribute.map_err(|error| self.error(ErrorKind::Malformed, cursor, error))?;
            let before_space = cursor;
            self.skip_space(&mut cursor);
            if cursor == before_space {
                return Err(self.error(
                    ErrorKind::Malformed,
                    cursor,
                    "missing whitespace before XML attribute",
                ));
            }
            cursor += attribute.key.as_ref().len();
            self.skip_space(&mut cursor);
            if self.source.get(cursor) != Some(&b'=') {
                return Err(self.error(
                    ErrorKind::Malformed,
                    cursor,
                    "missing attribute assignment",
                ));
            }
            cursor += 1;
            self.skip_space(&mut cursor);
            if !matches!(self.source.get(cursor), Some(b'\'' | b'"')) {
                return Err(self.error(ErrorKind::Malformed, cursor, "missing attribute quote"));
            }
            cursor += 1;
            let value_start = cursor;
            cursor += attribute.value.len();
            if self.source.get(value_start..cursor) != Some(attribute.value.as_ref())
                || attribute.value.contains(&b'<')
            {
                return Err(self.error(
                    ErrorKind::Malformed,
                    value_start,
                    "invalid attribute value",
                ));
            }
            let decoded = attribute
                .normalized_value(XmlVersion::Explicit1_0)
                .map_err(|error| self.error(ErrorKind::Malformed, value_start, error))?;
            let value = self.value(&decoded, value_start..cursor)?;
            if namespaces::is_metadata(attribute.key.as_ref()) || kind == Kind::NamespaceMetadata {
                if namespaces::is_metadata(attribute.key.as_ref()) {
                    namespaces::validate_attribute(
                        self,
                        attribute.key.as_ref(),
                        &declarations,
                        scope,
                        begin,
                    )?;
                } else {
                    namespaces::validate_unqualified(self, attribute.key.as_ref(), begin)?;
                }
                if namespace_attributes.len().saturating_add(scope.total()) >= MAX_NODES {
                    return Err(self.error(
                        ErrorKind::ResourceLimit,
                        begin,
                        "XML namespace attribute limit exceeded",
                    ));
                }
                namespace_attributes.push(super::NamespaceAttribute {
                    name: attribute.key.as_ref().to_vec(),
                    value: value.clone(),
                });
                if kind == Kind::Ruleset {
                    let legacy = match attribute.key.as_ref() {
                        b"xmlns:xsi" => Some(SettingName::SchemaNamespace),
                        b"xsi:noNamespaceSchemaLocation" => Some(SettingName::SchemaLocation),
                        _ => None,
                    };
                    if let Some(name) = legacy {
                        settings.push(Setting { name, value });
                    }
                }
            } else {
                let name = match attribute.key.as_ref() {
                    b"name" => SettingName::Name,
                    b"value" => SettingName::Value,
                    b"ref" => SettingName::Reference,
                    b"key" => SettingName::Key,
                    b"type" => SettingName::Type,
                    b"extend" => SettingName::Extend,
                    b"namespace" => SettingName::Namespace,
                    b"phpcs-only" => SettingName::CheckOnly,
                    b"phpcbf-only" => SettingName::FixOnly,
                    _ => {
                        return Err(self.error(
                            ErrorKind::Unsupported,
                            begin,
                            "unsupported XML setting or namespace",
                        ));
                    }
                };
                settings.push(Setting { name, value });
            }
            cursor += 1;
        }
        let node = Directive {
            kind,
            xml_name: name.as_ref().to_vec(),
            settings,
            namespace_attributes,
            children: Vec::new(),
            text: Value {
                decoded: Vec::new(),
                origin: self.origin(range.end..range.end),
            },
            origin: self.origin(begin..range.end),
        };
        self.validate_settings(&node, begin)?;
        Ok(Frame {
            node,
            content_start: range.end,
            declarations,
        })
    }

    /// Retain supported metadata and reject settings that are not modeled here.
    fn validate_settings(&self, node: &Directive, offset: usize) -> Result<(), Error> {
        for setting in &node.settings {
            let allowed = match setting.name {
                SettingName::CheckOnly | SettingName::FixOnly => true,
                SettingName::Name => matches!(
                    node.kind,
                    Kind::Ruleset
                        | Kind::Property
                        | Kind::Exclude
                        | Kind::Argument
                        | Kind::Config
                        | Kind::Ini
                ),
                SettingName::Value => matches!(
                    node.kind,
                    Kind::Property | Kind::Element | Kind::Argument | Kind::Config | Kind::Ini
                ),
                SettingName::Reference => node.kind == Kind::Rule,
                SettingName::Key => node.kind == Kind::Element,
                SettingName::Type => matches!(
                    node.kind,
                    Kind::Property | Kind::ExcludePattern | Kind::IncludePattern
                ),
                SettingName::Extend => node.kind == Kind::Property,
                SettingName::Namespace
                | SettingName::SchemaNamespace
                | SettingName::SchemaLocation => node.kind == Kind::Ruleset,
            };
            if !allowed {
                return Err(self.error(
                    ErrorKind::Unsupported,
                    offset,
                    "setting is unsupported on this directive",
                ));
            }
        }
        if node.setting(SettingName::SchemaLocation).is_some()
            && node.setting(SettingName::SchemaNamespace).is_none()
        {
            return Err(self.error(ErrorKind::Malformed, offset, "unbound schema namespace"));
        }
        Ok(())
    }

    /// Validate directive nesting without merging or interpreting child values.
    fn finish(&self, frame: Frame, content_end: usize, end: usize) -> Result<Directive, Error> {
        let mut node = frame.node;
        for child in node.semantic_children() {
            let allowed = match node.kind {
                Kind::Ruleset => matches!(
                    child.kind,
                    Kind::Description
                        | Kind::Rule
                        | Kind::Argument
                        | Kind::Config
                        | Kind::Ini
                        | Kind::File
                        | Kind::ExcludePattern
                        | Kind::Autoload
                ),
                Kind::Rule => matches!(
                    child.kind,
                    Kind::Properties
                        | Kind::Exclude
                        | Kind::Severity
                        | Kind::MessageType
                        | Kind::Message
                        | Kind::ExcludePattern
                        | Kind::IncludePattern
                ),
                Kind::Properties => child.kind == Kind::Property,
                Kind::Property => child.kind == Kind::Element,
                _ => false,
            };
            if !allowed {
                return Err(self.error(
                    ErrorKind::Unsupported,
                    content_end,
                    "unsupported directive nesting",
                ));
            }
        }
        node.text.origin = self.origin(frame.content_start..content_end);
        if let Origin::Ruleset { bytes, .. } = &mut node.origin {
            bytes.end = end;
        }
        Ok(node)
    }

    /// Collect direct text only; text outside the document root must be whitespace.
    fn append(&self, stack: &mut [Frame], text: &str, offset: usize) -> Result<(), Error> {
        self.value(text, offset..offset)?;
        if let Some(parent) = stack.last_mut() {
            parent.node.text.decoded.extend_from_slice(text.as_bytes());
        } else if !text.bytes().all(whitespace) {
            return Err(self.error(ErrorKind::Malformed, offset, "text outside ruleset root"));
        }
        Ok(())
    }
}

/// Attach one completed node to its parent, or establish the unique document root.
fn attach(
    context: &Context<'_>,
    stack: &mut [Frame],
    root: &mut Option<Directive>,
    node: Directive,
    offset: usize,
) -> Result<(), Error> {
    if let Some(parent) = stack.last_mut() {
        parent.node.children.push(node);
    } else {
        if root.is_some() {
            return Err(context.error(ErrorKind::Malformed, offset, "multiple document roots"));
        }
        if node.kind != Kind::Ruleset {
            return Err(context.error(ErrorKind::Unsupported, offset, "expected a ruleset root"));
        }
        *root = Some(node);
    }
    Ok(())
}

/// Parse bounded UTF-8 XML without DTD processing, entity callbacks, or I/O.
pub(super) fn parse(path: &Path, source: &[u8]) -> Result<Document, Error> {
    let context = Context {
        path,
        source,
        base: path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .into(),
    };
    if source.len() > MAX_BYTES {
        return Err(context.error(ErrorKind::ResourceLimit, 0, "XML exceeds 8 MiB input limit"));
    }
    let text = std::str::from_utf8(source)
        .map_err(|error| context.error(ErrorKind::Malformed, error.valid_up_to(), error))?;
    if let Some((offset, _)) = text
        .char_indices()
        .find(|(_, character)| !valid_char(*character))
    {
        return Err(context.error(ErrorKind::Malformed, offset, "invalid XML 1.0 character"));
    }
    let bom_bytes = usize::from(source.starts_with(b"\xef\xbb\xbf")) * 3;
    let mut reader = Reader::from_reader(source);
    reader.config_mut().check_comments = true;
    let mut stack = Vec::new();
    let mut namespace_scope = namespaces::Scope::default();
    let mut root = None;
    let mut declared = false;
    let mut nodes = 0;
    loop {
        let before = reader.buffer_position() as usize + bom_bytes;
        let event = reader.read_event().map_err(|error| {
            context.error(
                ErrorKind::Malformed,
                reader.error_position() as usize + bom_bytes,
                error,
            )
        })?;
        let after = reader.buffer_position() as usize + bom_bytes;
        match event {
            Event::Start(token) | Event::Empty(token) => {
                nodes += 1;
                if nodes > MAX_NODES || stack.len() >= MAX_DEPTH {
                    return Err(context.error(
                        ErrorKind::ResourceLimit,
                        before,
                        "XML node/depth limit exceeded",
                    ));
                }
                if stack.is_empty() && root.is_some() {
                    return Err(context.error(
                        ErrorKind::Malformed,
                        before,
                        "multiple document roots",
                    ));
                }
                let empty = source.get(after.saturating_sub(2)..after) == Some(b"/>");
                let frame = context.start(
                    &token,
                    before..after,
                    &namespace_scope,
                    stack.is_empty(),
                    stack
                        .last()
                        .is_some_and(|frame: &Frame| frame.node.kind == Kind::NamespaceMetadata),
                )?;
                namespace_scope.enter(&frame);
                if empty {
                    namespace_scope.leave(&frame).ok_or_else(|| {
                        context.error(ErrorKind::Malformed, before, "invalid XML namespace scope")
                    })?;
                    let node = context.finish(frame, after, after)?;
                    attach(&context, &mut stack, &mut root, node, before)?;
                } else {
                    stack.push(frame);
                }
            }
            Event::End(_) => {
                let frame = stack.pop().ok_or_else(|| {
                    context.error(ErrorKind::Malformed, before, "unexpected closing tag")
                })?;
                namespace_scope.leave(&frame).ok_or_else(|| {
                    context.error(ErrorKind::Malformed, before, "invalid XML namespace scope")
                })?;
                let node = context.finish(frame, before, after)?;
                attach(&context, &mut stack, &mut root, node, before)?;
            }
            Event::Text(value) => {
                if value.as_ref().windows(3).any(|bytes| bytes == b"]]>") {
                    return Err(context.error(
                        ErrorKind::Malformed,
                        before,
                        "CDATA terminator in text",
                    ));
                }
                let decoded = value
                    .xml_content(XmlVersion::Explicit1_0)
                    .map_err(|error| context.error(ErrorKind::Malformed, before, error))?;
                context.append(&mut stack, &decoded, before)?;
            }
            Event::CData(value) => {
                if stack.is_empty() {
                    return Err(context.error(ErrorKind::Malformed, before, "CDATA outside root"));
                }
                let decoded = value
                    .xml_content(XmlVersion::Explicit1_0)
                    .map_err(|error| context.error(ErrorKind::Malformed, before, error))?;
                context.append(&mut stack, &decoded, before)?;
            }
            Event::GeneralRef(value) => {
                if stack.is_empty() {
                    return Err(context.error(
                        ErrorKind::Malformed,
                        before,
                        "entity reference outside root",
                    ));
                }
                let name = std::str::from_utf8(value.as_ref())
                    .map_err(|error| context.error(ErrorKind::Malformed, before, error))?;
                let lexical = format!("&{name};");
                let decoded = quick_xml::escape::unescape(&lexical)
                    .map_err(|error| context.error(ErrorKind::Malformed, before, error))?;
                context.append(&mut stack, &decoded, before)?;
            }
            Event::Decl(value) => {
                if declared
                    || !stack.is_empty()
                    || root.is_some()
                    || !matches!(&source[..before], b"" | b"\xef\xbb\xbf")
                {
                    return Err(context.error(
                        ErrorKind::Malformed,
                        before,
                        "misplaced XML declaration",
                    ));
                }
                context.declaration(&value, before)?;
                declared = true;
            }
            Event::DocType(_) => {
                return Err(context.error(
                    ErrorKind::Unsupported,
                    before,
                    "DTD declarations are not implemented; entity loading is disabled",
                ));
            }
            Event::PI(value) => {
                let reserved = value.target().eq_ignore_ascii_case(b"xml");
                return Err(context.error(
                    if reserved {
                        ErrorKind::Malformed
                    } else {
                        ErrorKind::Unsupported
                    },
                    before,
                    if reserved {
                        "invalid reserved XML declaration"
                    } else {
                        "processing instructions are not modeled; no handler is executed"
                    },
                ));
            }
            Event::Comment(_) => (),
            Event::Eof => break,
        }
    }
    if !stack.is_empty() {
        return Err(context.error(ErrorKind::Malformed, source.len(), "unclosed XML directive"));
    }
    let root = root
        .ok_or_else(|| context.error(ErrorKind::Malformed, source.len(), "missing ruleset root"))?;
    Ok(Document {
        path: path.into(),
        source: source.to_vec(),
        root,
    })
}
