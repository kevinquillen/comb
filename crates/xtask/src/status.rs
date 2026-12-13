//! Review-aware status generation, independent of oracle execution and test runs.
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
    process::Command,
};

const OUTPUT: &str = "docs/status.md";
const REVIEW: &str = "compatibility/status-review.json";

/// Checking never writes; refreshing cannot acknowledge changed review inputs.
#[derive(Clone, Copy)]
pub(super) enum Mode {
    Check,
    Refresh,
    Review,
}

/// Explicit acknowledgement of reviewed bytes, not evidence of passing behavior.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Review {
    schema_version: u32,
    inputs_sha256: BTreeMap<String, String>,
}

/// Validate status sources, require review of changed inputs and render the page.
/// No PHP, test suite, network request or milestone promotion is performed.
pub(super) fn run(root: &Path, mode: Mode) -> Result<()> {
    let manifest: Value = json(root, "compatibility/manifest.json")?;
    comb_xtask::manifest::coverage(&manifest).map_err(Error::Invalid)?;
    let checklist: Value = json(root, "compatibility/m1-exit-checklist.json")?;
    let page = render(root, &manifest, &checklist)?;
    let mut inputs = BTreeMap::new();
    collect(root, &mut inputs)?;
    for path in [
        ".gitattributes",
        ".gitignore",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "upstream.lock.json",
        "README.md",
        "compatibility/manifest.json",
        "compatibility/m1-exit-checklist.json",
        text(&checklist["retained_checkpoint"], "path")?,
    ] {
        inputs.insert(path.to_owned(), digest(&fs::read(file(root, path)?)?));
    }
    if checklist.get("cli_coverage_map").is_some() {
        let path = text(&checklist, "cli_coverage_map")?;
        inputs.insert(path.to_owned(), digest(&fs::read(file(root, path)?)?));
    }
    for item in array(&checklist, "items")? {
        for reference in array(item, "references")?.iter().chain(
            item["completion"]["evidence"]
                .as_array()
                .into_iter()
                .flatten(),
        ) {
            let path = reference
                .as_str()
                .ok_or_else(|| invalid("invalid status reference"))?;
            inputs.insert(path.to_owned(), digest(&fs::read(file(root, path)?)?));
        }
    }
    if matches!(mode, Mode::Review) {
        let review = Review {
            schema_version: 1,
            inputs_sha256: inputs,
        };
        let mut bytes = serde_json::to_vec_pretty(&review)?;
        bytes.push(b'\n');
        write(root, REVIEW, bytes)?;
    } else {
        let review: Review = json(root, REVIEW).map_err(|error| Error::Blocked(format!("status review is missing or invalid: {error}; review the status sources, then run cargo xtask status --review")))?;
        if review.schema_version != 1 {
            return Err(invalid("unsupported status review schema"));
        }
        let changed = inputs
            .keys()
            .chain(review.inputs_sha256.keys())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|path| inputs.get(*path) != review.inputs_sha256.get(*path))
            .map(String::as_str)
            .collect::<Vec<_>>();
        if !changed.is_empty() {
            let preview = changed
                .iter()
                .take(8)
                .copied()
                .collect::<Vec<_>>()
                .join(", ");
            return Err(Error::Blocked(format!(
                "status review is stale for {} input(s): {preview}. Review the summaries and checklist against these changes, then run cargo xtask status --review",
                changed.len()
            )));
        }
    }
    if matches!(mode, Mode::Check) {
        if fs::read_to_string(file(root, OUTPUT)?)? != page {
            return Err(Error::Blocked(
                "generated status page is stale; run cargo xtask status".into(),
            ));
        }
    } else {
        write(root, OUTPUT, page)?;
    }
    Ok(())
}

/// Refuse to overwrite a symlink or special file when updating generated metadata.
fn write(root: &Path, path: &str, bytes: impl AsRef<[u8]>) -> Result<()> {
    match fs::symlink_metadata(root.join(path)) {
        Ok(_) => {
            file(root, path)?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
        Err(error) => return Err(error.into()),
    }
    fs::write(root.join(path), bytes)?;
    Ok(())
}

/// Keep development paths relative and regular, rejecting symlinks at every component.
fn file(root: &Path, relative: &str) -> Result<PathBuf> {
    let path = Path::new(relative);
    if relative.is_empty()
        || !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(invalid(format!("invalid status reference: {relative}")));
    }
    let mut resolved = root.to_path_buf();
    for part in path.components() {
        resolved.push(part);
        if fs::symlink_metadata(&resolved)?.file_type().is_symlink() {
            return Err(invalid(format!("symlink in status reference: {relative}")));
        }
    }
    if !resolved.is_file() {
        return Err(invalid(format!(
            "status reference is not a file: {relative}"
        )));
    }
    Ok(resolved)
}

/// Hash tracked and nonignored new files in explicit development roots.
/// Git enumeration excludes local build/cache/editor files without scanning the
/// oracle checkout, build output, raw artifacts or historical baseline trees.
fn collect(root: &Path, inputs: &mut BTreeMap<String, String>) -> Result<()> {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            "crates",
            "fixtures",
            "docs",
            "compatibility/oracle",
            ".github/workflows",
        ])
        .output()?;
    if !output.status.success() {
        return Err(invalid("cannot enumerate Git status review inputs"));
    }
    for bytes in output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
    {
        let name =
            std::str::from_utf8(bytes).map_err(|_| invalid("status input path is not UTF-8"))?;
        if let Err(error) = fs::symlink_metadata(root.join(name)) {
            if error.kind() == std::io::ErrorKind::NotFound {
                continue;
            }
            return Err(error.into());
        }
        if name != OUTPUT {
            inputs.insert(name.to_owned(), digest(&fs::read(file(root, name)?)?));
        }
    }
    Ok(())
}

/// Deserialize one referenced metadata file without following external paths.
fn json<T: serde::de::DeserializeOwned>(root: &Path, path: &str) -> Result<T> {
    Ok(serde_json::from_slice(&fs::read(file(root, path)?)?)?)
}

/// Render only declared state and historical observations after cross-checking them.
fn render(root: &Path, manifest: &Value, checklist: &Value) -> Result<String> {
    let lock: Value = json(root, "upstream.lock.json")?;
    let pin = text(&manifest["upstream"], "commit")?;
    if checklist["schema_version"] != 1
        || checklist["milestone"] != "M1"
        || checklist["upstream_commit"] != pin
        || lock["upstream"]["commit"] != pin
    {
        return Err(invalid(
            "status checklist schema, milestone or upstream pin differs",
        ));
    }
    let mut ids = BTreeSet::new();
    let mut counts = BTreeMap::<String, usize>::new();
    for feature in array(manifest, "features")? {
        if feature["kind"] == "cli-option" {
            ids.insert(text(feature, "id")?.to_owned());
            *counts
                .entry(text(feature, "status")?.to_owned())
                .or_default() += 1;
        }
    }
    let declared = array(&checklist["cli_inventory"], "feature_ids")?;
    let declared_ids = declared
        .iter()
        .map(|id| {
            id.as_str()
                .map(str::to_owned)
                .ok_or_else(|| invalid("invalid checklist CLI ID"))
        })
        .collect::<Result<BTreeSet<_>>>()?;
    if declared.len() != declared_ids.len()
        || declared_ids != ids
        || checklist["cli_inventory"]["status_counts"] != serde_json::to_value(&counts)?
    {
        return Err(invalid(
            "status checklist CLI inventory/counts differ from manifest",
        ));
    }
    if let Some(limits) = checklist.get("approved_native_limits") {
        for limit in limits
            .as_array()
            .ok_or_else(|| invalid("invalid approved-limit list"))?
        {
            file(root, text(limit, "reference")?)?;
        }
    }
    let coverage_note = if checklist.get("cli_coverage_map").is_some() {
        coverage_map(root, text(checklist, "cli_coverage_map")?, pin, &ids)?
    } else {
        String::new()
    };
    let checkpoint = &checklist["retained_checkpoint"];
    let checkpoint_path = text(checkpoint, "path")?;
    let evidence_bytes = fs::read(file(root, checkpoint_path)?)?;
    let evidence: Value = serde_json::from_slice(&evidence_bytes)?;
    if checkpoint["sha256"] != digest(&evidence_bytes) || evidence["upstream_commit"] != pin {
        return Err(invalid("recorded status checkpoint digest or pin differs"));
    }
    for (declared, actual) in [
        ("comparison_count", &evidence["final_comparisons"]),
        ("mismatches", &evidence["final_mismatches"]),
        ("unit_integration", &evidence["gates"]["unit_integration"]),
        ("doctests", &evidence["gates"]["doctests"]),
    ] {
        if actual.as_u64().is_none() || &checkpoint[declared] != actual {
            return Err(invalid(format!(
                "recorded status checkpoint {declared} differs"
            )));
        }
    }
    let state = text(checklist, "status")?;
    if !matches!(state, "incomplete" | "complete") {
        return Err(invalid("invalid milestone state"));
    }
    let items = array(checklist, "items")?;
    if items.is_empty() {
        return Err(invalid("empty status checklist"));
    }
    let mut seen = BTreeSet::new();
    let mut rows = String::new();
    for item in items {
        let id = text(item, "id")?;
        let status = text(item, "status")?;
        if !id.starts_with("M1-")
            || !seen.insert(id)
            || !matches!(status, "open" | "partial" | "blocked" | "complete")
        {
            return Err(invalid("invalid or duplicate status item"));
        }
        let acceptance = array(item, "acceptance")?;
        if acceptance.is_empty()
            || acceptance
                .iter()
                .any(|value| value.as_str().is_none_or(|v| v.trim().is_empty()))
        {
            return Err(invalid("status item lacks acceptance requirements"));
        }
        references(root, array(item, "references")?)?;
        if status == "complete" {
            text(&item["completion"], "resolution")?;
            references(root, array(&item["completion"], "evidence")?)?;
        } else if state == "complete" {
            return Err(invalid("milestone completion has unresolved status items"));
        }
        rows.push_str(&format!(
            "| {} | {} | {} |\n",
            cell(id),
            status,
            cell(text(item, "title")?)
        ));
    }
    let active_work = checklist["execution_order"]["active_work"]
        .as_str()
        .map(|work| format!("\nActive work: {}.\n", cell(work)))
        .unwrap_or_default();
    let mut page = format!(
        "# Project status\n\nGenerated by `cargo xtask status`; edit the manifest/checklist and review their changes.\n\nMilestone: **M1, {state}**. See [the roadmap](roadmap.md) for executable feature support.\nUpstream: PHPCS {} at {pin}.\n{active_work}\n## Declared CLI coverage\n\n| Status | Entries |\n| --- | ---: |\n",
        text(&manifest["upstream"], "tag")?
    );
    for name in ["unstarted", "partial", "passing", "blocked"] {
        page.push_str(&format!(
            "| {name} | {} |\n",
            counts.get(name).copied().unwrap_or(0)
        ));
    }
    page.push_str(&format!("\nCounts describe declared coverage, not measured completion percentages.\n\n## M1 acceptance work\n\n| ID | State | Requirement |\n| --- | --- | --- |\n{rows}\n{coverage_note}See [the exit checklist](m1-exit-checklist.md) for acceptance criteria and later milestone dependencies.\n\n## Recorded evidence\n\nThe [retained checkpoint](../{checkpoint_path}) records {} comparisons, {} mismatches,\n{} unit/integration tests and {} doctests. These are historical observations;\nstatus generation does not rerun tests or establish current-source/platform parity.\n\n## Review boundary\n\n`cargo xtask status --check` verifies declared counts, references, recorded evidence,\nreviewed input bytes and this generated page. Changed inputs require an explicit\nreview with `cargo xtask status --review`; generation cannot approve them implicitly.\nA matching fingerprint does not prove prose semantics, feature completeness or test success.\nThe global `parity --suite all` gate remains separate; this command does not run it.\n", checkpoint["comparison_count"], checkpoint["mismatches"], checkpoint["unit_integration"], checkpoint["doctests"]));
    Ok(page)
}

/// Validate primary dispatch receipts without executing fixtures or claiming that
/// every conditional is reached. Upstream anchors still require pinned-source review.
fn coverage_map(root: &Path, path: &str, pin: &str, cli_ids: &BTreeSet<String>) -> Result<String> {
    let map: Value = json(root, path)?;
    if map["schema_version"] != 1
        || map["upstream_commit"] != pin
        || map["modes"] != serde_json::json!(["phpcs", "phpcbf"])
    {
        return Err(invalid("CLI coverage map schema, pin or modes differ"));
    }
    let mut seen = BTreeSet::new();
    let mut suites = BTreeMap::<String, Value>::new();
    let mut receipts = 0;
    for entry in array(&map, "features")? {
        let id = text(entry, "feature_id")?;
        if !seen.insert(id.to_owned()) || !cli_ids.contains(id) {
            return Err(invalid("duplicate or unknown CLI coverage feature"));
        }
        text(&entry["dispatch"], "method")?;
        text(&entry["dispatch"], "anchor")?;
        if entry["dispatch"]["line"]
            .as_u64()
            .is_none_or(|line| line == 0)
        {
            return Err(invalid("CLI coverage anchor lacks a line"));
        }
        let witnesses = array(entry, "witnesses")?;
        if witnesses.is_empty() {
            if entry["status"] != "approved_native_rejection" {
                return Err(invalid(
                    "CLI coverage entry has no witness or explicit policy",
                ));
            }
            file(root, text(entry, "policy")?)?;
            file(root, text(entry, "known_mismatches")?)?;
        } else if entry["status"] != "partial" {
            return Err(invalid(
                "primary dispatch witnesses cannot claim complete CLI coverage",
            ));
        }
        let mut unique = BTreeSet::new();
        for witness in witnesses {
            let witness = witness
                .as_str()
                .ok_or_else(|| invalid("invalid CLI witness"))?;
            if !unique.insert(witness) {
                return Err(invalid("duplicate CLI witness"));
            }
            let parts = witness.split('/').collect::<Vec<_>>();
            let (suite, case, step) = match parts.as_slice() {
                [suite @ ("argument-settings" | "cli-info"), case] => (*suite, *case, None),
                ["config-commands", case, step] => (
                    "config-commands",
                    *case,
                    Some(
                        step.parse::<usize>()
                            .map_err(|_| invalid("invalid CLI witness step"))?,
                    ),
                ),
                _ => return Err(invalid("unsupported CLI witness identity")),
            };
            if !suites.contains_key(suite) {
                let data = json(root, &format!("fixtures/{suite}/cases.json"))?;
                suites.insert(suite.to_owned(), data);
            }
            let data = &suites[suite];
            if data["upstream_commit"] != pin {
                return Err(invalid("CLI witness fixture pin differs"));
            }
            let case = array(data, "cases")?
                .iter()
                .find(|entry| entry["id"] == case)
                .ok_or_else(|| invalid(format!("CLI witness does not exist: {witness}")))?;
            if let Some(step) = step
                && step >= array(case, "steps")?.len()
            {
                return Err(invalid("CLI witness step does not exist"));
            }
            receipts += 1;
        }
    }
    if &seen != cli_ids {
        return Err(invalid("CLI coverage map omits inventory entries"));
    }
    Ok(format!(
        "The [primary CLI dispatch map](../{path}) has {} entries and {receipts} fixture receipts in both modes. It does not establish exhaustive conditional/constructor coverage.\n\n",
        seen.len()
    ))
}

/// Require nonempty, repository-local evidence/reference lists.
fn references(root: &Path, values: &[Value]) -> Result<()> {
    if values.is_empty() {
        return Err(invalid("status item lacks references/evidence"));
    }
    for value in values {
        let path = value
            .as_str()
            .ok_or_else(|| invalid("invalid status reference"))?;
        if matches!(path, OUTPUT | REVIEW) {
            return Err(invalid(
                "generated status cannot be its own review evidence",
            ));
        }
        file(root, path)?;
    }
    Ok(())
}

/// Retrieve a required, nonempty string from trusted bookkeeping JSON.
fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .filter(|v| !v.trim().is_empty())
        .ok_or_else(|| invalid(format!("missing status field: {key}")))
}

/// Retrieve a required list without silently interpreting malformed data as empty.
fn array<'a>(value: &'a Value, key: &str) -> Result<&'a [Value]> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| invalid(format!("missing status array: {key}")))
}

/// Hash exact bytes, including line endings, independently of platform.
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Escape table delimiters while retaining readable metadata labels.
fn cell(value: &str) -> String {
    value.replace('|', "\\|").replace(['\r', '\n'], " ")
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Build a tiny repository with real retained evidence and no oracle checkout.
    fn repository() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for path in [
            "crates/example/src",
            "fixtures/example",
            "compatibility/oracle",
            "compatibility/baselines",
            "docs",
            ".github/workflows",
        ] {
            fs::create_dir_all(d.path().join(path)).unwrap();
        }
        for path in [
            ".gitattributes",
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain.toml",
            "README.md",
            "crates/example/src/lib.rs",
        ] {
            fs::write(d.path().join(path), b"reviewed bytes\n").unwrap();
        }
        fs::write(d.path().join(".gitignore"), b"*.ignored\n").unwrap();
        assert!(
            Command::new("git")
                .args(["init", "--quiet"])
                .current_dir(d.path())
                .status()
                .unwrap()
                .success()
        );
        let inventory = json!([{"id":"cli:version", "kind":"cli-option"}]);
        let manifest = json!({"upstream":{"tag":"4.0.4","commit":"pin"},"inventory":{"features":inventory},"features":[{"id":"cli:version","kind":"cli-option","status":"partial","reason":"subset","implementation_path":null,"test_ids":[]}]});
        fs::write(
            d.path().join("compatibility/manifest.json"),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        fs::write(
            d.path().join("upstream.lock.json"),
            br#"{"upstream":{"commit":"pin"}}"#,
        )
        .unwrap();
        let evidence = serde_json::to_vec(&json!({"upstream_commit":"pin","final_comparisons":2,"final_mismatches":0,"gates":{"unit_integration":3,"doctests":1}})).unwrap();
        fs::write(
            d.path().join("compatibility/baselines/example.json"),
            &evidence,
        )
        .unwrap();
        let checklist = json!({"schema_version":1,"milestone":"M1","status":"incomplete","upstream_commit":"pin","cli_inventory":{"feature_ids":["cli:version"],"status_counts":{"partial":1}},"retained_checkpoint":{"path":"compatibility/baselines/example.json","sha256":format!("{:x}",Sha256::digest(&evidence)),"comparison_count":2,"mismatches":0,"unit_integration":3,"doctests":1},"items":[{"id":"M1-01","title":"Configuration","status":"partial","acceptance":["Verify behavior"],"references":["crates/example/src/lib.rs"]}]});
        fs::write(
            d.path().join("compatibility/m1-exit-checklist.json"),
            serde_json::to_vec(&checklist).unwrap(),
        )
        .unwrap();
        assert!(
            Command::new("git")
                .args(["add", "--all"])
                .current_dir(d.path())
                .status()
                .unwrap()
                .success()
        );
        d
    }

    fn edit_checklist(root: &Path, edit: impl FnOnce(&mut Value)) {
        let path = root.join("compatibility/m1-exit-checklist.json");
        let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        edit(&mut value);
        fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
    }

    /// Generation must not silently approve source changes or overwrite on check.
    #[test]
    fn changed_added_and_deleted_inputs_require_explicit_review() {
        let d = repository();
        let root = d.path();
        assert!(run(root, Mode::Check).is_err());
        assert!(run(root, Mode::Refresh).is_err());
        assert!(!root.join(REVIEW).exists());
        run(root, Mode::Review).unwrap();
        run(root, Mode::Check).unwrap();
        let output = fs::read(root.join(OUTPUT)).unwrap();
        let review = fs::read(root.join(REVIEW)).unwrap();
        fs::write(
            root.join("crates/example/src/lib.rs"),
            b"new implementation",
        )
        .unwrap();
        assert!(
            run(root, Mode::Check)
                .unwrap_err()
                .to_string()
                .contains("review is stale")
        );
        assert!(run(root, Mode::Refresh).is_err());
        assert_eq!(fs::read(root.join(OUTPUT)).unwrap(), output);
        assert_eq!(fs::read(root.join(REVIEW)).unwrap(), review);
        run(root, Mode::Review).unwrap();
        fs::write(root.join("fixtures/example/new.json"), b"{}").unwrap();
        assert!(run(root, Mode::Check).is_err());
        run(root, Mode::Review).unwrap();
        assert!(
            Command::new("git")
                .args(["add", "--all"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        fs::remove_file(root.join("fixtures/example/new.json")).unwrap();
        assert!(run(root, Mode::Check).is_err());
    }

    #[test]
    fn stale_generated_page_is_repairable_without_reapproving_inputs() {
        let d = repository();
        run(d.path(), Mode::Review).unwrap();
        let expected = fs::read(d.path().join(OUTPUT)).unwrap();
        fs::write(
            d.path().join("docs/local.ignored"),
            b"ignored local artifact",
        )
        .unwrap();
        run(d.path(), Mode::Check).unwrap();
        fs::write(d.path().join(OUTPUT), b"stale").unwrap();
        assert!(run(d.path(), Mode::Check).is_err());
        run(d.path(), Mode::Refresh).unwrap();
        assert_eq!(fs::read(d.path().join(OUTPUT)).unwrap(), expected);
    }

    #[test]
    fn inventory_pin_evidence_and_completion_claims_are_validated_before_review() {
        for edit in [
            |v: &mut Value| v["cli_inventory"]["status_counts"] = json!({"passing":1}),
            |v: &mut Value| v["cli_inventory"]["feature_ids"] = json!(["invented"]),
            |v: &mut Value| v["upstream_commit"] = json!("other pin"),
            |v: &mut Value| v["retained_checkpoint"]["comparison_count"] = json!(2000),
            |v: &mut Value| v["items"][0]["status"] = json!("complete"),
            |v: &mut Value| v["status"] = json!("complete"),
            |v: &mut Value| v["items"][0]["references"] = json!(["../outside"]),
            |v: &mut Value| v["items"][0]["references"] = json!(["missing"]),
        ] {
            let d = repository();
            edit_checklist(d.path(), edit);
            assert!(run(d.path(), Mode::Review).is_err());
            assert!(!d.path().join(REVIEW).exists());
            assert!(!d.path().join(OUTPUT).exists());
        }
    }

    #[test]
    fn corrupt_retained_evidence_and_review_schema_fail_closed() {
        let d = repository();
        run(d.path(), Mode::Review).unwrap();
        fs::write(
            d.path().join(REVIEW),
            br#"{"schema_version":999,"inputs_sha256":{}}"#,
        )
        .unwrap();
        assert!(run(d.path(), Mode::Check).is_err());
        fs::write(d.path().join("compatibility/baselines/example.json"), b"{}").unwrap();
        assert!(run(d.path(), Mode::Review).is_err());
    }

    /// Review fingerprints include raw line endings, never normalized fixture bytes.
    #[test]
    fn line_ending_changes_and_markdown_table_metadata_are_preserved() {
        let d = repository();
        edit_checklist(d.path(), |value| {
            value["items"][0]["title"] = json!("one|two\nthree")
        });
        run(d.path(), Mode::Review).unwrap();
        let page = fs::read_to_string(d.path().join(OUTPUT)).unwrap();
        assert!(page.contains("one\\|two three"));
        assert!(page.contains("historical observations"));
        assert!(page.contains("| partial | 1 |"));
        fs::write(
            d.path().join("crates/example/src/lib.rs"),
            b"reviewed bytes\r\n",
        )
        .unwrap();
        assert!(run(d.path(), Mode::Check).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_review_outputs_and_references_are_not_followed() {
        use std::os::unix::fs::symlink;
        let d = repository();
        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), b"unchanged").unwrap();
        symlink(outside.path(), d.path().join(REVIEW)).unwrap();
        assert!(run(d.path(), Mode::Review).is_err());
        assert_eq!(fs::read(outside.path()).unwrap(), b"unchanged");
        fs::remove_file(d.path().join(REVIEW)).unwrap();
        symlink(outside.path(), d.path().join("docs/escape.md")).unwrap();
        assert!(run(d.path(), Mode::Review).is_err());
        assert_eq!(fs::read(outside.path()).unwrap(), b"unchanged");
    }

    /// Closing an item needs a resolution and evidence; it never promotes M1 itself.
    #[test]
    fn reviewed_completion_evidence_does_not_implicitly_promote_the_milestone() {
        let d = repository();
        fs::write(
            d.path().join("compatibility/baselines/receipt.json"),
            b"reviewed acceptance evidence",
        )
        .unwrap();
        edit_checklist(d.path(), |value| {
            value["items"][0]["status"] = json!("complete");
            value["items"][0]["completion"] = json!({"resolution":"Reviewed configuration acceptance result", "evidence":["compatibility/baselines/receipt.json"]});
        });
        run(d.path(), Mode::Review).unwrap();
        let page = fs::read_to_string(d.path().join(OUTPUT)).unwrap();
        assert!(page.contains("**M1, incomplete**"));
        assert!(page.contains("| M1-01 | complete |"));
        fs::write(
            d.path().join("compatibility/baselines/receipt.json"),
            b"changed acceptance evidence",
        )
        .unwrap();
        assert!(
            run(d.path(), Mode::Check)
                .unwrap_err()
                .to_string()
                .contains("review is stale")
        );
        run(d.path(), Mode::Review).unwrap();
        edit_checklist(d.path(), |value| value["status"] = json!("complete"));
        assert!(run(d.path(), Mode::Check).is_err());
        run(d.path(), Mode::Review).unwrap();
        assert!(
            fs::read_to_string(d.path().join(OUTPUT))
                .unwrap()
                .contains("**M1, complete**")
        );
    }

    /// Broken case/step links and inventory drift cannot be acknowledged by review.
    #[test]
    fn cli_dispatch_map_requires_existing_receipts_for_the_exact_inventory() {
        let d = repository();
        fs::create_dir_all(d.path().join("fixtures/cli-info")).unwrap();
        fs::write(
            d.path().join("fixtures/cli-info/cases.json"),
            br#"{"upstream_commit":"pin","cases":[{"id":"version"}]}"#,
        )
        .unwrap();
        fs::create_dir_all(d.path().join("fixtures/config-commands")).unwrap();
        fs::write(
            d.path().join("fixtures/config-commands/cases.json"),
            br#"{"upstream_commit":"pin","cases":[{"id":"valid","steps":[["--version"]]}]}"#,
        )
        .unwrap();
        let path = d.path().join("compatibility/coverage-map.json");
        let mut map = json!({"schema_version":1,"upstream_commit":"pin","modes":["phpcs","phpcbf"],"features":[{"feature_id":"cli:version","status":"partial","dispatch":{"method":"processLongArgument","line":1,"anchor":"case version"},"witnesses":["cli-info/version"]}]});
        fs::write(&path, serde_json::to_vec(&map).unwrap()).unwrap();
        edit_checklist(d.path(), |value| {
            value["cli_coverage_map"] = json!("compatibility/coverage-map.json");
            value["items"][0]["references"] = json!(["compatibility/coverage-map.json"]);
        });
        run(d.path(), Mode::Review).unwrap();
        for witness in [
            "cli-info/missing",
            "config-commands/valid/999",
            "../outside",
        ] {
            map["features"][0]["witnesses"] = json!([witness]);
            fs::write(&path, serde_json::to_vec(&map).unwrap()).unwrap();
            assert!(run(d.path(), Mode::Review).is_err());
        }
        map["features"] = json!([]);
        fs::write(&path, serde_json::to_vec(&map).unwrap()).unwrap();
        assert!(run(d.path(), Mode::Review).is_err());
    }
}
