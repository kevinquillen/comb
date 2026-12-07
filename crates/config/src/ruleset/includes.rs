//! Local ruleset include traversal; standard/sniff execution is not implemented.
use super::{Document, Mode};
use std::path::{Path, PathBuf};

/// Ordered visits and effective raw config assignments, without applying settings.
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
    let mut state = State {
        result: Resolution {
            documents: Vec::new(),
            configs: Vec::new(),
        },
        active: Vec::new(),
        bytes: 0,
        mode,
    };
    state.visit(path, 0)?;
    Ok(state.result)
}

/// Per-call traversal state; repeated off-stack documents are not deduplicated.
struct State {
    result: Resolution,
    active: Vec<PathBuf>,
    bytes: u64,
    mode: Mode,
}
impl State {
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
                            self.result.configs[index] = assignment;
                        }
                    } else {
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
                    let target = Path::new(value);
                    if value.starts_with('.') {
                        references.push(parent.join(target));
                    } else if target.is_absolute() {
                        references.push(target.to_path_buf());
                    } else {
                        return Err(Error::Unsupported(path.clone()));
                    }
                }
                Kind::Description => (),
                _ => return Err(Error::Unsupported(path.clone())),
            }
        }
        self.result.documents.push(document);
        self.active.push(path);
        for target in references {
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
    Cycle(PathBuf),
    Unsupported(PathBuf),
    Limit,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "cannot read included ruleset: {error}"),
            Self::Xml(error) => write!(f, "{error}"),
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
            _ => None,
        }
    }
}
