use crate::{Error, Result, oracle};
use comb_config::ruleset::{
    Mode, includes,
    settings::{self, ExtensionKey, ReportWidth, Settings},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path},
};

/// Controlled Config requests; filesystem contents are generated inert bytes/XML.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    upstream_commit: String,
    cases: Vec<Case>,
}

/// One clean CLI initialization followed by explicit batches or plain XML includes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    cli: Vec<String>,
    #[serde(default)]
    stdin_hex: Option<String>,
    #[serde(default)]
    initial_config: Option<Vec<(String, String)>>,
    #[serde(default)]
    selection_state: bool,
    #[serde(default)]
    sniff_state: bool,
    #[serde(default)]
    passive_state: bool,
    #[serde(default)]
    report_state: bool,
    #[serde(default)]
    generator_state: bool,
    #[serde(default)]
    action_state: bool,
    #[serde(default)]
    filter_state: bool,
    #[serde(default)]
    bootstrap_state: bool,
    #[serde(default)]
    constructor: bool,
    #[serde(default)]
    load_selected: bool,
    #[serde(default)]
    cwd: String,
    #[serde(default)]
    runtime_config: Vec<(String, String)>,
    batches: Vec<Batch>,
    files: Vec<String>,
    #[serde(default)]
    file_lists: BTreeMap<String, String>,
    directories: Vec<String>,
    xml: BTreeMap<String, String>,
}

/// A late Config call with an explicit fixture-relative working directory.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    cwd: String,
    args: Vec<String>,
}

/// Refuse generated file paths outside the disposable case before any write.
fn safe(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', ':', '\0'])
        && Path::new(path)
            .components()
            .all(|p| matches!(p, Component::Normal(_)))
}

/// Validate fixture layout independently of the PHP option preflight.
fn validate(suite: &Suite) -> Result<()> {
    let mut ids = BTreeSet::new();
    for c in &suite.cases {
        if (c.sniff_state && !c.selection_state)
            || (c.load_selected && !c.constructor)
            || (!c.cwd.is_empty() && (!c.constructor || !safe(&c.cwd)))
            || c.runtime_config
                .iter()
                .any(|(key, _)| key != "installed_paths")
            || (!c.runtime_config.is_empty() && c.xml.is_empty())
            || c.id.is_empty()
            || !c.id.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            || !ids.insert(&c.id)
            || c.stdin_hex.as_ref().is_some_and(|hex| {
                hex.len() % 2 != 0
                    || hex.len() > 16 * 1024 * 1024
                    || !hex.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
            || c.files.iter().chain(&c.directories).any(|p| !safe(p))
            || c.xml.keys().any(|p| !safe(p) || !p.ends_with(".xml"))
            || c.file_lists
                .keys()
                .any(|p| !safe(p) || !p.ends_with(".txt"))
            || c.batches.iter().any(|b| !b.cwd.is_empty() && !safe(&b.cwd))
            || (!c.xml.is_empty() && (!c.xml.contains_key("root.xml") || !c.batches.is_empty()))
        {
            return Err(Error::Invalid("unsafe settings fixture".into()));
        }
        let mut files = BTreeSet::new();
        if c.files
            .iter()
            .chain(c.xml.keys())
            .chain(c.file_lists.keys())
            .any(|p| !files.insert(p))
        {
            return Err(Error::Invalid("duplicate settings fixture path".into()));
        }
    }
    Ok(())
}

/// Hex encoding preserves raw extension key bytes across JSON observations.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Export only the supported effective settings; auto width stays symbolic.
fn state(s: &Settings, base: &Path) -> Value {
    let width = match s.report_width {
        ReportWidth::Auto => json!("auto"),
        ReportWidth::Columns(v) => json!(v),
    };
    let extensions = s
        .extensions
        .iter()
        .map(|key| match key {
            ExtensionKey::Integer(v) => json!({"integer":v}),
            ExtensionKey::Bytes(v) => json!({"bytes":hex(v)}),
        })
        .collect::<Vec<_>>();
    json!({"files":s.files.iter().map(|p|p.to_string_lossy().replace(&base.to_string_lossy().to_string(),"@CASE@")).collect::<Vec<_>>(),"stdin":s.stdin,"stdinPath":s.stdin_path.as_ref().map(|p|p.to_string_lossy().replace(&base.to_string_lossy().to_string(),"@CASE@")),"colors":s.colors,"cache":s.cache,"cacheFile":s.cache_file.as_ref().map(|p|p.to_string_lossy().replace(&base.to_string_lossy().to_string(),"@CASE@")),"reportWidth":width,"tabWidth":s.tab_width,"parallel":s.parallel,"errorSeverity":s.error_severity,"warningSeverity":s.warning_severity,"verbosity":s.verbosity,"showSources":s.show_sources,"showProgress":s.show_progress,"quiet":s.quiet,"recordErrors":s.record_errors,"local":s.local,"trackTime":s.track_time,"extensions":extensions})
}

/// Apply the public native APIs so XML integration and direct Config batches share code.
fn native(
    c: &Case,
    base: &Path,
    root: &Path,
    mode: Mode,
) -> std::result::Result<(Settings, Option<Value>), (u8, String)> {
    let tokens = |args: &[String]| {
        args.iter()
            .map(|arg| arg.replace("@CASE@", &base.to_string_lossy()).into_bytes())
            .collect::<Vec<_>>()
    };
    let cli = tokens(&c.cli);
    let initialized = initialize(c, &cli, base, root, mode)?;
    if c.load_selected {
        return comb_config::startup::load(
            &initialized,
            mode,
            &root.join(".upstream/PHP_CodeSniffer"),
            &base.join(&c.cwd),
        )
        .map(|loaded| {
            let registration = c.sniff_state.then(|| json!({"restrictionsHex":loaded.registration.restrictions.iter().map(|v|hex(v)).collect::<Vec<_>>(),"exclusionsHex":loaded.registration.exclusions.iter().map(|v|hex(v)).collect::<Vec<_>>()}));
            (loaded.settings, registration)
        })
        .map_err(|e| (16, e.to_string()));
    }
    let initial = initialized.settings;
    if !c.xml.is_empty() {
        let mut runtime = initialized.runtime;
        for (key, value) in &c.runtime_config {
            runtime
                .set_runtime(
                    key.as_bytes(),
                    value.replace("@CASE@", &base.to_string_lossy()).as_bytes(),
                )
                .map_err(|e| (16, e.to_string()))?;
        }
        let plan = includes::plan_with_runtime(
            &base.join("root.xml"),
            mode,
            &root.join(".upstream/PHP_CodeSniffer"),
            base,
            &runtime,
        )
        .map_err(|e| (16, e.to_string()))?;
        return settings::apply_plan_from(&plan, &initial)
            .map(|s| (s, None))
            .map_err(|e| (e.exit_code(), e.to_string()));
    }
    let mut state = initial;
    for batch in &c.batches {
        state = state
            .apply(&tokens(&batch.args), &base.join(&batch.cwd))
            .map_err(|e| (e.exit_code(), e.to_string()))?;
    }
    Ok((state, None))
}

/// Restore reviewed literal data with equivalent host/container fixture paths.
fn initial_data(
    c: &Case,
    base: &Path,
) -> std::result::Result<comb_config::persistent::Data, (u8, String)> {
    let mut data = comb_config::persistent::Data::default();
    for (key, value) in c.initial_config.iter().flatten() {
        data.set(
            key.as_bytes(),
            Some(value.replace("@CASE@", &base.to_string_lossy()).as_bytes()),
        )
        .map_err(|e| (16, e.to_string()))?;
    }
    Ok(data)
}

/// Apply CLI validation before constructor-time stdin, ahead of later XML/batches.
fn initialize(
    c: &Case,
    cli: &[Vec<u8>],
    base: &Path,
    root: &Path,
    mode: Mode,
) -> std::result::Result<comb_config::startup::Startup, (u8, String)> {
    let data = initial_data(c, base)?;
    let cwd = base.join(&c.cwd);
    let mut initialized = if c.constructor {
        comb_config::startup::initialize_in_mode(
            cli,
            &cwd,
            &root.join(".upstream/PHP_CodeSniffer"),
            &data,
            mode,
        )
        .map_err(|e| (16, e.to_string()))?
    } else {
        let paths = data
            .get(b"installed_paths")
            .map(std::str::from_utf8)
            .transpose()
            .map_err(|e| (16, e.to_string()))?;
        let roots = comb_config::ruleset::standards::installed_paths(
            &root.join(".upstream/PHP_CodeSniffer"),
            paths,
        )
        .map_err(|e| (16, e.to_string()))?;
        let roots = roots
            .into_iter()
            .map(|p| {
                if p.is_absolute() || p.as_os_str().is_empty() {
                    p
                } else {
                    base.join(p)
                }
            })
            .collect::<Vec<_>>();
        let names = comb_config::ruleset::standards::installed_names(&roots, false)
            .map_err(|e| (16, e.to_string()))?;
        let settings = Settings::restore_selection(&data, &names)
            .map_err(|e| (16, e.to_string()))?
            .with_mode(mode)
            .apply(cli, &cwd)
            .map_err(|e| (e.exit_code(), e.to_string()))?;
        comb_config::startup::Startup {
            settings,
            runtime: comb_config::persistent::Runtime::new(data),
            source: comb_config::discovery::Source::CommandLine,
        }
    };
    if c.stdin_hex.is_none() {
        return Ok(initialized);
    }
    #[cfg(unix)]
    {
        initialized.settings = initialized
            .settings
            .read_nonterminal_stdin(
                fs::File::open(base.join("stdin.bin")).map_err(|e| (16, e.to_string()))?,
            )
            .map_err(|e| (16, e.to_string()))?;
        Ok(initialized)
    }
    #[cfg(not(unix))]
    {
        Err((16, "live stdin parity requires Unix".into()))
    }
}

/// Compare supported Config values and first-line/exit-code validation outcomes.
///
/// Full usage text remains in raw oracle captures; it is not claimed as native CLI parity.
///
/// # Errors
///
/// Rejects unsafe fixture layouts, pin drift, failed oracle runs, mutations and mismatches.
pub fn run(root: &Path, oracle_only: bool) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked(
            "settings parity requires Linux Docker".into(),
        ));
    }
    let bytes = fs::read(root.join("fixtures/argument-settings/cases.json"))?;
    let suite: Suite = serde_json::from_slice(&bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    if suite.cases.is_empty() || suite.upstream_commit != lock["upstream"]["commit"] {
        return Err(Error::Invalid("invalid settings suite pin or cases".into()));
    }
    validate(&suite)?;
    oracle::verify(root)?;
    let directory = oracle::artifacts(root, "parity-argument-settings")?;
    let workspace = directory.join("workspace");
    let oracle_workspace = directory.join("oracle-workspace");
    for (workspace, in_container) in [(&workspace, false), (&oracle_workspace, true)] {
        for c in &suite.cases {
            let base = workspace.join(&c.id);
            fs::create_dir_all(&base)?;
            let target_base = if in_container {
                format!(
                    "/work/{}",
                    base.strip_prefix(root)
                        .map_err(|e| Error::Invalid(e.to_string()))?
                        .display()
                )
            } else {
                base.to_string_lossy().into_owned()
            };
            for path in c
                .directories
                .iter()
                .map(String::as_str)
                .chain(c.batches.iter().map(|b| b.cwd.as_str()))
            {
                fs::create_dir_all(base.join(path))?;
            }
            for name in &c.files {
                let path = base.join(name);
                fs::create_dir_all(
                    path.parent()
                        .ok_or_else(|| Error::Invalid("missing fixture parent".into()))?,
                )?;
                fs::write(path, b"INERT_SETTINGS_FIXTURE\n")?;
            }
            for (name, contents) in &c.file_lists {
                let path = base.join(name);
                fs::create_dir_all(
                    path.parent()
                        .ok_or_else(|| Error::Invalid("missing list parent".into()))?,
                )?;
                fs::write(path, contents.replace("@CASE@", &target_base))?;
            }
            if let Some(hex) = &c.stdin_hex {
                let bytes = (0..hex.len())
                    .step_by(2)
                    .map(|at| {
                        u8::from_str_radix(&hex[at..at + 2], 16)
                            .map_err(|e| Error::Invalid(e.to_string()))
                    })
                    .collect::<Result<Vec<_>>>()?;
                fs::write(base.join("stdin.bin"), bytes)?;
            }
            for (name, source) in &c.xml {
                let path = base.join(name);
                fs::create_dir_all(
                    path.parent()
                        .ok_or_else(|| Error::Invalid("missing XML parent".into()))?,
                )?;
                fs::write(path, source.replace("@CASE@", &target_base))?;
            }
        }
    }
    let original = (
        crate::parity::files(&workspace)?,
        crate::parity::files(&oracle_workspace)?,
    );
    fs::write(directory.join("suite.json"), &bytes)?;
    fs::write(
        directory.join("context.json"),
        serde_json::to_vec_pretty(
            &json!({"selected_adapter_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/selected-rulesets.php"))?)),"scope":"Supported Config/input-target settings and CLI/XML batches; closed stdin by default; selected constructor stdin is an EOF-terminated regular file; no interactive/slow-writer or full CLI/engine claim","upstream_lock":lock,"oracle_only":oracle_only,"suite_sha256":format!("{:x}",Sha256::digest(&bytes)),"adapter_sha256":format!("{:x}",Sha256::digest(fs::read(root.join("compatibility/oracle/argument-settings.php"))?)),"xtask_sha256":format!("{:x}",Sha256::digest(fs::read(std::env::current_exe()?)?))}),
        )?,
    )?;
    let mut results = Vec::new();
    let mut failures = 0;
    for (tool, mode) in [("phpcs", Mode::Check), ("phpcbf", Mode::Fix)] {
        let output = directory.join(tool);
        let capture = oracle::argument_settings(root, &oracle_workspace, tool, &output)?;
        if capture.exit_code != Some(0)
            || capture.timed_out
            || !fs::read(output.join("stderr.bin"))?.is_empty()
        {
            return Err(Error::Blocked(format!(
                "settings oracle failed; artifacts: {}",
                directory.display()
            )));
        }
        let expected: Vec<Value> = serde_json::from_slice(&fs::read(output.join("stdout.bin"))?)?;
        if expected.len() != suite.cases.len() {
            return Err(Error::Blocked("settings oracle count differs".into()));
        }
        for (c, mut expected) in suite.cases.iter().zip(expected) {
            if expected["id"] != c.id {
                return Err(Error::Blocked("settings oracle identity differs".into()));
            }
            if oracle_only {
                continue;
            }
            expected
                .as_object_mut()
                .ok_or_else(|| Error::Blocked("invalid settings observation".into()))?
                .remove("raw_error");
            let base = workspace.join(&c.id).canonicalize()?;
            let actual = match native(c, &base, root, mode) {
                Ok((s, registration)) => {
                    let mut value = state(&s, &base);
                    if c.bootstrap_state {
                        value["bootstrapPaths"] = json!(
                            s.bootstrap
                                .iter()
                                .map(|p| p
                                    .to_string_lossy()
                                    .replace(&base.to_string_lossy().to_string(), "@CASE@"))
                                .collect::<Vec<_>>()
                        );
                    }
                    if c.filter_state {
                        value["filterHex"] = json!(s.filter.as_ref().map(|v| hex(v)));
                    }
                    if c.action_state {
                        value["interactive"] = json!(s.interactive);
                        value["explain"] = json!(s.explain);
                    }
                    if c.generator_state {
                        value["generator"] = json!(s.generator.map(|g| g.name()));
                    }
                    if c.report_state {
                        value["reportFile"] = json!(s.report_file.as_ref().map(|p| {
                            p.to_string_lossy()
                                .replace(&base.to_string_lossy().to_string(), "@CASE@")
                        }));
                        value["reportOutputs"] = json!(s.reports.iter().map(|(key,path)|json!({"key":match key {ExtensionKey::Integer(v)=>json!({"integer":v}),ExtensionKey::Bytes(v)=>json!({"bytes":hex(v)})},"path":path.as_ref().map(|p|p.to_string_lossy().replace(&base.to_string_lossy().to_string(),"@CASE@"))})).collect::<Vec<_>>());
                    }
                    if c.passive_state {
                        value["annotations"] = json!(s.annotations);
                        value["suffixHex"] = json!(hex(&s.suffix));
                        value["basepath"] = json!(s.basepath.as_ref().map(|p| {
                            p.to_string_lossy()
                                .replace(&base.to_string_lossy().to_string(), "@CASE@")
                        }));
                        value["ignored"] = json!(
                            s.ignored
                                .iter()
                                .map(|key| match key {
                                    ExtensionKey::Integer(v) => json!({"integer":v}),
                                    ExtensionKey::Bytes(v) => json!({"bytes":hex(v)}),
                                })
                                .collect::<Vec<_>>()
                        );
                    }
                    if c.sniff_state {
                        value["sniffsHex"] =
                            json!(s.sniffs.iter().map(|v| hex(v)).collect::<Vec<_>>());
                        value["excludeHex"] =
                            json!(s.exclude.iter().map(|v| hex(v)).collect::<Vec<_>>());
                    }
                    if let Some(registration) = registration {
                        value["registration"] = registration;
                    }
                    if c.selection_state {
                        value["standardsHex"] = json!(
                            s.standards
                                .iter()
                                .map(|v| {
                                    let base = base.as_os_str().as_encoded_bytes();
                                    if let Some(rest) = v.strip_prefix(base)
                                        && (rest.is_empty() || rest.starts_with(b"/"))
                                    {
                                        hex(&[b"@CASE@".as_slice(), rest].concat())
                                    } else {
                                        hex(v)
                                    }
                                })
                                .collect::<Vec<_>>()
                        );
                        value["encodingHex"] = json!(hex(&s.encoding));
                        value["reports"] = json!(
                            s.reports
                                .iter()
                                .map(|(key, _)| match key {
                                    ExtensionKey::Integer(v) => json!({"integer":v}),
                                    ExtensionKey::Bytes(v) => json!({"bytes":hex(v)}),
                                })
                                .collect::<Vec<_>>()
                        );
                    }
                    if c.stdin_hex.is_some() {
                        value["stdinContentHex"] = json!(s.stdin_content.as_deref().map(hex));
                    }
                    json!({"id":c.id,"state":value})
                }
                Err((code, e)) => {
                    let message = e.replace(&base.to_string_lossy().to_string(), "@CASE@");
                    let first = message.split('\n').next().unwrap_or_default();
                    let mut value = json!({"id":c.id,"error":{"code":code,"first_line":first}});
                    if c.generator_state
                        || (c.sniff_state
                            && (first.starts_with("The --sniffs option")
                                || first.starts_with("The --exclude option")))
                    {
                        value["error"]["diagnostic_hex"] = json!(hex(format!(
                            "{message}\n\nRun \"{tool} --help\" for usage information\n\n"
                        )
                        .as_bytes()));
                    }
                    value
                }
            };
            let mismatch = actual != expected;
            failures += usize::from(mismatch);
            results.push(json!({"id":format!("argument-settings/{tool}/{}",c.id),"mismatch":mismatch,"actual":actual}));
        }
    }
    if original
        != (
            crate::parity::files(&workspace)?,
            crate::parity::files(&oracle_workspace)?,
        )
    {
        return Err(Error::Blocked(
            "settings application mutated fixtures".into(),
        ));
    }
    fs::write(
        directory.join("summary.json"),
        serde_json::to_vec_pretty(
            &json!({"oracle_only":oracle_only,"oracle_cases":suite.cases.len()*2,"native_comparisons":results.len(),"failures":failures,"results":results}),
        )?,
    )?;
    println!(
        "Argument settings: {} oracle cases, {} native comparisons, {failures} mismatches; artifacts: {}",
        suite.cases.len() * 2,
        results.len(),
        directory.display()
    );
    if failures != 0 {
        return Err(Error::Blocked("argument settings mismatches".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Suite, validate};
    #[test]
    fn unsafe_settings_fixture_paths_fail_before_writing() {
        let mut suite: Suite = serde_json::from_slice(include_bytes!(
            "../../../fixtures/argument-settings/cases.json"
        ))
        .unwrap();
        assert!(validate(&suite).is_ok());
        suite.cases[0].files.push("../escape".into());
        assert!(validate(&suite).is_err());
        suite.cases[0].files.clear();
        suite.cases[0]
            .file_lists
            .insert("../escape.txt".into(), "".into());
        assert!(validate(&suite).is_err());
        suite.cases[0].file_lists.clear();
        suite.cases[0].files.push("duplicate.txt".into());
        suite.cases[0]
            .file_lists
            .insert("duplicate.txt".into(), "".into());
        assert!(validate(&suite).is_err());
    }
}
