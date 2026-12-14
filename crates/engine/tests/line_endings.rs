use comb_engine::{Configuration, check};
use serde_json::{Value, json};
use std::path::Path;

/// Decode source and report byte fields without executing fixture PHP.
fn decode(value: &Value) -> Vec<u8> {
    value
        .as_str()
        .unwrap()
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}

/// Compare real rule/File/report output, default exit bits and recorded metrics.
#[test]
fn native_rule_matches_actual_file_pipeline_reference() {
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/engine/line-endings-reference.json"
    ))
    .unwrap();
    for case in reference["cases"].as_array().unwrap() {
        let xml = decode(&case["ruleset_xml_hex"]);
        let config = Configuration::from_document(
            comb_config::ruleset::parse(Path::new("ruleset.xml"), &xml).unwrap(),
        )
        .unwrap();
        let analysis = check(&config, &decode(&case["source_hex"]))
            .unwrap_or_else(|e| panic!("{}: {e}", case["id"]));
        let expected = decode(&case["json_hex"]);
        let filename = if case["id"] == "empty-stdin" {
            "STDIN"
        } else {
            "input.php"
        };
        let expected = if cfg!(windows) {
            [expected.strip_suffix(b"\n").unwrap(), b"\r\n"].concat()
        } else {
            expected
        };
        assert_eq!(
            analysis.json_report(filename).unwrap(),
            expected,
            "{}",
            case["id"]
        );
        assert_eq!(
            json!(analysis.exit_code()),
            case["exit_code"],
            "{}",
            case["id"]
        );
        let metrics = analysis
            .eol_metric
            .as_ref()
            .map_or(json!([]), |value| json!({"EOL char":{"values":{value:1}}}));
        assert_eq!(metrics, case["metrics"], "{}", case["id"]);
    }
}

/// Unsupported XML/rules/properties and source contexts must return no partial results.
#[test]
fn incomplete_execution_contexts_fail_closed() {
    for xml in [
        r#"<ruleset/>"#,
        r#"<ruleset><rule ref="Generic.Files.Other"/></ruleset>"#,
        r#"<ruleset><rule ref="Generic.Files.LineEndings"><severity>2</severity></rule></ruleset>"#,
        r#"<ruleset><config name="encoding" value="ascii"/><rule ref="Generic.Files.LineEndings"/></ruleset>"#,
        r#"<ruleset><rule ref="Generic.Files.LineEndings"><properties><property name="bad" value="x"/></properties></rule></ruleset>"#,
        r#"<ruleset><rule ref="Generic.Files.LineEndings"><properties><property name="eolChar" type="array"/></properties></rule></ruleset>"#,
    ] {
        let document = comb_config::ruleset::parse(Path::new("rules.xml"), xml.as_bytes()).unwrap();
        assert!(Configuration::from_document(document).is_err(), "{xml}");
    }
    let xml = br#"<ruleset><rule ref="Generic.Files.LineEndings"/></ruleset>"#;
    let config = Configuration::from_document(
        comb_config::ruleset::parse(Path::new("rules.xml"), xml).unwrap(),
    )
    .unwrap();
    assert!(check(&config, b"<?php \0").is_err());
    assert!(check(&config, b"<?php // phpcs:ignore").is_err());
    assert!(check(&config, b"phpcs_input_file: ignored.php\n<?php echo 1;").is_err());
}

/// Both unchanged upstream rule fixtures remain explicit mapping blockers.
#[test]
fn upstream_fixtures_are_retained_and_not_counted_as_native_parity() {
    let suite: Value =
        serde_json::from_slice(include_bytes!("../../../fixtures/engine/line-endings.json"))
            .unwrap();
    let xml = br#"<ruleset><rule ref="Generic.Files.LineEndings"/></ruleset>"#;
    let config = Configuration::from_document(
        comb_config::ruleset::parse(Path::new("rules.xml"), xml).unwrap(),
    )
    .unwrap();
    let mut rejected = 0;
    for case in suite["cases"].as_array().unwrap() {
        if case["native_outcome"] != "unsupported" {
            continue;
        }
        assert!(matches!(
            check(&config, &decode(&case["source_hex"])),
            Err(comb_engine::Error::Tokenizer(
                comb_tokenizer::phpcs::Error::Unsupported { .. }
            ))
        ));
        rejected += 1;
    }
    assert_eq!(rejected, 2);
}
