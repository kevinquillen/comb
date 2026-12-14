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

#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct BatchFile {
    name: String,
    source_hex: String,
}
#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    id: String,
    #[serde(default)]
    repeated_files: usize,
    files: Vec<BatchFile>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BatchSuite {
    schema_version: u32,
    upstream_commit: String,
    scope: String,
    header_hex: String,
    line_hex: String,
    lines: usize,
    batches: Vec<Batch>,
}

/// Compare ordered aggregate JSON, per-file metrics and exit bits against PHPCS.
/// # Errors
/// Rejects pin/input/bound drift, failed captures or any exact output mismatch.
pub fn run_batch(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked("batch oracle requires Linux Docker".into()));
    }
    let suite_bytes = fs::read(root.join("fixtures/engine/batch-cases.json"))?;
    let mut suite: BatchSuite = serde_json::from_slice(&suite_bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    if suite.schema_version != 1
        || suite.upstream_commit != lock["upstream"]["commit"]
        || suite.scope.is_empty()
        || suite.batches.is_empty()
        || suite.batches.len() > 32
        || suite.lines > 10000
    {
        return Err(Error::Invalid(
            "invalid batch suite identity or bound".into(),
        ));
    }
    let mut template = decode(&suite.header_hex)?;
    let line = decode(&suite.line_hex)?;
    if line.len().saturating_mul(suite.lines) > 64 * 1024 {
        return Err(Error::Invalid("batch source exceeds 64 KiB".into()));
    }
    for _ in 0..suite.lines {
        template.extend_from_slice(&line);
    }
    let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let mut total_bytes = 0;
    let mut ids = BTreeSet::new();
    for batch in &mut suite.batches {
        if !ids.insert(batch.id.clone())
            || batch.id.is_empty()
            || !batch
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || batch.repeated_files > 1000
        {
            return Err(Error::Invalid("invalid batch identity".into()));
        }
        for index in 1..=batch.repeated_files {
            batch.files.push(BatchFile {
                name: format!("sample-{index:03}.php"),
                source_hex: hex(&template),
            });
        }
        if batch.files.is_empty() || batch.files.len() > 1000 {
            return Err(Error::Invalid("invalid batch file count".into()));
        }
        let mut names = BTreeSet::new();
        for file in &batch.files {
            if !names.insert(&file.name)
                || file.name.is_empty()
                || file.name.len() > 80
                || !file
                    .name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
            {
                return Err(Error::Invalid("invalid batch filename".into()));
            }
            let bytes = decode(&file.source_hex)?;
            if bytes.len() > 64 * 1024 {
                return Err(Error::Invalid("batch source exceeds 64 KiB".into()));
            }
            total_bytes += bytes.len();
            if total_bytes > 4 * 1024 * 1024 {
                return Err(Error::Invalid("batch source total exceeds 4 MiB".into()));
            }
        }
    }
    oracle::verify(root)?;
    let directory = oracle::artifacts(root, "line-endings-batch")?;
    let input = directory.join("inputs.json");
    fs::write(&input, serde_json::to_vec_pretty(&suite.batches)?)?;
    fs::write(
        directory.join("context.json"),
        serde_json::to_vec_pretty(
            &json!({"scope":suite.scope,"oracle_only":oracle_only,"upstream_lock":lock,
        "suite_sha256":format!("{:x}",Sha256::digest(&suite_bytes)),"input_sha256":format!("{:x}",Sha256::digest(fs::read(&input)?)),
        "oracle_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/line-endings-batch.php"))?)),
        "xtask_sha256":format!("{:x}",Sha256::digest(fs::read(std::env::current_exe()?)?))}),
        )?,
    )?;
    let captured = directory.join("oracle");
    let process = oracle::line_endings_batch(root, &input, &captured)?;
    if process.exit_code != Some(0)
        || process.timed_out
        || !fs::read(captured.join("stderr.bin"))?.is_empty()
    {
        return Err(Error::Blocked(format!(
            "batch oracle failed; artifacts: {}",
            directory.display()
        )));
    }
    let output: Value = serde_json::from_slice(&fs::read(captured.join("stdout.bin"))?)?;
    let observations = output["observations"]
        .as_array()
        .ok_or_else(|| Error::Blocked("missing batch observations".into()))?;
    if output["short_open_tag"] != "1" || observations.len() != suite.batches.len() {
        return Err(Error::Blocked("batch oracle count or setting drift".into()));
    }
    let xml=br#"<ruleset><rule ref="Generic.Files.LineEndings"><properties><property name="eolChar" value="\r\n"/></properties></rule></ruleset>"#;
    let document = comb_config::ruleset::parse(Path::new("rules.xml"), xml)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    let config = comb_engine::Configuration::from_document(document)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    let mut mismatches = Vec::new();
    let mut results = Vec::new();
    for (batch, observed) in suite.batches.iter().zip(observations) {
        if observed["id"] != batch.id {
            return Err(Error::Blocked("batch identity differs".into()));
        }
        let expected = decode(
            observed["json_hex"]
                .as_str()
                .ok_or_else(|| Error::Blocked("missing batch report".into()))?,
        )?;
        let report: Value = serde_json::from_slice(&expected)?;
        if oracle_only {
            results.push(json!({"id":batch.id,"files":batch.files.len(),"totals":report["totals"],"exit_code":observed["exit_code"]}));
            continue;
        }
        let analyses = batch
            .files
            .iter()
            .map(|file| {
                comb_engine::check(&config, &decode(&file.source_hex)?)
                    .map_err(|e| Error::Blocked(e.to_string()))
            })
            .collect::<Result<Vec<_>>>()?;
        let entries = batch
            .files
            .iter()
            .zip(&analyses)
            .map(|(file, result)| (file.name.as_str(), result))
            .collect::<Vec<_>>();
        let native =
            comb_engine::json_report(&entries).map_err(|e| Error::Blocked(e.to_string()))?;
        let code = analyses.iter().fold(0, |code, r| code | r.exit_code());
        let metrics=batch.files.iter().zip(&analyses).map(|(file,result)|json!({"name":file.name,"metrics":result.eol_metric.as_ref().map_or(json!([]),|v|json!({"EOL char":{"values":{v:1}}}))})).collect::<Vec<_>>();
        fs::write(directory.join(format!("{}-native.json", batch.id)), &native)?;
        if native != expected
            || json!(code) != observed["exit_code"]
            || json!(metrics) != observed["metrics"]
        {
            mismatches.push(&batch.id);
        }
        results.push(json!({"id":batch.id,"files":batch.files.len(),"totals":report["totals"],"exit_code":code,"oracle_report_sha256":format!("{:x}",Sha256::digest(&expected)),"native_report_sha256":format!("{:x}",Sha256::digest(&native))}));
    }
    fs::write(
        directory.join("summary.json"),
        serde_json::to_vec_pretty(
            &json!({"scope":suite.scope,"oracle_only":oracle_only,"native_comparisons":if oracle_only{0}else{suite.batches.len()},"failures":mismatches.len(),"mismatches":mismatches,"results":results}),
        )?,
    )?;
    println!(
        "Batch reports: {} comparisons, {} mismatches; artifacts: {}",
        if oracle_only { 0 } else { suite.batches.len() },
        mismatches.len(),
        directory.display()
    );
    if mismatches.is_empty() {
        Ok(())
    } else {
        Err(Error::Blocked("batch report comparison failed".into()))
    }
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

/// Development-only explicit-file native check; stable phpcs/Runner dispatch is separate.
/// # Errors
/// Returns bounded file/XML, native binding/tokenizer or output errors. PHP never runs.
pub fn lint(root: &Path, ruleset: &str, files: &[&str]) -> Result<()> {
    use std::io::{Read, Write};
    if files.is_empty() || files.len() > 1000 {
        return Err(Error::Invalid(
            "development lint requires 1 through 1000 explicit files".into(),
        ));
    }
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
    let mut results = Vec::new();
    let mut seen = BTreeSet::new();
    for file in files {
        if !seen.insert(file) {
            return Err(Error::Invalid(format!(
                "duplicate development lint input: {file}"
            )));
        }
        let result = comb_engine::check(&config, &read(file)?)
            .map_err(|e| Error::Invalid(format!("{file}: {e}")))?;
        results.push((*file, result));
    }
    let references = results
        .iter()
        .map(|(name, result)| (*name, result))
        .collect::<Vec<_>>();
    let report =
        comb_engine::json_report(&references).map_err(|e| Error::Invalid(e.to_string()))?;
    let code = results
        .iter()
        .fold(0, |code, (_, result)| code | result.exit_code());
    std::io::stdout().lock().write_all(&report)?;
    if code == 0 {
        Ok(())
    } else {
        Err(Error::LintFindings(code))
    }
}
