use crate::{Error, Result, oracle};
use comb_config::ruleset::{Mode, includes, standards};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path},
};

/// Original XML layouts and inert sniff filenames; executable contents are forbidden.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    upstream_commit: String,
    cases: Vec<Case>,
}

/// Disposable files rooted at one case; references are read from those XML bytes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    files: BTreeMap<String, String>,
    #[serde(default)]
    installed_paths: Vec<String>,
    #[serde(default)]
    initial_paths: Option<String>,
    #[serde(default)]
    selected_standards: Option<Vec<String>>,
    #[serde(default)]
    runtime_config: Vec<(String, String)>,
    #[serde(default)]
    initial_value: Option<String>,
    sniffs: Vec<String>,
    #[serde(default)]
    expect_error: bool,
    expected_error_count: Option<usize>,
}

/// Reject unsafe output names and filesystem paths before starting Docker.
fn validate(suite: &Suite) -> Result<()> {
    let mut ids = BTreeSet::new();
    for case in &suite.cases {
        if case.id.is_empty()
            || !case.id.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            || !ids.insert(&case.id)
            || !case.files.contains_key("root.xml")
            || case
                .expected_error_count
                .is_some_and(|count| !case.expect_error || !(2..=100).contains(&count))
            || case
                .selected_standards
                .as_ref()
                .is_some_and(|s| s.is_empty())
            || case
                .runtime_config
                .iter()
                .any(|(key, _)| !matches!(key.as_str(), "fixture_value" | "installed_paths"))
        {
            return Err(Error::Invalid("invalid include case".into()));
        }
        for path in &case.installed_paths {
            if path.is_empty()
                || path.contains(['\\', ':', '\0', ','])
                || !Path::new(path)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_)))
            {
                return Err(Error::Invalid("unsafe installed root".into()));
            }
        }
        for path in &case.sniffs {
            if !path.ends_with("Sniff.php")
                || path.contains(['\\', ':', '\0'])
                || !Path::new(path)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_)))
            {
                return Err(Error::Invalid("unsafe plan sniff fixture".into()));
            }
        }
        for path in case.files.keys() {
            if path.is_empty()
                || path.contains(['\\', ':', '\0'])
                || !(path.to_ascii_lowercase().ends_with(".xml")
                    || path.to_ascii_lowercase().ends_with(".xml.dist"))
                || !Path::new(path)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_)))
            {
                return Err(Error::Invalid("unsafe include fixture path".into()));
            }
        }
    }
    Ok(())
}

/// Compare actual processRuleset planning with inert sniff files and no registration.
///
/// This scoped library suite does not establish sniff or CLI diagnostic parity.
///
/// # Errors
///
/// Rejects unsafe fixture paths, pin drift, failed oracle runs, and mismatches.
pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked(
            "include parity requires Linux Docker".into(),
        ));
    }
    let bytes = fs::read(root.join("fixtures/ruleset-plan/cases.json"))?;
    let suite: Suite = serde_json::from_slice(&bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    if suite.upstream_commit != lock["upstream"]["commit"] || suite.cases.is_empty() {
        return Err(Error::Invalid("invalid include suite pin or cases".into()));
    }
    validate(&suite)?;
    oracle::verify(root)?;
    let directory = oracle::artifacts(root, "parity-ruleset-plan")?;
    let workspace = directory.join("workspace");
    for case in &suite.cases {
        for (path, source) in &case.files {
            let file = workspace.join(&case.id).join(path);
            fs::create_dir_all(
                file.parent()
                    .ok_or_else(|| Error::Invalid("missing fixture parent".into()))?,
            )?;
            let base = workspace.join(&case.id);
            let relative = format!(
                "../../{}",
                base.strip_prefix(root)
                    .map_err(|e| Error::Invalid(e.to_string()))?
                    .display()
            );
            let source = source
                .replace("@CASE@", &base.to_string_lossy())
                .replace("@REL@", &relative);
            fs::write(file, source)?;
        }
    }
    for case in &suite.cases {
        for path in &case.sniffs {
            let path = workspace.join(&case.id).join(path);
            fs::create_dir_all(
                path.parent()
                    .ok_or_else(|| Error::Invalid("missing sniff parent".into()))?,
            )?;
            fs::write(path, b"INERT_PLAN_FIXTURE\n")?;
        }
    }
    let original_files = crate::parity::files(&workspace)?;
    fs::write(
        directory.join("context.json"),
        serde_json::to_vec_pretty(&json!({
            "selected_adapter_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/selected-rulesets.php"))?)),
            "scope":"Filesystem plan with raw file-pattern settings, exclusions, arguments, properties and overrides; no regex compilation, path matching, native diagnostics or property binding",
            "upstream_lock":lock,"oracle_only":oracle_only,
            "suite_sha256":format!("{:x}",Sha256::digest(&bytes)),
            "xtask_sha256":format!("{:x}",Sha256::digest(fs::read(std::env::current_exe()?)?)),
            "adapter_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/ruleset-plan.php"))?)),
        }))?,
    )?;
    fs::write(directory.join("suite.json"), &bytes)?;
    let mut failures = 0;
    let mut results = Vec::new();
    for (tool, mode) in [("phpcs", Mode::Check), ("phpcbf", Mode::Fix)] {
        let path = directory.join(tool);
        let capture = oracle::ruleset_plan(root, &workspace, tool, &path)?;
        if capture.exit_code != Some(0)
            || capture.timed_out
            || !fs::read(path.join("stderr.bin"))?.is_empty()
        {
            return Err(Error::Blocked(format!(
                "include oracle failed; artifacts: {}",
                directory.display()
            )));
        }
        let expected: Vec<Value> = serde_json::from_slice(&fs::read(path.join("stdout.bin"))?)?;
        if expected.len() != suite.cases.len() {
            return Err(Error::Blocked("oracle include case count differs".into()));
        }
        for (case, mut expected) in suite.cases.iter().zip(expected) {
            if expected["id"] != case.id {
                return Err(Error::Blocked("oracle include identity differs".into()));
            }
            if oracle_only {
                continue;
            }
            expected
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("invalid plan observation".into()))?
                .remove("raw_error");
            let base = workspace.join(&case.id).canonicalize()?;
            let relative = format!(
                "../../{}",
                base.strip_prefix(root)
                    .map_err(|e| Error::Invalid(e.to_string()))?
                    .display()
            );
            let initial = case
                .initial_paths
                .clone()
                .or_else(|| {
                    (!case.installed_paths.is_empty()).then(|| {
                        case.installed_paths
                            .iter()
                            .map(|p| base.join(p).to_string_lossy().into_owned())
                            .collect::<Vec<_>>()
                            .join(",")
                    })
                })
                .map(|s| {
                    s.replace("@CASE@", &base.to_string_lossy())
                        .replace("@REL@", &relative)
                });
            let installation = root.join(".upstream/PHP_CodeSniffer");
            let mut data = comb_config::persistent::Data::default();
            if let Some(paths) = &initial {
                data.set(b"installed_paths", Some(paths.as_bytes()))
                    .map_err(|e| Error::Invalid(e.to_string()))?;
            }
            if let Some(value) = &case.initial_value {
                data.set(b"fixture_value", Some(value.as_bytes()))
                    .map_err(|e| Error::Invalid(e.to_string()))?;
            }
            let mut runtime = comb_config::persistent::Runtime::new(data);
            for (key, value) in &case.runtime_config {
                let value = value.replace("@CASE@", &base.to_string_lossy());
                runtime
                    .set_runtime(key.as_bytes(), value.as_bytes())
                    .map_err(|e| Error::Invalid(e.to_string()))?;
            }
            let planned = if let Some(standards) = &case.selected_standards {
                let standards = standards
                    .iter()
                    .map(|v| v.replace("@CASE@", &base.to_string_lossy()).into_bytes())
                    .collect::<Vec<_>>();
                includes::plan_selected(&standards, mode, &installation, &base, &runtime)
                    .map(|selected| (selected.plan, Some(selected.name)))
            } else {
                includes::plan_with_runtime(
                    &base.join("root.xml"),
                    mode,
                    &installation,
                    &base,
                    &runtime,
                )
                .map(|plan| (plan, None))
            };
            let actual = match planned {
                Ok((plan, name)) => {
                    let normalize = |p: &Path| {
                        p.to_string_lossy()
                            .replace(&base.to_string_lossy().to_string(), "@CASE@")
                            .replace(&workspace.to_string_lossy().to_string(), "@WORKSPACE@")
                    };
                    let files = plan.sniffs.iter().map(|p| normalize(p)).collect::<Vec<_>>();
                    let history = plan
                        .history
                        .iter()
                        .map(|p| normalize(p))
                        .collect::<Vec<_>>();
                    let rules = plan.rules.iter().map(|r| json!({"reference":String::from_utf8_lossy(&r.reference),"depth":r.depth})).collect::<Vec<_>>();
                    let arguments = plan.arguments.iter().map(|batch| json!({"cwd":normalize(&batch.cwd),"depth":batch.depth,"argv_hex":batch.arguments.iter().map(|arg| arg.token.iter().map(|byte|format!("{byte:02x}")).collect::<String>()).collect::<Vec<_>>()})).collect::<Vec<_>>();
                    let resolution = plan.resolution;
                    let paths = resolution
                        .documents
                        .iter()
                        .map(|doc| {
                            doc.path
                                .strip_prefix(&base)
                                .map(|p| p.to_string_lossy().into_owned())
                                .map_err(|e| Error::Invalid(e.to_string()))
                        })
                        .collect::<Result<Vec<_>>>()?;
                    let value = plan
                        .runtime
                        .data()
                        .get(b"fixture_value")
                        .map(|v| std::str::from_utf8(v).map_err(|e| Error::Invalid(e.to_string())))
                        .transpose()?;
                    let setting = plan
                        .runtime
                        .data()
                        .get(b"installed_paths")
                        .map(|v| std::str::from_utf8(v).map_err(|e| Error::Invalid(e.to_string())))
                        .transpose()?;
                    let roots = standards::installed_paths(&installation, setting)
                        .map_err(|e| Error::Invalid(e.to_string()))?;
                    let roots = roots
                        .iter()
                        .map(|p| {
                            p.to_string_lossy()
                                .replace(&base.to_string_lossy().to_string(), "@CASE@")
                                .replace(&installation.to_string_lossy().to_string(), "@INSTALL@")
                        })
                        .collect::<Vec<_>>();
                    let mut value = json!({"id":case.id,"paths":paths,"value":value,"roots":roots,"files":files,"history":history,"rules":rules,"arguments":arguments,"properties":property_snapshot(&plan.rule_settings),"overrides":override_snapshot(&plan.rule_settings),"patterns":pattern_snapshot(&plan.rule_settings.patterns)});
                    if let Some(name) = name {
                        value["name_hex"] =
                            json!(name.iter().map(|b| format!("{b:02x}")).collect::<String>());
                    }
                    value
                }
                Err(error) => json!({"id":case.id,"error":error.to_string()}),
            };
            if case.expect_error != expected.get("error").is_some() {
                return Err(Error::Blocked(
                    "oracle property error expectation differs".into(),
                ));
            }
            let mismatch = actual != expected;
            failures += usize::from(mismatch);
            results.push(json!({"id":format!("ruleset-plan/{tool}/{}",case.id),"mismatch":mismatch,"actual":actual}));
        }
    }
    if original_files != crate::parity::files(&workspace)? {
        return Err(Error::Blocked(
            "include resolution mutated its fixtures".into(),
        ));
    }
    fs::write(
        directory.join("summary.json"),
        serde_json::to_vec_pretty(&json!({
            "oracle_only":oracle_only,"oracle_cases":suite.cases.len()*2,"native_comparisons":results.len(),"failures":failures,"results":results,
        }))?,
    )?;
    println!(
        "Ruleset plan: {} oracle cases, {} native comparisons, {failures} mismatches; artifacts: {}",
        suite.cases.len() * 2,
        results.len(),
        directory.display()
    );
    if failures != 0 {
        return Err(Error::Blocked("ruleset plan mismatches".into()));
    }
    Ok(())
}

/// Explicit tags preserve PHP key identity and insertion order in JSON.
fn property_snapshot(table: &comb_config::ruleset::properties::Table) -> Value {
    use comb_config::ruleset::properties::{Key, Scope, Value as PropertyValue};
    fn key(key: &Key) -> Value {
        match key {
            Key::Integer(i) => json!({"integer":i}),
            Key::Bytes(b) => json!({"bytes":hex(b)}),
        }
    }
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn value(v: &PropertyValue) -> Value {
        match v {
            PropertyValue::Null => json!({"null":true}),
            PropertyValue::Boolean(b) => json!({"boolean":b}),
            PropertyValue::Bytes(b) => json!({"bytes":hex(b)}),
            PropertyValue::Array(a) => {
                json!({"array":a.entries().iter().map(|(k,v)|json!({"key":key(k),"value":value(v)})).collect::<Vec<_>>()})
            }
        }
    }
    json!(table.targets.iter().filter(|target| !target.properties.is_empty()).map(|target| json!({"code":key(&target.code),"properties":target.properties.iter().map(|p|json!({"name":key(&p.name),"value":value(&p.value),"scope":match p.scope {Scope::Sniff=>"sniff",Scope::Standard=>"standard"},"extend":p.extend})).collect::<Vec<_>>()})).collect::<Vec<_>>())
}

/// Compare override presence and raw message bytes independently of JSON strings.
fn override_snapshot(table: &comb_config::ruleset::rules::Table) -> Value {
    use comb_config::ruleset::{properties::Key, rules::MessageType};
    json!(table.targets.iter().filter(|t| t.severity.is_some() || t.message_type.is_some() || t.message.is_some()).map(|t| {
        let code = match &t.code {
            Key::Integer(i) => json!({"integer":i}),
            Key::Bytes(b) => json!({"bytes":b.iter().map(|b|format!("{b:02x}")).collect::<String>()}),
        };
        json!({"code":code,"severity":t.severity.as_ref().map(|v|v.value),"type":t.message_type.as_ref().map(|v| match v.value {MessageType::Error=>"error",MessageType::Warning=>"warning"}),"message_hex":t.message.as_ref().map(|v|v.value.iter().map(|b|format!("{b:02x}")).collect::<String>())})
    }).collect::<Vec<_>>())
}

/// Preserve the mixed scalar/array shape of the actual public pattern getters.
fn pattern_snapshot(table: &comb_config::ruleset::patterns::Table) -> Value {
    use comb_config::ruleset::{
        patterns::{Entry, Value as PatternValue},
        properties::Key,
    };
    fn key(key: &Key) -> Value {
        match key {
            Key::Integer(i) => json!({"integer":i}),
            Key::Bytes(b) => json!({"bytes":hex(b)}),
        }
    }
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn entries(entries: &[Entry]) -> Value {
        json!(entries.iter().map(|entry|json!({"key":key(&entry.key),"value":match &entry.value {
            PatternValue::Global(kind)=>json!({"global":hex(&kind.value)}),
            PatternValue::Rule(patterns)=>json!({"rule":patterns.iter().map(|p|json!({"key":key(&p.key),"type_hex":hex(&p.kind)})).collect::<Vec<_>>()})
        }})).collect::<Vec<_>>())
    }
    json!({"ignore":entries(&table.ignore),"include":entries(&table.include)})
}

#[cfg(test)]
mod tests {
    use super::{Suite, validate};
    #[test]
    fn unsafe_fixture_paths_and_duplicate_ids_are_rejected() {
        let mut suite: Suite =
            serde_json::from_slice(include_bytes!("../../../fixtures/ruleset-plan/cases.json"))
                .unwrap();
        assert!(validate(&suite).is_ok());
        suite.cases[0]
            .files
            .insert("../outside.xml".into(), "<ruleset/>".into());
        assert!(validate(&suite).is_err());
        suite.cases[0].files.remove("../outside.xml");
        suite.cases[0].installed_paths.push("../outside".into());
        assert!(validate(&suite).is_err());
        suite.cases[0].installed_paths.clear();
        suite.cases[1].id = suite.cases[0].id.clone();
        assert!(validate(&suite).is_err());
    }
}
