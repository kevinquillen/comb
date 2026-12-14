//! First real File/rule/report observations; later CLI/Runner parity is separate.
use crate::{Error, Result, oracle};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    schema_version: u32,
    upstream_commit: String,
    scope: String,
    cases: Vec<Case>,
}
#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    source_hex: String,
    eol_property: Option<String>,
    stdin: bool,
    #[serde(default)]
    native_outcome: NativeOutcome,
    upstream_source: Option<String>,
    upstream_sha256: Option<String>,
}

#[derive(Default, Deserialize, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum NativeOutcome {
    #[default]
    Compare,
    Unsupported,
}

/// Decode validated hex bytes, retaining invalid UTF-8 in PHP source and reports.
fn decode(hex: &str) -> Result<Vec<u8>> {
    if !hex.len().is_multiple_of(2) || hex.len() > 2 * 1024 * 1024 {
        return Err(Error::Invalid("invalid engine hex length".into()));
    }
    hex.as_bytes()
        .chunks_exact(2)
        .map(|p| {
            let text =
                std::str::from_utf8(p).map_err(|_| Error::Invalid("invalid engine hex".into()))?;
            u8::from_str_radix(text, 16).map_err(|_| Error::Invalid("invalid engine hex".into()))
        })
        .collect()
}

/// Compare the actual pinned File/rule/report pipeline on its explicit native subset.
/// # Errors
/// Rejects pin/input drift, failed oracle, malformed output or native mismatches.
pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked(
            "engine oracle currently requires Linux Docker".into(),
        ));
    }
    let suite_bytes = fs::read(root.join("fixtures/engine/line-endings.json"))?;
    let suite: Suite = serde_json::from_slice(&suite_bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    let mut ids = BTreeSet::new();
    if suite.schema_version != 1
        || suite.upstream_commit != lock["upstream"]["commit"]
        || suite.cases.is_empty()
        || suite.cases.len() > 64
    {
        return Err(Error::Invalid("invalid engine suite identity".into()));
    }
    for case in &suite.cases {
        if !ids.insert(&case.id)
            || case.id.is_empty()
            || case.id.len() > 80
            || !case
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || case.source_hex.len() > 128 * 1024
            || !case.source_hex.len().is_multiple_of(2)
            || !case.source_hex.bytes().all(|b| b.is_ascii_hexdigit())
            || case.eol_property.as_ref().is_some_and(|s| s.len() > 128)
        {
            return Err(Error::Invalid(
                "invalid engine input or resource bound".into(),
            ));
        }
        if let (Some(path), Some(expected)) = (&case.upstream_source, &case.upstream_sha256) {
            if !path.starts_with("src/Standards/Generic/Tests/Files/LineEndingsUnitTest.")
                || Path::new(path)
                    .components()
                    .any(|p| !matches!(p, std::path::Component::Normal(_)))
            {
                return Err(Error::Invalid("invalid upstream fixture path".into()));
            }
            let original = fs::read(root.join(".upstream/PHP_CodeSniffer").join(path))?;
            if format!("{:x}", Sha256::digest(&original)) != *expected
                || original != decode(&case.source_hex)?
            {
                return Err(Error::Blocked("upstream engine fixture changed".into()));
            }
        } else if case.upstream_source.is_some()
            || case.upstream_sha256.is_some()
            || case.native_outcome == NativeOutcome::Unsupported
        {
            return Err(Error::Invalid(
                "unsupported engine cases require upstream source provenance".into(),
            ));
        }
    }
    oracle::verify(root)?;
    let directory = oracle::artifacts(root, "line-endings-engine")?;
    let input = directory.join("inputs.json");
    fs::write(&input, serde_json::to_vec_pretty(&suite.cases)?)?;
    fs::write(
        directory.join("context.json"),
        serde_json::to_vec_pretty(&json!({
            "scope":suite.scope,"oracle_only":oracle_only,"upstream_lock":lock,
            "suite_sha256":format!("{:x}",Sha256::digest(&suite_bytes)),
            "input_sha256":format!("{:x}",Sha256::digest(fs::read(&input)?)),
            "oracle_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/line-endings.php"))?)),
            "xtask_sha256":format!("{:x}",Sha256::digest(fs::read(std::env::current_exe()?)?)),
            "native_entry":"comb_engine::check; developer path only; no Runner/LocalFile/stable CLI parity",
            "expected_short_open_tag":"1"
        }))?,
    )?;
    let captured = directory.join("oracle");
    let process = oracle::line_endings(root, &input, &captured)?;
    if process.exit_code != Some(0)
        || process.timed_out
        || !fs::read(captured.join("stderr.bin"))?.is_empty()
    {
        return Err(Error::Blocked(format!(
            "engine oracle failed; artifacts: {}",
            directory.display()
        )));
    }
    let output: Value = serde_json::from_slice(&fs::read(captured.join("stdout.bin"))?)?;
    if output["short_open_tag"] != "1" {
        return Err(Error::Blocked(
            "native engine expects observed oracle short_open_tag=1".into(),
        ));
    }
    let observations = output["observations"]
        .as_array()
        .ok_or_else(|| Error::Blocked("missing engine observations".into()))?;
    if observations.len() != suite.cases.len() {
        return Err(Error::Blocked("engine observation count differs".into()));
    }
    let mut compared = 0;
    let mut rejected = 0;
    let mut mismatches = Vec::new();
    let mut results = Vec::new();
    for (case, observed) in suite.cases.iter().zip(observations) {
        if observed["id"] != case.id
            || observed["source_hex"] != case.source_hex
            || !observed["exit_code"].is_u64()
            || !observed["json_hex"].is_string()
        {
            return Err(Error::Blocked(
                "invalid engine oracle identity or report".into(),
            ));
        }
        let report = decode(
            observed["json_hex"]
                .as_str()
                .ok_or_else(|| Error::Blocked("missing JSON report".into()))?,
        )?;
        let report_value: Value = serde_json::from_slice(&report)?;
        if case.upstream_source.is_some()
            && (report_value["totals"]["errors"] != 1
                || report_value["totals"]["warnings"] != 0
                || report_value["files"]["input.php"]["messages"][0]["source"]
                    != "Generic.Files.LineEndings.InvalidEOLChar")
        {
            return Err(Error::Blocked(
                "upstream LineEndings fixture did not produce its expected rule error".into(),
            ));
        }
        if oracle_only {
            results.push(
                json!({"id":case.id,"status":"oracle_only","exit_code":observed["exit_code"]}),
            );
            continue;
        }
        let xml = decode(observed["ruleset_xml_hex"].as_str().unwrap_or("invalid"))?;
        let document = comb_config::ruleset::parse(Path::new("ruleset.xml"), &xml)
            .map_err(|e| Error::Blocked(e.to_string()))?;
        let config = comb_engine::Configuration::from_document(document)
            .map_err(|e| Error::Blocked(e.to_string()))?;
        let native = comb_engine::check(&config, &decode(&case.source_hex)?);
        if case.native_outcome == NativeOutcome::Unsupported {
            if !matches!(
                native,
                Err(comb_engine::Error::Tokenizer(
                    comb_tokenizer::phpcs::Error::Unsupported { .. }
                ))
            ) {
                return Err(Error::Blocked(format!(
                    "expected explicit native mapping rejection for {}",
                    case.id
                )));
            }
            rejected += 1;
            results.push(json!({"id":case.id,"status":"explicit_native_mapping_rejection","passing_native_comparison":false}));
            continue;
        }
        let native = native.map_err(|e| Error::Blocked(format!("{}: {e}", case.id)))?;
        let filename = if case.stdin { "STDIN" } else { "input.php" };
        let native_report = native
            .json_report(filename)
            .map_err(|e| Error::Blocked(e.to_string()))?;
        fs::write(
            directory.join(format!("{}-native.json", case.id)),
            &native_report,
        )?;
        let metric = native
            .eol_metric
            .as_ref()
            .map_or(json!([]), |value| json!({"EOL char":{"values":{value:1}}}));
        if native_report != report
            || json!(native.exit_code()) != observed["exit_code"]
            || metric != observed["metrics"]
        {
            mismatches.push(&case.id);
        }
        results.push(
            json!({"id":case.id,"status":"compared","exit_code":native.exit_code(),
            "oracle_report_sha256":format!("{:x}",Sha256::digest(&report)),
            "native_report_sha256":format!("{:x}",Sha256::digest(&native_report))}),
        );
        compared += 1;
    }
    fs::write(
        directory.join("summary.json"),
        serde_json::to_vec_pretty(
            &json!({"scope":suite.scope,"oracle_only":oracle_only,"oracle_observations":observations.len(),"native_comparisons":compared,"explicit_native_rejections":rejected,"mismatches":mismatches,"failures":mismatches.len(),"results":results}),
        )?,
    )?;
    println!(
        "LineEndings engine: {} oracle observations, {compared} native comparisons, {rejected} explicit mapping rejections, {} mismatches; artifacts: {}",
        observations.len(),
        mismatches.len(),
        directory.display()
    );
    if mismatches.is_empty() {
        Ok(())
    } else {
        Err(Error::Blocked("native engine comparison failed".into()))
    }
}

/// Development-only single-file native check; stable phpcs/Runner dispatch is separate.
/// # Errors
/// Returns bounded file/XML, native binding/tokenizer or output errors. PHP never runs.
pub fn lint(root: &Path, ruleset: &str, file: &str) -> Result<()> {
    use std::io::{Read, Write};
    let read = |name: &str| -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        fs::File::open(root.join(name))?
            .take(8 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > 8 * 1024 * 1024 {
            return Err(Error::Invalid(
                "development lint input exceeds 8 MiB".into(),
            ));
        }
        Ok(bytes)
    };
    let document = comb_config::ruleset::parse(&root.join(ruleset), &read(ruleset)?)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    let config = comb_engine::Configuration::from_document(document)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    let result =
        comb_engine::check(&config, &read(file)?).map_err(|e| Error::Invalid(e.to_string()))?;
    std::io::stdout().lock().write_all(
        &result
            .json_report(file)
            .map_err(|e| Error::Invalid(e.to_string()))?,
    )?;
    if result.exit_code() == 0 {
        Ok(())
    } else {
        Err(Error::LintFindings(result.exit_code()))
    }
}
