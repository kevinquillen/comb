//! Supported Config construction before ruleset loading or native analysis.
use crate::{
    discovery::{self, Source},
    persistent::{Data, Runtime},
    ruleset::settings::{self, Settings},
};
use std::path::Path;

/// Initialized settings and runtime data after argv and project discovery.
///
/// The source records constructor selection, before later XML arguments. No
/// selected XML or source content has been read. Callers may next capture chosen
/// nonterminal stdin, then plan/apply XML. Runtime data does not reapply defaults.
#[derive(Debug)]
pub struct Startup {
    pub settings: Settings,
    pub runtime: Runtime,
    pub source: Source,
}

/// Supported loaded configuration; selected sniff files are still unregistered.
/// The selected plan retains root order, XML provenance, metadata and final runtime
/// data. Settings include ordered XML args/file defaults over constructor state.
#[derive(Debug)]
pub struct Loaded<T = std::path::PathBuf> {
    pub registration: RegistrationSelection,
    pub selected: crate::ruleset::includes::SelectedPlan<T>,
    pub settings: Settings,
}

/// Class-name keys passed to registration, without loading or executing rules.
/// Initial CLI lists are snapshotted before XML. Final cache=true clears both
/// lists, as upstream does. These keys do not filter the retained plan's file list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistrationSelection {
    pub restrictions: Vec<Vec<u8>>,
    pub exclusions: Vec<Vec<u8>>,
}
impl RegistrationSelection {
    /// Translate prepared sniff codes to ASCII-lowercase PHP class identities.
    fn classes(codes: &[Vec<u8>]) -> Vec<Vec<u8>> {
        let mut seen = std::collections::BTreeSet::new();
        codes
            .iter()
            .map(|code| {
                let parts = code.split(|b| *b == b'.').collect::<Vec<_>>();
                let mut value = parts
                    .first()
                    .copied()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                value.extend_from_slice(b"\\sniffs\\");
                value.extend_from_slice(
                    &parts
                        .get(1)
                        .copied()
                        .unwrap_or_default()
                        .to_ascii_lowercase(),
                );
                value.push(b'\\');
                value.extend_from_slice(
                    &parts
                        .get(2)
                        .copied()
                        .unwrap_or_default()
                        .to_ascii_lowercase(),
                );
                value.extend_from_slice(b"sniff");
                value
            })
            .filter(|name| seen.insert(name.clone()))
            .collect()
    }
}

/// Failure while loading selected roots or applying their supported settings.
#[derive(Debug)]
pub enum LoadError {
    Plan(crate::ruleset::includes::Error),
    Settings(settings::Error),
}
impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Plan(e) => e.fmt(f),
            Self::Settings(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Plan(e) => Some(e),
            Self::Settings(e) => Some(e),
        }
    }
}

/// Load the constructor-selected roots and apply their ordered configuration.
///
/// Call after any explicitly selected stdin capture. Initial settings/runtime and
/// the original standard queue stay unchanged. All top-level XML is resolved first;
/// XML standard arguments do not redirect that queue. No selected PHP, autoload
/// code, registry, listeners or analysis executes. A successful result is metadata,
/// not proof that its selected sniffs can run natively.
/// Registration restrictions snapshot constructor lists before XML; final cache
/// state can clear them. XML-only lists remain settings without changing that snapshot.
/// Missing-reference diagnostics are finalized after deferred XML settings, so
/// reached input/settings failures supersede those cached messages as upstream does.
///
/// ```
/// use comb_config::{persistent::Data, ruleset::Mode, startup};
/// let directory = tempfile::tempdir()?;
/// std::fs::write(directory.path().join("phpcs.xml"), b"<ruleset name='Project'/>")?;
/// let initial = startup::initialize(&[], directory.path(), directory.path(), &Data::default())?;
/// let loaded = startup::load(&initial, Mode::Check, directory.path(), directory.path())?;
/// assert_eq!(loaded.selected.name, b"Project");
/// assert!(loaded.selected.plan.sniffs.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
/// Propagates selected-root validation, traversal and settings errors without a
/// partial result. Existing cumulative plan/input/catalog resource bounds apply.
pub fn load(
    initial: &Startup,
    mode: crate::ruleset::Mode,
    installation: &Path,
    cwd: &Path,
) -> Result<Loaded, LoadError> {
    let prepared = crate::ruleset::includes::prepare_selected(
        &initial.settings.standards,
        mode,
        installation,
        cwd,
        &initial.runtime,
    )
    .map_err(LoadError::Plan)?;
    finish_load(initial, prepared)
}

/// Load shared XML startup with explicit typed native selections.
///
/// Uses the same ordered traversal, deferred settings and registration snapshot as
/// [`load`]. Only canonical `Generic.Files.LineEndings` references are available
/// natively. Physical PHP selections remain distinctly typed metadata, never code
/// authorized for execution. Whole bundled standards and native categories fail
/// closed until their complete implementation and ordering are supported.
///
/// # Errors
/// Returns the errors of [`load`], plus unsupported native catalog selections.
/// No selected source is executed or modified and failures return no partial load.
pub fn load_native(
    initial: &Startup,
    mode: crate::ruleset::Mode,
    installation: &Path,
    cwd: &Path,
) -> Result<Loaded<crate::ruleset::catalog::SniffTarget>, LoadError> {
    let catalog = crate::ruleset::catalog::NativeCatalog::new(installation)
        .map_err(|e| LoadError::Plan(crate::ruleset::includes::Error::Reference(e)))?;
    let prepared = crate::ruleset::includes::prepare_selected_catalog(
        &initial.settings.standards,
        mode,
        installation,
        cwd,
        &initial.runtime,
        Some(catalog),
    )
    .map_err(LoadError::Plan)?;
    finish_load(initial, prepared)
}

/// Apply deferred settings before finalizing cached diagnostics for either resolver.
fn finish_load<T>(
    initial: &Startup,
    prepared: crate::ruleset::includes::PreparedSelected<T>,
) -> Result<Loaded<T>, LoadError> {
    let settings = settings::apply_plan_from(&prepared.selected.plan, &initial.settings)
        .map_err(LoadError::Settings)?;
    let selected = prepared.finish_startup().map_err(LoadError::Plan)?;
    let registration = RegistrationSelection {
        restrictions: if settings.cache {
            vec![]
        } else {
            RegistrationSelection::classes(&initial.settings.sniffs)
        },
        exclusions: if settings.cache {
            vec![]
        } else {
            RegistrationSelection::classes(&initial.settings.exclude)
        },
    };
    Ok(Loaded {
        selected,
        settings,
        registration,
    })
}

/// Failed supported construction; no partial settings/runtime or writes escape.
#[derive(Debug)]
pub enum Error {
    Settings(settings::Error),
    Data(crate::persistent::Error),
    Discovery(std::io::Error),
    RuntimeArguments,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Settings(e) => e.fmt(f),
            Self::Data(e) => e.fmt(f),
            Self::Discovery(e) => write!(f, "cannot discover project ruleset: {e}"),
            Self::RuntimeArguments => {
                f.write_str("Setting a runtime config option requires a name and value")
            }
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Settings(e) => Some(e),
            Self::Data(e) => Some(e),
            Self::Discovery(e) => Some(e),
            Self::RuntimeArguments => None,
        }
    }
}

/// Restore Check-mode defaults, apply supported argv/runtime values, then discover XML.
/// Fix-mode callers use [`initialize_in_mode`] so report-file options are ignored.
///
/// Paths use explicit absolute cwd/installation. Initial literal data is cloned.
/// Runtime values protect their first assignment but do not restore settings that
/// were initialized earlier. Each reached standard assignment uses the current
/// runtime catalog. Even an empty standard option suppresses project discovery.
/// Project selection checks names/metadata only; malformed XML is deferred.
///
/// Stdin capture follows successful construction: callers select the existing
/// Settings::read_nonterminal_stdin boundary on Unix. This API never probes global
/// stdin, changes cwd/environment, writes config or invokes PHP. Informational/
/// persistent commands, unsupported options and executable extensions fail closed.
/// It is not complete upstream Config/Runner support or native linting.
///
/// ```
/// use comb_config::{discovery::Source, persistent::Data, startup};
/// let directory = tempfile::tempdir()?;
/// std::fs::write(directory.path().join("phpcs.xml"), b"not parsed yet")?;
/// let result = startup::initialize(&[], directory.path(), directory.path(), &Data::default())?;
/// assert_eq!(result.source, Source::Project);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
/// Returns typed settings, data, discovery or missing-runtime-parameter failures.
/// Args are bounded to 100,000 tokens/8 MiB, with existing settings/catalog/data
/// bounds also enforced. Unix path bytes remain raw; other platforms require UTF-8.
pub fn initialize(
    args: &[Vec<u8>],
    cwd: &Path,
    installation: &Path,
    data: &Data,
) -> Result<Startup, Error> {
    initialize_in_mode(args, cwd, installation, data, crate::ruleset::Mode::Check)
}

/// Initialize supported startup settings in the selected command mode.
/// Behaves as [`initialize`], except Fix ignores --report-file before validation.
/// No report destination is opened or written.
///
/// # Errors
/// Returns the same bounded settings, data and discovery failures as [`initialize`].
pub fn initialize_in_mode(
    args: &[Vec<u8>],
    cwd: &Path,
    installation: &Path,
    data: &Data,
    mode: crate::ruleset::Mode,
) -> Result<Startup, Error> {
    let bytes = args
        .iter()
        .fold(0usize, |sum, arg| sum.saturating_add(arg.len()));
    if args.len() > 100_000 || bytes > 8 * 1024 * 1024 {
        return Err(Error::Settings(settings::Error::Limit));
    }
    if !cwd.is_absolute() || !cwd.is_dir() {
        return Err(Error::Settings(settings::Error::Context(cwd.to_path_buf())));
    }
    let cwd = cwd.canonicalize().map_err(Error::Discovery)?;
    let mut runtime = Runtime::new(data.clone());
    let names = settings::names_from_paths(installation, &cwd, data.get(b"installed_paths"))
        .map_err(Error::Settings)?;
    let mut state = Settings::restore_selection(data, &names)
        .map_err(Error::Settings)?
        .with_mode(mode);
    let mut explicit = false;
    let mut start = 0;
    let mut at = 0;
    loop {
        if at == args.len() || args[at] == b"--runtime-set" {
            let segment = &args[start..at];
            explicit |= segment.iter().any(|arg| arg.starts_with(b"--standard="));
            let catalog = |cwd: &Path| {
                settings::names_from_paths(
                    installation,
                    cwd,
                    runtime.data().get(b"installed_paths"),
                )
            };
            state = state
                .apply_with_catalog(segment, &cwd, Some(&catalog))
                .map_err(Error::Settings)?;
            if at == args.len() {
                break;
            }
            let value = args.get(at + 2).ok_or(Error::RuntimeArguments)?;
            runtime
                .set_runtime(&args[at + 1], value)
                .map_err(Error::Data)?;
            at += 3;
            start = at;
        } else {
            at += 1;
        }
    }
    let defaults = state
        .standards
        .iter()
        .map(|value| settings::path_from_bytes(value).map(std::path::PathBuf::into_os_string))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Error::Settings)?;
    let selection = discovery::select(&cwd, &defaults, explicit.then_some(defaults.as_slice()))
        .map_err(Error::Discovery)?;
    if selection.source == Source::Project {
        let catalog =
            settings::names_from_paths(installation, &cwd, runtime.data().get(b"installed_paths"))
                .map_err(Error::Settings)?;
        state = state
            .with_standard_catalog(&catalog)
            .map_err(Error::Settings)?;
        state.standards = selection
            .standards
            .iter()
            .map(|name| name.as_encoded_bytes().to_vec())
            .collect();
    }
    Ok(Startup {
        settings: state,
        runtime,
        source: selection.source,
    })
}
