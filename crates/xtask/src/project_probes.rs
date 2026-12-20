//! Small immutable project-source probes with explicit rejection receipts.
use crate::{Error, Result, oracle};
use comb_xtask::process;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

const SOURCES: &str = "fixtures/projects/sources.json";
const REFERENCE: &str = "fixtures/projects/reference.json";
const MAX_FILE: u64 = 65536;
const XML: &[u8] = include_bytes!("../../../fixtures/engine/line-endings-ruleset.xml");

/// Reviewed release provenance and explicitly selected source/license resources.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: u32,
    upstream_commit: String,
    scope: String,
    projects: Vec<Project>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    id: String,
    repository: String,
    tag: String,
    tag_object: String,
    commit: String,
    license_expression: String,
    license: Resource,
    files: Vec<Resource>,
}
/// A byte-exact resource; source files require IDs, while license records have none.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Resource {
    id: Option<String>,
    path: String,
    bytes: u64,
    sha256: String,
}

/// First unsupported context is retained separately from a completed native report.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
enum Native {
    Compared,
    Rejected {
        byte: usize,
        raw_kind: String,
        context: String,
    },
}
/// Stable observations omit source text and retain every selected file, including failures.
#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Receipt {
    project: String,
    id: String,
    raw_tokens: usize,
    raw_kind_counts: BTreeMap<String, usize>,
    oracle_exit_code: i32,
    oracle_report_sha256: String,
    oracle_totals: Value,
    native: Native,
    native_exit_code: i32,
    native_stderr_sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    schema_version: u32,
    upstream_commit: String,
    sources_sha256: String,
    scope: String,
    files: Vec<Receipt>,
}

/// Fetch only reviewed fixed-commit files into an ignored, hash-qualified cache.
/// Existing corrupt resources are rejected without overwrite. Download captures
/// remain available on failure; no project code or package installer executes.
/// # Errors
/// Rejects malformed provenance, unsafe cache paths, download failures and byte drift.
pub fn fetch(root: &Path) -> Result<()> {
    let (manifest, digest, cache) = load(root)?;
    directory(root, &cache, true)?;
    for project in &manifest.projects {
        for file in resources(project) {
            let path = cache.join(&project.id).join(&file.path);
            if exists(&path)? {
                read_resource(root, &path, file)?;
            }
        }
    }
    let artifacts = oracle::artifacts(root, "project-source-fetch")?;
    let mut downloaded = 0;
    for project in &manifest.projects {
        for (index, file) in resources(project).enumerate() {
            let path = cache.join(&project.id).join(&file.path);
            directory(
                root,
                path.parent()
                    .ok_or_else(|| invalid("source path lacks parent"))?,
                true,
            )?;
            if exists(&path)? {
                continue;
            }
            let url = format!(
                "https://raw.githubusercontent.com/{}/{}/{}",
                project.repository, project.commit, file.path
            );
            let capture_dir = artifacts.join(&project.id).join(index.to_string());
            let captured = process::capture(
                Command::new("curl").args([
                    "--fail",
                    "--silent",
                    "--show-error",
                    "--location",
                    "--proto",
                    "=https",
                    "--proto-redir",
                    "=https",
                    "--connect-timeout",
                    "10",
                    "--max-time",
                    "30",
                    "--max-filesize",
                    "65536",
                    &url,
                ]),
                &capture_dir,
                Duration::from_secs(40),
            )?;
            if captured.timed_out
                || captured.exit_code != Some(0)
                || !fs::read(capture_dir.join("stderr.bin"))?.is_empty()
            {
                return Err(Error::Blocked(format!(
                    "project source download failed: {url}; captures {}",
                    artifacts.display()
                )));
            }
            let bytes = read_resource(root, &capture_dir.join("stdout.bin"), file)?;
            fs::File::create_new(&path)?.write_all(&bytes)?;
            downloaded += 1;
        }
    }
    verify_resources(root, &manifest, &cache)?;
    fs::write(
        artifacts.join("context.json"),
        serde_json::to_vec_pretty(
            &json!({"sources_sha256":digest,"projects":manifest.projects.iter().map(|p|json!({"id":p.id,"repository":p.repository,"tag":p.tag,"tag_object":p.tag_object,"commit":p.commit,"license_expression":p.license_expression})).collect::<Vec<_>>(),"downloaded_resources":downloaded}),
        )?,
    )?;
    println!(
        "Eight pinned PHP source files and four licenses verified; {downloaded} resources downloaded. Cache: {}",
        cache.display()
    );
    Ok(())
}

/// Verify the selected source cache offline without executing or fetching anything.
/// # Errors
/// Returns missing-cache, unsafe-path, source-size or digest failures.
pub fn verify(root: &Path) -> Result<()> {
    let (manifest, _, cache) = load(root)?;
    verify_resources(root, &manifest, &cache)?;
    println!("Eight pinned PHP source files and four license files verified.");
    Ok(())
}

/// Compare actual PHPCS/native CLI reports and retain explicit native coverage gaps.
/// This suite performs no downloads and uses only one trusted LineEndings ruleset.
/// Rejected files are never counted as passing report comparisons. Both CLIs see
/// unchanged bytes, and the native executable runs with no PHP on PATH.
/// # Errors
/// Rejects missing/drifted sources, failed oracle runs, unexpected native outcomes,
/// altered inputs, report mismatches or changed reviewed gap observations.
pub fn run(root: &Path) -> Result<()> {
    if std::env::consts::OS != "linux" {
        return Err(Error::Blocked("project probes require Linux Docker".into()));
    }
    let (manifest, digest, cache) = load(root)?;
    let reference: Reference = serde_json::from_slice(&fs::read(root.join(REFERENCE))?)?;
    let selected = manifest
        .projects
        .iter()
        .flat_map(|p| p.files.iter().map(move |f| (p, f)))
        .collect::<Vec<_>>();
    if reference.schema_version != 1
        || reference.upstream_commit != manifest.upstream_commit
        || reference.sources_sha256 != digest
        || reference.scope.is_empty()
        || reference.files.len() != selected.len()
    {
        return Err(invalid("project probe reference identity drift"));
    }
    for ((project, file), receipt) in selected.iter().zip(&reference.files) {
        if receipt.project != project.id || receipt.id != id(file)? {
            return Err(invalid("project probe reference order drift"));
        }
    }
    verify_resources(root, &manifest, &cache)?;
    oracle::verify(root)?;
    let artifacts = oracle::artifacts(root, "project-probes")?;
    let rules = artifacts.join("rules.xml");
    fs::write(&rules, XML)?;
    let config = comb_engine::Configuration::from_document(
        comb_config::ruleset::parse(&rules, XML).map_err(|e| invalid(e.to_string()))?,
    )
    .map_err(|e| invalid(e.to_string()))?;
    let binary = root.join("target/debug/phpcs");
    fs::write(
        artifacts.join("context.json"),
        serde_json::to_vec_pretty(&json!({
            "upstream_commit":manifest.upstream_commit,"sources_sha256":digest,"reference_sha256":hash(&fs::read(root.join(REFERENCE))?),
            "native_binary_sha256":hash(&fs::read(&binary)?),"xtask_sha256":hash(&fs::read(std::env::current_exe()?)?),
            "ruleset_sha256":hash(XML),"source_only":true,"framework_standards":false,"benchmark":false,
        }))?,
    )?;
    let mut receipts = Vec::new();
    let mut mismatches = Vec::new();
    let mut compared = 0;
    let mut gaps = BTreeMap::<String, usize>::new();
    for ((project, file), expected) in selected.iter().zip(&reference.files) {
        let path = cache.join(&project.id).join(&file.path);
        let source = read_resource(root, &path, file)?;
        let (native, raw_tokens, raw_kind_counts) = inspect(&config, &source)?;
        let capture_dir = artifacts.join(&project.id).join(id(file)?);
        let oracle_dir = capture_dir.join("oracle");
        let observed = oracle::cli_case(
            root,
            "phpcs",
            &arguments(root, &rules, std::slice::from_ref(&path), true)?,
            root,
            &oracle_dir,
        )?;
        let oracle_report = read_oracle(&oracle_dir, &observed, &cache, root)?;
        let oracle_json: Value = serde_json::from_slice(&oracle_report)?;
        let native_dir = capture_dir.join("native");
        let actual = process::capture(
            Command::new(&binary)
                .args(arguments(root, &rules, &[path], false)?)
                .current_dir(root)
                .env("PATH", &capture_dir)
                .env("LC_ALL", "C")
                .env("LANG", "C")
                .env("TERM", "dumb"),
            &native_dir,
            Duration::from_secs(15),
        )?;
        if actual.timed_out || actual.exit_code.is_none() {
            return Err(Error::Blocked(
                "native project probe did not terminate normally".into(),
            ));
        }
        let stdout = fs::read(native_dir.join("stdout.bin"))?;
        let stderr = fs::read(native_dir.join("stderr.bin"))?;
        match &native {
            Native::Compared => {
                compared += 1;
                if actual.exit_code != observed.exit_code
                    || !stderr.is_empty()
                    || normalize(&stdout, &cache, root, false)? != oracle_report
                {
                    mismatches.push(format!("{}/{}: report", project.id, id(file)?));
                }
            }
            Native::Rejected { context, .. } => {
                *gaps.entry(context.clone()).or_default() += 1;
                if actual.exit_code != Some(16) || !stdout.is_empty() {
                    mismatches.push(format!("{}/{}: rejection", project.id, id(file)?));
                }
            }
        }
        let receipt = Receipt {
            project: project.id.clone(),
            id: id(file)?.to_owned(),
            raw_tokens,
            raw_kind_counts,
            oracle_exit_code: observed
                .exit_code
                .ok_or_else(|| invalid("missing oracle exit code"))?,
            oracle_report_sha256: hash(&oracle_report),
            oracle_totals: oracle_json["totals"].clone(),
            native,
            native_exit_code: actual
                .exit_code
                .ok_or_else(|| invalid("missing native exit code"))?,
            native_stderr_sha256: hash(&stderr),
        };
        if &receipt != expected {
            mismatches.push(format!(
                "{}/{}: reviewed observation drift",
                project.id,
                id(file)?
            ));
        }
        receipts.push(receipt);
    }
    let batch = blocked_batch(
        root, &binary, &rules, &cache, &artifacts, &selected, &receipts,
    )?;
    verify_resources(root, &manifest, &cache)?;
    if fs::read(&rules)? != XML {
        return Err(invalid("project probe ruleset was modified"));
    }
    let summary = json!({"scope":manifest.scope,"source_files":selected.len(),"oracle_file_reports":selected.len(),"native_report_comparisons":compared,
        "explicit_native_rejections":selected.len()-compared,"first_blockers":gaps,"blocked_batch":batch,"mismatches":mismatches,"results":receipts,
        "framework_parity":false,"full_project_gate":"BLOCKED","benchmark_claim":false});
    fs::write(
        artifacts.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    println!(
        "Project probes: {} report comparisons, {} explicit native rejections, {} mismatches; artifacts: {}",
        compared,
        selected.len() - compared,
        summary["mismatches"].as_array().map_or(0, Vec::len),
        artifacts.display()
    );
    if !summary["mismatches"].as_array().is_some_and(Vec::is_empty) {
        return Err(Error::Blocked(
            "project probe observations drifted; review every changed result".into(),
        ));
    }
    Ok(())
}

/// Run a completed control before rejected files to detect partial native output.
fn blocked_batch(
    root: &Path,
    binary: &Path,
    rules: &Path,
    cache: &Path,
    artifacts: &Path,
    selected: &[(&Project, &Resource)],
    receipts: &[Receipt],
) -> Result<Value> {
    let mut paths = Vec::new();
    for supported in [true, false] {
        for ((p, f), r) in selected.iter().zip(receipts) {
            if matches!(r.native, Native::Compared) == supported {
                paths.push(cache.join(&p.id).join(&f.path));
            }
        }
    }
    if !receipts
        .iter()
        .any(|r| matches!(r.native, Native::Compared))
        || !receipts
            .iter()
            .any(|r| matches!(r.native, Native::Rejected { .. }))
    {
        return Err(invalid(
            "blocked batch needs both a completed control and a rejected source",
        ));
    }
    let oracle_dir = artifacts.join("batch/oracle");
    let observed = oracle::cli_case(
        root,
        "phpcs",
        &arguments(root, rules, &paths, true)?,
        root,
        &oracle_dir,
    )?;
    let report = read_oracle(&oracle_dir, &observed, cache, root)?;
    let value: Value = serde_json::from_slice(&report)?;
    if value["files"].as_object().map(|v| v.len()) != Some(selected.len()) {
        return Err(invalid("oracle batch omitted a selected project source"));
    }
    let native_dir = artifacts.join("batch/native");
    let native = process::capture(
        Command::new(binary)
            .args(arguments(root, rules, &paths, false)?)
            .current_dir(root)
            .env("PATH", artifacts)
            .env("LC_ALL", "C")
            .env("LANG", "C")
            .env("TERM", "dumb"),
        &native_dir,
        Duration::from_secs(15),
    )?;
    if native.timed_out
        || native.exit_code != Some(16)
        || !fs::read(native_dir.join("stdout.bin"))?.is_empty()
    {
        return Err(Error::Blocked(
            "blocked project batch emitted partial output or failed to reject unsupported source"
                .into(),
        ));
    }
    let first_rejection = receipts
        .iter()
        .find(|r| matches!(r.native, Native::Rejected { .. }))
        .ok_or_else(|| invalid("missing rejected control"))?;
    if hash(&fs::read(native_dir.join("stderr.bin"))?) != first_rejection.native_stderr_sha256 {
        return Err(invalid(
            "blocked batch did not stop at the first unsupported source",
        ));
    }
    Ok(
        json!({"native_status":"explicit_rejection_no_partial_report","native_exit_code":16,"oracle_exit_code":observed.exit_code,"oracle_totals":value["totals"],"oracle_report_sha256":hash(&report),"passing_native_report_comparison":false}),
    )
}

/// Keep byte offsets and raw-kind observations separate from actual lint diagnostics.
fn inspect(
    config: &comb_engine::Configuration,
    source: &[u8],
) -> Result<(Native, usize, BTreeMap<String, usize>)> {
    let raw = comb_tokenizer::lex(source).map_err(|e| Error::Blocked(e.to_string()))?;
    let mut kinds = BTreeMap::new();
    for token in raw.tokens() {
        *kinds.entry(format!("{:?}", token.kind)).or_default() += 1;
    }
    let native = match comb_engine::check(config, source) {
        Ok(_) => Native::Compared,
        Err(comb_engine::Error::Tokenizer(comb_tokenizer::phpcs::Error::Unsupported { byte })) => {
            let token = raw
                .tokens()
                .iter()
                .find(|t| t.span.contains(&byte))
                .ok_or_else(|| {
                    invalid("native rejection does not point into an original raw token")
                })?;
            let raw_kind = format!("{:?}", token.kind);
            let context = if source[token.span.clone()].starts_with(b"/**") {
                "docblock".into()
            } else {
                raw_kind.clone()
            };
            Native::Rejected {
                byte,
                raw_kind,
                context,
            }
        }
        Err(error) => {
            return Err(Error::Blocked(format!(
                "unexpected project analysis failure: {error}"
            )));
        }
    };
    Ok((native, raw.tokens().len(), kinds))
}

/// Verify the actual oracle completed its chosen rule, retaining raw output separately.
fn read_oracle(
    directory: &Path,
    capture: &process::Capture,
    cache: &Path,
    root: &Path,
) -> Result<Vec<u8>> {
    if capture.timed_out
        || capture.exit_code != Some(1)
        || !fs::read(directory.join("stderr.bin"))?.is_empty()
    {
        return Err(Error::Blocked(format!(
            "project oracle failed; captures {}",
            directory.display()
        )));
    }
    let bytes = normalize(&fs::read(directory.join("stdout.bin"))?, cache, root, true)?;
    let report: Value = serde_json::from_slice(&bytes)?;
    let files = report["files"]
        .as_object()
        .ok_or_else(|| invalid("missing oracle source reports"))?;
    if files.is_empty()
        || files.values().any(|f| {
            f["errors"] != 1
                || f["warnings"] != 0
                || f["messages"].as_array().map(Vec::len) != Some(1)
                || f["messages"][0]["source"] != "Generic.Files.LineEndings.InvalidEOLChar"
        })
    {
        return Err(Error::Blocked(
            "project oracle did not produce every expected LineEndings diagnostic".into(),
        ));
    }
    Ok(bytes)
}

/// Pass identical absolute source/ruleset paths through their respective mounted roots.
fn arguments(root: &Path, rules: &Path, paths: &[PathBuf], oracle: bool) -> Result<Vec<String>> {
    let path = |p: &Path| -> Result<String> {
        if oracle {
            Ok(format!(
                "/work/{}",
                p.strip_prefix(root)
                    .map_err(|e| invalid(e.to_string()))?
                    .display()
            ))
        } else {
            p.to_str()
                .map(str::to_owned)
                .ok_or_else(|| invalid("probe paths require UTF-8"))
        }
    };
    let mut args = vec![
        "-q".into(),
        "--report=json".into(),
        "--no-cache".into(),
        format!("--standard={}", path(rules)?),
    ];
    for p in paths {
        args.push(path(p)?);
    }
    Ok(args)
}

/// Normalize only the JSON-escaped immutable source cache prefix in report labels.
fn normalize(bytes: &[u8], cache: &Path, root: &Path, oracle: bool) -> Result<Vec<u8>> {
    let prefix = if oracle {
        format!(
            "/work/{}",
            cache
                .strip_prefix(root)
                .map_err(|e| invalid(e.to_string()))?
                .display()
        )
    } else {
        cache
            .to_str()
            .ok_or_else(|| invalid("source cache requires UTF-8"))?
            .into()
    };
    let encoded = serde_json::to_string(&prefix)?.replace('/', "\\/");
    let text = std::str::from_utf8(bytes).map_err(|e| invalid(e.to_string()))?;
    Ok(text
        .replace(&encoded[1..encoded.len() - 1], "@SOURCES@")
        .into_bytes())
}

/// Validate all provenance before source access, network requests or oracle execution.
fn load(root: &Path) -> Result<(Manifest, String, PathBuf)> {
    let bytes = fs::read(root.join(SOURCES))?;
    if bytes.len() > 1024 * 1024 {
        return Err(invalid("project manifest exceeds 1 MiB"));
    }
    let manifest: Manifest = serde_json::from_slice(&bytes)?;
    let lock: Value = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    validate(
        &manifest,
        lock["upstream"]["commit"]
            .as_str()
            .ok_or_else(|| invalid("missing oracle pin"))?,
    )?;
    let digest = hash(&bytes);
    let cache = root.join(".artifacts/project-sources").join(&digest);
    Ok((manifest, digest, cache))
}

/// Admit only the four reviewed repositories and a small safe explicit file list.
fn validate(manifest: &Manifest, pin: &str) -> Result<()> {
    if manifest.schema_version != 1
        || manifest.upstream_commit != pin
        || manifest.scope.is_empty()
        || manifest.projects.len() != 4
    {
        return Err(invalid("project manifest identity or project count drift"));
    }
    let repositories = [
        ("drupal", "drupal/drupal", "GPL-2.0-or-later"),
        (
            "wordpress",
            "WordPress/wordpress-develop",
            "GPL-2.0-or-later",
        ),
        ("symfony", "symfony/symfony", "MIT"),
        ("laravel", "laravel/framework", "MIT"),
    ];
    let mut projects = BTreeSet::new();
    let mut bytes = 0u64;
    for p in &manifest.projects {
        if !repositories.iter().any(|(id, repo, license)| {
            p.id == *id && p.repository == *repo && p.license_expression == *license
        }) || !projects.insert(&p.id)
            || !hex(&p.commit, 40)
            || !hex(&p.tag_object, 40)
            || p.tag.is_empty()
            || p.tag.len() > 32
            || !p
                .tag
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
            || p.files.len() != 2
            || p.license.id.is_some()
        {
            return Err(invalid(
                "unreviewed project repository, release or file count",
            ));
        }
        let mut paths = BTreeSet::new();
        let mut ids = BTreeSet::new();
        for f in resources(p) {
            if !safe_path(&f.path)
                || !paths.insert(&f.path)
                || f.bytes == 0
                || f.bytes > MAX_FILE
                || !hex(&f.sha256, 64)
            {
                return Err(invalid("unsafe, duplicate or unbounded project resource"));
            }
            bytes += f.bytes;
        }
        for f in &p.files {
            if !valid_id(id(f)?) || !ids.insert(id(f)?) || !f.path.ends_with(".php") {
                return Err(invalid("invalid source ID or source extension"));
            }
        }
    }
    if bytes > 512 * 1024 {
        return Err(invalid("project resources exceed 512 KiB"));
    }
    Ok(())
}

/// Require source and license resources alike to remain byte-exact and regular.
fn verify_resources(root: &Path, manifest: &Manifest, cache: &Path) -> Result<()> {
    for p in &manifest.projects {
        for f in resources(p) {
            read_resource(root, &cache.join(&p.id).join(&f.path), f)?;
        }
    }
    Ok(())
}

/// Include each project's license in the same integrity boundary as its sources.
fn resources(project: &Project) -> impl Iterator<Item = &Resource> {
    std::iter::once(&project.license).chain(&project.files)
}

/// Read no more than the resource bound and reject altered, missing or symlinked files.
fn read_resource(root: &Path, path: &Path, resource: &Resource) -> Result<Vec<u8>> {
    directory(
        root,
        path.parent()
            .ok_or_else(|| invalid("resource lacks parent"))?,
        false,
    )?;
    let metadata = fs::symlink_metadata(path).map_err(|e| {
        Error::Blocked(format!(
            "project resource unavailable: {}: {e}; run cargo xtask projects fetch",
            path.display()
        ))
    })?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(invalid(
            "project resource is not a regular non-symlink file",
        ));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(MAX_FILE + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 != resource.bytes || hash(&bytes) != resource.sha256 {
        return Err(invalid(format!(
            "project resource size/digest drift: {}",
            path.display()
        )));
    }
    Ok(bytes)
}

/// Walk cache/capture directories without following links or escaping the workspace.
fn directory(root: &Path, path: &Path, create: bool) -> Result<()> {
    let relative = path
        .strip_prefix(root)
        .map_err(|e| invalid(e.to_string()))?;
    let mut current = root.to_path_buf();
    for component in relative.components() {
        if !matches!(component, std::path::Component::Normal(_)) {
            return Err(invalid("unsafe cache directory component"));
        }
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(m) if m.is_dir() && !m.file_type().is_symlink() => (),
            Ok(_) => {
                return Err(invalid(
                    "project cache directory is linked or not a directory",
                ));
            }
            Err(e) if create && e.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(&current)?
            }
            Err(e) => {
                return Err(Error::Blocked(format!(
                    "project source cache unavailable: {e}; run cargo xtask projects fetch"
                )));
            }
        }
        if !current.canonicalize()?.starts_with(root) {
            return Err(invalid("project cache resolves outside workspace"));
        }
    }
    Ok(())
}

/// Distinguish an absent cache entry from permission and other metadata failures.
fn exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

/// Source identifiers form stable receipt keys, independently of filenames.
fn id(file: &Resource) -> Result<&str> {
    file.id
        .as_deref()
        .ok_or_else(|| invalid("source resource lacks ID"))
}
/// Relative Git paths contain only literal safe components; no URL or platform escapes.
fn safe_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 240
        && path.split('/').all(|c| {
            !c.is_empty()
                && c != "."
                && c != ".."
                && c.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        })
}
/// Receipt and project identifiers are deliberately smaller than arbitrary paths.
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}
/// Pins and digests use canonical lower-case hexadecimal encodings.
fn hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// Hash bytes without normalizing source or license text.
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
/// Keep developer input failures distinct from missing external prerequisites.
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Use the real reviewed manifest, never inferred release names or floating refs.
    fn manifest_value() -> Value {
        serde_json::from_slice(include_bytes!("../../../fixtures/projects/sources.json")).unwrap()
    }

    /// An isolated canonical workspace avoids lexical temporary-path aliases on macOS/Windows.
    fn fixture() -> (tempfile::TempDir, PathBuf, Resource) {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        let resource = Resource {
            id: Some("control".into()),
            path: "control.php".into(),
            bytes: 14,
            sha256: hash(b"<?php echo 1;\n"),
        };
        (d, root, resource)
    }

    /// Bind source pins, observed receipts and summary counts/blockers to the reviewed bytes.
    #[test]
    fn reviewed_manifest_and_reference_are_bound() {
        let bytes = include_bytes!("../../../fixtures/projects/sources.json");
        let manifest: Manifest = serde_json::from_slice(bytes).unwrap();
        validate(&manifest, &manifest.upstream_commit).unwrap();
        let reference: Reference =
            serde_json::from_slice(include_bytes!("../../../fixtures/projects/reference.json"))
                .unwrap();
        assert_eq!(reference.sources_sha256, hash(bytes));
        assert_eq!(reference.upstream_commit, manifest.upstream_commit);
        let files = manifest
            .projects
            .iter()
            .flat_map(|p| p.files.iter().map(move |f| (&p.id, id(f).unwrap())))
            .collect::<Vec<_>>();
        assert_eq!(files.len(), reference.files.len());
        let compatibility: Value =
            serde_json::from_slice(include_bytes!("../../../compatibility/manifest.json")).unwrap();
        let summary = &compatibility["project_source_probes"];
        let mut compared = 0usize;
        let mut blockers = BTreeMap::<String, usize>::new();
        for receipt in &reference.files {
            match &receipt.native {
                Native::Compared => compared += 1,
                Native::Rejected { context, .. } => {
                    *blockers.entry(context.clone()).or_default() += 1
                }
            }
        }
        assert_eq!(summary["source_files"], json!(files.len()));
        assert_eq!(summary["projects"], json!(manifest.projects.len()));
        assert_eq!(
            summary["source_bytes"],
            json!(
                manifest
                    .projects
                    .iter()
                    .flat_map(|p| &p.files)
                    .map(|f| f.bytes)
                    .sum::<u64>()
            )
        );
        assert_eq!(summary["native_report_comparisons"], json!(compared));
        assert_eq!(
            summary["explicit_native_rejections"],
            json!(files.len() - compared)
        );
        assert_eq!(summary["first_blockers"], json!(blockers));
        for ((project, id), receipt) in files.iter().zip(&reference.files) {
            assert_eq!(*project, &receipt.project);
            assert_eq!(*id, receipt.id);
        }
        assert!(
            reference
                .files
                .iter()
                .any(|r| matches!(r.native, Native::Compared))
        );
        assert!(
            reference
                .files
                .iter()
                .any(|r| matches!(r.native, Native::Rejected { .. }))
        );
    }

    /// Unsafe paths, repositories, mutable pins and malformed bounds fail before source access.
    #[test]
    fn manifest_guards_reject_unreviewed_provenance_and_paths() {
        let original = manifest_value();
        let pin = original["upstream_commit"].as_str().unwrap();
        for path in [
            "../outside.php",
            "/absolute.php",
            "C:\\outside.php",
            "nested//file.php",
            "dir/../file.php",
            "https://example.com/file.php",
            "file.php?query",
            "file.php\0",
        ] {
            let mut value = original.clone();
            value["projects"][0]["files"][0]["path"] = json!(path);
            assert!(
                validate(&serde_json::from_value(value).unwrap(), pin).is_err(),
                "{path}"
            );
        }
        for (pointer, value) in [
            ("/schema_version", json!(2)),
            ("/upstream_commit", json!("different")),
            ("/projects/0/repository", json!("attacker/project")),
            ("/projects/0/commit", json!("main")),
            ("/projects/0/tag_object", json!("floating")),
            ("/projects/0/tag", json!("../latest")),
            ("/projects/0/license_expression", json!("unreviewed")),
            ("/projects/0/license/id", json!("source")),
            ("/projects/0/files/0/bytes", json!(65537)),
            ("/projects/0/files/0/bytes", json!(0)),
            ("/projects/0/files/0/sha256", json!("not-a-digest")),
            ("/projects/0/files/0/id", json!("../bad")),
        ] {
            let mut changed = original.clone();
            if pointer.ends_with("license/id") {
                changed["projects"][0]["license"]["id"] = value;
            } else {
                *changed.pointer_mut(pointer).unwrap() = value;
            }
            assert!(
                validate(&serde_json::from_value(changed).unwrap(), pin).is_err(),
                "{pointer}"
            );
        }
        let mut duplicate = original.clone();
        duplicate["projects"][0]["files"][1] = duplicate["projects"][0]["files"][0].clone();
        assert!(validate(&serde_json::from_value(duplicate).unwrap(), pin).is_err());
        let mut unknown = original;
        unknown["projects"][0]["unexpected"] = json!(true);
        assert!(serde_json::from_value::<Manifest>(unknown).is_err());
    }

    /// Cached bytes are always rehashed; missing, changed or nonregular files never pass.
    #[test]
    fn cache_integrity_refuses_changed_or_nonregular_resources() {
        let (_d, root, resource) = fixture();
        let parent = root.join(".artifacts/project-sources/cache/project");
        directory(&root, &parent, true).unwrap();
        let path = parent.join(&resource.path);
        assert!(read_resource(&root, &path, &resource).is_err());
        fs::write(&path, b"<?php echo 1;\n").unwrap();
        assert_eq!(
            read_resource(&root, &path, &resource).unwrap(),
            b"<?php echo 1;\n"
        );
        fs::write(&path, b"<?php echo 2;\n").unwrap();
        assert!(read_resource(&root, &path, &resource).is_err());
        fs::write(&path, b"<?php echo 1;\nextra").unwrap();
        assert!(read_resource(&root, &path, &resource).is_err());
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(read_resource(&root, &path, &resource).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn cache_symlinks_cannot_redirect_reads_or_creates() {
        use std::os::unix::fs::symlink;
        let (_d, root, resource) = fixture();
        let outside = tempfile::tempdir().unwrap();
        let sentinel = outside.path().join("sentinel");
        fs::write(&sentinel, b"unchanged").unwrap();
        symlink(outside.path(), root.join("linked")).unwrap();
        assert!(directory(&root, &root.join("linked/child"), true).is_err());
        symlink(&sentinel, root.join("source.php")).unwrap();
        assert!(read_resource(&root, &root.join("source.php"), &resource).is_err());
        assert_eq!(fs::read(sentinel).unwrap(), b"unchanged");
        assert!(!outside.path().join("child").exists());
    }

    /// A gap records the actual positioned token error, not an invented lint diagnostic.
    #[test]
    fn first_blockers_and_unexpected_failures_are_distinct() {
        let config = comb_engine::Configuration::from_document(
            comb_config::ruleset::parse(Path::new("rules.xml"), XML).unwrap(),
        )
        .unwrap();
        for (source, context) in [
            ("<?php\n\n/** phpcs:ignore */\necho 1;", "docblock"),
            ("<?php\n\ninterface Example {}", "Interface"),
            ("<?php\n\nwhile (1) {}", "While"),
        ] {
            let (native, count, kinds) = inspect(&config, source.as_bytes()).unwrap();
            assert!(matches!(native,Native::Rejected{byte:7,context:ref name,..} if name==context));
            assert_eq!(count, kinds.values().sum::<usize>());
        }
        assert!(matches!(
            inspect(&config, b"<?php echo 1;\n").unwrap().0,
            Native::Compared
        ));
        assert!(matches!(
            inspect(&config, b"<?php namespace Example; use Vendor\\Name;\n")
                .unwrap()
                .0,
            Native::Compared
        ));
        assert!(inspect(&config, b"<?php \0").is_err());
        assert!(inspect(&config, b"phpcs_input_file: ignored.php\n<?php echo 1;").is_err());
    }

    /// Oracle argument construction rejects files outside the mounted workspace.
    #[test]
    fn source_arguments_are_explicit_and_cannot_escape_the_mount() {
        let (_d, root, _) = fixture();
        let rules = root.join("rules.xml");
        let file = root.join("project/source.php");
        let args = arguments(&root, &rules, std::slice::from_ref(&file), true).unwrap();
        assert_eq!(
            args.last().unwrap(),
            &format!("/work/{}", file.strip_prefix(&root).unwrap().display())
        );
        let other = tempfile::tempdir().unwrap();
        assert!(arguments(&root, &rules, &[other.path().join("source.php")], true).is_err());
        let host = arguments(&root, &rules, std::slice::from_ref(&file), false).unwrap();
        assert_eq!(host.last().unwrap(), file.to_str().unwrap());
    }
}
