//! Ordered, unresolved configuration directives with original XML source bytes.
//!
//! This model describes configuration inputs, not executable sniffs. Parsing
//! never resolves includes, runs PHP, coerces properties, or applies precedence.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::Origin;

pub mod arguments;
pub mod catalog;
mod diagnostics;
pub use diagnostics::ConfigurationDiagnostic;
pub mod includes;
pub mod patterns;
pub mod properties;
pub mod references;
pub mod rules;
pub mod settings;
pub mod standards;
mod values;
mod xml;

/// Roles recognized by the pinned ruleset reader, before resolution or execution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A prefixed child or its descendants, outside ordinary PHPCS lookup.
    NamespaceMetadata,
    Ruleset,
    Description,
    Rule,
    Properties,
    Property,
    Element,
    Exclude,
    Severity,
    MessageType,
    Message,
    Argument,
    Config,
    Ini,
    File,
    ExcludePattern,
    IncludePattern,
    Autoload,
}

impl Kind {
    /// Return the canonical role spelling, or `#namespace-metadata` for inert nodes.
    /// Use [`Directive::xml_name`] for the original element name.
    pub fn xml_name(self) -> &'static str {
        match self {
            Self::NamespaceMetadata => "#namespace-metadata",
            Self::Ruleset => "ruleset",
            Self::Description => "description",
            Self::Rule => "rule",
            Self::Properties => "properties",
            Self::Property => "property",
            Self::Element => "element",
            Self::Exclude => "exclude",
            Self::Severity => "severity",
            Self::MessageType => "type",
            Self::Message => "message",
            Self::Argument => "arg",
            Self::Config => "config",
            Self::Ini => "ini",
            Self::File => "file",
            Self::ExcludePattern => "exclude-pattern",
            Self::IncludePattern => "include-pattern",
            Self::Autoload => "autoload",
        }
    }
}

/// Setting roles shared by configuration adapters; lexical spelling is separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingName {
    Name,
    Value,
    Reference,
    Key,
    Type,
    Extend,
    Namespace,
    CheckOnly,
    FixOnly,
    /// Compatibility view of the root `xmlns:xsi` attribute, with an opaque URI.
    /// Its presence does not request schema validation or require a particular URI.
    SchemaNamespace,
    /// Compatibility view of the root `xsi:noNamespaceSchemaLocation` attribute.
    /// The value remains metadata regardless of the declared `xsi` namespace URI.
    SchemaLocation,
}

impl SettingName {
    /// Return the upstream spelling used when reading or writing XML attributes.
    pub fn xml_name(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Value => "value",
            Self::Reference => "ref",
            Self::Key => "key",
            Self::Type => "type",
            Self::Extend => "extend",
            Self::Namespace => "namespace",
            Self::CheckOnly => "phpcs-only",
            Self::FixOnly => "phpcbf-only",
            Self::SchemaNamespace => "xmlns:xsi",
            Self::SchemaLocation => "xsi:noNamespaceSchemaLocation",
        }
    }
}

/// Decoded configuration value and its half-open byte range in original source.
///
/// XML decoding normalizes XML line endings and attribute whitespace and expands
/// predefined/numeric references. No PHP trimming, boolean, array-key, severity,
/// path, or property conversion is performed. Missing values remain `None` at
/// lookup; an explicit empty value is a present value with zero decoded bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub decoded: Vec<u8>,
    pub origin: Origin,
}

/// One ordered setting; repeated directives are never flattened into a map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub name: SettingName,
    pub value: Value,
}

/// Execution mode for upstream's exact `phpcs-only`/`phpcbf-only` value test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Check,
    Fix,
}

/// Declared property shape; actual coercion and array merging belong to resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyForm {
    Scalar,
    Array,
}

/// One attribute retained as opaque metadata.
///
/// `name` is the original attribute name, including any namespace prefix. `value`
/// retains decoded bytes and the original lexical range. These attributes do not
/// become unqualified PHPCS settings, resolve schemas or invoke any callbacks.
/// On [`Kind::NamespaceMetadata`] nodes this also includes ordinary attributes.
///
/// ```
/// use comb_config::ruleset;
/// use std::path::Path;
/// let document = ruleset::parse(Path::new("rules.xml"),
///     br#"<ruleset xmlns:m="urn:metadata" m:name="opaque"/>"#)?;
/// let attribute = &document.root.namespace_attributes[1];
/// assert_eq!(attribute.name, b"m:name");
/// assert_eq!(document.lexical(&attribute.value), Some(b"opaque".as_slice()));
/// # Ok::<(), comb_config::ruleset::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamespaceAttribute {
    pub name: Vec<u8>,
    pub value: Value,
}

/// A source-aware directive retaining ordered settings, children, and direct text.
///
/// Text is the concatenation of direct text/CDATA children, excluding text inside
/// child directives. Its origin covers the complete inner source, including child
/// syntax and comments. XML comments remain in Document::source. A rule reference
/// may name a sniff or include another ruleset; its relative base is retained in
/// every ruleset origin, but the reference is deliberately unresolved here.
/// Namespace attributes remain ordered metadata; existing canonical xsi settings
/// are compatibility views of the same source values, not additional directives.
/// Prefixed child elements and every descendant remain inert namespace metadata,
/// with raw names, attributes and source ranges. Use [`Self::semantic_children`]
/// when applying PHPCS semantics, and [`Self::children`] when preserving input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directive {
    pub kind: Kind,
    /// Original element QName, including its prefix, without normalization.
    pub xml_name: Vec<u8>,
    pub settings: Vec<Setting>,
    pub namespace_attributes: Vec<NamespaceAttribute>,
    pub children: Vec<Directive>,
    pub text: Value,
    pub origin: Origin,
}

impl Directive {
    /// Iterate ordinary PHPCS-visible children in source order.
    ///
    /// Prefixed child subtrees remain in [`Self::children`] as source-aware
    /// metadata. SimpleXML's ordinary child lookup excludes them even when
    /// their namespace URI equals the parent's default namespace URI.
    ///
    /// ```
    /// use comb_config::ruleset::parse;
    /// use std::path::Path;
    /// let document = parse(Path::new("rules.xml"),
    ///     br#"<ruleset xmlns:m="urn:m"><m:rule ref="hidden"/><rule ref="shown"/></ruleset>"#)?;
    /// assert_eq!(document.root.children.len(), 2);
    /// assert_eq!(document.root.semantic_children().count(), 1);
    /// # Ok::<(), comb_config::ruleset::Error>(())
    /// ```
    pub fn semantic_children(&self) -> impl Iterator<Item = &Directive> {
        self.children
            .iter()
            .filter(|child| child.kind != Kind::NamespaceMetadata)
    }

    /// Look up a setting without coalescing repeated child directives.
    pub fn setting(&self, name: SettingName) -> Option<&Value> {
        self.settings
            .iter()
            .find(|setting| setting.name == name)
            .map(|setting| &setting.value)
    }

    /// Apply the pinned shouldProcessElement test, without inheriting parent flags.
    ///
    /// An absent pair applies to both modes. Otherwise the selected mode requires
    /// its exact lowercase `true` value; `1`, `TRUE`, and whitespace do not match.
    /// The resolver must still call this at the same sites as upstream; this
    /// helper alone does not determine whether a complete ruleset executes.
    pub fn applies_to(&self, mode: Mode) -> bool {
        let check = self.setting(SettingName::CheckOnly);
        let fix = self.setting(SettingName::FixOnly);
        if check.is_none() && fix.is_none() {
            return true;
        }
        let value = match mode {
            Mode::Check => check,
            Mode::Fix => fix,
        };
        value.is_some_and(|value| value.decoded == b"true")
    }

    /// Classify a property using upstream's case-sensitive `type="array"` test.
    ///
    /// Scalar/array values, legacy array `value` attributes, extension flags,
    /// element keys, and duplicates remain intact for the later resolver.
    pub fn property_form(&self) -> Option<PropertyForm> {
        (self.kind == Kind::Property).then(|| {
            if self
                .setting(SettingName::Type)
                .is_some_and(|value| value.decoded == b"array")
            {
                PropertyForm::Array
            } else {
                PropertyForm::Scalar
            }
        })
    }
}

/// One original configuration document and its ordered, unresolved directives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub path: PathBuf,
    pub source: Vec<u8>,
    pub root: Directive,
}

impl Document {
    /// Return original lexical bytes when the value refers to this document.
    pub fn lexical(&self, value: &Value) -> Option<&[u8]> {
        match &value.origin {
            Origin::Ruleset { path, bytes, .. } if *path == self.path => {
                self.source.get(bytes.clone())
            }
            _ => None,
        }
    }
}

/// Separate malformed XML, explicit unsupported syntax, and resource limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Malformed,
    Unsupported,
    ResourceLimit,
}

/// One verified libxml syntax diagnostic, with one-based line and column.
/// Namespace warnings render only alongside a verified fatal XML diagnostic.
/// Unmapped malformed XML and unsupported syntax retain native detail.
#[derive(Debug)]
pub(crate) struct XmlDiagnostic {
    pub fatal: bool,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

/// A parser failure retaining its zero-based source byte offset and native detail.
/// A verified subset also exposes upstream CLI detail through [`Self::phpcs_message`].
#[derive(Debug)]
pub struct Error {
    pub kind: ErrorKind,
    pub path: PathBuf,
    pub offset: usize,
    pub message: String,
    pub(crate) diagnostics: Vec<XmlDiagnostic>,
}

impl Error {
    /// Render a verified PHPCS XML message without short usage or trailing EOL.
    ///
    /// Verified document-start, tag, attribute and lexical failures have mapped
    /// libxml detail, including reviewed namespace warnings when a fatal XML
    /// failure is verified. Other parser failures return `None`; callers retain
    /// the explicit native failure rather than imply exact compatibility. The path
    /// remains raw platform bytes, and `eol` controls the header's line ending.
    /// This method does not read source, resolve entities or invoke PHP.
    pub fn phpcs_message(&self, eol: &[u8]) -> Option<Vec<u8>> {
        if self.diagnostics.is_empty() {
            return None;
        }
        let mut message = b"ERROR: Ruleset ".to_vec();
        message.extend_from_slice(self.path.as_os_str().as_encoded_bytes());
        message.extend_from_slice(b" is not valid");
        message.extend_from_slice(eol);
        for (index, detail) in self.diagnostics.iter().enumerate() {
            if index > 0 {
                message.push(b'\n');
            }
            message.extend_from_slice(
                format!(
                    "- On line {}, column {}: {}",
                    detail.line, detail.column, detail.message
                )
                .as_bytes(),
            );
        }
        Some(message)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} at byte {}: {}",
            self.path.display(),
            self.offset,
            self.message
        )
    }
}
impl std::error::Error for Error {}

/// Parse a ruleset into ordered directives while retaining original source bytes.
///
/// This is an input adapter, not standard resolution or analysis. No filesystem,
/// network, entity resolver, PHP, or autoload operation is performed.
/// The adapter currently accepts UTF-8 XML 1.0 with the modeled directives and
/// settings. Unknown syntax, processing instructions, and DTD declarations fail explicitly. Inputs
/// are limited to 8 MiB, 128 nested elements, 100,000 directive nodes and 100,000
/// cumulative metadata attributes, with at most 100,000 attributes per element.
/// Bound Unicode-qualified attributes and default/prefixed declarations remain
/// ordered metadata. Bound prefixed roots expose ordinary child directives;
/// prefixed child subtrees remain inert metadata. Unknown ordinary directives and
/// unbound/reserved prefixes fail explicitly. Namespace metadata never fetches schemas.
///
/// ```
/// use comb_config::ruleset::{parse, Kind, SettingName};
/// use std::path::Path;
/// let document = parse(Path::new("config/phpcs.xml"),
///     br#"<ruleset><rule ref="./shared.xml"/></ruleset>"#)?;
/// let rule = &document.root.children[0];
/// assert_eq!(rule.kind, Kind::Rule);
/// let reference = rule.setting(SettingName::Reference).unwrap();
/// assert_eq!(document.lexical(reference), Some(b"./shared.xml".as_slice()));
/// # Ok::<(), comb_config::ruleset::Error>(())
/// ```
///
/// # Errors
///
/// Returns a typed error for malformed XML, unsupported syntax, or limits. Includes and
/// sniff identities are not validated until the separate resolution stage.
pub fn parse(path: &Path, bytes: &[u8]) -> Result<Document, Error> {
    xml::parse(path, bytes)
}
