use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;

use super::Selection;

/// Failure at the standard-option selection boundary.
#[derive(Debug)]
pub enum OptionError {
    /// A token outside this API's separated standard-option input contract.
    UnexpectedArgument(Vec<u8>),
    /// Raw option bytes cannot be represented by the host OS string type.
    Encoding(Vec<u8>),
    /// Inputs exceed 8 MiB or 100,000 entries, or a split list exceeds 100,000 names.
    Limit,
    /// Project discovery could not resolve its working directory.
    Io(std::io::Error),
}

impl std::fmt::Display for OptionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnexpectedArgument(_) => {
                formatter.write_str("expected a --standard=<value> token")
            }
            Self::Encoding(_) => {
                formatter.write_str("standard bytes cannot be represented on this platform")
            }
            Self::Limit => formatter.write_str("standard-option selection resource limit exceeded"),
            Self::Io(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for OptionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

/// Select standards from separated raw `--standard=<value>` tokens and defaults.
///
/// The ordered installed-name catalog is supplied by the caller. This boundary
/// does not enumerate installations, interpret XML, or parse a complete CLI.
/// ASCII case-insensitive matches use the first catalog spelling. Unknown names,
/// duplicates, empty comma-separated entries and explicit paths retain their bytes.
/// Defaults arrive already split, as after restoring `default_standard`.
///
/// Each option trims PHP's default whitespace from the whole value, then splits
/// on commas without trimming entries. The last nonempty value wins. Even an
/// empty option suppresses project discovery while retaining the current list.
/// With no options, the nearest project XML takes precedence over defaults.
/// Explicit options bypass filesystem access; no selected XML is read here.
///
/// ```
/// use comb_config::discovery::{select_standard_options, Source};
/// use std::{ffi::OsString, path::Path};
/// let selected = select_standard_options(
///     Path::new("unused"), &["PSR12".into()],
///     &[b"--standard=psr2,,psr2".to_vec()], &["PSR2".into()],
/// )?;
/// assert_eq!(selected.source, Source::CommandLine);
/// assert_eq!(selected.standards, ["PSR2", "", "PSR2"].map(OsString::from));
/// # Ok::<(), comb_config::discovery::OptionError>(())
/// ```
///
/// # Errors
///
/// Returns an error for other tokens, unrepresentable bytes, bounded-resource
/// failures, or filesystem discovery failures.
pub fn select_standard_options(
    cwd: &Path,
    defaults: &[OsString],
    options: &[Vec<u8>],
    installed_names: &[OsString],
) -> Result<Selection, OptionError> {
    const MAX_ENTRIES: usize = 100_000;
    const MAX_BYTES: usize = 8 * 1024 * 1024;
    let count = defaults
        .len()
        .saturating_add(options.len())
        .saturating_add(installed_names.len());
    let bytes = defaults
        .iter()
        .chain(installed_names)
        .map(|name| name.as_encoded_bytes().len())
        .chain(options.iter().map(Vec::len))
        .fold(0usize, usize::saturating_add);
    if count > MAX_ENTRIES || bytes > MAX_BYTES {
        return Err(OptionError::Limit);
    }
    let mut catalog = BTreeMap::new();
    for name in installed_names {
        catalog
            .entry(name.as_encoded_bytes().to_ascii_lowercase())
            .or_insert(name);
    }
    let canonical = |name: OsString| {
        catalog
            .get(&name.as_encoded_bytes().to_ascii_lowercase())
            .map_or(name, |canonical| (*canonical).clone())
    };
    let mut current = defaults.iter().cloned().map(&canonical).collect::<Vec<_>>();
    for option in options {
        let value = option
            .strip_prefix(b"--standard=")
            .ok_or_else(|| OptionError::UnexpectedArgument(option.clone()))?;
        let value = php_trim(value);
        if value.is_empty() {
            continue;
        }
        let mut names = Vec::new();
        for name in value.split(|byte| *byte == b',') {
            if names.len() == MAX_ENTRIES {
                return Err(OptionError::Limit);
            }
            names.push(canonical(os_string(name)?));
        }
        current = names;
    }
    super::select(
        cwd,
        &current,
        (!options.is_empty()).then_some(current.as_slice()),
    )
    .map_err(OptionError::Io)
}

/// Match PHP trim's default byte set, including NUL/VT but excluding form feed.
fn php_trim(mut value: &[u8]) -> &[u8] {
    let whitespace = |byte: &u8| matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | 0 | 11);
    while value.first().is_some_and(whitespace) {
        value = &value[1..];
    }
    while value.last().is_some_and(whitespace) {
        value = &value[..value.len() - 1];
    }
    value
}

/// Preserve raw Unix bytes; other platforms reject non-UTF-8 option values.
fn os_string(bytes: &[u8]) -> Result<OsString, OptionError> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(OsString::from_vec(bytes.to_vec()))
    }
    #[cfg(not(unix))]
    {
        std::str::from_utf8(bytes)
            .map(OsString::from)
            .map_err(|_| OptionError::Encoding(bytes.to_vec()))
    }
}
