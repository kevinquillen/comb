use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use comb_xtask::compare::{Observation, compare};
use comb_xtask::process::{Capture, capture};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::{Error, Result, oracle};

/// Scoped CLI cases; this fixture format does not claim fixer or stdin coverage.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    schema_version: u32,
    upstream_commit: String,
    scope: String,
    cases: Vec<Case>,
}

/// A single early-exit request, applied independently to PHPCS and PHPCBF.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    arguments: Vec<String>,
    expected_exit: i32,
}

/// Check suite identity and safe artifact names before starting either executable.
fn validate(suite: &Suite, commit: &str) -> Result<()> {
    if suite.schema_version != 1 || suite.upstream_commit != commit || suite.cases.is_empty() {
        return Err(Error::Invalid(
            "CLI suite schema, oracle pin, or case list is invalid".into(),
        ));
    }
    let mut ids = BTreeSet::new();
    for case in &suite.cases {
        if case.id.is_empty()
            || !case
                .id
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            || !ids.insert(&case.id)
        {
            return Err(Error::Invalid("CLI case IDs must be unique lowercase names containing letters, digits, or hyphens".into()));
        }
        if !matches!(case.expected_exit, 0 | 16) {
            return Err(Error::Invalid(
                "CLI informational cases must expect exit 0 or 16".into(),
            ));
        }
    }
    Ok(())
}

/// Snapshot an isolated fixture tree, rejecting symlinks and special files.
pub(crate) fn files(root: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut result = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() {
                let path = entry.path();
                let key = path
                    .strip_prefix(root)
                    .map_err(|error| Error::Invalid(error.to_string()))?
                    .to_str()
                    .ok_or_else(|| {
                        Error::Invalid(
                            "non-UTF-8 fixture path is outside this suite's scope".into(),
                        )
                    })?
                    .to_owned();
                result.insert(key, fs::read(path)?);
            } else {
                return Err(Error::Invalid(
                    "symlinks and special files are outside the CLI fixture suite's scope".into(),
                ));
            }
        }
    }
    Ok(result)
}

/// Combine raw process captures with a fixture snapshot without normalizing bytes.
fn observation(
    capture: &Capture,
    directory: &Path,
    files: BTreeMap<String, Vec<u8>>,
) -> Result<Observation> {
    Ok(Observation {
        exit_code: capture.exit_code,
        timed_out: capture.timed_out,
        stdout: fs::read(directory.join("stdout.bin"))?,
        stderr: fs::read(directory.join("stderr.bin"))?,
        files,
    })
}

/// Find sibling native binaries so custom Cargo target directories also work.
fn binary(tool: &str) -> Result<PathBuf> {
    let current = std::env::current_exe()?;
    Ok(current
        .parent()
        .ok_or_else(|| Error::Invalid("xtask has no executable parent directory".into()))?
        .join(format!("{tool}{}", std::env::consts::EXE_SUFFIX)))
}

/// Compare the implemented CLI slice against fresh executions of the pinned oracle.
///
/// Each case uses a disposable workspace copy. The oracle sees it read-only, and
/// unexpected native changes fail the file comparison. Both commands receive
/// closed stdin, fixed locale/terminal settings, and the same fixture contents.
/// Oracle-only mode validates cases without reporting native parity.
///
/// # Errors
///
/// Fails for malformed cases, pin drift, missing binaries, invalid oracle exits,
/// process/capture failures, or any byte/status/file mismatch. Other milestone
/// suites remain explicit blockers rather than being counted as passing.
pub fn cli_info(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked("live CLI parity currently requires Linux Docker; native snapshot tests run on all CI platforms".into()));
    }
    let suite_bytes = fs::read(root.join("fixtures/cli-info/cases.json"))?;
    let suite: Suite = serde_json::from_slice(&suite_bytes)?;
    let lock: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    validate(
        &suite,
        lock["upstream"]["commit"]
            .as_str()
            .ok_or_else(|| Error::Invalid("missing oracle commit".into()))?,
    )?;
    if !oracle_only {
        for tool in ["phpcs", "phpcbf"] {
            if !binary(tool)?.is_file() {
                return Err(Error::Blocked(
                    "native binaries are missing; run cargo build --workspace --locked first"
                        .into(),
                ));
            }
        }
    }
    oracle::verify(root)?;
    let directory = oracle::artifacts(root, "parity-cli-info")?;
    let mut hashes = BTreeMap::new();
    if !oracle_only {
        for tool in ["phpcs", "phpcbf"] {
            hashes.insert(
                tool,
                format!("{:x}", Sha256::digest(fs::read(binary(tool)?)?)),
            );
        }
    }
    fs::write(
        directory.join("context.json"),
        serde_json::to_vec_pretty(&json!({
            "scope": suite.scope, "suite_sha256": format!("{:x}", Sha256::digest(&suite_bytes)),
            "upstream_lock": lock, "native_binaries_sha256": hashes,
            "stdin": "closed", "environment": {"LC_ALL":"C", "LANG":"C", "TERM":"dumb"},
            "oracle_only": oracle_only,
        }))?,
    )?;
    let fixture = fs::read(root.join("fixtures/cli-info/project/phpcs.xml"))?;
    let mut results = Vec::new();
    let mut failures = 0;
    for tool in ["phpcs", "phpcbf"] {
        for case in &suite.cases {
            let case_root = directory.join(tool).join(&case.id);
            let workspace = case_root.join("workspace");
            fs::create_dir_all(&workspace)?;
            fs::write(workspace.join("phpcs.xml"), &fixture)?;
            let expected_files = files(&workspace)?;
            let oracle_path = case_root.join("oracle");
            let expected = oracle::cli_case(root, tool, &case.arguments, &workspace, &oracle_path)?;
            if expected.exit_code != Some(case.expected_exit) || expected.timed_out {
                return Err(Error::Blocked(format!(
                    "oracle case {tool}/{} did not meet its expected exit; artifacts: {}",
                    case.id,
                    directory.display()
                )));
            }
            let mismatches = if oracle_only {
                Vec::new()
            } else {
                let native_path = case_root.join("native");
                let mut command = Command::new(binary(tool)?);
                command
                    .args(&case.arguments)
                    .current_dir(&workspace)
                    .env("LC_ALL", "C")
                    .env("LANG", "C")
                    .env("TERM", "dumb");
                let actual = capture(&mut command, &native_path, Duration::from_secs(15))?;
                compare(
                    &observation(&expected, &oracle_path, expected_files)?,
                    &observation(&actual, &native_path, files(&workspace)?)?,
                )
            };
            if !mismatches.is_empty() {
                failures += 1;
            }
            results.push(json!({"id": format!("cli-info/{tool}/{}", case.id), "mismatches": mismatches.iter().map(|mismatch| format!("{mismatch:?}")).collect::<Vec<_>>() }));
        }
    }
    fs::write(
        directory.join("summary.json"),
        serde_json::to_vec_pretty(&json!({
            "suite": "cli-info", "oracle_only": oracle_only, "oracle_cases": results.len(),
            "native_comparisons": if oracle_only { 0 } else { results.len() },
            "failures": failures, "results": results,
        }))?,
    )?;
    println!(
        "CLI info: {} oracle cases, {} native mismatches; artifacts: {}{}",
        suite.cases.len() * 2,
        failures,
        directory.display(),
        if oracle_only {
            " (oracle only; no native parity claimed)"
        } else {
            ""
        }
    );
    if failures != 0 {
        return Err(Error::Blocked(
            "CLI informational parity has mismatches".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Case, Suite, files, validate};

    /// Build a minimal valid suite without starting a PHP or Docker process.
    fn suite() -> Suite {
        Suite {
            schema_version: 1,
            upstream_commit: "pin".into(),
            scope: "test".into(),
            cases: vec![Case {
                id: "version".into(),
                arguments: vec!["--version".into()],
                expected_exit: 0,
            }],
        }
    }

    #[test]
    fn malformed_suite_identity_and_artifact_names_fail_before_execution() {
        let mut suite = suite();
        assert!(validate(&suite, "pin").is_ok());
        assert!(validate(&suite, "changed-pin").is_err());
        suite.cases[0].id = "../outside".into();
        assert!(validate(&suite, "pin").is_err());
        suite.cases[0].id = "version".into();
        suite.cases.push(Case {
            id: "version".into(),
            arguments: vec![],
            expected_exit: 0,
        });
        assert!(validate(&suite, "pin").is_err());
    }

    #[test]
    fn fixture_snapshots_detect_created_changed_and_deleted_bytes() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("file"), b"original\r\n").unwrap();
        let before = files(directory.path()).unwrap();
        std::fs::write(directory.path().join("file"), b"changed\n").unwrap();
        std::fs::write(directory.path().join("new"), [0xff]).unwrap();
        let after = files(directory.path()).unwrap();
        assert_ne!(before, after);
        assert_eq!(after["new"], [0xff]);
        std::fs::remove_file(directory.path().join("file")).unwrap();
        assert!(!files(directory.path()).unwrap().contains_key("file"));
    }

    #[cfg(unix)]
    #[test]
    fn fixture_symlinks_are_rejected_instead_of_followed() {
        let directory = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(directory.path(), directory.path().join("cycle")).unwrap();
        assert!(files(directory.path()).is_err());
    }
}
