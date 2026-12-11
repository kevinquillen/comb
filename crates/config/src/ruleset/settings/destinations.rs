use super::{Error, ExtensionKey, Settings, cache_path, lexical_parent, path_from_bytes};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// Invalid default or named report destination, retaining raw diagnostic bytes.
/// This validates paths only; settings never open or write report output files.
#[derive(Debug)]
pub struct ReportPathError {
    pub report: Option<Vec<u8>>,
    pub path: Vec<u8>,
    pub directory: bool,
}
impl ReportPathError {
    /// Render the diagnostic body without the ERROR prefix or command usage.
    pub fn diagnostic(&self) -> Vec<u8> {
        let mut result = b"The specified ".to_vec();
        if let Some(name) = &self.report {
            result.extend_from_slice(name);
            result.push(b' ');
        }
        result.extend_from_slice(b"report file path \"");
        result.extend_from_slice(&self.path);
        result.extend_from_slice(if self.directory {
            b"\" is a directory"
        } else {
            b"\" points to a non-existent directory"
        });
        result
    }
}
impl std::fmt::Display for ReportPathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&String::from_utf8_lossy(&self.diagnostic()))
    }
}
impl std::error::Error for ReportPathError {}

/// Default destinations resolve the whole existing path; named destinations
/// resolve only their parent, retaining the final spelling even for symlinks.
pub(super) fn path(value: &[u8], cwd: &Path, report: Option<&[u8]>) -> Result<PathBuf, Error> {
    let failure = |path: Vec<u8>, directory| {
        Error::ReportPath(ReportPathError {
            report: report.map(<[u8]>::to_vec),
            path,
            directory,
        })
    };
    if report.is_none() {
        return cache_path(value, cwd).map_err(|error| match error {
            Error::CacheParent(path) => failure(path, false),
            Error::CacheDirectory(path) => {
                failure(path.as_os_str().as_encoded_bytes().to_vec(), true)
            }
            other => other,
        });
    }
    if value.contains(&0)
        || value.starts_with(b"~/")
        || value.starts_with(b"/dev/fd")
        || value.windows(3).any(|v| v == b"://")
    {
        return Err(Error::Unsupported(value.to_vec()));
    }
    let raw = path_from_bytes(value)?;
    let parent = lexical_parent(&raw)?;
    let parent = if parent.is_absolute() {
        parent
    } else {
        cwd.join(parent)
    };
    let parent = parent
        .canonicalize()
        .ok()
        .filter(|p| p.is_dir())
        .ok_or_else(|| failure(value.to_vec(), false))?;
    let result = parent.join(path_from_bytes(super::super::standards::basename(&raw))?);
    if result.is_dir() {
        return Err(failure(
            result.as_os_str().as_encoded_bytes().to_vec(),
            true,
        ));
    }
    Ok(result)
}

/// Apply a named report after path validation, using PHP array_merge behavior:
/// string keys overwrite in place, while integer keys append and are reindexed.
pub(super) fn named(
    state: &mut Settings,
    name: &[u8],
    value: Option<&[u8]>,
    cwd: &Path,
) -> Result<(), Error> {
    let output = value.map(|v| path(v, cwd, Some(name))).transpose()?;
    let key = ExtensionKey::from_bytes(name);
    if !state.protected.contains("reports") {
        state.reports = vec![(key, output)];
    } else {
        let mut entries = Vec::new();
        let mut positions = BTreeMap::new();
        let mut integer = 0;
        for (key, path) in state
            .reports
            .iter()
            .cloned()
            .chain(std::iter::once((key, output)))
        {
            match key {
                ExtensionKey::Integer(_) => {
                    entries.push((ExtensionKey::Integer(integer), path));
                    integer += 1;
                }
                ExtensionKey::Bytes(name) => {
                    if let Some(index) = positions.get(&name).copied() {
                        entries[index] = (ExtensionKey::Bytes(name), path);
                    } else {
                        positions.insert(name.clone(), entries.len());
                        entries.push((ExtensionKey::Bytes(name), path));
                    }
                }
            }
        }
        if entries.len() > 100_000 {
            return Err(Error::Limit);
        }
        state.reports = entries;
    }
    state.protected.insert("reports");
    state.report_timing();
    Ok(())
}
