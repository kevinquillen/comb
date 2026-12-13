//! Filesystem standard lookup and name enumeration without loading PHP or XML.

mod natural;
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

/// Invalid lookup context; callers must resolve installed-root settings first.
#[derive(Debug)]
pub struct RelativeRoot(pub PathBuf);

impl std::fmt::Display for RelativeRoot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "installed standard root must be absolute: {}",
            self.0.display()
        )
    }
}
impl std::error::Error for RelativeRoot {}

/// Build the ordered filesystem roots from an installed_paths setting.
///
/// The bundled src/Standards directory is always first. Commas split the raw
/// setting without trimming, deduplication or dropping empty entries. Only
/// dot-prefixed entries are canonicalized, relative to the installation rather
/// than cwd or the including XML file. Unresolvable dot entries are omitted;
/// other entries remain lexical paths, including missing, relative and empty
/// paths. This does not load XML/PHP, expand home directories, or handle archives.
/// Callers must separately supply cwd when using relative roots for lookup.
///
/// ```
/// use comb_config::ruleset::standards;
/// let installation = tempfile::tempdir()?;
/// let roots = standards::installed_paths(installation.path(), Some("vendor,,vendor"))?;
/// assert_eq!(roots.len(), 4);
/// assert!(roots[2].as_os_str().is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns a context error when the installation directory is relative.
/// Canonicalization failures omit dot-prefixed entries as upstream does.
pub fn installed_paths(
    installation: &Path,
    config: Option<&str>,
) -> Result<Vec<PathBuf>, RelativeRoot> {
    let entries = config
        .map(|value| value.split(',').map(PathBuf::from).collect::<Vec<_>>())
        .unwrap_or_default();
    installed_path_entries(installation, &entries)
}

/// Resolve already split installed-path entries, preserving raw OS spelling/order.
/// Bundled roots come first; only dot-prefixed entries are canonicalized against
/// installation and omitted when unresolved. Empty/bare entries remain lexical.
/// No XML or PHP is loaded. This is the raw-path counterpart of [`installed_paths`].
///
/// # Errors
/// Returns RelativeRoot when installation is not absolute.
pub fn installed_path_entries(
    installation: &Path,
    entries: &[PathBuf],
) -> Result<Vec<PathBuf>, RelativeRoot> {
    if !installation.is_absolute() {
        return Err(RelativeRoot(installation.to_path_buf()));
    }
    let mut roots = vec![installation.join("src/Standards")];
    for entry in entries {
        if entry.as_os_str().as_encoded_bytes().first() == Some(&b'.') {
            if let Ok(path) = installation.join(entry).canonicalize() {
                roots.push(path);
            }
        } else {
            roots.push(entry.clone());
        }
    }
    Ok(roots)
}

/// Locate a whole standard using ordered, already resolved filesystem roots.
///
/// This is the getInstalledStandardPath boundary, not installed_paths parsing,
/// CLI case normalization, category/sniff expansion, or execution. Names containing
/// a dot return None immediately. The first matching root wins, with a same-named
/// child checked before treating the root itself as the standard. XML display
/// names do not participate; filesystem case behavior is retained. No PHP,
/// archive handling, or XML parsing occurs.
///
/// ```
/// use comb_config::ruleset::standards;
/// use std::{ffi::OsStr, fs};
/// let directory = tempfile::tempdir()?;
/// fs::create_dir(directory.path().join("Project"))?;
/// fs::write(directory.path().join("Project/ruleset.xml"), b"<ruleset/>")?;
/// let found = standards::locate(OsStr::new("Project"),
///     &[directory.path().to_path_buf()])?;
/// assert!(found.is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns an explicit context error for relative roots. Missing standards
/// return None; the supplied roots are not changed.
pub fn locate(name: &OsStr, roots: &[PathBuf]) -> Result<Option<PathBuf>, RelativeRoot> {
    if name.as_encoded_bytes().contains(&b'.') {
        return Ok(None);
    }
    for root in roots {
        if !root.is_absolute() {
            return Err(RelativeRoot(root.clone()));
        }
        let mut candidate = append(root, name);
        if !candidate.exists() {
            if basename(root) != name.as_encoded_bytes() {
                continue;
            }
            candidate = root.clone();
        }
        if let Ok(path) = candidate.join("ruleset.xml").canonicalize()
            && path.is_file()
        {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

/// Match PHP's lexical basename, retaining a trailing dot component.
pub(super) fn basename(path: &Path) -> &[u8] {
    let separator = |b: &u8| *b == b'/' || (cfg!(windows) && *b == b'\\');
    let bytes = path.as_os_str().as_encoded_bytes();
    let end = bytes
        .iter()
        .rposition(|b| !separator(b))
        .map_or(0, |i| i + 1);
    let bytes = &bytes[..end];
    let start = bytes.iter().rposition(separator).map_or(0, |i| i + 1);
    &bytes[start..]
}

/// Concatenate with a native separator, preserving PHP's string path semantics.
/// Path::join would instead discard the prefix when the suffix is absolute.
fn append(root: &Path, name: &OsStr) -> PathBuf {
    let mut value = root.as_os_str().to_owned();
    value.push(std::path::MAIN_SEPARATOR_STR);
    value.push(name);
    value.into()
}

/// Failure while enumerating filesystem standard names without reading XML.
#[derive(Debug)]
pub enum EnumerationError {
    /// A caller supplied an unresolved relative installed root.
    RelativeRoot(RelativeRoot),
    /// Directory enumeration failed.
    Io(std::io::Error),
    /// Reading an installed root or one of its entries failed without a catalog.
    DirectoryRead {
        /// Lexical absolute root, retained without canonicalization or UTF-8 loss.
        root: PathBuf,
        /// Underlying directory I/O failure, exposed through Error::source.
        source: std::io::Error,
    },
    /// A lexical direct-root name cannot be represented on this platform.
    Encoding,
    /// The explicit root/entry/byte resource bounds were exceeded.
    Limit,
}

impl std::fmt::Display for EnumerationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RelativeRoot(error) => error.fmt(f),
            Self::Io(error) => error.fmt(f),
            Self::DirectoryRead { root, source } => write!(
                f,
                "cannot enumerate installed-standard directory {}: {source}",
                root.display()
            ),
            Self::Encoding => {
                f.write_str("installed root name cannot be represented on this platform")
            }
            Self::Limit => f.write_str("installed-standard enumeration resource limit exceeded"),
        }
    }
}
impl std::error::Error for EnumerationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::RelativeRoot(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::DirectoryRead { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Enumerate canonical filesystem names in ordered, absolute installed roots.
///
/// A root containing a regular `ruleset.xml` contributes its lexical basename
/// directly and shadows its children. Other directory roots contribute immediate
/// subdirectories containing that marker, naturally sorted within each root using
/// PHP's case-sensitive C-locale order. The sort preserves filesystem iteration
/// order for equal comparisons. Exact duplicate names retain their first position;
/// case variants remain distinct. Symlinks to directories/files qualify.
///
/// `Generic` is excluded only among children when `include_generic` is false.
/// A direct root named `Generic` still contributes. Missing/non-directory roots
/// and broken links contribute nothing. Dot/hidden standard names are included.
/// Root paths are not canonicalized. Relative settings must be resolved by the
/// caller before this boundary. The literal empty installed-path entry is also
/// accepted: its marker is /ruleset.xml and it is never enumerated as cwd/root.
/// No XML, PHP, sniff registration or analysis runs.
///
/// ```
/// use comb_config::ruleset::standards::installed_names;
/// let d = tempfile::tempdir()?;
/// std::fs::create_dir(d.path().join("Project"))?;
/// std::fs::write(d.path().join("Project/ruleset.xml"), b"not parsed")?;
/// assert_eq!(installed_names(&[d.path().to_path_buf()], false)?,
///            [std::ffi::OsString::from("Project")]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns an error for relative roots, unrepresentable direct-root names,
/// directory-read failures or resource bounds. Inputs and scanned entries share
/// a 100,000-entry limit; root paths and all scanned names share an 8 MiB encoded
/// byte limit. These fail explicitly rather than returning an incomplete catalog.
/// Filesystem metadata predicates follow upstream's missing/non-file behavior.
pub fn installed_names(
    roots: &[PathBuf],
    include_generic: bool,
) -> Result<Vec<std::ffi::OsString>, EnumerationError> {
    const MAX_ENTRIES: usize = 100_000;
    const MAX_BYTES: usize = 8 * 1024 * 1024;
    let mut bytes = roots
        .iter()
        .map(|root| root.as_os_str().as_encoded_bytes().len())
        .fold(0usize, usize::saturating_add);
    if roots.len() > MAX_ENTRIES || bytes > MAX_BYTES {
        return Err(EnumerationError::Limit);
    }
    for root in roots {
        if !root.is_absolute() && !root.as_os_str().is_empty() {
            return Err(EnumerationError::RelativeRoot(RelativeRoot(root.clone())));
        }
    }
    let mut names = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut entries = roots.len();
    for root in roots {
        let candidates = if append(root, OsStr::new("ruleset.xml")).is_file() {
            vec![direct_name(root)?]
        } else if root.is_dir() {
            let mut candidates = Vec::new();
            for entry in
                std::fs::read_dir(root).map_err(|source| EnumerationError::DirectoryRead {
                    root: root.clone(),
                    source,
                })?
            {
                let entry = entry.map_err(|source| EnumerationError::DirectoryRead {
                    root: root.clone(),
                    source,
                })?;
                entries = entries.saturating_add(1);
                let name = entry.file_name();
                bytes = bytes.saturating_add(name.as_encoded_bytes().len());
                if entries > MAX_ENTRIES || bytes > MAX_BYTES {
                    return Err(EnumerationError::Limit);
                }
                if (include_generic || name != "Generic")
                    && entry.path().is_dir()
                    && entry.path().join("ruleset.xml").is_file()
                {
                    candidates.push(name);
                }
            }
            candidates.sort_by(|a, b| natural::compare(a.as_encoded_bytes(), b.as_encoded_bytes()));
            candidates
        } else {
            continue;
        };
        for name in candidates {
            if seen.insert(name.clone()) {
                names.push(name);
            }
        }
    }
    Ok(names)
}

/// Preserve PHP's lexical basename, including a terminal dot or symlink spelling.
fn direct_name(root: &Path) -> Result<std::ffi::OsString, EnumerationError> {
    let bytes = basename(root);
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(std::ffi::OsString::from_vec(bytes.to_vec()))
    }
    #[cfg(not(unix))]
    {
        std::str::from_utf8(bytes)
            .map(std::ffi::OsString::from)
            .map_err(|_| EnumerationError::Encoding)
    }
}

/// Build first-match ASCII case identity while retaining borrowed OS spelling.
pub(crate) fn name_map(
    names: &[std::ffi::OsString],
) -> std::collections::BTreeMap<Vec<u8>, &std::ffi::OsStr> {
    let mut map = std::collections::BTreeMap::new();
    for name in names {
        map.entry(name.as_encoded_bytes().to_ascii_lowercase())
            .or_insert(name.as_os_str());
    }
    map
}
