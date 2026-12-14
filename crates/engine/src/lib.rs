//! First serial native rule pipeline; general registry, Runner and CLI parity remain open.
use comb_config::ruleset::{
    Document, Kind, Mode, SettingName,
    properties::{Key, Value},
    rules,
};
use serde::Serialize;

/// An unsupported execution context or a typed dependency failure.
#[derive(Debug)]
pub enum Error {
    /// The current pilot does not implement this feature.
    Unsupported(&'static str),
    /// An unregistered rule identity cannot be silently ignored.
    Rule(Vec<u8>),
    /// Shared ordered rule declaration processing failed.
    Settings(comb_config::ruleset::rules::Error),
    /// Tokenization or PHPCS adaptation failed without partial diagnostics.
    Tokenizer(comb_tokenizer::phpcs::Error),
    /// JSON report serialization failed.
    Json(serde_json::Error),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported(feature) => write!(f, "native engine does not implement {feature}"),
            Self::Rule(id) => write!(
                f,
                "native rule is not implemented: {}",
                String::from_utf8_lossy(id)
            ),
            Self::Settings(error) => write!(f, "{error}"),
            Self::Tokenizer(error) => write!(f, "{error}"),
            Self::Json(error) => write!(f, "{error}"),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Settings(e) => Some(e),
            Self::Tokenizer(e) => Some(e),
            Self::Json(e) => Some(e),
            _ => None,
        }
    }
}

/// An immutable one-rule binding over the shared ordered XML semantic model.
///
/// Supports compiled Generic.Files.LineEndings and its string eolChar property.
/// `from_document` accepts a direct development ruleset; `from_plan` binds shared
/// startup selections including resolved local XML includes. Both use the ordered
/// property table. Overrides, patterns and other implementations remain unsupported.
/// No PHP sniff placeholders, autoloading or class execution occur.
pub struct Configuration {
    documents: Vec<Document>,
    expected_eol: String,
}
impl Configuration {
    /// Bind the supported one-rule configuration without PHP files or class loading.
    ///
    /// ```
    /// use std::path::Path;
    /// let xml = br#"<ruleset><rule ref="Generic.Files.LineEndings"/></ruleset>"#;
    /// let document = comb_config::ruleset::parse(Path::new("rules.xml"), xml)?;
    /// let config = comb_engine::Configuration::from_document(document)?;
    /// let result = comb_engine::check(&config, b"<?php\r\necho 1;\r\n")?;
    /// assert_eq!(result.exit_code(), 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Unknown rules, directives, properties and unsupported settings fail explicitly.
    pub fn from_document(document: Document) -> Result<Self, Error> {
        let mut table = rules::Table::default();
        let mut registered = false;
        for child in document.root.semantic_children() {
            if !child.applies_to(Mode::Check) {
                continue;
            }
            match child.kind {
                Kind::Description => (),
                Kind::Rule => {
                    let reference = child
                        .setting(SettingName::Reference)
                        .ok_or(Error::Unsupported("rules without a reference"))?;
                    if reference.decoded != b"Generic.Files.LineEndings" {
                        return Err(Error::Rule(reference.decoded.clone()));
                    }
                    if child
                        .semantic_children()
                        .any(|c| c.kind != Kind::Properties)
                    {
                        return Err(Error::Unsupported("rule overrides, exclusions or patterns"));
                    }
                    table
                        .apply(child, &[], Mode::Check)
                        .map_err(Error::Settings)?;
                    registered = true;
                }
                _ => return Err(Error::Unsupported("XML includes or additional directives")),
            }
        }
        if !registered {
            return Err(Error::Unsupported("an empty native rule registry"));
        }
        Ok(Self {
            expected_eol: bind_line_endings(&table, &[])?,
            documents: vec![document],
        })
    }

    /// Bind the supported native targets from the shared ordered ruleset planner.
    ///
    /// Nested XML and property precedence have already been resolved by
    /// `comb_config::startup::load_native`. This method never reinterprets XML or
    /// executes physical PHP selections. Runtime and reporting settings remain
    /// the caller's responsibility; use only the supported default check profile.
    /// Original documents remain available through [`Self::documents`].
    ///
    /// # Errors
    /// Rejects empty selections, physical PHP extensions, unknown property targets,
    /// diagnostic overrides and path patterns, with no partial configuration.
    pub fn from_plan(
        plan: comb_config::ruleset::includes::Plan<comb_config::ruleset::catalog::SniffTarget>,
    ) -> Result<Self, Error> {
        use comb_config::ruleset::catalog::{NativeSniff, SniffTarget};
        if plan.resolution.documents.is_empty() || plan.sniffs.is_empty() {
            return Err(Error::Unsupported("an empty native rule registry"));
        }
        if plan
            .sniffs
            .iter()
            .any(|target| !matches!(target, SniffTarget::Native(NativeSniff::LineEndings)))
        {
            return Err(Error::Unsupported("physical PHP sniff execution"));
        }
        let inert_includes = plan
            .rules
            .iter()
            .filter(|rule| {
                rule.reference != NativeSniff::LineEndings.code().as_bytes()
                    && !rule.expanded.is_empty()
                    && rule.expanded.iter().all(|target| {
                        matches!(target, SniffTarget::Native(NativeSniff::LineEndings))
                    })
            })
            .map(|rule| rule.reference.as_slice())
            .collect::<Vec<_>>();
        Ok(Self {
            expected_eol: bind_line_endings(&plan.rule_settings, &inert_includes)?,
            documents: plan.resolution.documents,
        })
    }

    /// Borrow the first original XML document; both constructors retain at least one.
    pub fn document(&self) -> &Document {
        &self.documents[0]
    }

    /// Borrow all original XML visits in planner order, including repeated includes.
    pub fn documents(&self) -> &[Document] {
        &self.documents
    }
}

/// Validate the one implemented sniff schema over already resolved declarations.
/// The shared table also retains literal include-reference entries. Registration
/// never binds those XML path keys; their expanded native entries are checked here.
fn bind_line_endings(table: &rules::Table, inert_includes: &[&[u8]]) -> Result<String, Error> {
    if !table.patterns.ignore.is_empty() || !table.patterns.include.is_empty() {
        return Err(Error::Unsupported("rule path patterns"));
    }
    let mut expected_eol = "\\n".to_string();
    for target in &table.targets {
        if matches!(&target.code, Key::Bytes(code) if inert_includes.contains(&code.as_slice())) {
            continue;
        }
        if target.code != Key::Bytes(b"Generic.Files.LineEndings".to_vec()) {
            return Err(Error::Unsupported("other rule or message targets"));
        }
        if target.severity.is_some() || target.message_type.is_some() || target.message.is_some() {
            return Err(Error::Unsupported("diagnostic overrides"));
        }
        for property in &target.properties {
            if property.name != Key::Bytes(b"eolChar".to_vec()) {
                return Err(Error::Unsupported("unknown LineEndings property"));
            }
            let Value::Bytes(value) = &property.value else {
                return Err(Error::Unsupported("non-string LineEndings property"));
            };
            expected_eol = String::from_utf8(value.clone())
                .map_err(|_| Error::Unsupported("non-UTF-8 LineEndings property"))?;
        }
    }
    Ok(expected_eol)
}

/// A report severity, distinct from numeric diagnostic severity.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Level {
    /// Error reported by the native rule.
    Error,
    /// Non-fixable file-processing warning.
    Warning,
}

/// One PHPCS report message with original identifier, severity and position.
#[derive(Clone, Debug, Serialize)]
pub struct Diagnostic {
    /// Original message before JSON report control-character escaping.
    pub message: String,
    /// Exact PHPCS diagnostic identifier, including the message suffix.
    pub source: &'static str,
    /// Numeric PHPCS severity; supported diagnostics use its default value 5.
    pub severity: u8,
    /// Whether PHPCBF could fix this issue; native fixing remains unavailable.
    pub fixable: bool,
    #[serde(rename = "type")]
    /// Error or warning category used in the report.
    pub level: Level,
    /// One-based source line.
    pub line: usize,
    /// One-based visual source column.
    pub column: usize,
}

/// Serial check results; no fixes or source mutations are performed.
pub struct Analysis {
    /// Messages in the supported file/report order, including internal warnings.
    pub messages: Vec<Diagnostic>,
    /// Escaped first EOL value recorded once, or None when no PHP tag dispatched.
    pub eol_metric: Option<String>,
}
impl Analysis {
    /// Default PHPCS check exit bits: fixable=1, non-fixable=2, combined=3.
    pub fn exit_code(&self) -> u8 {
        u8::from(self.messages.iter().any(|m| m.fixable))
            | (u8::from(self.messages.iter().any(|m| !m.fixable)) << 1)
    }
    /// Serialize the supported single-file JSON report with platform line ending.
    /// # Errors
    /// Returns JSON serialization errors; report creation never writes a file.
    pub fn json_report(&self, filename: &str) -> Result<Vec<u8>, Error> {
        json_report(&[(filename, self)])
    }

    /// Return errors, warnings and fixable counts from stored diagnostics.
    fn counts(&self) -> (usize, usize, usize) {
        let errors = self
            .messages
            .iter()
            .filter(|m| m.level == Level::Error)
            .count();
        let warnings = self.messages.len() - errors;
        let fixable = self.messages.iter().filter(|m| m.fixable).count();
        (errors, warnings, fixable)
    }

    /// Render one file entry for both single-file and aggregate reports.
    fn file_report(&self, filename: &str) -> Result<String, Error> {
        let (errors, warnings, _) = self.counts();
        let messages = self
            .messages
            .iter()
            .map(|message| Diagnostic {
                message: message
                    .message
                    .replace('\n', "\\n")
                    .replace('\r', "\\r")
                    .replace('\t', "\\t"),
                ..message.clone()
            })
            .collect::<Vec<_>>();
        let messages = php_json(serde_json::to_string(&messages).map_err(Error::Json)?);
        let filename = php_json(serde_json::to_string(filename).map_err(Error::Json)?);
        Ok(format!(
            "{filename}:{{\"errors\":{errors},\"warnings\":{warnings},\"messages\":{messages}}}"
        ))
    }
}

/// Serialize one native JSON report for distinct files in caller-provided order.
///
/// Analyses must be complete before this call; no report is returned on failure.
/// File names are report labels, not paths opened by this function. Totals include
/// every supplied diagnostic, with PHP slash/Unicode escaping and platform EOL.
/// This does not provide Runner discovery, canonicalization or duplicate handling.
///
/// # Errors
/// Rejects an empty list, duplicate labels or JSON serialization failure.
pub fn json_report(files: &[(&str, &Analysis)]) -> Result<Vec<u8>, Error> {
    if files.is_empty() {
        return Err(Error::Unsupported("empty report file lists"));
    }
    let mut seen = std::collections::BTreeSet::new();
    let (mut errors, mut warnings, mut fixable) = (0, 0, 0);
    let mut entries = Vec::new();
    for (name, analysis) in files {
        if !seen.insert(*name) {
            return Err(Error::Unsupported("duplicate report filenames"));
        }
        let counts = analysis.counts();
        errors += counts.0;
        warnings += counts.1;
        fixable += counts.2;
        entries.push(analysis.file_report(name)?);
    }
    let entries = entries.join(",");
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    Ok(format!("{{\"totals\":{{\"errors\":{errors},\"warnings\":{warnings},\"fixable\":{fixable}}},\"files\":{{{entries}}}}}{eol}").into_bytes())
}

/// Execute the bound native rule serially on bytes without reading or executing PHP.
///
/// The current mapped-token subset uses UTF-8, tab width zero and enabled short
/// tags, matching the observed oracle defaults. It includes mixed-EOL warnings
/// and one callback per registered rule, skipping further tags as upstream asks.
/// Named functions with empty parameter lists and simple calls retain their
/// validated token relationships. It does not implement general Runner/LocalFile
/// preprocessing, filename headers, general
/// token maps, alternate runtime settings, annotations or fixing.
/// # Errors
/// Unsupported file contexts and tokenization return errors without partial results.
pub fn check(configuration: &Configuration, source: &[u8]) -> Result<Analysis, Error> {
    if source.starts_with(b"phpcs_input_file:") {
        return Err(Error::Unsupported("DummyFile filename headers"));
    }
    let eol = line_ending(source);
    let tokens =
        comb_tokenizer::phpcs::mapped::tokenize(source, eol, 0).map_err(Error::Tokenizer)?;
    let mut result = Analysis {
        messages: Vec::new(),
        eol_metric: None,
    };
    let filtered = source
        .iter()
        .copied()
        .filter(|b| *b != b'\\')
        .collect::<Vec<_>>();
    let mut at = 0;
    while at < filtered.len() {
        if filtered[at..].starts_with(eol) {
            at += eol.len();
        } else {
            if matches!(filtered[at], b'\r' | b'\n') {
                result.messages.push(diagnostic(
                    "File has mixed line endings; this may cause incorrect results".into(),
                    "Internal.LineEndings.Mixed",
                    Level::Warning,
                    false,
                ));
                break;
            }
            at += 1;
        }
    }
    for mapped_token in &tokens {
        let token = &mapped_token.scalar;
        if !matches!(token.name, "T_OPEN_TAG" | "T_OPEN_TAG_WITH_ECHO") {
            continue;
        }
        let found = escaped_eol(
            std::str::from_utf8(eol).map_err(|_| Error::Unsupported("invalid detected EOL"))?,
        );
        result.eol_metric = Some(found.clone());
        if found != configuration.expected_eol {
            let single_line = found == "\\n"
                && tokens
                    .last()
                    .is_some_and(|t| t.scalar.line == 1 && t.scalar.content.as_ref() != b"\n");
            if !single_line {
                result.messages.push(diagnostic(
                    format!(
                        "End of line character is invalid; expected \"{}\" but found \"{found}\"",
                        escaped_eol(&configuration.expected_eol)
                    ),
                    "Generic.Files.LineEndings.InvalidEOLChar",
                    Level::Error,
                    true,
                ));
            }
        }
        break;
    }
    Ok(result)
}

/// Detect the first LF, CRLF or CR, defaulting to LF for a source without newlines.
fn line_ending(source: &[u8]) -> &'static [u8] {
    for (index, byte) in source.iter().enumerate() {
        match byte {
            b'\n' => return b"\n",
            b'\r' => {
                return if source.get(index + 1) == Some(&b'\n') {
                    b"\r\n"
                } else {
                    b"\r"
                };
            }
            _ => (),
        }
    }
    b"\n"
}

/// Preserve the rule's literal backslash spelling of CR and LF.
fn escaped_eol(value: &str) -> String {
    value.replace('\n', "\\n").replace('\r', "\\r")
}

/// This rule and mixed-line-ending warning both report at token zero, line/column 1.
fn diagnostic(message: String, source: &'static str, level: Level, fixable: bool) -> Diagnostic {
    Diagnostic {
        message,
        source,
        severity: 5,
        fixable,
        level,
        line: 1,
        column: 1,
    }
}

/// Match PHP's default JSON slash and Unicode escaping without changing key order.
fn php_json(serialized: String) -> String {
    let mut result = String::new();
    for ch in serialized.chars() {
        if ch == '/' {
            result.push_str("\\/");
        } else if !ch.is_ascii() {
            let mut units = [0; 2];
            for unit in ch.encode_utf16(&mut units) {
                result.push_str(&format!("\\u{unit:04x}"));
            }
        } else {
            result.push(ch);
        }
    }
    result
}
