//! Filesystem selection of reference targets without loading PHP or rulesets.
use std::path::{Path, PathBuf};

/// Explicit lookup inputs; cwd, ruleset_dir and every installed root are absolute.
///
/// Roots are already preprocessed and ordered. History may contain relative
/// paths from earlier bare sniff references; they use cwd. Callers append the
/// returned remember path after a successful lookup, and add a ruleset's directory
/// when actually processing that ruleset. Neither slice is mutated here.
pub struct Context<'a> {
    pub cwd: &'a Path,
    pub ruleset_dir: &'a Path,
    pub roots: &'a [PathBuf],
    pub history: &'a [PathBuf],
}

/// A selected processing action, not a registered or executable sniff.
#[derive(Debug, PartialEq, Eq)]
pub enum Selection {
    /// Paths in filesystem traversal order; registration and validation are pending.
    Sniffs(Vec<PathBuf>),
    /// The path that would be passed to XML processing, without reading its bytes.
    Ruleset(PathBuf),
    /// The original message reference, retained for later overrides/exclusions.
    InternalMessage(String),
}

/// Selection plus the directory an explicit sniff adds to reference history.
#[derive(Debug, PartialEq, Eq)]
pub struct Lookup {
    pub selection: Selection,
    pub remember: Option<PathBuf>,
}

/// Distinguish missing references, reserved names and unsupported lookup contexts.
#[derive(Debug)]
pub enum Error {
    Missing(PathBuf),
    ReservedInternal,
    Unsupported(PathBuf),
    Io(std::io::Error),
    Limit,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(path) => {
                write!(f, "Referenced sniff \"{}\" does not exist.", path.display())
            }
            Self::ReservedInternal => write!(
                f,
                "The name \"Internal\" is reserved for internal use. A PHP_CodeSniffer standard should not be called \"Internal\".\nContact the maintainer of the standard to fix this."
            ),
            Self::Unsupported(path) => write!(
                f,
                "unsupported reference lookup context: {}",
                path.display()
            ),
            Self::Io(error) => write!(f, "cannot enumerate sniff directory: {error}"),
            Self::Limit => f.write_str("sniff directory traversal limit or cycle reached"),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        if let Self::Io(error) = self {
            Some(error)
        } else {
            None
        }
    }
}

/// Select a ruleset, sniff files or retained internal-message reference.
///
/// Follows the filesystem branches of pinned expandRulesetReference: dot paths
/// use the including ruleset directory; bare files/directories use cwd; whole
/// standards use ordered absolute roots before category/sniff expansion. A valid
/// installed target wins; otherwise the last existing matching history entry
/// wins, comparing only the standard basename without ASCII case sensitivity.
/// Message suffixes after the first three dot components select the same sniff.
/// Explicit sniff files report a history addition without mutating the caller.
///
/// Directory expansion preserves filesystem iteration order and lexical paths,
/// follows directory symlinks, and includes AbstractSniff.php files. Hidden files
/// and descendants below hidden directories are omitted; a hidden ancestor above
/// the selected directory is allowed. This selection layer does not read source,
/// parse XML, load PHP, register native rules, or execute any selected file.
/// Internal message references remain explicit actions for a later rule processor.
///
/// ```
/// use comb_config::ruleset::references::{self, Context, Selection};
/// let directory = tempfile::tempdir()?;
/// let context = Context { cwd: directory.path(), ruleset_dir: directory.path(),
///     roots: &[], history: &[] };
/// let result = references::locate("Internal.Tokenizer.Exception", &context)?;
/// assert!(matches!(result.selection, Selection::InternalMessage(_)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns typed missing/reserved-name errors, unsupported home/archive or invalid
/// absolute-context errors, filesystem traversal errors, or a bound/cycle error.
/// Directory traversal is limited to 64 active directories and 10,000 entries;
/// failures return no partial selection. Unlike upstream's CATCH_GET_CHILD, this
/// bounded implementation fails on directory read errors rather than hiding work.
/// Exact full CLI diagnostics and cross-platform filesystem parity remain pending.
pub fn locate(reference: &str, context: &Context<'_>) -> Result<Lookup, Error> {
    for path in [context.cwd, context.ruleset_dir]
        .into_iter()
        .chain(context.roots.iter().map(PathBuf::as_path))
    {
        if !path.is_absolute() {
            return Err(Error::Unsupported(path.to_path_buf()));
        }
    }
    if reference.is_empty() {
        return Err(Error::Missing(PathBuf::new()));
    }
    if reference.contains('\0') || reference.starts_with("~/") || reference.contains("://") {
        return Err(Error::Unsupported(reference.into()));
    }
    if reference.eq_ignore_ascii_case("internal") {
        return Err(Error::ReservedInternal);
    }
    if reference.starts_with("Internal.") {
        return Ok(Lookup {
            selection: Selection::InternalMessage(reference.to_owned()),
            remember: None,
        });
    }
    let mut target = PathBuf::from(reference);
    if reference.starts_with('.')
        && let Ok(path) = context.ruleset_dir.join(reference).canonicalize()
    {
        target = path;
    }
    let probe = physical(&target, context.cwd);
    if probe.is_file() {
        if is_sniff(&target) {
            return Ok(Lookup {
                remember: Some(ancestor(&target, 3)),
                selection: Selection::Sniffs(vec![target]),
            });
        }
    } else {
        let name = target.as_os_str();
        let installed = super::standards::locate(name, context.roots)
            .map_err(|error| Error::Unsupported(error.0))?;
        if let Some(path) = installed {
            target = path;
        } else if !probe.is_dir() {
            let (standard, suffix) = split(reference);
            let installed = super::standards::locate(std::ffi::OsStr::new(standard), context.roots)
                .map_err(|error| Error::Unsupported(error.0))?;
            let selected = installed
                .filter(|_| !suffix.is_empty())
                .and_then(|path| concat(path.parent()?, &suffix).canonicalize().ok());
            if let Some(path) = selected {
                target = path;
            } else {
                for directory in context.history {
                    if super::standards::basename(directory)
                        .eq_ignore_ascii_case(standard.as_bytes())
                        && let Ok(path) =
                            physical(&concat(directory, &suffix), context.cwd).canonicalize()
                    {
                        target = path;
                    }
                }
            }
        }
    }
    let probe = physical(&target, context.cwd);
    let selection = if probe.is_dir() {
        if probe.join("ruleset.xml").is_file() {
            Selection::Ruleset(target.join("ruleset.xml"))
        } else {
            Selection::Sniffs(directory(&target, context.cwd)?)
        }
    } else if !probe.is_file() {
        return Err(Error::Missing(target));
    } else if is_sniff(&target) {
        Selection::Sniffs(vec![target])
    } else {
        Selection::Ruleset(target)
    };
    Ok(Lookup {
        selection,
        remember: None,
    })
}

/// Resolve filesystem probes against explicit cwd without changing lexical results.
fn physical(path: &Path, cwd: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}

/// Check the case-sensitive upstream file suffix without requiring PHP contents.
fn is_sniff(path: &Path) -> bool {
    path.as_os_str().as_encoded_bytes().ends_with(b"Sniff.php")
}

/// Match PHP dirname for an explicit file, including shallow relative names.
fn ancestor(path: &Path, levels: usize) -> PathBuf {
    let mut path = path.to_path_buf();
    for _ in 0..levels {
        path = path
            .parent()
            .map(|parent| {
                if parent.as_os_str().is_empty() {
                    PathBuf::from(".")
                } else {
                    parent.to_path_buf()
                }
            })
            .unwrap_or(path);
    }
    path
}

/// Preserve string concatenation; Path::join would discard a leading separator.
fn concat(directory: &Path, suffix: &str) -> PathBuf {
    let mut path = directory.as_os_str().to_os_string();
    path.push(suffix);
    path.into()
}

/// Separate a native slash reference or the first three dot components.
fn split(reference: &str) -> (&str, String) {
    let sep = std::path::MAIN_SEPARATOR;
    if let Some(index) = reference.find(sep) {
        return (&reference[..index], reference[index..].to_owned());
    }
    let mut parts = reference.split('.');
    let standard = parts.next().unwrap_or_default();
    let Some(category) = parts.next() else {
        return (standard, String::new());
    };
    let suffix = if let Some(sniff) = parts.next() {
        format!("{sep}Sniffs{sep}{category}{sep}{sniff}Sniff.php")
    } else {
        format!("{sep}Sniffs{sep}{category}")
    };
    (standard, suffix)
}

/// Expand an own-Sniffs directory directly, without interpreting a ruleset.xml child.
pub(super) fn directory(path: &Path, cwd: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut files = Vec::new();
    walk(path, cwd, &mut Vec::new(), &mut 0, &mut files)?;
    Ok(files)
}

/// Enumerate depth-first in filesystem order, bounded and without partial results.
fn walk(
    directory: &Path,
    cwd: &Path,
    active: &mut Vec<PathBuf>,
    entries: &mut usize,
    files: &mut Vec<PathBuf>,
) -> Result<(), Error> {
    let physical = physical(directory, cwd);
    let identity = physical.canonicalize().map_err(Error::Io)?;
    if active.len() >= 64 || active.contains(&identity) {
        return Err(Error::Limit);
    }
    active.push(identity);
    for entry in std::fs::read_dir(physical).map_err(Error::Io)? {
        let entry = entry.map_err(Error::Io)?;
        *entries += 1;
        if *entries > 10_000 {
            return Err(Error::Limit);
        }
        let name = entry.file_name();
        if name.as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let path = directory.join(&name);
        if entry.path().is_dir() {
            walk(&path, cwd, active, entries, files)?;
        } else if is_sniff(&path) {
            files.push(path);
        }
    }
    active.pop();
    Ok(())
}
