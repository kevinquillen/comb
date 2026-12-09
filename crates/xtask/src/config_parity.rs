#[cfg(unix)]
pub use implementation::run;

/// Keep the platform gate explicit without invoking Docker.
#[cfg(not(unix))]
pub fn run(_root: &std::path::Path, _oracle_only: bool) -> crate::Result<()> {
    Err(crate::Error::Blocked(
        "live discovery parity requires Linux Docker".into(),
    ))
}

#[cfg(unix)]
mod implementation {
    use std::collections::{BTreeMap, BTreeSet};
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Component, Path};

    use comb_config::{discovery, ruleset::standards};
    use serde::Deserialize;
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};

    use crate::{Error, Result, oracle};

    /// Inputs for the selection boundary, not a native CLI or XML execution suite.
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Suite {
        schema_version: u32,
        upstream_commit: String,
        scope: String,
        cases: Vec<Case>,
    }

    /// Disposable topology with resolved values or separated raw standard options.
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Case {
        id: String,
        cwd: String,
        defaults: Vec<String>,
        explicit: Option<Vec<String>>,
        #[serde(default)]
        standard_options: Option<Vec<String>>,
        #[serde(default)]
        installed_names: Vec<String>,
        #[serde(default)]
        catalog_roots: Option<Vec<String>>,
        #[serde(default)]
        include_generic: bool,
        files: BTreeMap<String, String>,
        directories: Vec<String>,
        symlinks: BTreeMap<String, String>,
        expected: Vec<Value>,
    }

    /// Keep fixture construction inside its case, including symlink destinations.
    fn relative(path: &str, allow_dot: bool) -> bool {
        !path.is_empty()
            && !path.contains(['\\', '\0', ':'])
            && Path::new(path).components().all(|part| {
                matches!(part, Component::Normal(_))
                    || (allow_dot && matches!(part, Component::CurDir))
            })
    }

    /// Reject unsafe paths, duplicate IDs, and inputs the PHP adapter cannot encode.
    fn validate(suite: &Suite, pin: &str) -> Result<()> {
        if suite.schema_version != 1 || suite.upstream_commit != pin || suite.cases.is_empty() {
            return Err(Error::Invalid("invalid discovery suite identity".into()));
        }
        let mut ids = BTreeSet::new();
        for case in &suite.cases {
            if case.id.is_empty()
                || !case
                    .id
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
                || !ids.insert(&case.id)
                || !relative(&case.cwd, true)
                || (case.standard_options.is_none()
                    && case.catalog_roots.is_none()
                    && !case.installed_names.is_empty())
                || case
                    .catalog_roots
                    .as_ref()
                    .is_some_and(|roots| roots.iter().any(|p| !relative(p, false)))
                || (case.include_generic
                    && (case.catalog_roots.is_none() || case.standard_options.is_some()))
                || case
                    .files
                    .keys()
                    .chain(&case.directories)
                    .chain(case.symlinks.keys())
                    .chain(case.symlinks.values())
                    .any(|path| !relative(path, false))
                || case.standard_options.as_ref().is_some_and(|options| {
                    case.explicit.is_some()
                        || options
                            .iter()
                            .any(|value| !value.starts_with("--standard="))
                })
                || case
                    .installed_names
                    .iter()
                    .any(|name| name.is_empty() || name.contains(['/', '\\', '\0']))
                || [
                    &case.defaults,
                    case.explicit.as_ref().unwrap_or(&case.defaults),
                ]
                .iter()
                .any(|values| {
                    values.is_empty()
                        || values.iter().any(|value| {
                            value.is_empty() || value.contains([',', '\0']) || value.trim() != value
                        })
                })
            {
                return Err(Error::Invalid(
                    "invalid discovery fixture paths or standards".into(),
                ));
            }
            for link in case.symlinks.keys() {
                if case
                    .files
                    .keys()
                    .chain(&case.directories)
                    .chain(case.symlinks.keys())
                    .any(|path| path != link && Path::new(path).starts_with(link))
                {
                    return Err(Error::Invalid(
                        "fixture entries cannot be created through symlinks".into(),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Materialize reviewed fixture bytes; create symlinks only after regular paths.
    fn prepare(base: &Path, case: &Case) -> Result<()> {
        fs::create_dir_all(base)?;
        for path in &case.directories {
            fs::create_dir_all(base.join(path))?;
        }
        for (path, bytes) in &case.files {
            let path = base.join(path);
            fs::create_dir_all(
                path.parent()
                    .ok_or_else(|| Error::Invalid("missing fixture parent".into()))?,
            )?;
            fs::write(path, bytes)?;
        }
        for (path, target) in &case.symlinks {
            let path = base.join(path);
            fs::create_dir_all(
                path.parent()
                    .ok_or_else(|| Error::Invalid("missing symlink parent".into()))?,
            )?;
            std::os::unix::fs::symlink(target, path)?;
        }
        if !base.join(&case.cwd).is_dir() {
            fs::create_dir_all(base.join(&case.cwd))?;
        }
        Ok(())
    }

    /// Preserve directory entries, raw bytes, and symlink text without following links.
    fn snapshot(base: &Path) -> Result<BTreeMap<std::path::PathBuf, Vec<u8>>> {
        let mut result = BTreeMap::new();
        let mut pending = vec![base.to_path_buf()];
        while let Some(directory) = pending.pop() {
            for entry in fs::read_dir(directory)? {
                let entry = entry?;
                let path = entry.path();
                let kind = entry.file_type()?;
                let mut bytes;
                if kind.is_symlink() {
                    bytes = b"link:".to_vec();
                    bytes.extend_from_slice(fs::read_link(&path)?.as_os_str().as_encoded_bytes());
                } else if kind.is_dir() {
                    bytes = b"directory:".to_vec();
                    pending.push(path.clone());
                } else if kind.is_file() {
                    bytes = b"file:".to_vec();
                    bytes.extend_from_slice(&fs::read(&path)?);
                } else {
                    return Err(Error::Invalid(
                        "special files are outside this fixture suite".into(),
                    ));
                }
                result.insert(
                    path.strip_prefix(base)
                        .map_err(|error| Error::Invalid(error.to_string()))?
                        .to_path_buf(),
                    bytes,
                );
            }
        }
        Ok(result)
    }

    /// Observe native selection in-process without giving the native CLI PHP access.
    fn native(root: &Path, base: &Path, case: &Case) -> Result<Value> {
        let defaults = case.defaults.iter().map(OsString::from).collect::<Vec<_>>();
        let explicit = case
            .explicit
            .as_ref()
            .map(|values| values.iter().map(OsString::from).collect::<Vec<_>>());
        let enumerated = case
            .catalog_roots
            .as_ref()
            .map(|roots| {
                let roots = std::iter::once(root.join(".upstream/PHP_CodeSniffer/src/Standards"))
                    .chain(roots.iter().map(|root| base.join(root)))
                    .collect::<Vec<_>>();
                standards::installed_names(&roots, case.include_generic)
                    .map_err(|error| Error::Invalid(error.to_string()))
            })
            .transpose()?;
        let selection = if let Some(options) = &case.standard_options {
            let options = options
                .iter()
                .map(|value| {
                    value
                        .replace("@CASE@", &base.to_string_lossy())
                        .into_bytes()
                })
                .collect::<Vec<_>>();
            let supplied = case
                .installed_names
                .iter()
                .map(OsString::from)
                .collect::<Vec<_>>();
            discovery::select_standard_options(
                &base.join(&case.cwd),
                &defaults,
                &options,
                enumerated.as_deref().unwrap_or(&supplied),
            )
            .map_err(|error| Error::Invalid(error.to_string()))?
        } else {
            discovery::select(&base.join(&case.cwd), &defaults, explicit.as_deref())?
        };
        let mut standards = Vec::new();
        for standard in selection.standards {
            let entry = if Path::new(&standard).is_absolute() {
                let relative = Path::new(&standard)
                    .strip_prefix(base)
                    .map_err(|error| Error::Invalid(error.to_string()))?;
                json!({"path": relative.to_str().ok_or_else(|| Error::Invalid("non-UTF-8 path is outside this suite".into()))?})
            } else {
                json!({"name": standard.to_str().ok_or_else(|| Error::Invalid("non-UTF-8 standard is outside this suite".into()))?})
            };
            standards.push(entry);
        }
        let mut result = json!({"id": case.id, "standards": standards});
        if case.standard_options.is_some() || case.catalog_roots.is_some() {
            result["installed_names"] = if let Some(names) = enumerated {
                json!(
                    names
                        .iter()
                        .map(|name| name.to_str().ok_or_else(|| Error::Invalid(
                            "non-UTF-8 catalog is outside this fixture suite".into()
                        )))
                        .collect::<Result<Vec<_>>>()?
                )
            } else {
                json!(case.installed_names)
            };
        }
        Ok(result)
    }

    /// Compare structural selections with upstream Config, retaining raw oracle output.
    ///
    /// Both sides see identical disposable filesystem topology, including symlinks.
    /// The observed contract is ordered selected names and fixture-relative project
    /// paths. This deliberately makes no CLI-output or XML-interpretation claim.
    ///
    /// # Errors
    ///
    /// Returns an error for unsupported platforms, unsafe fixtures, oracle drift,
    /// unexpected oracle output/status, changed fixture bytes, or native mismatches.
    pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
        if std::env::consts::OS != "linux" {
            return Err(Error::Blocked(
                "live discovery parity requires Linux Docker".into(),
            ));
        }
        let suite_bytes = fs::read(root.join("fixtures/config-discovery/cases.json"))?;
        let suite: Suite = serde_json::from_slice(&suite_bytes)?;
        let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
        validate(
            &suite,
            lock["upstream"]["commit"]
                .as_str()
                .ok_or_else(|| Error::Invalid("missing oracle pin".into()))?,
        )?;
        oracle::verify(root)?;
        let artifacts = oracle::artifacts(root, "parity-config-discovery")?;
        let workspace = artifacts.join("workspace");
        for case in &suite.cases {
            prepare(&workspace.join(&case.id), case)?;
        }
        let before = snapshot(&workspace)?;
        fs::write(artifacts.join("suite.json"), &suite_bytes)?;
        let expected: Vec<Value> = suite
            .cases
            .iter()
            .map(|case| {
                let mut expected = json!({"id":case.id, "standards":case.expected});
                if case.standard_options.is_some() || case.catalog_roots.is_some() {
                    expected["installed_names"] = json!(case.installed_names);
                }
                expected
            })
            .collect();
        fs::write(
            artifacts.join("context.json"),
            serde_json::to_vec_pretty(&json!({
                "scope": suite.scope, "upstream_lock": lock, "oracle_only": oracle_only,
                "suite_sha256": format!("{:x}", Sha256::digest(&suite_bytes)),
                "adapter_sha256": format!("{:x}", Sha256::digest(fs::read(root.join("compatibility/oracle/config-discovery.php"))?)),
                "xtask_sha256": format!("{:x}", Sha256::digest(fs::read(std::env::current_exe()?)?)),
                "comparison": "structural library selection, no output normalization", "stdin": "closed",
            }))?,
        )?;
        let oracle_path = artifacts.join("oracle");
        let capture = oracle::config_discovery(root, &workspace, &oracle_path)?;
        if capture.exit_code != Some(0)
            || capture.timed_out
            || !fs::read(oracle_path.join("stderr.bin"))?.is_empty()
        {
            return Err(Error::Blocked(format!(
                "discovery oracle failed; artifacts: {}",
                artifacts.display()
            )));
        }
        let observed: Vec<Value> =
            serde_json::from_slice(&fs::read(oracle_path.join("stdout.bin"))?)?;
        if observed != expected {
            return Err(Error::Blocked(format!(
                "discovery oracle disagrees with fixture expectations; artifacts: {}",
                artifacts.display()
            )));
        }
        let mut results = Vec::new();
        let mut failures = 0;
        if !oracle_only {
            for (case, expected) in suite.cases.iter().zip(&observed) {
                let actual = native(root, &workspace.join(&case.id), case)
                    .unwrap_or_else(|error| json!({"id":case.id, "error":error.to_string()}));
                let mismatch = actual != *expected;
                failures += usize::from(mismatch);
                results.push(json!({"id":case.id, "mismatch":mismatch, "actual":actual}));
            }
        }
        if before != snapshot(&workspace)? {
            return Err(Error::Blocked(
                "native discovery modified its fixture tree".into(),
            ));
        }
        fs::write(
            artifacts.join("summary.json"),
            serde_json::to_vec_pretty(&json!({
                "suite":"config-discovery", "oracle_only":oracle_only, "oracle_cases":suite.cases.len(),
                "native_comparisons":results.len(), "failures":failures, "results":results,
            }))?,
        )?;
        println!(
            "Config discovery: {} oracle cases, {} native comparisons, {failures} mismatches; artifacts: {}",
            suite.cases.len(),
            if oracle_only { 0 } else { results.len() },
            artifacts.display()
        );
        if failures != 0 {
            return Err(Error::Blocked(
                "configuration discovery has mismatches".into(),
            ));
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::{Suite, relative, snapshot, validate};

        #[test]
        fn fixture_paths_cannot_escape_or_create_through_symlinks() {
            for path in ["../out", "/out", "a/../../out", "C:\\out", "a\\b", ""] {
                assert!(!relative(path, false), "{path}");
            }
            assert!(relative("project space/café/phpcs.xml", false));
            let bytes = include_bytes!("../../../fixtures/config-discovery/cases.json");
            let mut suite: Suite = serde_json::from_slice(bytes).unwrap();
            let pin = suite.upstream_commit.clone();
            assert!(validate(&suite, &pin).is_ok());
            assert!(validate(&suite, "wrong pin").is_err());
            suite.cases[0].symlinks.insert("a".into(), "b".into());
            suite.cases[0]
                .files
                .insert("a/escaped".into(), "bytes".into());
            assert!(validate(&suite, &pin).is_err());
        }

        #[test]
        fn snapshots_preserve_symlinks_without_traversing_cycles() {
            let directory = tempfile::tempdir().unwrap();
            std::os::unix::fs::symlink("cycle", directory.path().join("cycle")).unwrap();
            let before = snapshot(directory.path()).unwrap();
            assert_eq!(before[std::path::Path::new("cycle")], b"link:cycle");
            std::fs::write(directory.path().join("file"), [0xff]).unwrap();
            assert_ne!(before, snapshot(directory.path()).unwrap());
        }
    }
}
