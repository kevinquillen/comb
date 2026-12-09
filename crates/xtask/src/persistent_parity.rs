use crate::{Error, Result, oracle};
use comb_config::persistent::Data;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

/// Trusted byte-data operations, not executable PHP fixture files.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    upstream_commit: String,
    cases: Vec<Case>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    initial: Vec<(String, String)>,
    operations: Vec<(String, Option<String>)>,
    short: bool,
    expected: Vec<(String, String)>,
}

/// Validate and decode hex without lossy source conversion or panics.
fn decode(value: &str) -> Result<Vec<u8>> {
    if !value.len().is_multiple_of(2)
        || value.len() > 16 * 1024 * 1024
        || !value.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(Error::Invalid("invalid persistent fixture hex".into()));
    }
    (0..value.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&value[i..i + 2], 16).map_err(|e| Error::Invalid(e.to_string()))
        })
        .collect()
}
fn hex(value: &[u8]) -> String {
    value.iter().map(|b| format!("{b:02x}")).collect()
}

/// Compare parser, ordered updates/deletions and exact serialized bytes with Config.
///
/// # Errors
/// Rejects invalid fixtures, oracle drift/failures and native mismatches.
pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked(
            "persistent data parity requires Linux Docker".into(),
        ));
    }
    let bytes = fs::read(root.join("fixtures/persistent-data/cases.json"))?;
    let suite: Suite = serde_json::from_slice(&bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    if suite.upstream_commit != lock["upstream"]["commit"] || suite.cases.is_empty() {
        return Err(Error::Invalid("invalid persistent suite pin".into()));
    }
    let mut ids = BTreeSet::new();
    for c in &suite.cases {
        if c.id.is_empty()
            || !c.id.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            || !ids.insert(&c.id)
        {
            return Err(Error::Invalid("invalid persistent case id".into()));
        }
        for (k, v) in c.initial.iter().chain(&c.expected) {
            decode(k)?;
            decode(v)?;
        }
        for (k, v) in &c.operations {
            decode(k)?;
            if let Some(v) = v {
                decode(v)?;
            }
        }
        let _ = c.short;
    }
    oracle::verify(root)?;
    let dir = oracle::artifacts(root, "parity-persistent-data")?;
    fs::write(dir.join("suite.json"), &bytes)?;
    fs::write(
        dir.join("context.json"),
        serde_json::to_vec_pretty(
            &json!({"upstream_lock":lock,"oracle_only":oracle_only,"scope":"Literal string-valued array data and byte-exact Config writer format; no file loading/writes, runtime protection, CLI or PHP execution by native code","suite_sha256":format!("{:x}",Sha256::digest(&bytes)),"adapter_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/persistent-data.php"))?)),"xtask_sha256":format!("{:x}",Sha256::digest(fs::read(std::env::current_exe()?)?))}),
        )?,
    )?;
    let capture = oracle::persistent_data(root, &dir.join("oracle"))?;
    if capture.exit_code != Some(0)
        || capture.timed_out
        || !fs::read(dir.join("oracle/stderr.bin"))?.is_empty()
    {
        return Err(Error::Blocked(format!(
            "persistent oracle failed; artifacts: {}",
            dir.display()
        )));
    }
    let observed: Vec<Value> = serde_json::from_slice(&fs::read(dir.join("oracle/stdout.bin"))?)?;
    if observed.len() != suite.cases.len() {
        return Err(Error::Blocked("persistent oracle count differs".into()));
    }
    let mut results = Vec::new();
    let mut failures = 0;
    for (case, expected) in suite.cases.iter().zip(observed) {
        if expected["id"] != case.id || expected["entries"] != json!(case.expected) {
            return Err(Error::Blocked(
                "persistent oracle disagrees with reviewed expectations".into(),
            ));
        }
        if oracle_only {
            continue;
        }
        let input = decode(
            expected["input_hex"]
                .as_str()
                .ok_or_else(|| Error::Invalid("missing literal input".into()))?,
        )?;
        let actual = (|| -> Result<Value> {
            let mut data = Data::parse(&input).map_err(|e|Error::Invalid(e.to_string()))?;
            for (k,v) in &case.operations { data.set(&decode(k)?,v.as_ref().map(|v|decode(v)).transpose()?.as_deref()).map_err(|e|Error::Invalid(e.to_string()))?; }
            let encoded = data.encode().map_err(|e|Error::Invalid(e.to_string()))?;
            if Data::parse(&encoded).map_err(|e|Error::Invalid(e.to_string()))? != data { return Err(Error::Invalid("persistent roundtrip mismatch".into())); }
            Ok(json!({"entries":data.entries().iter().map(|(k,v)|(hex(k),hex(v))).collect::<Vec<_>>(),"encoded_hex":hex(&encoded)}))
        })().unwrap_or_else(|e|json!({"error":e.to_string()}));
        let mismatch = actual["entries"] != expected["entries"]
            || actual["encoded_hex"] != expected["encoded_hex"];
        failures += usize::from(mismatch);
        results.push(json!({"id":case.id,"mismatch":mismatch,"actual":actual}));
    }
    fs::write(
        dir.join("summary.json"),
        serde_json::to_vec_pretty(
            &json!({"oracle_only":oracle_only,"oracle_cases":suite.cases.len(),"native_comparisons":results.len(),"failures":failures,"results":results}),
        )?,
    )?;
    println!(
        "Persistent data: {} oracle cases, {} native comparisons, {failures} mismatches; artifacts: {}",
        suite.cases.len(),
        results.len(),
        dir.display()
    );
    if failures != 0 {
        return Err(Error::Blocked("persistent data mismatches".into()));
    }
    Ok(())
}
