//! Ordered diagnostic overrides and property declarations before native binding.
use super::catalog::SniffTarget;
use super::properties::{Array, Key, Property, Scope, Value};
use super::{Directive, Kind, Mode, SettingName};
use crate::Origin;
use std::path::PathBuf;

/// Valid upstream diagnostic types after ASCII lowercase conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageType {
    Error,
    Warning,
}

/// A current value and the directive that last assigned it.
#[derive(Clone, Debug)]
pub struct Override<T> {
    pub value: T,
    pub origin: Origin,
}

/// One target in PHP insertion order, shared by properties and diagnostic overrides.
#[derive(Clone, Debug)]
pub struct Target {
    pub code: Key,
    pub properties: Vec<Property>,
    pub severity: Option<Override<i64>>,
    pub message_type: Option<Override<MessageType>>,
    pub message: Option<Override<Vec<u8>>>,
}

/// Ordered current declarations; source XML remains in the owning plan.
///
/// This is a typed view of declarations, before sniff schemas or class defaults.
/// Repeated names replace values in place. A rule applies after its included
/// rules. Only the first child of each override kind or properties group
/// participates, matching SimpleXML. All active pattern declarations participate.
/// Empty messages differ from absent ones. Patterns are not compiled or matched.
#[derive(Clone, Debug, Default)]
pub struct Table {
    pub targets: Vec<Target>,
    pub patterns: super::patterns::Table,
    operations: usize,
}

/// Unsupported binding semantics and malformed declaration operations fail closed.
#[derive(Debug)]
pub enum Error {
    LegacyArray {
        property: Vec<u8>,
        code: Vec<u8>,
    },
    InvalidMessageType {
        message_type: Vec<u8>,
        code: Vec<u8>,
    },
    MixedExtension,
    AppendOverflow,
    Unsupported(&'static str),
    Limit,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LegacyArray { property, code } => write!(
                f,
                "Passing an array of values to a property using a comma-separated string\nis no longer supported since PHP_CodeSniffer 4.0.0.\nThe unsupported syntax was used for property \"{}\"\nfor sniff \"{}\".\nPass array values via <element [key=\"...\" ]value=\"...\"> nodes instead.",
                String::from_utf8_lossy(property),
                String::from_utf8_lossy(code)
            ),
            Self::InvalidMessageType { message_type, code } => write!(
                f,
                "Message type \"{}\" for \"{}\" is invalid; must be \"error\" or \"warning\".",
                String::from_utf8_lossy(message_type),
                String::from_utf8_lossy(code)
            ),
            Self::MixedExtension => {
                f.write_str("extending an array from a scalar property is unsupported")
            }
            Self::AppendOverflow => f.write_str(
                "Cannot add element to the array as the next element is already occupied",
            ),
            Self::Unsupported(reason) => {
                write!(f, "unsupported rule setting operation: {reason}")
            }
            Self::Limit => f.write_str("rule setting resource limit reached"),
        }
    }
}
impl std::error::Error for Error {}
impl Table {
    /// Apply a rule's explicit overrides and property declarations after its includes.
    ///
    /// Severity, type and message apply in that order before properties, regardless
    /// of XML child order. Exclude patterns then include patterns apply after
    /// properties. Message and pattern text retain decoded bytes without trimming.
    /// The planner separately resolves exclusions and applies implicit four-part
    /// inclusion severities. This metadata-only API rejects exclusion children.
    ///
    /// # Errors
    ///
    /// Returns invalid-type, unsupported, legacy-array, append-overflow or resource-limit
    /// errors. A failed application leaves the table unchanged. Each table admits
    /// 100,000 cumulative override/property/pattern assignments and array elements.
    /// A rule-pattern target colliding with a global scalar fails explicitly.
    /// Sniff schemas, inline name[] syntax and extension from scalar values are
    /// unsupported. Values are converted without instantiating PHP objects.
    pub fn apply(
        &mut self,
        rule: &Directive,
        new_sniffs: &[PathBuf],
        mode: Mode,
    ) -> Result<(), Error> {
        let targets = new_sniffs
            .iter()
            .cloned()
            .map(SniffTarget::PhpFile)
            .collect::<Vec<_>>();
        let (next, _) = self.prepare_application(rule, &targets, mode, false)?;
        *self = next;
        Ok(())
    }

    /// Apply prepared declarations while retaining the errors processRule caches.
    /// Fatal unsupported/resource errors remain transactional. Cached invalid type
    /// and legacy-array operations are skipped individually, as upstream does; the
    /// caller must reject the prepared plan before exposing successful metadata.
    ///
    /// # Errors
    /// Returns unsupported/resource/binding failures without changing the table.
    pub(super) fn apply_with_diagnostics(
        &mut self,
        rule: &Directive,
        new_sniffs: &[SniffTarget],
        mode: Mode,
    ) -> Result<Vec<Error>, Error> {
        let (next, diagnostics) = self.prepare_application(rule, new_sniffs, mode, true)?;
        *self = next;
        Ok(diagnostics)
    }

    /// Keep the public first-error/rollback contract separate from cached startup flow.
    fn prepare_application(
        &self,
        rule: &Directive,
        new_sniffs: &[SniffTarget],
        mode: Mode,
        cache_errors: bool,
    ) -> Result<(Self, Vec<Error>), Error> {
        if rule.kind != Kind::Rule
            || rule.semantic_children().any(|c| {
                !matches!(
                    c.kind,
                    Kind::Properties
                        | Kind::Severity
                        | Kind::MessageType
                        | Kind::Message
                        | Kind::ExcludePattern
                        | Kind::IncludePattern
                )
            })
        {
            return Err(Error::Unsupported(
                "only properties, overrides and pattern declarations are supported",
            ));
        }
        if !rule.applies_to(mode) {
            return Ok((self.clone(), Vec::new()));
        }
        let group = rule
            .semantic_children()
            .find(|c| c.kind == Kind::Properties)
            .filter(|c| c.applies_to(mode));
        let Some(reference) = rule.setting(SettingName::Reference) else {
            return Ok((self.clone(), Vec::new()));
        };
        let reference = reference.decoded.as_slice();
        let parts = reference.split(|b| *b == b'.').collect::<Vec<_>>();
        let expand = parts.len() <= 2
            || parts.iter().any(|p| p.is_empty() || *p == b"0")
            || new_sniffs
                .iter()
                .any(|target| target.is_path_reference(reference));
        let mut targets = vec![reference.to_vec()];
        if expand {
            for file in new_sniffs {
                targets.push(file.code()?);
            }
        }
        let mut next = self.clone();
        let mut diagnostics = Vec::new();
        for code in targets {
            for kind in [Kind::Severity, Kind::MessageType, Kind::Message] {
                if let Some(directive) = rule
                    .semantic_children()
                    .find(|c| c.kind == kind)
                    .filter(|c| c.applies_to(mode))
                {
                    match next.assign_override(&code, directive) {
                        Err(error @ Error::InvalidMessageType { .. }) if cache_errors => {
                            diagnostics.push(error)
                        }
                        Err(error) => return Err(error),
                        Ok(()) => (),
                    }
                }
            }
            if let Some(group) = group {
                for property in group.semantic_children() {
                    if property.kind != Kind::Property {
                        return Err(Error::Unsupported("unexpected child in properties"));
                    }
                    if !property.applies_to(mode) {
                        continue;
                    }
                    next.reserve()?;
                    match next.assign(&code, reference, property, mode) {
                        Err(error @ Error::LegacyArray { .. }) if cache_errors => {
                            diagnostics.push(error)
                        }
                        Err(error) => return Err(error),
                        Ok(()) => (),
                    }
                }
            }
            for kind in [Kind::ExcludePattern, Kind::IncludePattern] {
                for directive in rule
                    .semantic_children()
                    .filter(|c| c.kind == kind && c.applies_to(mode))
                {
                    next.reserve()?;
                    next.patterns.insert_rule(
                        code.as_slice(),
                        super::patterns::declaration(directive)?,
                        kind == Kind::IncludePattern,
                    )?;
                }
            }
        }
        Ok((next, diagnostics))
    }

    /// Apply a document's global excludes after its rules and deferred arguments.
    ///
    /// Defaults absent types to absolute, preserving explicit empty/unknown types.
    /// Pattern keys and type bytes remain raw; no regex or path matching runs.
    ///
    /// # Errors
    ///
    /// Rejects non-global or nested directives and the shared 100,000-operation
    /// budget. Failed calls leave all metadata and pattern declarations unchanged.
    pub fn apply_global_patterns(
        &mut self,
        patterns: &[Directive],
        mode: Mode,
    ) -> Result<(), Error> {
        if patterns.is_empty() {
            return Ok(());
        }
        let mut next = self.clone();
        for pattern in patterns {
            if pattern.kind != Kind::ExcludePattern {
                return Err(Error::Unsupported("only exclude-pattern is global"));
            }
            if !pattern.applies_to(mode) {
                continue;
            }
            next.reserve()?;
            next.patterns
                .insert_global(super::patterns::declaration(pattern)?);
        }
        *self = next;
        Ok(())
    }

    /// Apply processRuleset's implicit severity changes for a four-part reference.
    pub(super) fn include_message(
        &mut self,
        rule: &Directive,
        new_sniffs: &[SniffTarget],
        own_sniffs: &[SniffTarget],
    ) -> Result<(), Error> {
        let reference = bytes(rule, SettingName::Reference);
        let parts = reference.split(|b| *b == b'.').collect::<Vec<_>>();
        if parts.len() != 4 || parts[..3].iter().any(|p| p.is_empty()) {
            return Ok(());
        }
        let sniff = parts[..3].join(&b'.');
        let key = Key::from_bytes(&sniff);
        let disabled = self
            .targets
            .iter()
            .find(|t| t.code == key)
            .and_then(|t| t.severity.as_ref())
            .is_some_and(|s| s.value == 0);
        if disabled {
            self.set_severity(reference, 5, rule.origin.clone())?;
        } else if new_sniffs
            .first()
            .is_some_and(|sniff| !own_sniffs.contains(sniff))
        {
            self.set_severity(&sniff, 0, rule.origin.clone())?;
            self.set_severity(reference, 5, rule.origin.clone())?;
        }
        Ok(())
    }

    /// Keep one insertion order shared by properties and diagnostic overrides.
    fn target(&mut self, code: &[u8]) -> usize {
        let code = Key::from_bytes(code);
        if let Some(index) = self.targets.iter().position(|t| t.code == code) {
            return index;
        }
        self.targets.push(Target {
            code,
            properties: Vec::new(),
            severity: None,
            message_type: None,
            message: None,
        });
        self.targets.len() - 1
    }

    /// Assign implicit and explicit severities through the same operation budget.
    pub(super) fn set_severity(
        &mut self,
        code: &[u8],
        value: i64,
        origin: Origin,
    ) -> Result<(), Error> {
        self.reserve()?;
        let index = self.target(code);
        self.targets[index].severity = Some(Override { value, origin });
        Ok(())
    }

    /// Interpret each override's first child, without trimming type or message text.
    fn assign_override(&mut self, code: &[u8], directive: &Directive) -> Result<(), Error> {
        if directive.semantic_children().next().is_some() {
            return Err(Error::Unsupported("overrides require text-only directives"));
        }
        let value = &directive.text.decoded;
        if directive.kind == Kind::Severity {
            return self.set_severity(
                code,
                super::values::integer(value),
                directive.origin.clone(),
            );
        }
        self.reserve()?;
        let index = self.target(code);
        match directive.kind {
            Kind::MessageType => {
                let lowered = value.to_ascii_lowercase();
                let value = match lowered.as_slice() {
                    b"error" => MessageType::Error,
                    b"warning" => MessageType::Warning,
                    _ => {
                        return Err(Error::InvalidMessageType {
                            message_type: lowered,
                            code: code.to_vec(),
                        });
                    }
                };
                self.targets[index].message_type = Some(Override {
                    value,
                    origin: directive.origin.clone(),
                });
            }
            Kind::Message => {
                self.targets[index].message = Some(Override {
                    value: value.clone(),
                    origin: directive.origin.clone(),
                })
            }
            _ => return Err(Error::Unsupported("unexpected diagnostic override")),
        }
        Ok(())
    }

    /// Bound cumulative assignments and element operations, including replacements.
    fn reserve(&mut self) -> Result<(), Error> {
        self.operations = self.operations.checked_add(1).ok_or(Error::Limit)?;
        if self.operations > 100_000 {
            return Err(Error::Limit);
        }
        Ok(())
    }

    /// Replace a declaration in place, preserving upstream key order and extend policy.
    fn assign(
        &mut self,
        code: &[u8],
        reference: &[u8],
        property: &Directive,
        mode: Mode,
    ) -> Result<(), Error> {
        let name = bytes(property, SettingName::Name);
        if name.ends_with(b"[]") {
            return Err(Error::Unsupported(
                "inline name[] binding is not implemented",
            ));
        }
        let code_key = Key::from_bytes(code);
        let name_key = Key::from_bytes(name);
        let target_index = self.targets.iter().position(|t| t.code == code_key);
        let previous = target_index.and_then(|i| {
            self.targets[i]
                .properties
                .iter()
                .find(|p| p.name == name_key)
        });
        let (value, extend) = if bytes(property, SettingName::Type) == b"array" {
            if property.setting(SettingName::Value).is_some() {
                return Err(Error::LegacyArray {
                    property: name.to_vec(),
                    code: code.to_vec(),
                });
            }
            let requested = bytes(property, SettingName::Extend) == b"true";
            let (mut array, extend) = match (requested, previous) {
                (
                    true,
                    Some(Property {
                        value: Value::Array(a),
                        extend,
                        ..
                    }),
                ) => (a.clone(), extend.unwrap_or(false)),
                (true, Some(_)) => return Err(Error::MixedExtension),
                _ => (Array::default(), requested),
            };
            for element in property.semantic_children() {
                if element.kind != Kind::Element || element.semantic_children().next().is_some() {
                    return Err(Error::Unsupported(
                        "array values require leaf element nodes",
                    ));
                }
                if !element.applies_to(mode) {
                    continue;
                }
                self.reserve()?;
                let value = super::values::scalar(bytes(element, SettingName::Value));
                if let Some(key) = element.setting(SettingName::Key) {
                    array.insert(Key::from_bytes(&key.decoded), value);
                } else {
                    array.append(value)?;
                }
            }
            (Value::Array(array), Some(extend))
        } else {
            (
                super::values::scalar(bytes(property, SettingName::Value)),
                None,
            )
        };
        let scope = if code == reference || reference.ends_with(b"Sniff.php") {
            Scope::Sniff
        } else {
            Scope::Standard
        };
        let declaration = Property {
            name: name_key,
            value,
            scope,
            extend,
            origin: property.origin.clone(),
        };
        let index = self.target(code);
        let properties = &mut self.targets[index].properties;
        if let Some(old) = properties.iter_mut().find(|p| p.name == declaration.name) {
            *old = declaration;
        } else {
            properties.push(declaration);
        }
        Ok(())
    }
}

/// Missing attributes have the same empty string value as SimpleXML casts.
fn bytes(directive: &Directive, name: SettingName) -> &[u8] {
    directive
        .setting(name)
        .map_or(b"", |v| v.decoded.as_slice())
}

/// Derive the processRule target from its lexical file path, without registration.
pub(crate) fn sniff_code(file: &std::path::Path) -> Result<Vec<u8>, Error> {
    let path = file.as_os_str().as_encoded_bytes();
    let separator = std::path::MAIN_SEPARATOR as u8;
    let mut parts = path.split(|b| *b == separator).collect::<Vec<_>>();
    if cfg!(windows) && parts.len() == 1 {
        parts = path.split(|b| *b == b'/').collect();
    }
    let filename = parts
        .pop()
        .ok_or(Error::Unsupported("invalid selected sniff path"))?;
    let category = parts.pop().unwrap_or(b"");
    parts.pop();
    let standard = parts.pop().unwrap_or(b"");
    let name = filename
        .strip_suffix(b"Sniff.php")
        .ok_or(Error::Unsupported("invalid selected sniff path"))?;
    Ok([standard, b".", category, b".", name].concat())
}

#[cfg(test)]
mod tests {
    use super::{Error, Table};

    #[test]
    fn operation_budget_counts_replacements_and_stops_at_boundary() {
        let mut table = Table::default();
        for _ in 0..100_000 {
            table.reserve().unwrap();
        }
        assert!(matches!(table.reserve(), Err(Error::Limit)));
    }
    #[test]
    fn pattern_operations_share_the_metadata_budget_and_roll_back_at_limit() {
        use crate::ruleset::{Mode, parse};
        let doc = parse(std::path::Path::new("root.xml"),b"<ruleset><rule ref='Internal.NoCodeFound'><exclude-pattern>one</exclude-pattern><include-pattern>two</include-pattern></rule></ruleset>").unwrap();
        let mut table = Table::default();
        for _ in 0..99_999 {
            table.reserve().unwrap();
        }
        assert!(matches!(
            table.apply(&doc.root.children[0], &[], Mode::Check),
            Err(Error::Limit)
        ));
        assert_eq!(table.operations, 99_999);
        assert!(table.patterns.ignore.is_empty());
        assert!(table.patterns.include.is_empty());
        assert!(table.targets.is_empty());
    }
}
