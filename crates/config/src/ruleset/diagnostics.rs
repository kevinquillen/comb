//! Typed pre-registration configuration errors, without PHP or rule execution.
use super::{includes, references, rules};
use std::{fmt, path::PathBuf};

/// One blocking message cached by the pinned ruleset reader before registration.
///
/// Order and duplicates are significant. Values retain decoded source bytes;
/// filesystem selection and rule declarations remain metadata. This models the
/// four reviewed pre-registration error classes, not the complete PHP collector's
/// warnings, notices, deprecations or registration-dependent messages.
///
/// ```
/// use comb_config::ruleset::ConfigurationDiagnostic;
/// let error = ConfigurationDiagnostic::InvalidMessageType {
///     message_type: b"invalid".to_vec(), code: b"Internal.NoCodeFound".to_vec(),
/// };
/// assert_eq!(error.to_string(),
///     "Message type \"invalid\" for \"Internal.NoCodeFound\" is invalid; must be \"error\" or \"warning\".");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigurationDiagnostic {
    MissingReference(PathBuf),
    ReservedInternal,
    InvalidMessageType {
        message_type: Vec<u8>,
        code: Vec<u8>,
    },
    LegacyArray {
        property: Vec<u8>,
        code: Vec<u8>,
    },
}

impl ConfigurationDiagnostic {
    /// Convert only cacheable lookup failures; unsupported/I/O/limit errors stay fatal.
    ///
    /// # Errors
    /// Returns the original error when its behavior is not a reviewed cached message.
    pub(super) fn from_reference(error: references::Error) -> Result<Self, references::Error> {
        match error {
            references::Error::Missing(path) => Ok(Self::MissingReference(path)),
            references::Error::ReservedInternal => Ok(Self::ReservedInternal),
            other => Err(other),
        }
    }

    /// Convert only errors the pinned processRule caches while continuing declarations.
    ///
    /// # Errors
    /// Returns the original unsupported/resource error instead of caching it.
    pub(super) fn from_rule(error: rules::Error) -> Result<Self, rules::Error> {
        match error {
            rules::Error::InvalidMessageType { message_type, code } => {
                Ok(Self::InvalidMessageType { message_type, code })
            }
            rules::Error::LegacyArray { property, code } => {
                Ok(Self::LegacyArray { property, code })
            }
            other => Err(other),
        }
    }

    /// Preserve the established singular planning error without claiming registration.
    pub(super) fn planning_error(self) -> includes::Error {
        match self {
            Self::MissingReference(path) => {
                includes::Error::Reference(references::Error::Missing(path))
            }
            Self::ReservedInternal => {
                includes::Error::Reference(references::Error::ReservedInternal)
            }
            Self::InvalidMessageType { message_type, code } => {
                includes::Error::Rules(rules::Error::InvalidMessageType { message_type, code })
            }
            Self::LegacyArray { property, code } => {
                includes::Error::Rules(rules::Error::LegacyArray { property, code })
            }
        }
    }

    /// Render one unprefixed message with raw value/path bytes and platform EOLs.
    /// Only the initial line receives the collector's error prefix at the call site.
    pub(super) fn message(&self, eol: &[u8]) -> Vec<u8> {
        let mut output = Vec::new();
        match self {
            Self::MissingReference(path) => {
                output.extend_from_slice(b"Referenced sniff \"");
                output.extend_from_slice(path.as_os_str().as_encoded_bytes());
                output.extend_from_slice(b"\" does not exist.");
            }
            Self::ReservedInternal => {
                output.extend_from_slice(b"The name \"Internal\" is reserved for internal use. A PHP_CodeSniffer standard should not be called \"Internal\".");
                output.extend_from_slice(eol);
                output.extend_from_slice(b"Contact the maintainer of the standard to fix this.");
            }
            Self::InvalidMessageType { message_type, code } => {
                output.extend_from_slice(b"Message type \"");
                output.extend_from_slice(message_type);
                output.extend_from_slice(b"\" for \"");
                output.extend_from_slice(code);
                output.extend_from_slice(b"\" is invalid; must be \"error\" or \"warning\".");
            }
            Self::LegacyArray { property, code } => {
                output.extend_from_slice(
                    b"Passing an array of values to a property using a comma-separated string",
                );
                output.extend_from_slice(eol);
                output.extend_from_slice(b"is no longer supported since PHP_CodeSniffer 4.0.0.");
                output.extend_from_slice(eol);
                output.extend_from_slice(b"The unsupported syntax was used for property \"");
                output.extend_from_slice(property);
                output.extend_from_slice(b"\"");
                output.extend_from_slice(eol);
                output.extend_from_slice(b"for sniff \"");
                output.extend_from_slice(code);
                output.extend_from_slice(b"\".");
                output.extend_from_slice(eol);
                output.extend_from_slice(
                    b"Pass array values via <element [key=\"...\" ]value=\"...\"> nodes instead.",
                );
            }
        }
        output
    }
}

impl fmt::Display for ConfigurationDiagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&String::from_utf8_lossy(&self.message(b"\n")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Unsupported, I/O and resource errors cannot be downgraded into cached messages.
    #[test]
    fn unreviewed_lookup_and_rule_failures_remain_fatal() {
        assert!(matches!(
            ConfigurationDiagnostic::from_reference(references::Error::Unsupported(
                "context".into()
            )),
            Err(references::Error::Unsupported(_))
        ));
        assert!(matches!(
            ConfigurationDiagnostic::from_reference(references::Error::Io(std::io::Error::from(
                std::io::ErrorKind::PermissionDenied
            ))),
            Err(references::Error::Io(_))
        ));
        assert!(matches!(
            ConfigurationDiagnostic::from_reference(references::Error::Limit),
            Err(references::Error::Limit)
        ));
        assert!(matches!(
            ConfigurationDiagnostic::from_rule(rules::Error::MixedExtension),
            Err(rules::Error::MixedExtension)
        ));
        assert!(matches!(
            ConfigurationDiagnostic::from_rule(rules::Error::Limit),
            Err(rules::Error::Limit)
        ));
    }
}
