//! Compare the real quiet PHPCS Runner with the first native CLI profile.
use crate::{Error, Result, oracle};
use comb_xtask::process;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path, process::Command, time::Duration};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    schema_version: u32,
    upstream_commit: String,
    cases: Vec<Case>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    eol: String,
    sources: Vec<String>,
    exit_code: i32,
    #[serde(default)]
    duplicate: bool,
    #[serde(default)]
    nested: bool,
    #[serde(default)]
    xml_files: bool,
}

/// Compare bounded trusted templates through both real CLIs, retaining raw captures.
/// # Errors
/// Rejects fixture/pin drift, failed or timed-out captures and byte/status mismatches.
/// Only the isolated fixture path prefix is normalized; report contents stay exact.
pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked(
            "native CLI oracle requires Linux Docker".into(),
        ));
    }
    let bytes = fs::read(root.join("fixtures/engine/native-cli.json"))?;
    let suite: Suite = serde_json::from_slice(&bytes)?;
    let lock: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    if suite.schema_version != 1
        || suite.upstream_commit != lock["upstream"]["commit"]
        || suite.cases.is_empty()
        || suite.cases.len() > 32
    {
        return Err(Error::Invalid(
            "invalid native CLI fixture identity or count".into(),
        ));
    }
    let reference: serde_json::Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/engine/native-cli-reference.json"),
    )?)?;
    if reference["fixture_sha256"] != format!("{:x}", Sha256::digest(&bytes))
        || reference["upstream_commit"] != suite.upstream_commit
        || reference["results"].as_array().map(Vec::len) != Some(suite.cases.len())
    {
        return Err(Error::Invalid("native CLI reference drift".into()));
    }
    let mut ids = BTreeSet::new();
    for case in &suite.cases {
        if !ids.insert(&case.id)
            || case.id.is_empty()
            || !case.id.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            || !matches!(case.eol.as_str(), "\\n" | "\\r\\n" | "\\r")
            || case.sources.is_empty()
            || case.sources.len() > 8
            || case.sources.iter().any(|s| s.len() > 65536)
            || !(0..=3).contains(&case.exit_code)
        {
            return Err(Error::Invalid(
                "invalid native CLI case or resource bound".into(),
            ));
        }
    }
    oracle::verify(root)?;
    let directory = oracle::artifacts(root, "native-cli")?;
    let binary = root.join("target/debug/phpcs");
    fs::write(
        directory.join("context.json"),
        serde_json::to_vec_pretty(&json!({
            "upstream_commit": suite.upstream_commit,
            "fixture_sha256": format!("{:x}",Sha256::digest(&bytes)),
            "native_binary_sha256": format!("{:x}",Sha256::digest(fs::read(&binary)?)),
            "oracle_only": oracle_only,
            "scope":"Real quiet JSON CLI on explicit files, shared XML includes/properties; not full Runner parity"
        }))?,
    )?;
    let mut results = Vec::new();
    let mut mismatches = Vec::new();
    for (case, baseline) in suite.cases.into_iter().zip(
        reference["results"]
            .as_array()
            .ok_or_else(|| Error::Invalid("missing CLI reference results".into()))?,
    ) {
        let input = directory.join(&case.id).join("inputs");
        fs::create_dir_all(&input)?;
        let property = format!(
            "<properties><property name='eolChar' value='{}'/></properties>",
            case.eol
        );
        let rule = if case.nested {
            fs::write(
                input.join("child.xml"),
                "<ruleset><rule ref='Generic.Files.LineEndings'><properties><property name='eolChar' value='\\n'/></properties></rule></ruleset>",
            )?;
            format!("<rule ref='./child.xml'>{property}</rule>")
        } else {
            format!("<rule ref='Generic.Files.LineEndings'>{property}</rule>")
        };
        let mut files = Vec::new();
        for (i, source) in case.sources.iter().enumerate() {
            let name = format!("source-{i}.php");
            fs::write(input.join(&name), source)?;
            files.push(name);
        }
        let defaults = if case.xml_files {
            files
                .iter()
                .map(|f| format!("<file>{f}</file>"))
                .collect::<String>()
        } else {
            String::new()
        };
        fs::write(
            input.join("rules.xml"),
            format!("<ruleset>{rule}{defaults}</ruleset>"),
        )?;
        let before = snapshot(&input)?;
        let mut args = vec![
            "-q".into(),
            "--report=json".into(),
            "--no-cache".into(),
            "--standard=rules.xml".into(),
        ];
        if !case.xml_files {
            args.extend(files.clone());
        }
        if case.duplicate {
            args.push(files[0].clone());
        }
        let oracle_dir = directory.join(&case.id).join("oracle");
        let observed = oracle::cli_case(root, "phpcs", &args, &input, &oracle_dir)?;
        if observed.timed_out
            || observed.exit_code != Some(case.exit_code)
            || !fs::read(oracle_dir.join("stderr.bin"))?.is_empty()
        {
            return Err(Error::Blocked(format!(
                "native CLI oracle failed for {}; artifacts {}",
                case.id,
                directory.display()
            )));
        }
        let oracle_prefix = format!(
            "/work/{}",
            input
                .strip_prefix(root)
                .map_err(|e| Error::Invalid(e.to_string()))?
                .display()
        );
        let expected = normalize(&fs::read(oracle_dir.join("stdout.bin"))?, &oracle_prefix)?;
        let report: serde_json::Value = serde_json::from_slice(&expected)?;
        if report["files"].as_object().map(|f| f.len()) != Some(case.sources.len()) {
            return Err(Error::Blocked("unexpected real CLI file count".into()));
        }
        if baseline["id"] != case.id
            || baseline["report"] != report
            || baseline["normalized_report_sha256"] != format!("{:x}", Sha256::digest(&expected))
        {
            return Err(Error::Blocked(format!(
                "native CLI oracle reference drift for {}; artifacts {}",
                case.id,
                directory.display()
            )));
        }
        let mut mismatch = false;
        if !oracle_only {
            let native_dir = directory.join(&case.id).join("native");
            let captured = process::capture(
                Command::new(&binary)
                    .args(&args)
                    .current_dir(&input)
                    .env("PATH", &input)
                    .env("LC_ALL", "C")
                    .env("TERM", "dumb"),
                &native_dir,
                Duration::from_secs(15),
            )?;
            let native = normalize(
                &fs::read(native_dir.join("stdout.bin"))?,
                input
                    .to_str()
                    .ok_or_else(|| Error::Invalid("non-UTF-8 fixture root".into()))?,
            )?;
            mismatch = captured.timed_out
                || captured.exit_code != observed.exit_code
                || !fs::read(native_dir.join("stderr.bin"))?.is_empty()
                || native != expected;
            if mismatch {
                mismatches.push(case.id.clone());
            }
        }
        if snapshot(&input)? != before {
            return Err(Error::Invalid("native CLI mutated fixture input".into()));
        }
        results.push(json!({"id":case.id,"exit_code":case.exit_code,"report":report,"normalized_report_sha256":format!("{:x}",Sha256::digest(&expected)),"mismatch":mismatch}));
    }
    let summary = json!({"schema_version":1,"native_comparisons":if oracle_only {0}else{results.len()},"oracle_observations":results.len(),"mismatches":mismatches,"results":results});
    fs::write(
        directory.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"artifacts":directory,"native_comparisons":summary["native_comparisons"],"oracle_observations":summary["oracle_observations"],"mismatches":summary["mismatches"]})
        )?
    );
    if !summary["mismatches"].as_array().is_some_and(Vec::is_empty) {
        return Err(Error::Invalid("native CLI differential mismatches".into()));
    }
    Ok(())
}

/// Replace only the JSON-escaped fixture directory prefix, preserving report bytes.
fn normalize(bytes: &[u8], prefix: &str) -> Result<Vec<u8>> {
    let encoded = serde_json::to_string(prefix)?.replace('/', "\\/");
    let prefix = &encoded[1..encoded.len() - 1];
    let text = std::str::from_utf8(bytes).map_err(|e| Error::Invalid(e.to_string()))?;
    Ok(text.replace(prefix, "@FIXTURE@").into_bytes())
}

/// Snapshot generated regular files; no source mutation is expected from either CLI.
fn snapshot(directory: &Path) -> Result<Vec<(std::ffi::OsString, Vec<u8>)>> {
    let mut files = fs::read_dir(directory)?
        .map(|entry| {
            let entry = entry?;
            Ok((entry.file_name(), fs::read(entry.path())?))
        })
        .collect::<std::io::Result<Vec<_>>>()?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pin the compact process fixtures to their independently captured PHP reports.
    #[test]
    fn cli_reference_matches_reviewed_fixture_bytes() {
        let bytes = include_bytes!("../../../fixtures/engine/native-cli.json");
        let suite: Suite = serde_json::from_slice(bytes).unwrap();
        let reference: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../fixtures/engine/native-cli-reference.json"
        ))
        .unwrap();
        assert_eq!(
            reference["fixture_sha256"],
            format!("{:x}", Sha256::digest(bytes))
        );
        assert_eq!(reference["upstream_commit"], suite.upstream_commit);
        assert_eq!(
            reference["results"].as_array().unwrap().len(),
            suite.cases.len()
        );
        for (case, result) in suite
            .cases
            .iter()
            .zip(reference["results"].as_array().unwrap())
        {
            assert_eq!(result["id"], case.id);
            assert_eq!(result["exit_code"], case.exit_code);
        }
    }
}
