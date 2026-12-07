use crate::{Error, Result, oracle};
use comb_config::ruleset::references::{self, Context, Selection};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path},
};

/// Original filesystem layouts; every PHP-named file has fixed inert contents.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    upstream_commit: String,
    cases: Vec<Case>,
}

/// Ordered reference queries share only the history generated within this case.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    references: Vec<String>,
    files: Vec<String>,
    roots: Vec<String>,
    history: Vec<String>,
    directories: Vec<String>,
    ruleset_dir: String,
    cwd: String,
}

/// Restrict generated paths to relative normal components inside each fixture.
fn safe_path(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', ':', '\0'])
        && Path::new(path)
            .components()
            .all(|p| matches!(p, Component::Normal(_)))
}

/// Reject unsafe names before writing files or invoking the explicit PHP oracle.
fn validate(suite: &Suite) -> Result<()> {
    let mut ids = BTreeSet::new();
    for case in &suite.cases {
        if case.id.is_empty()
            || !case.id.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            || !ids.insert(&case.id)
            || case.references.is_empty()
            || !safe_path(&case.ruleset_dir)
            || (!case.cwd.is_empty() && !safe_path(&case.cwd))
            || case
                .files
                .iter()
                .chain(&case.roots)
                .chain(&case.history)
                .chain(&case.directories)
                .any(|p| !safe_path(p))
        {
            return Err(Error::Invalid("unsafe reference fixture layout".into()));
        }
        let mut files = BTreeSet::new();
        if case.files.iter().any(|p| !files.insert(p)) {
            return Err(Error::Invalid("duplicate reference fixture file".into()));
        }
    }
    Ok(())
}

/// Compare filesystem expansion only, with actual XML processing intercepted.
///
/// No PHP fixture is loaded and no selected sniff is registered or executed.
///
/// # Errors
///
/// Rejects unsafe fixtures, pin drift, oracle failures, mutations and mismatches.
pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked(
            "reference parity requires Linux Docker".into(),
        ));
    }
    let bytes = fs::read(root.join("fixtures/reference-lookup/cases.json"))?;
    let suite: Suite = serde_json::from_slice(&bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    if suite.upstream_commit != lock["upstream"]["commit"] || suite.cases.is_empty() {
        return Err(Error::Invalid(
            "invalid reference suite pin or cases".into(),
        ));
    }
    validate(&suite)?;
    oracle::verify(root)?;
    let directory = oracle::artifacts(root, "parity-reference-lookup")?;
    let workspace = directory.join("workspace");
    for case in &suite.cases {
        let base = workspace.join(&case.id);
        fs::create_dir_all(base.join(&case.ruleset_dir))?;
        fs::create_dir_all(base.join(&case.cwd))?;
        for path in &case.directories {
            fs::create_dir_all(base.join(path))?;
        }
        for path in &case.files {
            let file = base.join(path);
            fs::create_dir_all(
                file.parent()
                    .ok_or_else(|| Error::Invalid("missing parent".into()))?,
            )?;
            fs::write(
                file,
                if path.ends_with(".xml") {
                    b"<ruleset/>\n".as_slice()
                } else {
                    b"INERT_REFERENCE_FIXTURE\n".as_slice()
                },
            )?;
        }
    }
    let original = crate::parity::files(&workspace)?;
    fs::write(directory.join("suite.json"), &bytes)?;
    fs::write(
        directory.join("context.json"),
        serde_json::to_vec_pretty(&json!({
            "scope":"Filesystem reference selection, directory expansion and history updates only; XML processing intercepted, no PHP loaded",
            "upstream_lock":lock,"oracle_only":oracle_only,
            "suite_sha256":format!("{:x}",Sha256::digest(&bytes)),
            "adapter_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/reference-lookup.php"))?)),
            "xtask_sha256":format!("{:x}",Sha256::digest(fs::read(std::env::current_exe()?)?)),
        }))?,
    )?;
    let mut results = Vec::new();
    let mut failures = 0;
    let count = suite
        .cases
        .iter()
        .map(|c| c.references.len())
        .sum::<usize>();
    for tool in ["phpcs", "phpcbf"] {
        let output = directory.join(tool);
        let capture = oracle::reference_lookup(root, &workspace, tool, &output)?;
        if capture.exit_code != Some(0)
            || capture.timed_out
            || !fs::read(output.join("stderr.bin"))?.is_empty()
        {
            return Err(Error::Blocked(format!(
                "reference oracle failed; artifacts: {}",
                directory.display()
            )));
        }
        let expected: Vec<Value> = serde_json::from_slice(&fs::read(output.join("stdout.bin"))?)?;
        if expected.len() != count {
            return Err(Error::Blocked("reference oracle count differs".into()));
        }
        let mut expected = expected.iter();
        for case in &suite.cases {
            let base = workspace.join(&case.id).canonicalize()?;
            let cwd = base.join(&case.cwd);
            let ruleset_dir = base.join(&case.ruleset_dir);
            let roots = case.roots.iter().map(|p| base.join(p)).collect::<Vec<_>>();
            let mut history = case
                .history
                .iter()
                .map(|p| base.join(p))
                .collect::<Vec<_>>();
            for (index, reference) in case.references.iter().enumerate() {
                let id = format!("{}/{index}", case.id);
                let expected = expected
                    .next()
                    .ok_or_else(|| Error::Blocked("missing oracle reference".into()))?;
                if expected["id"] != id {
                    return Err(Error::Blocked("reference identity differs".into()));
                }
                if oracle_only {
                    continue;
                }
                let reference = reference.replace("@CASE@", &base.to_string_lossy());
                let normalize = |p: &Path| {
                    p.to_string_lossy()
                        .replace(&base.to_string_lossy().to_string(), "@CASE@")
                        .replace(&workspace.to_string_lossy().to_string(), "@WORKSPACE@")
                };
                let mut files = Vec::new();
                let mut rulesets = Vec::new();
                let mut errors = Vec::new();
                let kind = match references::locate(
                    &reference,
                    &Context {
                        cwd: &cwd,
                        ruleset_dir: &ruleset_dir,
                        roots: &roots,
                        history: &history,
                    },
                ) {
                    Ok(lookup) => {
                        if let Some(path) = lookup.remember {
                            history.push(path);
                        }
                        match lookup.selection {
                            Selection::Sniffs(paths) => {
                                files = paths.iter().map(|p| normalize(p)).collect();
                                "sniffs"
                            }
                            Selection::Ruleset(path) => {
                                rulesets.push(normalize(&path));
                                "ruleset"
                            }
                            Selection::InternalMessage(_) => "internal",
                        }
                    }
                    Err(error) => {
                        errors.push(
                            error
                                .to_string()
                                .replace(&base.to_string_lossy().to_string(), "@CASE@")
                                .replace(&workspace.to_string_lossy().to_string(), "@WORKSPACE@"),
                        );
                        "error"
                    }
                };
                let actual = json!({"id":id,"kind":kind,"files":files,"rulesets":rulesets,"history":history.iter().map(|p|normalize(p)).collect::<Vec<_>>(),"errors":errors});
                let mismatch = actual != *expected;
                failures += usize::from(mismatch);
                results.push(json!({"id":format!("reference-lookup/{tool}/{id}"),"mismatch":mismatch,"actual":actual}));
            }
        }
    }
    if original != crate::parity::files(&workspace)? {
        return Err(Error::Blocked("reference lookup mutated fixtures".into()));
    }
    fs::write(
        directory.join("summary.json"),
        serde_json::to_vec_pretty(
            &json!({"oracle_only":oracle_only,"oracle_cases":count*2,"native_comparisons":results.len(),"failures":failures,"results":results}),
        )?,
    )?;
    println!(
        "Reference lookup: {} oracle cases, {} native comparisons, {failures} mismatches; artifacts: {}",
        count * 2,
        results.len(),
        directory.display()
    );
    if failures != 0 {
        return Err(Error::Blocked("reference lookup mismatches".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Suite, validate};
    #[test]
    fn unsafe_layouts_and_duplicate_ids_fail_before_writes() {
        let mut suite: Suite = serde_json::from_slice(include_bytes!(
            "../../../fixtures/reference-lookup/cases.json"
        ))
        .unwrap();
        assert!(validate(&suite).is_ok());
        suite.cases[0].files.push("../escape.php".into());
        assert!(validate(&suite).is_err());
        suite.cases[0].files.pop();
        suite.cases[1].id = suite.cases[0].id.clone();
        assert!(validate(&suite).is_err());
    }
}
