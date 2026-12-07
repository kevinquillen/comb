//! Filesystem lookup of a whole installed standard without loading PHP or XML.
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
    if !installation.is_absolute() {
        return Err(RelativeRoot(installation.to_path_buf()));
    }
    let mut roots = vec![installation.join("src/Standards")];
    if let Some(config) = config {
        for entry in config.split(',') {
            if entry.starts_with('.') {
                if let Ok(path) = installation.join(entry).canonicalize() {
                    roots.push(path);
                }
            } else {
                roots.push(PathBuf::from(entry));
            }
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
