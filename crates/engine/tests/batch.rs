use comb_engine::{Configuration, check, json_report};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Decode binary fixture bytes without executing source.
fn decode(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}

/// Verify actual PHP aggregate byte digests for 100 errors and mixed clean/warning/error files.
#[test]
fn aggregate_reports_match_pinned_php_reporter() {
    let suite_bytes = include_bytes!("../../../fixtures/engine/batch-cases.json");
    let suite: Value = serde_json::from_slice(suite_bytes).unwrap();
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/engine/batch-reference.json"
    ))
    .unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(suite_bytes)),
        reference["fixture_sha256"]
    );
    let xml=br#"<ruleset><rule ref="Generic.Files.LineEndings"><properties><property name="eolChar" value="\r\n"/></properties></rule></ruleset>"#;
    let config = Configuration::from_document(
        comb_config::ruleset::parse(Path::new("rules.xml"), xml).unwrap(),
    )
    .unwrap();
    let mut source = decode(suite["header_hex"].as_str().unwrap());
    for _ in 0..suite["lines"].as_u64().unwrap() {
        source.extend(decode(suite["line_hex"].as_str().unwrap()));
    }
    assert_eq!(
        suite["batches"].as_array().unwrap().len(),
        reference["results"].as_array().unwrap().len()
    );
    for (batch, expected) in suite["batches"]
        .as_array()
        .unwrap()
        .iter()
        .zip(reference["results"].as_array().unwrap())
    {
        assert_eq!(batch["id"], expected["id"]);
        let mut files = batch["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                (
                    f["name"].as_str().unwrap().to_string(),
                    decode(f["source_hex"].as_str().unwrap()),
                )
            })
            .collect::<Vec<_>>();
        for index in 1..=batch["repeated_files"].as_u64().unwrap() {
            files.push((format!("sample-{index:03}.php"), source.clone()));
        }
        let analyses = files
            .iter()
            .map(|(_, source)| check(&config, source).unwrap())
            .collect::<Vec<_>>();
        let entries = files
            .iter()
            .zip(&analyses)
            .map(|((name, _), a)| (name.as_str(), a))
            .collect::<Vec<_>>();
        let report = json_report(&entries).unwrap();
        let decoded: Value = serde_json::from_slice(&report).unwrap();
        assert_eq!(decoded["totals"], expected["totals"]);
        assert_eq!(
            decoded["files"].as_object().unwrap().len() as u64,
            expected["files"].as_u64().unwrap()
        );
        let normalized = if cfg!(windows) {
            [report.strip_suffix(b"\r\n").unwrap(), b"\n"].concat()
        } else {
            report
        };
        assert_eq!(
            format!("{:x}", Sha256::digest(normalized)),
            expected["report_sha256"]
        );
        let code = analyses.iter().fold(0, |code, a| code | a.exit_code());
        assert_eq!(u64::from(code), expected["exit_code"].as_u64().unwrap());
    }
}

/// Empty batches and duplicate file labels must not produce misleading reports.
#[test]
fn invalid_report_sets_fail_without_output() {
    let empty = comb_engine::Analysis {
        messages: Vec::new(),
        eol_metric: None,
    };
    assert!(json_report(&[]).is_err());
    assert!(json_report(&[("same.php", &empty), ("same.php", &empty)]).is_err());
}
