//! Local ruleset include traversal; standard/sniff execution is not implemented.
use super::{Document, Mode};
use std::path::{Path, PathBuf};

/// Ordered visits and raw assignments, without changing process configuration.
#[derive(Debug)]
pub struct Resolution {
    pub documents: Vec<Document>,
    pub configs: Vec<Assignment>,
}

/// One effective config value, retaining its source and upstream traversal depth.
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
/// Limits are 64 active documents, 256 visits, and 16 MiB cumulative input.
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
    if !cwd.is_absolute() {
        return Err(Error::Lookup(super::standards::RelativeRoot(
            cwd.to_path_buf(),
        )));
    }
    let roots =
        super::standards::installed_paths(installation, installed_paths).map_err(Error::Lookup)?;
    let mut state = State::new(mode, roots);
    state.registry = Some(Registry {
        installation: installation.to_path_buf(),
        cwd: cwd.to_path_buf(),
        setting: installed_paths.map(str::to_owned),
    });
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
    result: Resolution,
    active: Vec<PathBuf>,
    bytes: u64,
    mode: Mode,
    standards: Vec<PathBuf>,
    registry: Option<Registry>,
}
/// Explicit per-resolution installation context; never shared across calls.
struct Registry {
    installation: PathBuf,
    cwd: PathBuf,
    setting: Option<String>,
}
impl State {
    /// Initialize an isolated traversal with fixed roots unless a registry is supplied.
    fn new(mode: Mode, standards: Vec<PathBuf>) -> Self {
        Self {
            result: Resolution {
                documents: Vec::new(),
                configs: Vec::new(),
            },
            active: Vec::new(),
            bytes: 0,
            mode,
            standards,
            registry: None,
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
        let mut roots = self.standards.clone();
        if let Some(registry) = &self.registry {
            if registry.cwd.join(target).is_file() {
                return Err(Error::Unsupported(source.to_path_buf()));
            }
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
        } else if target.is_file() {
            return Err(Error::Unsupported(source.to_path_buf()));
        }
        super::standards::locate(target.as_os_str(), &roots)
            .map_err(Error::Lookup)?
            .ok_or_else(|| Error::Unsupported(source.to_path_buf()))
    }

    /// Apply only accepted path settings; callers have already checked depth precedence.
    fn apply_paths(&mut self, value: &[u8], source: &Path) -> Result<(), Error> {
        let value =
            std::str::from_utf8(value).map_err(|_| Error::Unsupported(source.to_path_buf()))?;
        if let Some(registry) = &mut self.registry {
            registry.setting = Some(value.to_owned());
        }
        Ok(())
    }

    /// Read bounded immutable source and process the same config/include passes.
    fn visit(&mut self, path: &Path, depth: usize) -> Result<(), Error> {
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
        if parent.join("Sniffs").is_dir() {
            return Err(Error::Unsupported(parent.join("Sniffs")));
        }
        let remaining = 16 * 1024 * 1024 - self.bytes;
        let mut source = Vec::new();
        std::fs::File::open(&path)
            .map_err(Error::Io)?
            .take(remaining + 1)
            .read_to_end(&mut source)
            .map_err(Error::Io)?;
        self.bytes += source.len() as u64;
        if self.bytes > 16 * 1024 * 1024 {
            return Err(Error::Limit);
        }
        let document = super::parse(&path, &source).map_err(Error::Xml)?;
        let mut references = Vec::new();
        for directive in &document.root.children {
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
                            if assignment.name == b"installed_paths" {
                                self.apply_paths(&assignment.value, &path)?;
                            }
                            self.result.configs[index] = assignment;
                        }
                    } else {
                        if assignment.name == b"installed_paths" {
                            self.apply_paths(&assignment.value, &path)?;
                        }
                        self.result.configs.push(assignment);
                    }
                }
                Kind::Rule => {
                    let Some(reference) = directive.setting(SettingName::Reference) else {
                        continue;
                    };
                    if !directive.children.is_empty() {
                        return Err(Error::Unsupported(path.clone()));
                    }
                    let value = std::str::from_utf8(&reference.decoded)
                        .map_err(|_| Error::Unsupported(path.clone()))?;
                    references.push(value.to_owned());
                }
                Kind::Description => (),
                _ => return Err(Error::Unsupported(path.clone())),
            }
        }
        self.result.documents.push(document);
        self.active.push(path.clone());
        for reference in references {
            let target = self.reference(&reference, parent, &path)?;
            self.visit(&target, depth + 2)?;
        }
        self.active.pop();
        Ok(())
    }
}

/// Distinguish filesystem, parsing, cycles, unsupported operations, and limits.
#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Xml(super::Error),
    Lookup(super::standards::RelativeRoot),
    Cycle(PathBuf),
    Unsupported(PathBuf),
    Limit,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "cannot read included ruleset: {error}"),
            Self::Xml(error) => write!(f, "{error}"),
            Self::Lookup(error) => write!(f, "{error}"),
            Self::Cycle(path) => write!(f, "ruleset include cycle at {}", path.display()),
            Self::Unsupported(path) => write!(
                f,
                "unsupported reference or active directive at {}",
                path.display()
            ),
            Self::Limit => f.write_str("ruleset include depth, visit, or byte limit exceeded"),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Xml(error) => Some(error),
            Self::Lookup(error) => Some(error),
            _ => None,
        }
    }
}
