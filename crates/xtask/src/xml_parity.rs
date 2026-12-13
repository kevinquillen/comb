use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path};

use comb_config::ruleset::{self, Directive, ErrorKind, Mode, PropertyForm, SettingName};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{Error, Result, oracle};

/// Explicit XML input-boundary scope, independently verified against the pin.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    schema_version: u32,
    upstream_commit: String,
    scope: String,
    cases: Vec<Case>,
}

/// Original XML, an unchanged pinned test fixture, or retained bundled standard XML.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    path: String,
    xml: Option<String>,
    upstream_fixture: Option<String>,
    bundled_standard: Option<String>,
    expected_valid: bool,
}

/// Keep fixture imports and origin paths local; references *inside* XML stay raw.
fn relative(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', '\0', ':'])
        && Path::new(path)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

/// Reject unsafe/ambiguous definitions before oracle access or fixture imports.
fn validate(suite: &Suite, commit: &str) -> Result<()> {
    if suite.schema_version != 1 || suite.upstream_commit != commit || suite.cases.is_empty() {
        return Err(Error::Invalid("invalid XML model suite identity".into()));
    }
    let mut ids = BTreeSet::new();
    for case in &suite.cases {
        if case.id.is_empty()
            || !case
                .id
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            || !ids.insert(&case.id)
            || !relative(&case.path)
            || usize::from(case.xml.is_some())
                + usize::from(case.upstream_fixture.is_some())
                + usize::from(case.bundled_standard.is_some())
                != 1
            || case
                .bundled_standard
                .as_ref()
                .is_some_and(|name| crate::dev_catalog::xml(name).is_none())
            || case.upstream_fixture.as_ref().is_some_and(|path| {
                !relative(path)
                    || !Path::new(path).starts_with("tests/Core/Ruleset")
                    || !path.ends_with(".xml")
            })
        {
            return Err(Error::Invalid(
                "invalid XML model case ID, path, or input source".into(),
            ));
        }
    }
    Ok(())
}

/// Serialize only the explicitly observed input contract, not native source spans.
fn projection(node: &Directive, mode: Mode) -> Result<Value> {
    let text = |bytes: &[u8]| {
        String::from_utf8(bytes.to_vec()).map_err(|error| Error::Invalid(error.to_string()))
    };
    let settings = node
        .settings
        .iter()
        .filter(|setting| {
            !matches!(
                setting.name,
                SettingName::SchemaNamespace | SettingName::SchemaLocation
            )
        })
        .map(|setting| {
            Ok(json!([
                setting.name.xml_name(),
                text(&setting.value.decoded)?
            ]))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({
        "kind":node.kind.xml_name(), "settings":settings, "text":text(&node.text.decoded)?,
        "applies":node.applies_to(mode),
        "property_form":node.property_form().map(|form| match form {PropertyForm::Array=>"array",PropertyForm::Scalar=>"scalar"}),
        "children":node.semantic_children().map(|child| projection(child, mode)).collect::<Result<Vec<_>>>()?,
    }))
}

/// Compare ordered XML input observations; this never invokes the native CLI.
///
/// The oracle parses the same expanded fixture bytes, then invokes only the
/// pinned mode predicate on an unconstructed Ruleset instance. Malformed XML
/// comparisons assert rejection only. Schema metadata is retained by Rust but
/// excluded from both structural observations. No XML CLI error-message,
/// property coercion, include resolution, or analysis parity is claimed.
///
/// # Errors
///
/// Fails for unsafe fixtures, pin drift, unexpected oracle validation/status,
/// capture errors, or native structural/acceptance mismatches. Raw evidence is
/// written only to ignored artifact storage; tracked summaries are never updated.
pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked(
            "live XML model parity requires Linux Docker".into(),
        ));
    }
    let bytes = fs::read(root.join("fixtures/xml-model/cases.json"))?;
    let suite: Suite = serde_json::from_slice(&bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    validate(
        &suite,
        lock["upstream"]["commit"]
            .as_str()
            .ok_or_else(|| Error::Invalid("missing oracle pin".into()))?,
    )?;
    if suite
        .cases
        .iter()
        .any(|case| case.bundled_standard.is_some())
    {
        crate::dev_catalog::validate(root)?;
    }
    oracle::verify(root)?;
    let directory = oracle::artifacts(root, "parity-xml-model")?;
    let mut inputs = Vec::new();
    let mut hashes = BTreeMap::new();
    for case in &suite.cases {
        let xml = match (&case.xml, &case.upstream_fixture, &case.bundled_standard) {
            (Some(xml), None, None) => xml.clone(),
            (None, Some(path), None) => {
                fs::read_to_string(root.join(".upstream/PHP_CodeSniffer").join(path))?
            }
            (None, None, Some(name)) => String::from_utf8(
                crate::dev_catalog::xml(name)
                    .ok_or_else(|| Error::Invalid("unknown bundled standard".into()))?
                    .to_vec(),
            )
            .map_err(|error| Error::Invalid(error.to_string()))?,
            _ => return Err(Error::Invalid("ambiguous XML input".into())),
        };
        hashes.insert(&case.id, format!("{:x}", Sha256::digest(xml.as_bytes())));
        inputs.push(json!({"id":case.id,"xml":xml}));
    }
    let input = directory.join("inputs.json");
    fs::write(&input, serde_json::to_vec_pretty(&inputs)?)?;
    fs::write(
        directory.join("context.json"),
        serde_json::to_vec_pretty(&json!({
            "scope":suite.scope,"suite_sha256":format!("{:x}",Sha256::digest(&bytes)),"input_sha256":hashes,
            "upstream_lock":lock,"oracle_only":oracle_only,
            "oracle_adapter_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/xml-model.php"))?)),
            "xtask_sha256":format!("{:x}",Sha256::digest(fs::read(std::env::current_exe()?)?)),
        }))?,
    )?;
    let mut results = Vec::new();
    let mut failures = 0;
    for (tool, mode) in [("phpcs", Mode::Check), ("phpcbf", Mode::Fix)] {
        let oracle_path = directory.join(tool).join("oracle");
        let capture = oracle::xml_model(root, &input, tool, &oracle_path)?;
        if capture.exit_code != Some(0)
            || capture.timed_out
            || !fs::read(oracle_path.join("stderr.bin"))?.is_empty()
        {
            return Err(Error::Blocked(format!(
                "XML oracle failed; artifacts: {}",
                directory.display()
            )));
        }
        let expected: Vec<Value> =
            serde_json::from_slice(&fs::read(oracle_path.join("stdout.bin"))?)?;
        if expected.len() != suite.cases.len() {
            return Err(Error::Blocked("XML oracle case count differs".into()));
        }
        let mut actuals = Vec::new();
        for ((case, input), expected) in suite.cases.iter().zip(&inputs).zip(expected) {
            if expected["id"] != case.id
                || expected["status"]
                    != if case.expected_valid {
                        "parsed"
                    } else {
                        "invalid"
                    }
            {
                return Err(Error::Blocked(format!(
                    "XML oracle disagrees with case {}; artifacts: {}",
                    case.id,
                    directory.display()
                )));
            }
            if oracle_only {
                continue;
            }
            let xml = input["xml"]
                .as_str()
                .ok_or_else(|| Error::Invalid("missing XML input".into()))?;
            let actual = match ruleset::parse(Path::new(&case.path), xml.as_bytes()) {
                Ok(document) => {
                    json!({"id":case.id,"status":"parsed","document":projection(&document.root,mode)?})
                }
                Err(error) => {
                    json!({"id":case.id,"status": match error.kind { ErrorKind::Malformed=>"invalid", ErrorKind::Unsupported=>"unsupported",ErrorKind::ResourceLimit=>"limit" }})
                }
            };
            let mismatch = actual != expected;
            failures += usize::from(mismatch);
            actuals.push(actual);
            results.push(json!({"id":format!("xml-model/{tool}/{}",case.id),"mismatch":mismatch}));
        }
        if !oracle_only {
            fs::write(
                directory.join(tool).join("native.json"),
                serde_json::to_vec_pretty(&actuals)?,
            )?;
        }
    }
    fs::write(
        directory.join("summary.json"),
        serde_json::to_vec_pretty(&json!({
            "suite":"xml-model","oracle_only":oracle_only,"oracle_cases":suite.cases.len()*2,
            "native_comparisons":results.len(),"failures":failures,"results":results,
        }))?,
    )?;
    println!(
        "XML model: {} oracle cases, {} native comparisons, {failures} mismatches; artifacts: {}",
        suite.cases.len() * 2,
        results.len(),
        directory.display()
    );
    if failures != 0 {
        return Err(Error::Blocked("XML model parity has mismatches".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Suite, validate};

    #[test]
    fn suite_cannot_import_outside_the_pinned_fixtures() {
        let mut suite: Suite =
            serde_json::from_slice(include_bytes!("../../../fixtures/xml-model/cases.json"))
                .unwrap();
        let pin = suite.upstream_commit.clone();
        assert!(validate(&suite, &pin).is_ok());
        assert!(validate(&suite, "different pin").is_err());
        let bundled = suite
            .cases
            .iter_mut()
            .find(|case| case.bundled_standard.is_some())
            .unwrap();
        bundled.bundled_standard = Some("../outside".into());
        assert!(validate(&suite, &pin).is_err());
        let bundled = suite
            .cases
            .iter_mut()
            .find(|case| case.bundled_standard.is_some())
            .unwrap();
        bundled.bundled_standard = Some("PSR12".into());
        bundled.xml = Some("<ruleset/>".into());
        assert!(validate(&suite, &pin).is_err());
        let bundled = suite
            .cases
            .iter_mut()
            .find(|case| case.bundled_standard.is_some())
            .unwrap();
        bundled.xml = None;
        assert!(validate(&suite, &pin).is_ok());
        suite.cases[0].xml = None;
        suite.cases[0].upstream_fixture = Some("tests/Core/Ruleset/../../outside.xml".into());
        assert!(validate(&suite, &pin).is_err());
    }
}
