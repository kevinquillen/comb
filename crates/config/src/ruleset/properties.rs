//! Property declaration metadata, without native sniff schemas or object mutation.
pub use super::values::{Array, Key, Value};
use super::{Directive, Kind, Mode, SettingName};
use crate::Origin;
use std::path::PathBuf;

/// Upstream declaration scope, retained for later schema-aware property binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Sniff,
    Standard,
}

/// One current property declaration; extend is present only for array declarations.
#[derive(Clone, Debug)]
pub struct Property {
    pub name: Key,
    pub value: Value,
    pub scope: Scope,
    pub extend: Option<bool>,
    pub origin: Origin,
}

/// Properties for one rule target, retaining PHP insertion order.
#[derive(Clone, Debug)]
pub struct Target {
    pub code: Key,
    pub properties: Vec<Property>,
}

/// Ordered current declarations; source XML remains in the owning plan.
///
/// This is a typed view of declarations, before sniff schemas or class defaults.
/// Repeated names replace values in place. A rule applies after its included
/// rules, and only the first properties group participates, matching SimpleXML.
#[derive(Clone, Debug, Default)]
pub struct Table {
    pub targets: Vec<Target>,
    operations: usize,
}

/// Unsupported binding semantics and malformed declaration operations fail closed.
#[derive(Debug)]
pub enum Error {
    LegacyArray { property: Vec<u8>, code: Vec<u8> },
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
            Self::MixedExtension => {
                f.write_str("extending an array from a scalar property is unsupported")
            }
            Self::AppendOverflow => f.write_str(
                "Cannot add element to the array as the next element is already occupied",
            ),
            Self::Unsupported(reason) => {
                write!(f, "unsupported property binding operation: {reason}")
            }
            Self::Limit => f.write_str("property declaration resource limit reached"),
        }
    }
}
impl std::error::Error for Error {}
impl Table {
    /// Apply one plain rule's property declarations after its nested references.
    ///
    /// # Errors
    ///
    /// Returns explicit unsupported, legacy-array, append-overflow or resource-limit
    /// errors. A failed application leaves the table unchanged. Each table admits
    /// 100,000 cumulative property assignments and array element operations.
    /// Sniff schemas, inline name[] syntax and extension from scalar values are
    /// unsupported. Values are converted without instantiating PHP objects.
    pub fn apply(
        &mut self,
        rule: &Directive,
        new_sniffs: &[PathBuf],
        mode: Mode,
    ) -> Result<(), Error> {
        if rule.kind != Kind::Rule || rule.children.iter().any(|c| c.kind != Kind::Properties) {
            return Err(Error::Unsupported(
                "only property declarations are supported",
            ));
        }
        let Some(group) = rule.children.iter().find(|c| c.kind == Kind::Properties) else {
            return Ok(());
        };
        if !rule.applies_to(mode) || !group.applies_to(mode) {
            return Ok(());
        }
        let Some(reference) = rule.setting(SettingName::Reference) else {
            return Ok(());
        };
        let reference = reference.decoded.as_slice();
        let parts = reference.split(|b| *b == b'.').collect::<Vec<_>>();
        let expand = parts.len() <= 2
            || parts.iter().any(|p| p.is_empty() || *p == b"0")
            || new_sniffs
                .iter()
                .any(|p| p.as_os_str().as_encoded_bytes() == reference);
        let mut targets = vec![reference.to_vec()];
        if expand {
            for file in new_sniffs {
                targets.push(sniff_code(file)?);
            }
        }
        let mut next = self.clone();
        for code in targets {
            for property in &group.children {
                if property.kind != Kind::Property {
                    return Err(Error::Unsupported("unexpected child in properties"));
                }
                if !property.applies_to(mode) {
                    continue;
                }
                next.reserve()?;
                next.assign(&code, reference, property, mode)?;
            }
        }
        *self = next;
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
            for element in &property.children {
                if element.kind != Kind::Element || !element.children.is_empty() {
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
        let index = target_index.unwrap_or_else(|| {
            self.targets.push(Target {
                code: code_key,
                properties: Vec::new(),
            });
            self.targets.len() - 1
        });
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
fn sniff_code(file: &std::path::Path) -> Result<Vec<u8>, Error> {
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
}
