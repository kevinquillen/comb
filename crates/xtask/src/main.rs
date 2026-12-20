mod config_commands_parity;
mod config_parity;
mod dev_catalog;
mod engine_parity;
mod includes_parity;
mod native_cli_parity;
mod native_tokenizer;
mod oracle;
mod parity;
mod persistent_parity;
mod plan_parity;
mod project_probes;
mod reference_parity;
mod settings_parity;
mod status;
mod tokenizer_parity;
mod xml_parity;

use std::env;
use std::fmt;
use std::io;
use std::path::Path;
use std::process::ExitCode;

/// Distinguish invalid requests and missing gates from I/O and decoding errors.
#[derive(Debug)]
enum Error {
    Io(io::Error),
    Json(serde_json::Error),
    Invalid(String),
    Blocked(String),
    LintFindings(u8),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::Json(error) => write!(formatter, "{error}"),
            Self::Invalid(message) => write!(formatter, "{message}"),
            Self::Blocked(message) => write!(formatter, "BLOCKED: {message}"),
            Self::LintFindings(code) => write!(formatter, "native lint findings (exit {code})"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

type Result<T> = std::result::Result<T, Error>;

/// Dispatch implemented development commands and explicitly block absent gates.
///
/// These commands operate on the workspace, independently of the caller's
/// working directory. Oracle execution is explicit; no command supplies an
/// implicit PHP fallback to the native entry points.
fn run(arguments: &[String]) -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    match arguments
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["upstream", "setup"] => oracle::setup(&root),
        ["upstream", "verify"] => {
            oracle::verify(&root).map(|_| println!("Pinned oracle verified."))
        }
        ["upstream", "test"] => oracle::test(&root),
        ["upstream", "capture"] => oracle::capture_cli(&root),
        ["upstream", "cli-data"] => oracle::cli_data(&root, false),
        ["upstream", "cli-data", "--check"] => oracle::cli_data(&root, true),
        ["projects", "fetch"] => project_probes::fetch(&root),
        ["projects", "verify"] => project_probes::verify(&root),
        ["parity", "--suite", "project-probes"] => project_probes::run(&root),
        ["dev-catalog"] => dev_catalog::run(&root, false),
        ["dev-catalog", "--check"] => dev_catalog::run(&root, true),
        ["inventory"] => oracle::inventory(&root, false),
        ["parity", "--suite", "line-endings-batch"] => engine_parity::run_batch(&root, false),
        ["parity", "--suite", "line-endings-batch", "--oracle-only"] => engine_parity::run_batch(&root, true),
        ["lint", "--standard", ruleset, files @ ..] => engine_parity::lint(&root, ruleset, files),
        ["parity", "--suite", "line-endings-engine", "--oracle-only"] => engine_parity::run(&root, true),
        ["parity", "--suite", "line-endings-engine"] => engine_parity::run(&root, false),
        ["parity", "--suite", "tokenizer-ellipsis"] => tokenizer_parity::run_ellipsis(&root, false),
        ["parity", "--suite", "tokenizer-ellipsis", "--oracle-only"] => tokenizer_parity::run_ellipsis(&root, true),
        ["parity", "--suite", "tokenizer-closures"] => tokenizer_parity::run_closures(&root, false),
        ["parity", "--suite", "tokenizer-closures", "--oracle-only"] => tokenizer_parity::run_closures(&root, true),
        ["parity", "--suite", "tokenizer-types"] => tokenizer_parity::run_types(&root, false),
        ["parity", "--suite", "tokenizer-types", "--oracle-only"] => tokenizer_parity::run_types(&root, true),
        ["parity", "--suite", "tokenizer-constructs"] => tokenizer_parity::run_constructs(&root, false),
        ["parity", "--suite", "tokenizer-constructs", "--oracle-only"] => tokenizer_parity::run_constructs(&root, true),
        ["parity", "--suite", "tokenizer-iteration"] => tokenizer_parity::run_iteration(&root, false),
        ["parity", "--suite", "tokenizer-iteration", "--oracle-only"] => tokenizer_parity::run_iteration(&root, true),
        ["parity", "--suite", "tokenizer-operators"] => tokenizer_parity::run_operators(&root, false),
        ["parity", "--suite", "tokenizer-operators", "--oracle-only"] => tokenizer_parity::run_operators(&root, true),
        ["parity", "--suite", "tokenizer-loading"] => tokenizer_parity::run_loading(&root, false),
        ["parity", "--suite", "tokenizer-loading", "--oracle-only"] => tokenizer_parity::run_loading(&root, true),
        ["parity", "--suite", "tokenizer-casts"] => tokenizer_parity::run_casts(&root, false),
        ["parity", "--suite", "tokenizer-casts", "--oracle-only"] => tokenizer_parity::run_casts(&root, true),
        ["parity", "--suite", "tokenizer-construction"] => tokenizer_parity::run_construction(&root, false),
        ["parity", "--suite", "tokenizer-construction", "--oracle-only"] => tokenizer_parity::run_construction(&root, true),
        ["parity", "--suite", "tokenizer-expressions"] => tokenizer_parity::run_expressions(&root, false),
        ["parity", "--suite", "tokenizer-expressions", "--oracle-only"] => tokenizer_parity::run_expressions(&root, true),
        ["parity", "--suite", "tokenizer-conditionals"] => tokenizer_parity::run_conditionals(&root, false),
        ["parity", "--suite", "tokenizer-conditionals", "--oracle-only"] => tokenizer_parity::run_conditionals(&root, true),
        ["parity", "--suite", "tokenizer-signatures"] => tokenizer_parity::run_signatures(&root, false),
        ["parity", "--suite", "tokenizer-signatures", "--oracle-only"] => tokenizer_parity::run_signatures(&root, true),
        ["parity", "--suite", "tokenizer-members"] => tokenizer_parity::run_members(&root, false),
        ["parity", "--suite", "tokenizer-members", "--oracle-only"] => tokenizer_parity::run_members(&root, true),
        ["parity", "--suite", "tokenizer-arrays"] => tokenizer_parity::run_arrays(&root, false),
        ["parity", "--suite", "tokenizer-arrays", "--oracle-only"] => tokenizer_parity::run_arrays(&root, true),
        ["parity", "--suite", "tokenizer-classes"] => tokenizer_parity::run_classes(&root, false),
        ["parity", "--suite", "tokenizer-classes", "--oracle-only"] => tokenizer_parity::run_classes(&root, true),
        ["parity", "--suite", "tokenizer-docblocks"] => tokenizer_parity::run_docblocks(&root, false),
        ["parity", "--suite", "tokenizer-docblocks", "--oracle-only"] => tokenizer_parity::run_docblocks(&root, true),
        ["parity", "--suite", "tokenizer-namespaces"] => tokenizer_parity::run_namespaces(&root, false),
        ["parity", "--suite", "tokenizer-namespaces", "--oracle-only"] => tokenizer_parity::run_namespaces(&root, true),
        ["parity", "--suite", "tokenizer-functions"] => tokenizer_parity::run_functions(&root, false),
        ["parity", "--suite", "tokenizer-functions", "--oracle-only"] => tokenizer_parity::run_functions(&root, true),
        ["parity", "--suite", "tokenizer-flat"] => tokenizer_parity::run_flat(&root, false),
        ["parity", "--suite", "tokenizer-flat", "--oracle-only"] => tokenizer_parity::run_flat(&root, true),
        ["inventory", "--check"] => oracle::inventory(&root, true),
        ["coverage"] => oracle::coverage(&root, false),
        ["coverage", "--check"] => oracle::coverage(&root, true),
        ["status"] => status::run(&root, status::Mode::Refresh),
        ["status", "--check"] => status::run(&root, status::Mode::Check),
        ["status", "--review"] => status::run(&root, status::Mode::Review),
        [
            "bench",
            "--oracle",
            "--corpus",
            "phpcs-source",
            "--workers",
            workers,
            "--runs",
            runs,
        ] => {
            let workers = workers
                .parse::<u32>()
                .map_err(|_| Error::Invalid("workers must be an integer in 1..=64".into()))?;
            let runs = runs
                .parse::<u32>()
                .map_err(|_| Error::Invalid("runs must be an integer in 15..=1000".into()))?;
            if !(1..=64).contains(&workers) || !(15..=1000).contains(&runs) {
                return Err(Error::Invalid(
                    "workers must be in 1..=64 and runs in 15..=1000".into(),
                ));
            }
            oracle::bench(&root, workers, runs)
        }
        ["parity", "--suite", "cli-info"] => parity::cli_info(&root, false),
        ["parity", "--suite", "cli-info", "--oracle-only"] => parity::cli_info(&root, true),
        ["parity", "--suite", "config-discovery"] => config_parity::run(&root, false),
        ["parity", "--suite", "config-discovery", "--oracle-only"] => config_parity::run(&root, true),
        ["parity", "--suite", "xml-includes"] => includes_parity::run(&root,false),
        ["parity", "--suite", "xml-includes", "--oracle-only"] => includes_parity::run(&root,true),
        ["parity", "--suite", "xml-model"] => xml_parity::run(&root, false),
        ["parity", "--suite", "xml-model", "--oracle-only"] => xml_parity::run(&root, true),
        ["parity", "--suite", "reference-lookup"] => reference_parity::run(&root, false),
        ["parity", "--suite", "reference-lookup", "--oracle-only"] => reference_parity::run(&root, true),
        ["parity", "--suite", "native-cli"] => native_cli_parity::run(&root, false),
        ["parity", "--suite", "native-cli", "--oracle-only"] => native_cli_parity::run(&root, true),
        ["parity", "--suite", "ruleset-plan"] => plan_parity::run(&root, false),
        ["parity", "--suite", "ruleset-plan", "--oracle-only"] => plan_parity::run(&root, true),
        ["parity", "--suite", "config-commands"] => config_commands_parity::run(&root, false),
        ["parity", "--suite", "config-commands", "--oracle-only"] => config_commands_parity::run(&root, true),
        ["parity", "--suite", "persistent-data"] => persistent_parity::run(&root, false),
        ["parity", "--suite", "persistent-data", "--oracle-only"] => persistent_parity::run(&root, true),
        ["parity", "--suite", "argument-settings"] => settings_parity::run(&root, false),
        ["parity", "--suite", "argument-settings", "--oracle-only"] => settings_parity::run(&root, true),
        ["tokenize", "--raw", path] => native_tokenizer::dump(&root, path),
        ["parity", "--suite", "tokenizer"] => tokenizer_parity::run(&root, false),
        ["parity", "--suite", "tokenizer", "--oracle-only"] => tokenizer_parity::run(&root, true),
        ["parity", "--suite", "all"] => Err(Error::Blocked(
            "full parity is not implemented: only focused cli-info, config-discovery, xml-model, xml-includes, reference-lookup, ruleset-plan, argument-settings, persistent-data, config-commands, tokenizer-flat, line-endings-engine, line-endings-batch, native-cli, tokenizer-functions, tokenizer-namespaces, tokenizer-docblocks, tokenizer-classes, tokenizer-arrays, tokenizer-members, tokenizer-signatures, tokenizer-conditionals, tokenizer-expressions, tokenizer-construction, tokenizer-casts, tokenizer-loading, tokenizer-operators, tokenizer-iteration, tokenizer-constructs, tokenizer-types, tokenizer-closures, tokenizer-ellipsis, and project-probes suites are available; complete configuration, tokenizer, sniff, report, fixer, cache, parallel, and corpus suites remain pending".into()
        )),
        ["parity", "--suite", suite] => Err(Error::Blocked(format!(
            "parity suite '{suite}' is not implemented; available focused suites: cli-info, config-discovery, xml-model, xml-includes, reference-lookup, ruleset-plan, argument-settings, persistent-data, config-commands, tokenizer-flat, line-endings-engine, line-endings-batch, native-cli, tokenizer-functions, tokenizer-namespaces, tokenizer-docblocks, tokenizer-classes, tokenizer-arrays, tokenizer-members, tokenizer-signatures, tokenizer-conditionals, tokenizer-expressions, tokenizer-construction, tokenizer-casts, tokenizer-loading, tokenizer-operators, tokenizer-iteration, tokenizer-constructs, tokenizer-types, tokenizer-closures, tokenizer-ellipsis, project-probes"
        ))),
        ["bench", ..] | ["package-test", ..] => Err(Error::Blocked(
            "this xtask command is not implemented; no benchmark or packaging gate has passed"
                .into(),
        )),
        [] | ["--help"] | ["-h"] => {
            println!(
                "Development tooling for Comb\n\nCommands:\n  upstream setup\n  upstream verify\n  upstream test\n  upstream capture\n  upstream cli-data [--check]\n  dev-catalog [--check]\n  projects fetch\n  projects verify\n  parity --suite project-probes\n  inventory [--check]\n  coverage [--check]\n  status [--check | --review]\n  parity --suite cli-info [--oracle-only]\n  parity --suite config-discovery [--oracle-only]\n  parity --suite xml-model [--oracle-only]\n  parity --suite xml-includes [--oracle-only]\n  parity --suite reference-lookup [--oracle-only]\n  parity --suite ruleset-plan [--oracle-only]\n  parity --suite argument-settings [--oracle-only]\n  parity --suite persistent-data [--oracle-only]\n  parity --suite config-commands [--oracle-only]\n  parity --suite tokenizer --oracle-only\n  parity --suite tokenizer-flat [--oracle-only]\n  parity --suite tokenizer-functions [--oracle-only]\n  parity --suite tokenizer-namespaces [--oracle-only]\n  parity --suite tokenizer-docblocks [--oracle-only]\n  parity --suite tokenizer-classes [--oracle-only]\n  parity --suite tokenizer-arrays [--oracle-only]\n  parity --suite tokenizer-members [--oracle-only]\n  parity --suite tokenizer-signatures [--oracle-only]\n  parity --suite tokenizer-conditionals [--oracle-only]\n  parity --suite tokenizer-expressions [--oracle-only]\n  parity --suite tokenizer-construction [--oracle-only]\n  parity --suite tokenizer-casts [--oracle-only]\n  parity --suite tokenizer-loading [--oracle-only]\n  parity --suite tokenizer-operators [--oracle-only]\n  parity --suite tokenizer-iteration [--oracle-only]\n  parity --suite tokenizer-constructs [--oracle-only]\n  parity --suite tokenizer-types [--oracle-only]\n  parity --suite tokenizer-closures [--oracle-only]\n  parity --suite tokenizer-ellipsis [--oracle-only]\n  parity --suite line-endings-engine [--oracle-only]\n  parity --suite line-endings-batch [--oracle-only]\n  parity --suite native-cli [--oracle-only]\n  lint --standard <xml> <file>...\n  tokenize --raw <file>\n  bench --oracle --corpus phpcs-source --workers N --runs N\n\nFull parity, comparative benchmarks, and packaging remain explicit blockers."
            );
            Ok(())
        }
        _ => Err(Error::Invalid("unknown xtask command; use --help".into())),
    }
}

/// Reject non-UTF-8 arguments without panicking and report failures on stderr.
fn main() -> ExitCode {
    let arguments = env::args_os()
        .skip(1)
        .map(|argument| {
            argument
                .into_string()
                .map_err(|_| Error::Invalid("xtask arguments must be valid UTF-8".into()))
        })
        .collect::<Result<Vec<_>>>();
    match arguments.and_then(|arguments| run(&arguments)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Error::LintFindings(code)) => ExitCode::from(code),
        Err(error) => {
            eprintln!("xtask: {error}");
            ExitCode::FAILURE
        }
    }
}
