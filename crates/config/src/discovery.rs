//! Standard selection before XML parsing, following the pinned Config constructor.

use std::ffi::OsString;
use std::io;
use std::path::Path;

mod options;
pub use options::{OptionError, select_standard_options};

/// The source that supplied the selected standards before XML interpretation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    CommandLine,
    Project,
    Default,
}

/// Ordered standards after discovery, without reading or validating their XML.
///
/// Named standards and explicit paths retain their spelling and duplicates.
/// A project selection contains one absolute path, retaining a ruleset symlink's
/// name. This value does not establish that any standard can execute natively.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub standards: Vec<OsString>,
    pub source: Source,
}

/// Select command-line standards, the nearest project XML, or restored defaults.
///
/// Inputs are already processed option values. Use [`select_standard_options`]
/// for comma splitting, installed-name capitalization, and repeated/empty options.
/// `Some` suppresses discovery even when its values equal the defaults. No XML,
/// PHP configuration, bootstrap, or standard implementation is executed.
///
/// The working directory is resolved physically, as with upstream `getcwd`.
/// Search the current directory before ancestors, trying `.phpcs.xml`,
/// `phpcs.xml`, `.phpcs.xml.dist`, then `phpcs.xml.dist` in each directory.
/// File symlinks qualify, directory/broken symlinks do not. XML readability and
/// well-formedness are deliberately deferred. Stop before an unreadable ancestor.
///
/// ```
/// use comb_config::discovery::{select, Source};
/// use std::{ffi::OsString, path::Path};
/// let explicit = [OsString::from("PSR2"), OsString::from("PSR2")];
/// let selection = select(Path::new("unused"), &[], Some(&explicit))?;
/// assert_eq!(selection.source, Source::CommandLine);
/// assert_eq!(selection.standards, explicit);
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// # Errors
///
/// Returns an I/O error when the starting path cannot be resolved or is not a
/// directory. Explicit standards bypass filesystem discovery entirely.
pub fn select(
    working_directory: &Path,
    defaults: &[OsString],
    explicit: Option<&[OsString]>,
) -> io::Result<Selection> {
    if let Some(standards) = explicit {
        return Ok(Selection {
            standards: standards.to_vec(),
            source: Source::CommandLine,
        });
    }
    let mut directory = working_directory.canonicalize()?;
    if !directory.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            "ruleset discovery requires a working directory",
        ));
    }
    loop {
        for filename in [
            ".phpcs.xml",
            "phpcs.xml",
            ".phpcs.xml.dist",
            "phpcs.xml.dist",
        ] {
            let candidate = directory.join(filename);
            if candidate.is_file() {
                return Ok(Selection {
                    standards: vec![candidate.into_os_string()],
                    source: Source::Project,
                });
            }
        }
        let Some(parent) = directory.parent() else {
            break;
        };
        if std::fs::read_dir(parent).is_err() {
            break;
        }
        directory = parent.to_path_buf();
    }
    Ok(Selection {
        standards: defaults.to_vec(),
        source: Source::Default,
    })
}

#[cfg(test)]
mod tests {
    use super::{Source, select};
    use std::ffi::OsString;
    use std::fs;

    #[test]
    fn nearer_directory_wins_before_filename_priority() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join(".phpcs.xml"), b"parent").unwrap();
        let child = directory.path().join("child");
        let cwd = child.join("deeper");
        fs::create_dir_all(&cwd).unwrap();
        fs::write(child.join("phpcs.xml.dist"), b"not parsed").unwrap();
        let result = select(&cwd, &["PSR12".into()], None).unwrap();
        assert_eq!(result.source, Source::Project);
        assert_eq!(
            result.standards,
            [child.canonicalize().unwrap().join("phpcs.xml.dist")]
        );
        fs::write(child.join("phpcs.xml"), b"\0 malformed").unwrap();
        fs::create_dir(child.join(".phpcs.xml")).unwrap();
        assert_eq!(
            select(&cwd, &[], None).unwrap().standards,
            [child.canonicalize().unwrap().join("phpcs.xml")]
        );
    }

    #[test]
    fn explicit_selection_preserves_raw_values_and_avoids_filesystem_access() {
        let explicit = [
            OsString::from("./missing.xml"),
            OsString::from("PSR2"),
            OsString::from("PSR2"),
        ];
        let result = select(
            std::path::Path::new("/does/not/exist"),
            &["PSR12".into()],
            Some(&explicit),
        )
        .unwrap();
        assert_eq!(result.source, Source::CommandLine);
        assert_eq!(result.standards, explicit);
    }

    #[test]
    fn missing_or_non_directory_start_is_an_error() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            select(&directory.path().join("absent"), &[], None)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::NotFound
        );
        let file = directory.path().join("file");
        fs::write(&file, b"").unwrap();
        assert!(select(&file, &[], None).is_err());
    }

    #[cfg(unix)]
    #[test]
    /// APFS rejects invalid UTF-8 names with EILSEQ (92); Linux fixtures permit
    /// them. Check discovery's error on rejection and raw paths when representable.
    fn invalid_utf8_paths_follow_filesystem_limits_and_standards_preserve_bytes() {
        use std::os::unix::ffi::OsStringExt;
        let directory = tempfile::tempdir().unwrap();
        let cwd = directory.path().join(OsString::from_vec(vec![0xff]));
        match fs::create_dir(&cwd) {
            Ok(()) => {
                fs::write(cwd.join("phpcs.xml"), b"").unwrap();
                assert_eq!(
                    select(&cwd, &[], None).unwrap().standards,
                    [cwd.canonicalize().unwrap().join("phpcs.xml")]
                );
            }
            Err(error) => {
                if cfg!(target_os = "macos") {
                    assert_eq!(error.raw_os_error(), Some(92));
                    assert!(select(&cwd, &[], None).is_err());
                } else {
                    panic!("could not create raw-byte path fixture: {error}");
                }
            }
        }
        let explicit = [OsString::from_vec(vec![0xfe])];
        assert_eq!(
            select(&cwd, &[], Some(&explicit)).unwrap().standards,
            explicit
        );
    }

    #[test]
    fn source_paths_preserve_unicode_on_all_platforms() {
        let directory = tempfile::tempdir().unwrap();
        let cwd = directory.path().join("project space").join("café");
        fs::create_dir_all(&cwd).unwrap();
        fs::write(cwd.join("phpcs.xml"), b"").unwrap();
        assert_eq!(
            select(&cwd, &[], None).unwrap().standards,
            [cwd.canonicalize().unwrap().join("phpcs.xml")]
        );
    }
}
