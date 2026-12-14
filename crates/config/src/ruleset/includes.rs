//! Local ruleset include traversal; standard/sniff execution is not implemented.
use super::catalog::{NativeCatalog, SniffTarget};
use super::{ConfigurationDiagnostic as Diagnostic, Document, Mode};
use crate::persistent::{Data, Runtime};
use std::path::{Path, PathBuf};

/// Ordered visits and depth-selected XML assignments, without process mutation.
/// Runtime protection can reject selected assignments; a plan's runtime data
/// records the values actually applied rather than replacing their XML provenance.
#[derive(Debug)]
pub struct Resolution {
    pub documents: Vec<Document>,
    pub configs: Vec<Assignment>,
}

/// Ordered ruleset plan; selections are not registered or executed.
///
/// The default target type preserves filesystem-only APIs. Native startup uses
/// [`SniffTarget`] to distinguish compiled symbols from physical PHP extensions.
///
/// Documents retain original XML bytes and directive order. Rules are in
/// reference-visit order, with an including rule before its nested rules. Final
/// sniff paths are canonical, with own sniffs before included sniffs. Upstream
/// deduplicates lexical strings before canonicalization, so aliases can leave
/// repeated canonical paths. History retains the paths used during lookup.
/// Argument batches retain raw argv plus conditional file defaults, ordered after
/// each document's includes;
/// their values/default eligibility are not applied as effective CLI configuration.
/// Rule settings retain severity/type/message overrides, typed property values,
/// declaration scope and array-extension policy;
/// sniff schemas and class-default merging are not applied.
#[derive(Debug)]
pub struct Plan<T = PathBuf> {
    pub runtime: Runtime,
    pub resolution: Resolution,
    pub sniffs: Vec<T>,
    pub rules: Vec<PlannedRule<T>>,
    pub history: Vec<PathBuf>,
    pub arguments: Vec<super::arguments::ArgumentBatch>,
    pub rule_settings: super::rules::Table,
}

/// One source rule in visit order, populated with its completed expansion.
///
/// Expanded filesystem paths retain lookup's lexical spelling; native targets
/// retain compiled identities. new_sniffs is the lexical selection
/// difference against earlier included references in this document, before own
/// sniffs are merged. Origin and decoded reference bytes remain available for
/// later rule processing. Rule settings include explicit overrides and implicit
/// four-part message selection. Exclusions filter the final document list without
/// erasing expansion or metadata. Pattern declarations retain raw ordered metadata;
/// regex compilation and path matching remain unimplemented.
#[derive(Debug)]
pub struct PlannedRule<T = PathBuf> {
    pub reference: Vec<u8>,
    pub origin: crate::Origin,
    pub depth: usize,
    pub expanded: Vec<T>,
    pub new_sniffs: Vec<T>,
}

impl Plan<SniffTarget> {
    /// Preserve the filesystem-only public API without disguising native IDs as paths.
    fn into_files(self) -> Result<Plan, Error> {
        let rules = self
            .rules
            .into_iter()
            .map(|rule| {
                Ok(PlannedRule {
                    reference: rule.reference,
                    origin: rule.origin,
                    depth: rule.depth,
                    expanded: rule
                        .expanded
                        .into_iter()
                        .map(SniffTarget::into_file)
                        .collect::<Result<_, _>>()?,
                    new_sniffs: rule
                        .new_sniffs
                        .into_iter()
                        .map(SniffTarget::into_file)
                        .collect::<Result<_, _>>()?,
                })
            })
            .collect::<Result<_, Error>>()?;
        Ok(Plan {
            runtime: self.runtime,
            resolution: self.resolution,
            sniffs: self
                .sniffs
                .into_iter()
                .map(SniffTarget::into_file)
                .collect::<Result<_, _>>()?,
            rules,
            history: self.history,
            arguments: self.arguments,
            rule_settings: self.rule_settings,
        })
    }
}

/// Build an isolated ordered ruleset plan without loading PHP.
///
/// The entry point is an XML file or a directory containing ruleset.xml. Relative
/// entry points use explicit cwd; dot-prefixed installed paths use installation.
/// Plain references, own-Sniffs discovery, raw config precedence, lookup history
/// and a bounded subset of deferred XML arguments are modeled. Argument batches
/// admit colors/cache toggles, report/tab width, parallel, severity, extensions,
/// report selection, encoding and short p/s/q/v/n/w/m/l flags. Report/encoding
/// values remain metadata: no report is loaded and no source is transcoded.
/// Standard arguments retain installed-path context for deferred name lookup.
/// Unknown, executable or traversal-affecting
/// options and unsupported rule children fail explicitly. Raw global excludes and
/// per-rule include/exclude patterns are collected without compilation or matching. Sniff exclusions filter lexical paths per document before
/// canonicalization; four-part exclusions set message severity to zero. Exclusion
/// rulesets run at depth + 3, before the including rule's explicit overrides.
/// Internal message overrides and four-part selection are retained. No argument
/// values or effective CLI settings are applied.
/// No process cwd, persistent config
/// or source file changes, and no selected PHP is read or executed.
///
/// ```
/// use comb_config::ruleset::{Mode, includes};
/// let directory = tempfile::tempdir()?;
/// std::fs::write(directory.path().join("ruleset.xml"), b"<ruleset/>")?;
/// let plan = includes::plan(directory.path(), Mode::Check,
///     directory.path(), directory.path(), None)?;
/// assert!(plan.sniffs.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns the I/O, XML, context, cycle and unsupported errors of strict resolution
/// or a typed reference-selection error. Bounds are 64 active documents, 256
/// visits, 16 MiB of XML and 100,000 cumulative own/rule/exclusion path selections
/// before deduplication. Directory expansion has its own bounded traversal. Any failure
/// returns no partial plan. Configuration data is bounded to 8 MiB and 100,000
/// entries. This API does not establish executable rule support.
pub fn plan(
    path: &Path,
    mode: Mode,
    installation: &Path,
    cwd: &Path,
    installed_paths: Option<&str>,
) -> Result<Plan, Error> {
    let mut data = Data::default();
    if let Some(paths) = installed_paths {
        data.set(b"installed_paths", Some(paths.as_bytes()))
            .map_err(Error::Config)?;
    }
    plan_with_runtime(path, mode, installation, cwd, &Runtime::new(data))
}

/// Plan XML over a snapshot of loaded/runtime configuration, retaining protection.
///
/// Initial data and first-runtime-value history are cloned and never mutated.
/// Depth-selected XML configs remain in `resolution.configs` even when protected;
/// `runtime` holds the actual final values and protection history. Only applied
/// installed_paths changes affect subsequent reference lookup. XML configs do not
/// restore initialized CLI settings, write config files or execute PHP.
///
/// ```
/// use comb_config::{persistent::Runtime, ruleset::{includes, Mode}};
/// let directory = tempfile::tempdir()?;
/// let root = directory.path().join("ruleset.xml");
/// std::fs::write(&root, b"<ruleset><config name='key' value='xml'/></ruleset>")?;
/// let mut runtime = Runtime::default();
/// runtime.set_runtime(b"key", b"cli")?;
/// let plan = includes::plan_with_runtime(&root, Mode::Check,
///     directory.path(), directory.path(), &runtime)?;
/// assert_eq!(plan.runtime.data().get(b"key"), Some(b"cli".as_slice()));
/// assert_eq!(plan.resolution.configs[0].value, b"xml");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
/// Returns the traversal failures and limits of [`plan`], or a configuration data
/// limit (8 MiB and 100,000 entries). Installed paths must be UTF-8 in this API;
/// unsupported bytes fail explicitly. Failure returns no partial plan or runtime.
pub fn plan_with_runtime(
    path: &Path,
    mode: Mode,
    installation: &Path,
    cwd: &Path,
    runtime: &Runtime,
) -> Result<Plan, Error> {
    let mut state = State::planner(mode, installation, cwd, runtime, path)?;
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    let sniffs = state.visit(&path, 0)?;
    let (plan, diagnostics) = state.finish(sniffs, path)?;
    let plan = plan.into_files()?;
    check_diagnostics(diagnostics, !plan.sniffs.is_empty(), false).map_err(planning_error)?;
    Ok(plan)
}

/// Selected root paths and display name alongside their shared ordered plan.
/// Paths are resolved before XML changes config, retaining duplicates. Name bytes
/// follow upstream concatenation of top-level ruleset names, not included names.
#[derive(Debug)]
pub struct SelectedPlan<T = PathBuf> {
    pub paths: Vec<PathBuf>,
    pub name: Vec<u8>,
    pub plan: Plan<T>,
}

/// Resolve selected standards first, then process all XML roots in order.
///
/// Installed whole standards take priority over cwd-relative paths. Explicit XML
/// files (including .xml.dist) and directories with ruleset.xml qualify. Root
/// validation/resolution completes before any XML is read, matching Runner and
/// Ruleset construction. Later XML installed_paths changes affect references,
/// never the already selected root queue. Repeated roots remain repeated visits.
/// Config/depth/argument/property/history state and resource budgets are shared.
/// Top-level sniff arrays concatenate without an extra global deduplication.
/// No autoloader, sniff registration, listener population or PHP execution occurs.
/// Validation preserves upstream's case-sensitive ruleset.xml substring check on
/// canonical installed paths. A marker symlink can therefore need cwd fallback
/// validation while construction still selects the installed target.
///
/// # Errors
/// Returns typed missing-standard, XML/traversal/config or resource errors with
/// no partial result and no mutation of input runtime. Roots admit 256 entries
/// and 8 MiB combined selection bytes; existing cumulative plan bounds still apply.
/// Empty selections and unsupported home/archive/fd contexts fail explicitly.
/// Runtime installed_paths still requires UTF-8 in this traversal API.
pub fn plan_selected(
    standards: &[Vec<u8>],
    mode: Mode,
    installation: &Path,
    cwd: &Path,
    runtime: &Runtime,
) -> Result<SelectedPlan, Error> {
    prepare_selected(standards, mode, installation, cwd, runtime)?
        .complete()
        .map_err(planning_error)
}

/// Selected metadata awaiting deferred XML settings and cached-error finalization.
/// This internal state cannot escape through the public successful-plan APIs.
pub(crate) struct PreparedSelected<T = PathBuf> {
    pub selected: SelectedPlan<T>,
    diagnostics: Vec<Diagnostic>,
}
impl<T> PreparedSelected<T> {
    /// Reject cached failures at the public planning API boundary.
    fn complete(self) -> Result<SelectedPlan<T>, Error> {
        self.finalize(false)
    }

    /// Mark XML settings applied before producing a startup-finalized error.
    pub(crate) fn finish_startup(self) -> Result<SelectedPlan<T>, Error> {
        self.finalize(true)
    }

    /// Keep planning-only errors distinguishable from finalized startup messages.
    fn finalize(self, startup_finalized: bool) -> Result<SelectedPlan<T>, Error> {
        check_diagnostics(
            self.diagnostics,
            !self.selected.plan.sniffs.is_empty(),
            startup_finalized,
        )?;
        Ok(self.selected)
    }
}

/// Preserve the existing singular planning error while retaining plural failures.
fn planning_error(error: Error) -> Error {
    match error {
        Error::MissingReferences {
            references,
            selected_sniffs,
            startup_finalized,
        } => {
            if let [path] = references.as_slice() {
                Error::Reference(super::references::Error::Missing(path.clone()))
            } else {
                Error::MissingReferences {
                    references,
                    selected_sniffs,
                    startup_finalized,
                }
            }
        }
        Error::CachedDiagnostics {
            diagnostics,
            selected_sniffs,
            startup_finalized,
        } => {
            if let [diagnostic] = diagnostics.as_slice() {
                diagnostic.clone().planning_error()
            } else {
                Error::CachedDiagnostics {
                    diagnostics,
                    selected_sniffs,
                    startup_finalized,
                }
            }
        }
        other => other,
    }
}

/// Preserve missing-only error shapes and retain all other cache classes in order.
fn check_diagnostics(
    diagnostics: Vec<Diagnostic>,
    selected_sniffs: bool,
    startup_finalized: bool,
) -> Result<(), Error> {
    if diagnostics.is_empty() {
        return Ok(());
    }
    if diagnostics
        .iter()
        .all(|diagnostic| matches!(diagnostic, Diagnostic::MissingReference(_)))
    {
        let references = diagnostics
            .into_iter()
            .filter_map(|diagnostic| match diagnostic {
                Diagnostic::MissingReference(path) => Some(path),
                _ => None,
            })
            .collect();
        Err(Error::MissingReferences {
            references,
            selected_sniffs,
            startup_finalized,
        })
    } else {
        Err(Error::CachedDiagnostics {
            diagnostics,
            selected_sniffs,
            startup_finalized,
        })
    }
}

/// Prepare root traversal while deferring cached lookup failures until settings apply.
/// Fatal traversal/XML/unsupported errors still return immediately with no state.
pub(crate) fn prepare_selected(
    standards: &[Vec<u8>],
    mode: Mode,
    installation: &Path,
    cwd: &Path,
    runtime: &Runtime,
) -> Result<PreparedSelected, Error> {
    let prepared = prepare_selected_catalog(standards, mode, installation, cwd, runtime, None)?;
    Ok(PreparedSelected {
        selected: SelectedPlan {
            paths: prepared.selected.paths,
            name: prepared.selected.name,
            plan: prepared.selected.plan.into_files()?,
        },
        diagnostics: prepared.diagnostics,
    })
}

/// Prepare shared traversal with typed native selections; cached errors remain deferred.
pub(crate) fn prepare_selected_catalog(
    standards: &[Vec<u8>],
    mode: Mode,
    installation: &Path,
    cwd: &Path,
    runtime: &Runtime,
    catalog: Option<NativeCatalog>,
) -> Result<PreparedSelected<SniffTarget>, Error> {
    if standards.is_empty() {
        return Err(Error::NoStandards);
    }
    let bytes = standards
        .iter()
        .fold(0usize, |sum, value| sum.saturating_add(value.len()));
    if standards.len() > 256 || bytes > 8 * 1024 * 1024 {
        return Err(Error::Limit);
    }
    let mut state = State::planner(mode, installation, cwd, runtime, cwd)?;
    state.catalog = catalog;
    let roots = state.roots()?;
    let mut paths = Vec::with_capacity(standards.len());
    for value in standards {
        if value.starts_with(b"~/")
            || value.starts_with(b"/dev/fd")
            || value.windows(3).any(|w| w == b"://")
            || value.contains(&0)
        {
            return Err(Error::Unsupported(
                super::settings::path_from_bytes(value)
                    .map_err(|_| Error::Unsupported(cwd.to_path_buf()))?,
            ));
        }
        let raw = super::settings::path_from_bytes(value)
            .map_err(|_| Error::Unsupported(cwd.to_path_buf()))?;
        let installed = super::standards::locate(raw.as_os_str(), &roots).map_err(Error::Lookup)?;
        if let Some(path) = &installed
            && path
                .as_os_str()
                .as_encoded_bytes()
                .windows(b"ruleset.xml".len())
                .any(|part| part == b"ruleset.xml")
        {
            paths.push(path.clone());
            continue;
        }
        let path = if raw.is_absolute() {
            raw
        } else {
            cwd.join(raw)
        };
        let path = path
            .canonicalize()
            .map_err(|_| Error::MissingStandard(value.clone()))?;
        let lower = path.as_os_str().as_encoded_bytes().to_ascii_lowercase();
        if path.is_file() && (lower.ends_with(b".xml") || lower.ends_with(b".xml.dist")) {
            paths.push(installed.unwrap_or(path));
        } else if path.join("ruleset.xml").is_file() {
            paths.push(
                installed.unwrap_or(path.join("ruleset.xml").canonicalize().map_err(Error::Io)?),
            );
        } else {
            return Err(Error::MissingStandard(value.clone()));
        }
    }
    let mut sniffs = Vec::new();
    let mut name = Vec::new();
    for path in &paths {
        let first_document = state.result.documents.len();
        sniffs.extend(state.visit(path, 0)?);
        if !name.is_empty() {
            name.extend_from_slice(b", ");
        }
        if let Some(value) = state
            .result
            .documents
            .get(first_document)
            .and_then(|doc| doc.root.setting(super::SettingName::Name))
        {
            name.extend_from_slice(&value.decoded);
        }
    }
    let (plan, diagnostics) = state.finish(sniffs, cwd.to_path_buf())?;
    Ok(PreparedSelected {
        selected: SelectedPlan { paths, name, plan },
        diagnostics,
    })
}

/// One depth-selected XML declaration, retaining source and traversal depth.
/// Runtime protection may prevent its value from entering the plan's runtime data.
#[derive(Debug)]
pub struct Assignment {
    pub name: Vec<u8>,
    pub value: Vec<u8>,
    pub origin: crate::Origin,
    pub depth: usize,
}

/// Resolve explicit local XML includes and raw config precedence.
///
/// Dot-prefixed references use the physical including file's directory. Absolute
/// paths are accepted. Named standards/sniffs, cwd-relative bare references,
/// home expansion, rule overrides, and other active operations fail explicitly.
/// Repeated includes remain repeated visits; only active-stack cycles fail.
/// Configs are collected before includes: shallower wins, same-depth last wins.
/// No process cwd, environment, PHP config, or source file is modified.
///
/// # Errors
///
/// Returns typed I/O/XML errors, cycles, unsupported operations, or limits.
/// Limits are 64 active documents, 256 visits, 16 MiB cumulative input, and
/// 8 MiB/100,000 entries of effective configuration data.
/// No partial resolution is returned after failure.
pub fn resolve(path: &Path, mode: Mode) -> Result<Resolution, Error> {
    resolve_with_standards(path, mode, &[])
}

/// Resolve local/named XML with an installation and a temporary path setting.
///
/// Bundled standards precede configured paths. XML installed_paths assignments
/// affect subsequent references using the usual shallower/last-at-equal-depth
/// precedence. The initial setting is temporary config data, not a protected
/// --runtime-set override. Dot paths use the installation; bare paths use cwd.
/// Empty root entries follow upstream separator concatenation (filesystem root).
/// The context is explicit; no process cwd, registry or config file is changed.
/// Autoloader registration, archives, home expansion, sniff/category references
/// and CLI config loading remain unsupported. Lookup does not execute sniffs.
///
/// # Errors
///
/// Returns the bounded traversal errors documented by resolve, invalid absolute
/// context errors, or unsupported path/setting errors. No partial result returns.
pub fn resolve_with_installation(
    path: &Path,
    mode: Mode,
    installation: &Path,
    cwd: &Path,
    installed_paths: Option<&str>,
) -> Result<Resolution, Error> {
    let mut state = State::configured(mode, installation, cwd, installed_paths)?;
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    state.visit(&path, 0)?;
    Ok(state.result)
}

/// Resolve local XML and whole named standards using fixed, ordered roots.
///
/// Supply the bundled root first when appropriate. Roots must already be
/// resolved absolute paths. No installed_paths parsing, CLI case normalization,
/// sniff/category expansion, or registry mutation is performed.
///
/// # Errors
///
/// Returns the errors documented by resolve, or a lookup-context error for
/// relative roots. Active installed_paths directives and cwd-file shadowing
/// are rejected rather than silently bypassing lookup semantics.
pub fn resolve_with_standards(
    path: &Path,
    mode: Mode,
    roots: &[PathBuf],
) -> Result<Resolution, Error> {
    for root in roots {
        if !root.is_absolute() {
            return Err(Error::Lookup(super::standards::RelativeRoot(root.clone())));
        }
    }
    let mut state = State::new(mode, roots.to_vec());
    state.visit(path, 0)?;
    Ok(state.result)
}

/// Per-call traversal state; repeated off-stack documents are not deduplicated.
struct State {
    runtime: Runtime,
    result: Resolution,
    active: Vec<PathBuf>,
    bytes: u64,
    mode: Mode,
    standards: Vec<PathBuf>,
    registry: Option<Registry>,
    planning: Option<Planning>,
    catalog: Option<NativeCatalog>,
}
/// Explicit per-resolution installation context; never shared across calls.
struct Registry {
    installation: PathBuf,
    cwd: PathBuf,
    setting: Option<std::sync::Arc<str>>,
}
/// Planner-only rule visits and history; selection is never executable registration.
struct Planning {
    diagnostics: Vec<Diagnostic>,
    rules: Vec<PlannedRule<SniffTarget>>,
    history: Vec<PathBuf>,
    selections: usize,
    argument_selector: super::arguments::Selector,
    arguments: Vec<super::arguments::ArgumentBatch>,
    rule_settings: super::rules::Table,
}
impl State {
    /// Initialize one shared config/depth/history context for all selected roots.
    fn planner(
        mode: Mode,
        installation: &Path,
        cwd: &Path,
        runtime: &Runtime,
        path: &Path,
    ) -> Result<Self, Error> {
        let installed_paths = runtime
            .data()
            .get(b"installed_paths")
            .map(std::str::from_utf8)
            .transpose()
            .map_err(|_| Error::Unsupported(path.to_path_buf()))?;
        let mut state = Self::configured(mode, installation, cwd, installed_paths)?;
        state.runtime = runtime.clone();
        state.planning = Some(Planning {
            diagnostics: Vec::new(),
            rules: Vec::new(),
            history: Vec::new(),
            selections: 0,
            argument_selector: super::arguments::Selector::default(),
            arguments: Vec::new(),
            rule_settings: super::rules::Table::default(),
        });
        Ok(state)
    }

    /// Return internal traversal data and cached lookup failures for finalization.
    /// Public callers reject cached errors before exposing a successful plan.
    fn finish(
        self,
        sniffs: Vec<SniffTarget>,
        source: PathBuf,
    ) -> Result<(Plan<SniffTarget>, Vec<Diagnostic>), Error> {
        let planning = self.planning.ok_or(Error::Unsupported(source))?;
        Ok((
            Plan {
                runtime: self.runtime,
                resolution: self.result,
                sniffs,
                rules: planning.rules,
                history: planning.history,
                arguments: planning.arguments,
                rule_settings: planning.rule_settings,
            },
            planning.diagnostics,
        ))
    }

    /// Construct isolated installation context shared by strict resolution and planning.
    fn configured(
        mode: Mode,
        installation: &Path,
        cwd: &Path,
        installed_paths: Option<&str>,
    ) -> Result<Self, Error> {
        if !cwd.is_absolute() {
            return Err(Error::Lookup(super::standards::RelativeRoot(
                cwd.to_path_buf(),
            )));
        }
        let roots = super::standards::installed_paths(installation, installed_paths)
            .map_err(Error::Lookup)?;
        let mut state = Self::new(mode, roots);
        state.registry = Some(Registry {
            installation: installation.to_path_buf(),
            cwd: cwd.to_path_buf(),
            setting: installed_paths.map(std::sync::Arc::from),
        });
        Ok(state)
    }

    /// Expand an inclusion or exclusion with the same lookup history and resource budget.
    /// Load relative ruleset selections against lookup's explicit cwd; dot-prefixed
    /// references already have their ruleset-parent base resolved by lookup.
    fn expand(
        &mut self,
        reference: &str,
        parent: &Path,
        source: &Path,
        nested_depth: usize,
    ) -> Result<Vec<SniffTarget>, Error> {
        let roots = self.roots()?;
        let registry = self
            .registry
            .as_ref()
            .ok_or_else(|| Error::Unsupported(source.to_path_buf()))?;
        let planning = self
            .planning
            .as_mut()
            .ok_or_else(|| Error::Unsupported(source.to_path_buf()))?;
        let lookup = super::references::locate(
            reference,
            &super::references::Context {
                cwd: &registry.cwd,
                ruleset_dir: parent,
                roots: &roots,
                history: &planning.history,
            },
        );
        let lookup = match lookup {
            Ok(lookup) => lookup,
            Err(error) => {
                if matches!(error, super::references::Error::Missing(_))
                    && let Some(catalog) = &self.catalog
                    && let Some(id) = catalog
                        .resolve(reference, &roots)
                        .map_err(Error::Reference)?
                {
                    self.reserve(1)?;
                    return Ok(vec![SniffTarget::Native(id)]);
                }
                let diagnostic = Diagnostic::from_reference(error).map_err(Error::Reference)?;
                self.record_diagnostic(diagnostic, source)?;
                return Ok(Vec::new());
            }
        };
        if let Some(directory) = lookup.remember {
            planning.history.push(directory);
        }
        let files = match lookup.selection {
            super::references::Selection::Ruleset(path) => {
                let path = registry.cwd.join(path);
                self.visit(&path, nested_depth)?
            }
            super::references::Selection::Sniffs(files) => {
                files.into_iter().map(SniffTarget::PhpFile).collect()
            }
            super::references::Selection::InternalMessage(_) => Vec::new(),
        };
        self.reserve(files.len())?;
        Ok(files)
    }

    /// Bound and retain a pre-registration message before exposing any successful plan.
    fn record_diagnostic(&mut self, diagnostic: Diagnostic, source: &Path) -> Result<(), Error> {
        self.reserve(1)?;
        self.planning
            .as_mut()
            .ok_or_else(|| Error::Unsupported(source.to_path_buf()))?
            .diagnostics
            .push(diagnostic);
        Ok(())
    }

    /// Bound cumulative own/rule/exclusion selection occurrences, including repeated visits.
    fn reserve(&mut self, count: usize) -> Result<(), Error> {
        if let Some(planning) = &mut self.planning {
            planning.selections = planning.selections.checked_add(count).ok_or(Error::Limit)?;
            if planning.selections > 100_000 {
                return Err(Error::Limit);
            }
        }
        Ok(())
    }

    /// Initialize an isolated traversal with fixed roots unless a registry is supplied.
    fn new(mode: Mode, standards: Vec<PathBuf>) -> Self {
        Self {
            runtime: Runtime::default(),
            result: Resolution {
                documents: Vec::new(),
                configs: Vec::new(),
            },
            active: Vec::new(),
            bytes: 0,
            mode,
            standards,
            registry: None,
            planning: None,
            catalog: None,
        }
    }

    /// Resolve each reference at visit time so child config changes affect siblings.
    fn reference(&self, value: &str, parent: &Path, source: &Path) -> Result<PathBuf, Error> {
        let target = Path::new(value);
        if value.starts_with('.') {
            return Ok(parent.join(target));
        }
        if target.is_absolute() {
            return Ok(target.to_path_buf());
        }
        if value.starts_with("~/") || value.eq_ignore_ascii_case("internal") {
            return Err(Error::Unsupported(source.to_path_buf()));
        }
        if self
            .registry
            .as_ref()
            .map_or_else(|| target.is_file(), |r| r.cwd.join(target).is_file())
        {
            return Err(Error::Unsupported(source.to_path_buf()));
        }
        let roots = self.roots()?;
        super::standards::locate(target.as_os_str(), &roots)
            .map_err(Error::Lookup)?
            .ok_or_else(|| Error::Unsupported(source.to_path_buf()))
    }

    /// Qualify raw installed roots against explicit cwd, preserving empty-root semantics.
    fn roots(&self) -> Result<Vec<PathBuf>, Error> {
        let mut roots = self.standards.clone();
        if let Some(registry) = &self.registry {
            roots = super::standards::installed_paths(
                &registry.installation,
                registry.setting.as_deref(),
            )
            .map_err(Error::Lookup)?;
            for root in &mut roots {
                let raw = root.as_os_str().as_encoded_bytes();
                if raw.starts_with(b"~/") || raw.windows(3).any(|w| w == b"://") || raw.contains(&0)
                {
                    return Err(Error::Unsupported(root.clone()));
                }
                if raw.is_empty() {
                    *root = registry
                        .cwd
                        .ancestors()
                        .last()
                        .unwrap_or(&registry.cwd)
                        .to_path_buf();
                } else if !root.is_absolute() {
                    *root = registry.cwd.join(&*root);
                }
            }
        }
        Ok(roots)
    }

    /// Apply only accepted path settings; callers have already checked depth precedence.
    fn apply_paths(&mut self, value: &[u8], source: &Path) -> Result<(), Error> {
        let value =
            std::str::from_utf8(value).map_err(|_| Error::Unsupported(source.to_path_buf()))?;
        if let Some(registry) = &mut self.registry {
            registry.setting = Some(value.into());
        }
        Ok(())
    }

    /// Apply a depth-selected declaration only when runtime protection permits it.
    fn apply_config(&mut self, assignment: &Assignment, source: &Path) -> Result<(), Error> {
        let applied = self
            .runtime
            .set(&assignment.name, Some(&assignment.value))
            .map_err(Error::Config)?;
        if applied && assignment.name == b"installed_paths" {
            self.apply_paths(&assignment.value, source)?;
        }
        Ok(())
    }

    /// Read bounded immutable source and process the same config/include passes.
    fn visit(&mut self, path: &Path, depth: usize) -> Result<Vec<SniffTarget>, Error> {
        use super::{Kind, SettingName};
        use std::io::Read;
        if self.active.len() >= 64 || self.result.documents.len() >= 256 {
            return Err(Error::Limit);
        }
        let mut path = path.canonicalize().map_err(Error::Io)?;
        if path.is_dir() {
            path = path.join("ruleset.xml");
            if !path.is_file() {
                return Err(Error::Unsupported(path));
            }
            path = path.canonicalize().map_err(Error::Io)?;
        }
        if self
            .catalog
            .as_ref()
            .is_some_and(|catalog| catalog.owns_ruleset(&path))
        {
            return Err(Error::Unsupported(path));
        }
        if self.active.contains(&path) {
            return Err(Error::Cycle(path));
        }
        if path
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().ends_with(b"Sniff.php"))
        {
            return Err(Error::Unsupported(path));
        }
        let parent = path
            .parent()
            .ok_or_else(|| Error::Unsupported(path.clone()))?;
        if self.planning.is_none() && parent.join("Sniffs").is_dir() {
            return Err(Error::Unsupported(parent.join("Sniffs")));
        }
        let remaining = 16 * 1024 * 1024 - self.bytes;
        let mut source = Vec::new();
        std::fs::File::open(&path)
            .map_err(|source| Error::Read {
                path: path.clone(),
                source,
            })?
            .take(remaining + 1)
            .read_to_end(&mut source)
            .map_err(|source| Error::Read {
                path: path.clone(),
                source,
            })?;
        self.bytes += source.len() as u64;
        if self.bytes > 16 * 1024 * 1024 {
            return Err(Error::Limit);
        }
        let document = super::parse(&path, &source).map_err(Error::Xml)?;
        let mut own_sniffs = Vec::new();
        if let Some(planning) = &mut self.planning {
            planning.history.push(parent.to_path_buf());
            let cwd = &self
                .registry
                .as_ref()
                .ok_or_else(|| Error::Unsupported(path.clone()))?
                .cwd;
            if parent.join("Sniffs").is_dir() {
                own_sniffs = super::references::directory(&parent.join("Sniffs"), cwd)
                    .map_err(Error::Reference)?
                    .into_iter()
                    .map(SniffTarget::PhpFile)
                    .collect();
            }
            self.reserve(own_sniffs.len())?;
        }
        let mut references = Vec::new();
        let mut global_patterns = Vec::new();
        let mut file_defaults = Vec::new();
        for directive in document.root.semantic_children() {
            if directive.kind == Kind::File {
                if self.planning.is_none() || !super::arguments::file_supported(directive) {
                    return Err(Error::Unsupported(path.clone()));
                }
                file_defaults.push(super::arguments::SelectedArgument {
                    token: directive.text.decoded.clone(),
                    origin: directive.origin.clone(),
                });
                continue;
            }
            if !directive.applies_to(self.mode) {
                continue;
            }
            match directive.kind {
                Kind::Config => {
                    let name = directive
                        .setting(SettingName::Name)
                        .map(|v| v.decoded.clone())
                        .unwrap_or_default();
                    let value = directive
                        .setting(SettingName::Value)
                        .map(|v| v.decoded.clone())
                        .unwrap_or_default();
                    if name == b"installed_paths" && self.registry.is_none() {
                        return Err(Error::Unsupported(path.clone()));
                    }
                    let assignment = Assignment {
                        name,
                        value,
                        depth,
                        origin: directive.origin.clone(),
                    };
                    if let Some(index) = self
                        .result
                        .configs
                        .iter()
                        .position(|old| old.name == assignment.name)
                    {
                        if self.result.configs[index].depth >= depth {
                            self.apply_config(&assignment, &path)?;
                            self.result.configs[index] = assignment;
                        }
                    } else {
                        self.apply_config(&assignment, &path)?;
                        self.result.configs.push(assignment);
                    }
                }
                Kind::Rule => {
                    let Some(reference) = directive.setting(SettingName::Reference) else {
                        continue;
                    };
                    if directive.semantic_children().next().is_some()
                        && (self.planning.is_none()
                            || directive.semantic_children().any(|child| {
                                !matches!(
                                    child.kind,
                                    Kind::Properties
                                        | Kind::Exclude
                                        | Kind::ExcludePattern
                                        | Kind::IncludePattern
                                        | Kind::Severity
                                        | Kind::MessageType
                                        | Kind::Message
                                )
                            }))
                    {
                        return Err(Error::Unsupported(path.clone()));
                    }
                    let value = std::str::from_utf8(&reference.decoded)
                        .map_err(|_| Error::Unsupported(path.clone()))?;
                    references.push((value.to_owned(), directive.clone()));
                }
                Kind::Argument => {
                    if self.planning.is_none() || !super::arguments::supported(directive) {
                        return Err(Error::Unsupported(path.clone()));
                    }
                }
                Kind::ExcludePattern => {
                    if self.planning.is_none() {
                        return Err(Error::Unsupported(path.clone()));
                    }
                    global_patterns.push(directive.clone());
                }
                Kind::Description => (),
                _ => return Err(Error::Unsupported(path.clone())),
            }
        }
        let arguments = self
            .planning
            .as_mut()
            .map(|planning| {
                planning
                    .argument_selector
                    .select(&document, self.mode, depth)
            })
            .unwrap_or_default();
        self.result.documents.push(document);
        self.active.push(path.clone());
        let mut included = Vec::<SniffTarget>::new();
        let mut included_seen = std::collections::BTreeSet::new();
        let mut excluded = std::collections::BTreeSet::new();
        for (reference, mut directive) in references {
            if self.planning.is_none() {
                let target = self.reference(&reference, parent, &path)?;
                self.visit(&target, depth + 2)?;
                continue;
            }
            let planning = self
                .planning
                .as_mut()
                .ok_or_else(|| Error::Unsupported(path.clone()))?;
            let slot = planning.rules.len();
            planning.rules.push(PlannedRule {
                reference: reference.as_bytes().to_vec(),
                origin: directive.origin.clone(),
                depth,
                expanded: Vec::new(),
                new_sniffs: Vec::new(),
            });
            let expanded = self.expand(&reference, parent, &path, depth + 2)?;
            let new_sniffs = expanded
                .iter()
                .filter(|file| !included_seen.contains(&file.identity()))
                .cloned()
                .collect::<Vec<_>>();
            included_seen.extend(expanded.iter().map(SniffTarget::identity));
            included.extend(expanded.iter().cloned());
            let planning = self
                .planning
                .as_mut()
                .ok_or_else(|| Error::Unsupported(path.clone()))?;
            planning
                .rule_settings
                .include_message(&directive, &new_sniffs, &own_sniffs)
                .map_err(Error::Rules)?;
            for exclude in directive
                .semantic_children()
                .filter(|child| child.kind == Kind::Exclude)
            {
                let Some(name) = exclude.setting(SettingName::Name) else {
                    continue;
                };
                if !exclude.applies_to(self.mode) {
                    continue;
                }
                if name.decoded.split(|byte| *byte == b'.').count() == 4 {
                    self.planning
                        .as_mut()
                        .ok_or_else(|| Error::Unsupported(path.clone()))?
                        .rule_settings
                        .set_severity(&name.decoded, 0, exclude.origin.clone())
                        .map_err(Error::Rules)?;
                } else {
                    let reference = std::str::from_utf8(&name.decoded)
                        .map_err(|_| Error::Unsupported(path.clone()))?;
                    let files = self.expand(reference, parent, &path, depth + 3)?;
                    excluded.extend(files.into_iter().map(|file| file.identity()));
                }
            }
            directive
                .children
                .retain(|child| child.kind != Kind::Exclude);
            let planning = self
                .planning
                .as_mut()
                .ok_or_else(|| Error::Unsupported(path.clone()))?;
            let diagnostics = planning
                .rule_settings
                .apply_with_diagnostics(&directive, &new_sniffs, self.mode)
                .map_err(Error::Rules)?;
            for diagnostic in diagnostics {
                self.record_diagnostic(
                    Diagnostic::from_rule(diagnostic).map_err(Error::Rules)?,
                    &path,
                )?;
            }
            let planning = self
                .planning
                .as_mut()
                .ok_or_else(|| Error::Unsupported(path.clone()))?;
            let rule = planning.rules.get_mut(slot).ok_or(Error::Limit)?;
            rule.expanded = expanded;
            rule.new_sniffs = new_sniffs;
        }
        if !arguments.is_empty() || !file_defaults.is_empty() {
            let registry = self
                .registry
                .as_ref()
                .ok_or_else(|| Error::Unsupported(path.clone()))?;
            let standard_context = super::arguments::StandardContext {
                installation: registry.installation.clone(),
                installed_paths: registry.setting.clone(),
            };
            let planning = self
                .planning
                .as_mut()
                .ok_or_else(|| Error::Unsupported(path.clone()))?;
            planning.arguments.push(super::arguments::ArgumentBatch {
                standard_context,
                cwd: parent.to_path_buf(),
                depth,
                arguments,
                file_defaults,
            });
        }
        if let Some(planning) = self.planning.as_mut() {
            planning
                .rule_settings
                .apply_global_patterns(&global_patterns, self.mode)
                .map_err(Error::Rules)?;
        }
        self.active.pop();
        if self.planning.is_none() {
            return Ok(Vec::new());
        }
        let cwd = &self
            .registry
            .as_ref()
            .ok_or_else(|| Error::Unsupported(path.clone()))?
            .cwd;
        let mut seen = std::collections::BTreeSet::new();
        let mut files = Vec::new();
        for file in own_sniffs.into_iter().chain(included) {
            if seen.insert(file.identity()) && !excluded.contains(&file.identity()) {
                files.push(file.canonical(cwd).map_err(Error::Io)?);
            }
        }
        Ok(files)
    }
}

/// Distinguish filesystem, parsing, cycles, unsupported operations, and limits.
#[derive(Debug)]
pub enum Error {
    MissingStandard(Vec<u8>),
    NoStandards,
    Config(crate::persistent::Error),
    Io(std::io::Error),
    /// Opening or reading XML failed; no partial document or plan is returned.
    Read {
        /// Canonical source path, retained without UTF-8 conversion.
        path: PathBuf,
        /// Underlying filesystem failure, available through Error::source.
        source: std::io::Error,
    },
    Xml(super::Error),
    Lookup(super::standards::RelativeRoot),
    Reference(super::references::Error),
    /// Ordered cached missing references; selected paths still require registration.
    MissingReferences {
        references: Vec<PathBuf>,
        selected_sniffs: bool,
        startup_finalized: bool,
    },
    /// Reviewed pre-registration error classes in source processing order.
    CachedDiagnostics {
        diagnostics: Vec<Diagnostic>,
        selected_sniffs: bool,
        startup_finalized: bool,
    },
    Rules(super::rules::Error),
    Cycle(PathBuf),
    Unsupported(PathBuf),
    Limit,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingStandard(value) => write!(
                f,
                "the \"{}\" coding standard is not installed.",
                String::from_utf8_lossy(value)
            ),
            Self::NoStandards => f.write_str("no coding standards were selected"),
            Self::Config(error) => write!(f, "cannot apply ruleset config: {error}"),
            Self::Io(error) => write!(f, "cannot read included ruleset: {error}"),
            Self::Read { path, source } => {
                write!(f, "cannot read ruleset {}: {source}", path.display())
            }
            Self::Xml(error) => write!(f, "{error}"),
            Self::Lookup(error) => write!(f, "{error}"),
            Self::Reference(error) => write!(f, "{error}"),
            Self::MissingReferences { references, .. } => {
                for (index, path) in references.iter().enumerate() {
                    if index > 0 {
                        writeln!(f)?;
                    }
                    write!(f, "{}", super::references::Error::Missing(path.clone()))?;
                }
                Ok(())
            }
            Self::CachedDiagnostics { diagnostics, .. } => {
                for (index, diagnostic) in diagnostics.iter().enumerate() {
                    if index > 0 {
                        writeln!(f)?;
                    }
                    write!(f, "{diagnostic}")?;
                }
                Ok(())
            }
            Self::Rules(error) => write!(f, "{error}"),
            Self::Cycle(path) => write!(f, "ruleset include cycle at {}", path.display()),
            Self::Unsupported(path) => write!(
                f,
                "unsupported reference or active directive at {}",
                path.display()
            ),
            Self::Limit => f.write_str("ruleset depth, visit, selection, or byte limit exceeded"),
        }
    }
}
impl Error {
    /// Render finalized cached startup errors when no sniff paths need registration.
    ///
    /// Messages retain raw path/value bytes, order and duplicates. Planning-only
    /// errors return None until startup has applied deferred XML settings.
    /// Selected sniff paths also leave registration outcomes unverified and return
    /// None; this never registers or runs a rule.
    /// Message separators use the caller's platform line ending.
    pub fn phpcs_message(&self, eol: &[u8]) -> Option<Vec<u8>> {
        if let Self::CachedDiagnostics {
            diagnostics,
            selected_sniffs: false,
            startup_finalized: true,
        } = self
        {
            if diagnostics.is_empty() {
                return None;
            }
            let mut output = Vec::new();
            for diagnostic in diagnostics {
                output.extend_from_slice(b"ERROR: ");
                output.extend_from_slice(&diagnostic.message(eol));
                output.extend_from_slice(eol);
            }
            output.extend_from_slice(b"ERROR: No sniffs were registered.");
            return Some(output);
        }
        let Self::MissingReferences {
            references,
            selected_sniffs: false,
            startup_finalized: true,
        } = self
        else {
            return None;
        };
        if references.is_empty() {
            return None;
        }
        let mut output = Vec::new();
        for reference in references {
            output.extend_from_slice(b"ERROR: Referenced sniff \"");
            output.extend_from_slice(reference.as_os_str().as_encoded_bytes());
            output.extend_from_slice(b"\" does not exist.");
            output.extend_from_slice(eol);
        }
        output.extend_from_slice(b"ERROR: No sniffs were registered.");
        Some(output)
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::Read { source, .. } => Some(source),
            Self::Xml(error) => Some(error),
            Self::Lookup(error) => Some(error),
            Self::Reference(error) => Some(error),
            Self::Rules(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Missing attempts share the cumulative selection budget before storage.
    #[test]
    fn missing_reference_cache_stops_at_the_shared_work_budget() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("rules.xml");
        let mut state = State::planner(
            Mode::Check,
            temp.path(),
            temp.path(),
            &Runtime::default(),
            &source,
        )
        .unwrap();
        state.planning.as_mut().unwrap().selections = 99_999;
        assert!(
            state
                .expand("Missing.One.Sniff", temp.path(), &source, 2)
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            state.expand("Missing.Two.Sniff", temp.path(), &source, 2),
            Err(Error::Limit)
        ));
        assert_eq!(state.planning.as_ref().unwrap().diagnostics.len(), 1);
    }

    /// Rule-setting diagnostics share the same bounded cache work as lookup failures.
    #[test]
    fn rule_diagnostic_cache_stops_before_storing_over_budget_messages() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("rules.xml");
        let mut state = State::planner(
            Mode::Check,
            temp.path(),
            temp.path(),
            &Runtime::default(),
            &source,
        )
        .unwrap();
        state.planning.as_mut().unwrap().selections = 99_999;
        state
            .record_diagnostic(
                Diagnostic::InvalidMessageType {
                    message_type: b"bad".to_vec(),
                    code: b"Internal.Code".to_vec(),
                },
                &source,
            )
            .unwrap();
        assert!(matches!(
            state.record_diagnostic(
                Diagnostic::LegacyArray {
                    property: b"p".to_vec(),
                    code: b"Internal.Code".to_vec()
                },
                &source
            ),
            Err(Error::Limit)
        ));
        assert_eq!(state.planning.as_ref().unwrap().diagnostics.len(), 1);
    }
}
