use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use comb_xtask::process;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{Error, Result};

/// Identities and input hashes required to reproduce the development oracle.
#[derive(Deserialize)]
struct Lock {
    schema_version: u32,
    upstream: Upstream,
    runtime: Runtime,
    composer: Composer,
    bashunit: Bashunit,
}

/// Release tag, exact source commit, and original upstream license identity.
#[derive(Deserialize)]
struct Upstream {
    repository: String,
    tag: String,
    commit: String,
    license_path: String,
    license_sha256: String,
}

/// Expected PHP/Composer environment and the Dockerfile used to build it.
///
/// The derived image ID is captured separately because rebuilding pcntl is not
/// claimed bit-reproducible, even though the base image is pinned by digest.
#[derive(Deserialize)]
struct Runtime {
    image: String,
    php_version: String,
    extensions: Vec<String>,
    composer_version: String,
    dockerfile_sha256: String,
}

/// Separate development dependency lock, since upstream disables lock generation.
#[derive(Deserialize)]
struct Composer {
    manifest_path: String,
    manifest_sha256: String,
    lock_path: String,
    lock_sha256: String,
}

/// Download identity of the Bashunit executable used only by oracle tests.
#[derive(Deserialize)]
struct Bashunit {
    url: String,
    sha256: String,
}

/// Load pins and reject unsupported schemas, malformed SHAs, or input hash drift.
///
/// Validation never rewrites the lock or silently accepts changed dependencies.
fn load(root: &Path) -> Result<Lock> {
    let lock: Lock = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    if lock.schema_version != 1 {
        return Err(Error::Invalid("unsupported upstream lock schema".into()));
    }
    if lock.upstream.commit.len() != 40
        || !lock
            .upstream
            .commit
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(Error::Invalid("upstream commit must be a full SHA".into()));
    }
    for (path, expected) in [
        (
            lock.upstream.license_path.as_str(),
            lock.upstream.license_sha256.as_str(),
        ),
        (
            lock.composer.manifest_path.as_str(),
            lock.composer.manifest_sha256.as_str(),
        ),
        (
            lock.composer.lock_path.as_str(),
            lock.composer.lock_sha256.as_str(),
        ),
        (
            "compatibility/oracle/Dockerfile",
            lock.runtime.dockerfile_sha256.as_str(),
        ),
    ] {
        check_hash(&root.join(path), expected)?;
    }
    Ok(lock)
}

/// Require the file's SHA-256 digest to match its pin without refreshing it.
fn check_hash(path: &Path, expected: &str) -> Result<()> {
    let actual = format!("{:x}", Sha256::digest(fs::read(path)?));
    if actual != expected {
        return Err(Error::Blocked(format!(
            "hash mismatch for {}; do not refresh the oracle implicitly",
            path.display()
        )));
    }
    Ok(())
}

/// Run a setup/probe command, treating any nonzero exit as a blocker.
///
/// Test and CLI observations use `record` instead so expected nonzero statuses
/// are retained as data rather than being mistaken for provisioning failures.
fn output(command: &mut Command) -> Result<Vec<u8>> {
    let output = command.stdin(Stdio::null()).output()?;
    if !output.status.success() {
        return Err(Error::Blocked(format!(
            "command {:?} failed: {}",
            command.get_program(),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(output.stdout)
}

/// Construct an offline oracle invocation with the workspace mounted read-only.
///
/// Tests that need writable fixtures must copy them into container-local storage.
/// Provisioning uses a separate invocation that explicitly permits downloads.
fn docker(root: &Path, lock: &Lock, entrypoint: &str) -> Command {
    docker_at(root, lock, entrypoint, "/tmp", false)
}

/// Keep oracle cwd and locale explicit when comparing commands on fixture copies.
fn docker_at(
    root: &Path,
    lock: &Lock,
    entrypoint: &str,
    cwd: &str,
    cli_environment: bool,
) -> Command {
    let mut command = Command::new("docker");
    command.args([
        "run",
        "--rm",
        "--init",
        "--network",
        "none",
        "--security-opt",
        "label=disable",
        "--volume",
    ]);
    command.arg(format!("{}:/work:ro", root.display()));
    command.args(["--workdir", cwd]);
    if cli_environment {
        command.args(["--env", "LC_ALL=C", "--env", "LANG=C", "--env", "TERM=dumb"]);
    }
    command.args(["--entrypoint", entrypoint, &lock.runtime.image]);
    command
}

/// Verify source pins, PHP/Composer identity, extensions, and installed tool data.
///
/// Composer package names and versions are compared with the locked list. This
/// does not audit every installed dependency file or certify a reproducible image.
///
/// # Errors
///
/// Returns a blocker for pin/environment drift or failed probes, and propagates
/// I/O or decoding errors when required local state is unavailable or malformed.
pub fn verify(root: &Path) -> Result<()> {
    let lock = load(root)?;
    verify_source(root, &lock)?;
    let runtime: Value = serde_json::from_slice(&output(docker(root, &lock, "php").args([
        "-r", "echo json_encode(['php_version' => PHP_VERSION, 'extensions' => get_loaded_extensions()]);",
    ]))?)?;
    let mut extensions: Vec<String> = serde_json::from_value(runtime["extensions"].clone())?;
    extensions.sort();
    if runtime["php_version"] != lock.runtime.php_version || extensions != lock.runtime.extensions {
        return Err(Error::Blocked(
            "PHP version or extensions differ from upstream.lock.json".into(),
        ));
    }
    let composer = output(docker(root, &lock, "composer").arg("--version"))?;
    if !String::from_utf8_lossy(&composer).starts_with(&format!(
        "Composer version {} ",
        lock.runtime.composer_version
    )) {
        return Err(Error::Blocked(
            "Composer version differs from upstream.lock.json".into(),
        ));
    }
    check_hash(
        &root.join(".upstream/tools/bashunit"),
        &lock.bashunit.sha256,
    )?;
    let installed: Value = serde_json::from_slice(&fs::read(
        root.join(".upstream/PHP_CodeSniffer/vendor/composer/installed.json"),
    )?)?;
    let dependencies: Value =
        serde_json::from_slice(&fs::read(root.join(&lock.composer.lock_path))?)?;
    let versions = |packages: &Value| -> Result<BTreeMap<String, String>> {
        packages
            .as_array()
            .ok_or_else(|| Error::Invalid("invalid Composer package list".into()))?
            .iter()
            .map(|package| {
                let name = package["name"]
                    .as_str()
                    .ok_or_else(|| Error::Invalid("missing dependency name".into()))?;
                let version = package["version"]
                    .as_str()
                    .ok_or_else(|| Error::Invalid("missing dependency version".into()))?;
                Ok((name.to_owned(), version.to_owned()))
            })
            .collect()
    };
    if versions(&installed["packages"])? != versions(&dependencies["packages-dev"])? {
        return Err(Error::Blocked(
            "installed oracle dependencies differ from the Composer lock".into(),
        ));
    }
    Ok(())
}

/// Reject source/tag changes, extra source files, and persistent configuration.
///
/// Extra PHP files could be autoloaded during reflection, so ignored files under
/// src are checked as well as ordinary untracked files before executing PHP.
fn verify_source(root: &Path, lock: &Lock) -> Result<()> {
    let source = root.join(".upstream/PHP_CodeSniffer");
    let head = output(
        Command::new("git")
            .arg("-C")
            .arg(&source)
            .args(["rev-parse", "HEAD"]),
    )?;
    if String::from_utf8_lossy(&head).trim() != lock.upstream.commit {
        return Err(Error::Blocked(
            "upstream checkout differs from the pinned commit".into(),
        ));
    }
    let tag = output(Command::new("git").arg("-C").arg(&source).args([
        "rev-parse",
        &format!("refs/tags/{}^{{commit}}", lock.upstream.tag),
    ]))?;
    if head != tag {
        return Err(Error::Blocked(
            "upstream release tag differs from the pinned commit".into(),
        ));
    }
    let changes = output(Command::new("git").arg("-C").arg(&source).args([
        "status",
        "--porcelain",
        "--untracked-files=no",
    ]))?;
    if !changes.is_empty() || source.join("CodeSniffer.conf").exists() {
        return Err(Error::Blocked(
            "oracle source or persistent configuration has been modified".into(),
        ));
    }
    for flags in [
        vec!["ls-files", "--others", "--exclude-standard", "--", "src"],
        vec![
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--",
            "src",
        ],
    ] {
        if !output(Command::new("git").arg("-C").arg(&source).args(flags))?.is_empty() {
            return Err(Error::Blocked(
                "untracked files in upstream src could alter the oracle; use a clean checkout"
                    .into(),
            ));
        }
    }
    check_hash(&source.join("licence.txt"), &lock.upstream.license_sha256)
}

/// Provision the pinned checkout, container, and locked oracle dependencies.
///
/// Existing source is verified rather than updated. Composer plugins and install
/// scripts are disabled; host PHP and system packages are not installed.
///
/// # Errors
///
/// Propagates provisioning failures or invalid pins and fails if final verification
/// differs from the lock. Downloads/builds may leave local state for inspection.
pub fn setup(root: &Path) -> Result<()> {
    let lock = load(root)?;
    let source = root.join(".upstream/PHP_CodeSniffer");
    if !source.exists() {
        output(
            Command::new("git")
                .args([
                    "clone",
                    "--depth",
                    "1",
                    "--branch",
                    &lock.upstream.tag,
                    "--",
                    &lock.upstream.repository,
                ])
                .arg(&source),
        )?;
    }
    verify_source(root, &lock)?;
    output(Command::new("docker").current_dir(root).args([
        "build",
        "--tag",
        &lock.runtime.image,
        "--file",
        "compatibility/oracle/Dockerfile",
        "compatibility/oracle",
    ]))?;
    let user = format!(
        "{}:{}",
        String::from_utf8_lossy(&output(Command::new("id").arg("-u"))?).trim(),
        String::from_utf8_lossy(&output(Command::new("id").arg("-g"))?).trim()
    );
    output(
        Command::new("docker")
            .args([
                "run",
                "--rm",
                "--security-opt",
                "label=disable",
                "--user",
                &user,
                "--volume",
            ])
            .arg(format!("{}:/work", root.display()))
            .args([
                "--workdir",
                "/work/.upstream/PHP_CodeSniffer",
                "--env",
                "COMPOSER=/work/compatibility/oracle/composer.json",
                "--env",
                "COMPOSER_VENDOR_DIR=/work/.upstream/PHP_CodeSniffer/vendor",
                "--env",
                "COMPOSER_CACHE_DIR=/tmp/composer-cache",
                "--entrypoint",
                "composer",
                &lock.runtime.image,
                "install",
                "--no-interaction",
                "--no-plugins",
                "--no-scripts",
                "--prefer-dist",
            ]),
    )?;
    let tools = root.join(".upstream/tools");
    fs::create_dir_all(&tools)?;
    let bashunit = tools.join("bashunit");
    if !bashunit.exists() {
        output(
            Command::new("curl")
                .args([
                    "--fail",
                    "--silent",
                    "--show-error",
                    "--location",
                    "--proto",
                    "=https",
                    "--output",
                ])
                .arg(&bashunit)
                .arg(&lock.bashunit.url),
        )?;
    }
    verify(root)?;
    println!("Pinned oracle setup and verification passed.");
    Ok(())
}

/// Keep full raw runs in ignored local storage, named by timestamp and process ID.
///
/// Reviewed summaries belong in compatibility/baselines; capture generation must
/// not populate that tracked directory. CI archives this raw tree separately.
pub(crate) fn artifacts(root: &Path, category: &str) -> Result<PathBuf> {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| Error::Invalid(error.to_string()))?
        .as_nanos();
    let path = root
        .join(".artifacts")
        .join(format!("{category}-{id}-{}", std::process::id()));
    fs::create_dir_all(&path)?;
    Ok(path)
}

/// Capture an oracle invocation and name its container for timeout cleanup.
///
/// Killing the Docker client does not guarantee that its container stops. On
/// timeout the named container is explicitly removed and the cleanup stderr is
/// retained. Ordinary nonzero exits remain available for the caller to interpret.
fn record(command: &mut Command, directory: &Path, timeout: Duration) -> Result<process::Capture> {
    let name = format!(
        "comb-oracle-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| Error::Invalid(error.to_string()))?
            .as_nanos()
    );
    let arguments = command
        .get_args()
        .map(|arg| arg.to_os_string())
        .collect::<Vec<_>>();
    let mut named = Command::new("docker");
    named
        .args(["run", "--name", &name])
        .args(arguments.into_iter().skip(1));
    let result = process::capture(&mut named, directory, timeout)?;
    if result.timed_out {
        let cleanup = Command::new("docker")
            .args(["rm", "--force", &name])
            .output()?;
        fs::write(directory.join("cleanup.stderr"), cleanup.stderr)?;
        return Err(Error::Blocked(format!(
            "oracle timed out; raw capture: {}",
            directory.display()
        )));
    }
    if result.exit_code.is_none() {
        return Err(Error::Blocked(format!(
            "oracle terminated abnormally; raw capture: {}",
            directory.display()
        )));
    }
    Ok(result)
}

/// Run upstream PHPUnit CS/CBF and Bash suites in disposable checkout copies.
///
/// Copies omit host ownership preservation so Git can trust the container-owned
/// repository without weakening ownership checks. Raw skips and deprecations are
/// retained under upstream's existing test configuration.
///
/// # Errors
///
/// Returns a blocker for any suite's nonzero exit, timeout, abnormal termination,
/// or failed verification. Capture and provisioning I/O errors are propagated.
pub fn test(root: &Path) -> Result<()> {
    verify(root)?;
    let lock = load(root)?;
    let directory = artifacts(root, "upstream-tests")?;
    let suites = [
        (
            "phpunit-cs",
            "cp -R /work/.upstream/PHP_CodeSniffer /tmp/oracle && cd /tmp/oracle && composer test -- --display-skipped",
        ),
        (
            "phpunit-cbf",
            "cp -R /work/.upstream/PHP_CodeSniffer /tmp/oracle && cd /tmp/oracle && PHP_CODESNIFFER_CBF=1 php vendor/bin/phpunit --group CBF --exclude-group nothing --no-coverage --display-skipped",
        ),
        (
            "end-to-end",
            "cp -R /work/.upstream/PHP_CodeSniffer /tmp/oracle && cd /tmp/oracle && bash /work/.upstream/tools/bashunit -p tests/EndToEndBash",
        ),
    ];
    let mut failed = Vec::new();
    for (name, script) in suites {
        let capture = record(
            docker(root, &lock, "sh").args(["-c", script]),
            &directory.join(name),
            Duration::from_secs(600),
        )?;
        println!(
            "{name}: exit {:?}; {}",
            capture.exit_code,
            directory.join(name).display()
        );
        if capture.exit_code != Some(0) {
            failed.push(name);
        }
    }
    if !failed.is_empty() {
        return Err(Error::Blocked(format!(
            "upstream baseline failures in {}; do not port around them",
            failed.join(", ")
        )));
    }
    Ok(())
}

/// Record upstream CLI output, defaults, and invalid-option exit behavior.
///
/// Nonzero option-error statuses are intentional observations, not parity results.
/// Captures use fresh containers and never write persistent upstream settings.
///
/// # Errors
///
/// Fails on verification/capture errors or a nonzero default-configuration export.
pub fn capture_cli(root: &Path) -> Result<()> {
    verify(root)?;
    let lock = load(root)?;
    let directory = artifacts(root, "cli")?;
    for (name, tool, args) in [
        ("phpcs-help", "phpcs", vec!["-h"]),
        ("phpcbf-help", "phpcbf", vec!["-h"]),
        ("installed-standards", "phpcs", vec!["-i"]),
        ("default-sniffs", "phpcs", vec!["-e"]),
        ("persistent-config", "phpcs", vec!["--config-show"]),
        ("phpcs-version", "phpcs", vec!["--version"]),
        ("phpcbf-version", "phpcbf", vec!["--version"]),
        (
            "phpcs-invalid-option",
            "phpcs",
            vec!["--comb-intentionally-invalid"],
        ),
        (
            "phpcbf-invalid-option",
            "phpcbf",
            vec!["--comb-intentionally-invalid"],
        ),
    ] {
        let mut command = docker(root, &lock, "php");
        command
            .arg(format!("/work/.upstream/PHP_CodeSniffer/bin/{tool}"))
            .args(args);
        record(&mut command, &directory.join(name), Duration::from_secs(30))?;
    }
    let defaults = record(
        docker(root, &lock, "php").args(["/work/compatibility/oracle/inventory.php", "--defaults"]),
        &directory.join("defaults"),
        Duration::from_secs(30),
    )?;
    if defaults.exit_code != Some(0) {
        return Err(Error::Blocked(format!(
            "default configuration export failed; see {}",
            directory.display()
        )));
    }
    println!("Raw CLI captures: {}", directory.display());
    Ok(())
}

/// Export or verify embedded help definitions without replacing an existing pin.
///
/// # Errors
///
/// Rejects oracle failures, changed metadata in check mode, and attempts to
/// overwrite an existing asset. Required oracle and artifact I/O errors propagate.
pub fn cli_data(root: &Path, check: bool) -> Result<()> {
    verify(root)?;
    let lock = load(root)?;
    let directory = artifacts(root, "cli-data")?;
    let result = record(
        docker(root, &lock, "php").arg("/work/compatibility/oracle/cli-help.php"),
        &directory,
        Duration::from_secs(30),
    )?;
    if result.exit_code != Some(0) {
        return Err(Error::Blocked(format!(
            "help export failed; see {}",
            directory.display()
        )));
    }
    let bytes = fs::read(directory.join("stdout.bin"))?;
    let data: Value = serde_json::from_slice(&bytes)?;
    if data["upstream_commit"] != lock.upstream.commit {
        return Err(Error::Blocked(
            "help export has the wrong upstream pin".into(),
        ));
    }
    let path = root.join("crates/cli/data/help.json");
    if check {
        let existing: Value = serde_json::from_slice(&fs::read(&path)?)?;
        if existing != data {
            return Err(Error::Blocked(
                "embedded help definitions differ from the oracle".into(),
            ));
        }
    } else {
        use std::io::Write;
        fs::create_dir_all(
            path.parent()
                .ok_or_else(|| Error::Invalid("missing help asset parent".into()))?,
        )?;
        let mut file = fs::File::options()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(&bytes)?;
    }
    println!(
        "Pinned CLI help definitions {}.",
        if check { "verified" } else { "exported" }
    );
    Ok(())
}

/// Run one informational CLI oracle case on a mirrored, read-only fixture copy.
pub(crate) fn cli_case(
    root: &Path,
    tool: &str,
    arguments: &[String],
    cwd: &Path,
    artifacts: &Path,
) -> Result<process::Capture> {
    if !matches!(tool, "phpcs" | "phpcbf") {
        return Err(Error::Invalid("invalid oracle command".into()));
    }
    let lock = load(root)?;
    let relative = cwd
        .strip_prefix(root)
        .map_err(|error| Error::Invalid(error.to_string()))?;
    let cwd = format!("/work/{}", relative.display());
    record(
        docker_at(root, &lock, "php", &cwd, true)
            .arg(format!("/work/.upstream/PHP_CodeSniffer/bin/{tool}"))
            .args(arguments),
        artifacts,
        Duration::from_secs(15),
    )
}

/// Observe resolved standard selection without parsing XML or running any sniff.
#[cfg(unix)]
pub(crate) fn config_discovery(
    root: &Path,
    workspace: &Path,
    artifacts: &Path,
) -> Result<process::Capture> {
    let lock = load(root)?;
    let relative = workspace
        .strip_prefix(root)
        .map_err(|error| Error::Invalid(error.to_string()))?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/config-discovery.php")
            .arg("/work/fixtures/config-discovery/cases.json")
            .arg(format!("/work/{}", relative.display())),
        artifacts,
        Duration::from_secs(15),
    )
}

/// Observe actual PHPCS tokenizer APIs with read-only inputs and no source execution.
pub(crate) fn tokenizer(
    root: &Path,
    input: &Path,
    mode: &str,
    artifacts: &Path,
) -> Result<process::Capture> {
    if !matches!(mode, "phpcs" | "phpcbf") {
        return Err(Error::Invalid("invalid tokenizer oracle mode".into()));
    }
    let lock = load(root)?;
    let relative = input
        .strip_prefix(root)
        .map_err(|error| Error::Invalid(error.to_string()))?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/tokenizer.php")
            .arg(format!("/work/{}", relative.display()))
            .arg(mode),
        artifacts,
        Duration::from_secs(30),
    )
}

/// Run the real pinned LineEndings rule on trusted generated XML and source data.
pub(crate) fn line_endings_batch(
    root: &Path,
    input: &Path,
    artifacts: &Path,
) -> Result<process::Capture> {
    let lock = load(root)?;
    let relative = input
        .strip_prefix(root)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/line-endings-batch.php")
            .arg(format!("/work/{}", relative.display())),
        artifacts,
        Duration::from_secs(30),
    )
}

/// Run the real pinned LineEndings rule on trusted generated XML and source data.
pub(crate) fn line_endings(
    root: &Path,
    input: &Path,
    artifacts: &Path,
) -> Result<process::Capture> {
    let lock = load(root)?;
    let relative = input
        .strip_prefix(root)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/line-endings.php")
            .arg(format!("/work/{}", relative.display())),
        artifacts,
        Duration::from_secs(30),
    )
}

/// Observe ordered XML metadata without constructing or registering sniffs.
pub(crate) fn xml_model(
    root: &Path,
    input: &Path,
    mode: &str,
    artifacts: &Path,
) -> Result<process::Capture> {
    if !matches!(mode, "phpcs" | "phpcbf") {
        return Err(Error::Invalid("invalid XML oracle mode".into()));
    }
    let lock = load(root)?;
    let relative = input
        .strip_prefix(root)
        .map_err(|error| Error::Invalid(error.to_string()))?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/xml-model.php")
            .arg(format!("/work/{}", relative.display()))
            .arg(mode),
        artifacts,
        Duration::from_secs(15),
    )
}

/// Observe local include traversal without constructing or registering sniffs.
pub(crate) fn xml_includes(
    root: &Path,
    workspace: &Path,
    mode: &str,
    artifacts: &Path,
) -> Result<process::Capture> {
    if !matches!(mode, "phpcs" | "phpcbf") {
        return Err(Error::Invalid("invalid mode".into()));
    }
    let lock = load(root)?;
    let path = workspace
        .strip_prefix(root)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/xml-includes.php")
            .arg(format!("/work/{}", path.display()))
            .arg(mode),
        artifacts,
        Duration::from_secs(30),
    )
}

/// Observe filesystem-only reference expansion with recursive XML processing intercepted.
pub(crate) fn reference_lookup(
    root: &Path,
    workspace: &Path,
    mode: &str,
    artifacts: &Path,
) -> Result<process::Capture> {
    if !matches!(mode, "phpcs" | "phpcbf") {
        return Err(Error::Invalid("invalid mode".into()));
    }
    let lock = load(root)?;
    let path = workspace
        .strip_prefix(root)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/reference-lookup.php")
            .arg(format!("/work/{}", path.display()))
            .arg(mode),
        artifacts,
        Duration::from_secs(30),
    )
}

/// Observe actual ruleset processing without constructor registration or PHP fixtures.
pub(crate) fn ruleset_plan(
    root: &Path,
    workspace: &Path,
    mode: &str,
    artifacts: &Path,
) -> Result<process::Capture> {
    if !matches!(mode, "phpcs" | "phpcbf") {
        return Err(Error::Invalid("invalid mode".into()));
    }
    let lock = load(root)?;
    let path = workspace
        .strip_prefix(root)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/ruleset-plan.php")
            .arg(format!("/work/{}", path.display()))
            .arg(mode),
        artifacts,
        Duration::from_secs(30),
    )
}

/// Apply reviewed Config options without running a file scan or loading extension code.
pub(crate) fn argument_settings(
    root: &Path,
    workspace: &Path,
    mode: &str,
    artifacts: &Path,
) -> Result<process::Capture> {
    if !matches!(mode, "phpcs" | "phpcbf") {
        return Err(Error::Invalid("invalid mode".into()));
    }
    let lock = load(root)?;
    let path = workspace
        .strip_prefix(root)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/argument-settings.php")
            .arg(format!("/work/{}", path.display()))
            .arg(mode),
        artifacts,
        Duration::from_secs(60),
    )
}

/// Export the pinned inventory and create or validate its manifest and coverage.
///
/// Creation refuses to overwrite an existing manifest, preserving native feature
/// statuses. Check mode compares upstream metadata and validates coverage without
/// replacing either file; raw exporter output is still retained as an artifact.
///
/// # Errors
///
/// Rejects exporter failures, malformed output, existing manifests in creation
/// mode, and drift in check mode. Oracle verification and I/O errors propagate.
pub fn inventory(root: &Path, check: bool) -> Result<()> {
    verify(root)?;
    let lock = load(root)?;
    let directory = artifacts(root, "inventory")?;
    let result = record(
        docker(root, &lock, "php").arg("/work/compatibility/oracle/inventory.php"),
        &directory,
        Duration::from_secs(60),
    )?;
    if result.exit_code != Some(0) {
        return Err(Error::Blocked(format!(
            "inventory exporter failed; see {}",
            directory.display()
        )));
    }
    let inventory: Value = serde_json::from_slice(&fs::read(directory.join("stdout.bin"))?)?;
    let entries = inventory["features"]
        .as_array()
        .ok_or_else(|| Error::Invalid("inventory has no features".into()))?;
    let features = entries
        .iter()
        .map(|feature| {
            let mut feature = feature.clone();
            feature["status"] = json!("unstarted");
            feature["reason"] =
                json!("Native implementation and differential cases are not implemented.");
            feature["implementation_path"] = Value::Null;
            feature["test_ids"] = json!([]);
            feature
        })
        .collect::<Vec<_>>();
    let manifest = json!({"schema_version": 1, "upstream": {"tag": lock.upstream.tag, "commit": lock.upstream.commit}, "inventory": inventory, "features": features});
    let path = root.join("compatibility/manifest.json");
    if check {
        let existing: Value = serde_json::from_slice(&fs::read(&path)?)?;
        if existing["upstream"] != manifest["upstream"]
            || existing["inventory"] != manifest["inventory"]
        {
            return Err(Error::Blocked(
                "tracked inventory differs from the pinned oracle export".into(),
            ));
        }
    } else if path.exists() {
        return Err(Error::Blocked("manifest already exists; use inventory --check to avoid overwriting implementation status".into()));
    } else {
        let mut file = fs::File::options()
            .write(true)
            .create_new(true)
            .open(&path)?;
        serde_json::to_writer_pretty(&mut file, &manifest)?;
    }
    coverage(root, check)?;
    println!(
        "{} features; inventory {}.",
        entries.len(),
        if check { "verified" } else { "created" }
    );
    Ok(())
}

/// Generate or check declared coverage without requiring a running PHP oracle.
///
/// # Errors
///
/// Rejects malformed feature bookkeeping, stale summaries in check mode, and
/// failures reading or writing the manifest and generated document.
pub fn coverage(root: &Path, check: bool) -> Result<()> {
    let manifest: Value =
        serde_json::from_slice(&fs::read(root.join("compatibility/manifest.json"))?)?;
    let summary = comb_xtask::manifest::coverage(&manifest).map_err(Error::Invalid)?;
    let path = root.join("compatibility/COVERAGE.md");
    if check {
        if fs::read_to_string(path)? != summary {
            return Err(Error::Blocked(
                "coverage summary is stale; run cargo xtask coverage".into(),
            ));
        }
    } else {
        fs::write(path, summary)?;
    }
    Ok(())
}

/// Capture an upstream-only baseline with raw samples and controller provenance.
///
/// The PHP helper measures child spawn through exit and output file close;
/// Docker startup and this controller are outside each sample's timing interval.
/// Warmups are retained but excluded from statistics. This establishes no native
/// parity, speedup, or process-tree CPU/RSS measurement.
///
/// # Errors
///
/// Rejects inventory drift, benchmark failures, invalid sample data, and missing
/// host provenance. Verification, capture, serialization, and I/O errors propagate.
pub fn bench(root: &Path, workers: u32, runs: u32) -> Result<()> {
    inventory(root, true)?;
    let lock = load(root)?;
    let manifest: Value =
        serde_json::from_slice(&fs::read(root.join("compatibility/manifest.json"))?)?;
    if manifest["upstream"]["commit"] != lock.upstream.commit {
        return Err(Error::Blocked(
            "benchmark manifest differs from the pinned oracle".into(),
        ));
    }
    let directory = artifacts(root, "oracle-benchmark")?;
    let mut hashes = BTreeMap::new();
    for path in [
        "upstream.lock.json",
        "Cargo.lock",
        "compatibility/oracle/bench.php",
        "compatibility/oracle/inventory.php",
        "crates/xtask/src/oracle.rs",
        "crates/xtask/src/process.rs",
        "crates/xtask/src/statistics.rs",
        "benchmarks/corpora/phpcs-source.json",
    ] {
        hashes.insert(
            path,
            format!("{:x}", Sha256::digest(fs::read(root.join(path))?)),
        );
    }
    let controller = json!({
        "git_commit": String::from_utf8_lossy(&output(Command::new("git").current_dir(root).args(["rev-parse", "HEAD"]))?).trim(),
        "git_status": String::from_utf8_lossy(&output(Command::new("git").current_dir(root).args(["status", "--porcelain"]))?),
        "source_sha256": hashes,
        "host_load_before": fs::read_to_string("/proc/loadavg")?,
        "profile": "development controller outside measured PHP child intervals"
    });
    fs::write(
        directory.join("controller.json"),
        serde_json::to_vec_pretty(&controller)?,
    )?;
    let result = record(
        docker(root, &lock, "php").args([
            "/work/compatibility/oracle/bench.php",
            &workers.to_string(),
            &runs.to_string(),
        ]),
        &directory,
        Duration::from_secs(600),
    )?;
    if result.exit_code != Some(0) {
        return Err(Error::Blocked(format!(
            "oracle benchmark failed; see {}",
            directory.display()
        )));
    }
    let mut samples: Value = serde_json::from_slice(&fs::read(directory.join("stdout.bin"))?)?;
    samples["controller"] = controller;
    let times = samples["samples"]
        .as_array()
        .ok_or_else(|| Error::Invalid("missing benchmark samples".into()))?
        .iter()
        .filter(|sample| sample["warmup"] == false)
        .map(|sample| {
            sample["wall_ns"]
                .as_u64()
                .ok_or_else(|| Error::Invalid("invalid benchmark duration".into()))
        })
        .collect::<Result<Vec<_>>>()?;
    if times.len() != runs as usize {
        return Err(Error::Blocked(
            "benchmark sample count differs from requested runs".into(),
        ));
    }
    let summary = comb_xtask::statistics::summarize(&times)
        .ok_or_else(|| Error::Invalid("empty benchmark samples".into()))?;
    samples["summary"] = serde_json::to_value(&summary)?;
    samples["upstream_lock"] = serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    samples["image_id"] = json!(
        String::from_utf8_lossy(&output(Command::new("docker").args([
            "image",
            "inspect",
            &lock.runtime.image,
            "--format",
            "{{.Id}}"
        ]))?)
        .trim()
    );
    samples["host"] = json!({
        "os": std::env::consts::OS,
        "architecture": std::env::consts::ARCH,
        "available_parallelism": std::thread::available_parallelism()?.get(),
        "cpu": fs::read_to_string("/proc/cpuinfo")?.lines().find(|line| line.starts_with("model name")),
        "memory": fs::read_to_string("/proc/meminfo")?.lines().next(),
        "kernel": String::from_utf8_lossy(&output(Command::new("uname").arg("-a"))?).trim(),
        "filesystem": String::from_utf8_lossy(&output(Command::new("stat").args(["-f", "-c", "%T"]).arg(root))?).trim(),
        "load": fs::read_to_string("/proc/loadavg")?,
        "power_mode": null,
        "cpu_affinity": "not set",
        "runner": "developer workstation, not a dedicated regression runner"
    });
    fs::write(
        directory.join("samples.json"),
        serde_json::to_vec_pretty(&samples)?,
    )?;
    let mut csv = String::from("index,warmup,wall_ns,exit_code,stdout_sha256,stderr_sha256\n");
    for sample in samples["samples"]
        .as_array()
        .ok_or_else(|| Error::Invalid("missing samples".into()))?
    {
        csv.push_str(&format!(
            "{},{},{},{},{},{}\n",
            sample["index"],
            sample["warmup"],
            sample["wall_ns"],
            sample["exit_code"],
            sample["stdout_sha256"].as_str().unwrap_or(""),
            sample["stderr_sha256"].as_str().unwrap_or("")
        ));
    }
    fs::write(directory.join("samples.csv"), csv)?;
    fs::write(
        directory.join("SUMMARY.md"),
        format!(
            "# Oracle baseline\n\nPHPCS {} at {}. Corpus: phpcs-source. Workers: {}. Cache: disabled.\n\n{} measured samples after 3 warmups. Median: {} ns. p95: {} ns.\nMin/max: {}/{} ns. IQR: {} ns. Quantiles: nearest-rank.\n\nTiming covers PHP child spawn through exit and output file close inside the container.\nDocker startup is outside this interval. Host process duration is recorded separately\nin process.json. CPU and process-tree RSS are unavailable. Developer workstation\nmeasurements are informational. Raw samples and provenance are in samples.json and samples.csv.\n\nThis is an upstream baseline only. Native parity and paired speed comparisons are blocked.\n",
            lock.upstream.tag,
            lock.upstream.commit,
            workers,
            summary.samples,
            summary.median_ns,
            summary.p95_ns,
            summary.min_ns,
            summary.max_ns,
            summary.iqr_ns
        ),
    )?;
    println!(
        "Oracle-only baseline: {}. Native parity and speedup are not measured.",
        directory.display()
    );
    Ok(())
}

/// Observe literal configuration data and exact Config serialization without file writes.
pub(crate) fn persistent_data(root: &Path, artifacts: &Path) -> Result<process::Capture> {
    let lock = load(root)?;
    record(
        docker_at(root, &lock, "php", "/tmp", true)
            .arg("/work/compatibility/oracle/persistent-data.php"),
        artifacts,
        Duration::from_secs(15),
    )
}

/// Run disposable Config copies under the host UID/GID so permission checks are
/// comparable with native execution. Only the fixture mount permits writes.
pub(crate) fn config_commands(
    root: &Path,
    workspace: &Path,
    mode: &str,
    artifacts: &Path,
) -> Result<process::Capture> {
    if !matches!(mode, "phpcs" | "phpcbf") {
        return Err(Error::Invalid("invalid config command mode".into()));
    }
    let lock = load(root)?;
    let user = format!(
        "{}:{}",
        String::from_utf8_lossy(&output(Command::new("id").arg("-u"))?).trim(),
        String::from_utf8_lossy(&output(Command::new("id").arg("-g"))?).trim()
    );
    record(
        Command::new("docker")
            .args([
                "run",
                "--rm",
                "--init",
                "--user",
                &user,
                "--network",
                "none",
                "--security-opt",
                "label=disable",
                "--volume",
            ])
            .arg(format!("{}:/work:ro", root.display()))
            .arg("--volume")
            .arg(format!("{}:/fixtures:rw", workspace.display()))
            .args([
                "--workdir",
                "/tmp",
                "--env",
                "LC_ALL=C",
                "--env",
                "LANG=C",
                "--env",
                "TERM=dumb",
                "--entrypoint",
                "php",
                &lock.runtime.image,
            ])
            .arg("/work/compatibility/oracle/config-commands.php")
            .arg(mode),
        artifacts,
        Duration::from_secs(60),
    )
}
