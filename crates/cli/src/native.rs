//! First fail-closed Runner profile over shared startup and the serial native engine.
use crate::{Command, Output, error};
use comb_config::{
    ruleset::{
        catalog::SniffTarget,
        settings::{ExtensionKey, Settings},
    },
    startup::Loaded,
};
use std::{collections::BTreeSet, io::Read, path::PathBuf};

/// Keep execution failures typed until the CLI output boundary.
#[derive(Debug)]
enum Error {
    Unsupported(&'static str),
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    Engine(comb_engine::Error),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported(feature) => {
                write!(f, "Native analysis is not implemented for {feature}.")
            }
            Self::Read { path, source } => write!(f, "Cannot read {}: {source}", path.display()),
            Self::Engine(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Engine(e) => Some(e),
            Self::Unsupported(_) => None,
        }
    }
}
impl From<&'static str> for Error {
    fn from(feature: &'static str) -> Self {
        Self::Unsupported(feature)
    }
}
impl From<comb_engine::Error> for Error {
    fn from(error: comb_engine::Error) -> Self {
        Self::Engine(error)
    }
}

/// Validate the supported execution profile before reading sources or emitting JSON.
/// All results are buffered so a later unsupported source cannot produce a clean
/// partial report. No PHP, extension code, report destination or cache is executed.
pub(super) fn execute(command: Command, loaded: Loaded<SniffTarget>) -> Output {
    run(command, loaded)
        .unwrap_or_else(|failure| error(command, format!("ERROR: {failure}").as_bytes(), b"", b""))
}

/// Execute quiet JSON checking with default settings and explicit physical files.
fn run(command: Command, loaded: Loaded<SniffTarget>) -> Result<Output, Error> {
    if command != Command::Phpcs {
        return Err("fixing".into());
    }
    validate(&loaded.settings).map_err(Error::Unsupported)?;
    if loaded
        .selected
        .plan
        .runtime
        .data()
        .entries()
        .iter()
        .any(|(key, _)| key != b"installed_paths")
    {
        return Err("additional runtime configuration".into());
    }
    if !loaded.registration.restrictions.is_empty() || !loaded.registration.exclusions.is_empty() {
        return Err("registration restrictions or exclusions".into());
    }
    if loaded.selected.plan.sniffs.is_empty() {
        return Ok(error(
            command,
            b"ERROR: No sniffs were registered.",
            b"",
            b"",
        ));
    }
    let configuration = comb_engine::Configuration::from_plan(loaded.selected.plan)?;
    let mut seen = BTreeSet::new();
    let mut results = Vec::new();
    for path in &loaded.settings.files {
        if !path.is_file() {
            return Err("directory discovery or non-regular source files".into());
        }
        let name = path.to_str().ok_or("non-UTF-8 report paths")?;
        if !name.is_ascii() || name.bytes().any(|b| b < 32) {
            return Err("non-ASCII or control-character report paths".into());
        }
        if !matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("php" | "inc")
        ) {
            return Err("other source extensions".into());
        }
        if !seen.insert(path.clone()) {
            continue;
        }
        let mut source = Vec::new();
        std::fs::File::open(path)
            .and_then(|f| f.take(8 * 1024 * 1024 + 1).read_to_end(&mut source))
            .map_err(|source| Error::Read {
                path: path.clone(),
                source,
            })?;
        if source.len() > 8 * 1024 * 1024 {
            return Err("source inputs larger than 8 MiB".into());
        }
        if source.windows(6).any(|s| s.eq_ignore_ascii_case(b"phpcs:")) {
            return Err("source annotations".into());
        }
        let analysis = comb_engine::check(&configuration, &source)?;
        if !source.is_empty() && analysis.eol_metric.is_none() {
            return Err("files without PHP open tags".into());
        }
        results.push((name, analysis));
    }
    let exit_code = results.iter().fold(0, |code, (_, a)| code | a.exit_code());
    let report = results
        .iter()
        .map(|(name, a)| (*name, a))
        .collect::<Vec<_>>();
    let stdout = comb_engine::json_report(&report)?;
    Ok(Output {
        stdout,
        stderr: vec![],
        exit_code,
    })
}

/// Reject settings whose effects are not implemented rather than approximating them.
fn validate(s: &Settings) -> Result<(), &'static str> {
    if !s.quiet || s.reports != [(ExtensionKey::Bytes(b"json".to_vec()), None)] {
        return Err("reports other than quiet JSON (-q --report=json)");
    }
    if s.files.is_empty()
        || s.files.len() > 1000
        || s.stdin
        || s.stdin_content.is_some()
        || s.stdin_path.is_some()
    {
        return Err("stdin, empty inputs or more than 1000 explicit files");
    }
    if !s.bootstrap.is_empty()
        || s.filter.is_some()
        || s.interactive
        || s.explain
        || s.generator.is_some()
    {
        return Err("bootstrap, filters, interactive checking, explanation or generators");
    }
    if s.cache
        || s.cache_file.is_some()
        || s.report_file.is_some()
        || s.basepath.is_some()
        || !s.ignored.is_empty()
    {
        return Err("cache, report destinations, basepath or ignore patterns");
    }
    if s.encoding != b"utf-8"
        || s.tab_width != 0
        || s.parallel != 1
        || s.error_severity != 5
        || s.warning_severity != 5
    {
        return Err("alternate encoding, tab width, workers or severity settings");
    }
    if s.verbosity != 0
        || s.show_sources
        || s.show_progress
        || !s.record_errors
        || s.local
        || s.track_time
        || s.colors
        || !s.suffix.is_empty()
    {
        return Err("additional presentation or processing settings");
    }
    if s.extensions
        != [
            ExtensionKey::Bytes(b"php".to_vec()),
            ExtensionKey::Bytes(b"inc".to_vec()),
        ]
    {
        return Err("custom extension filtering");
    }
    Ok(())
}
