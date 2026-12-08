//! Apply the reviewed argument subset without executing PHP or changing process state.
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

/// Report width before optional terminal discovery; auto never invokes a shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportWidth {
    Auto,
    Columns(i64),
}

/// PHP array-key identity for ordered extension names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExtensionKey {
    Integer(i64),
    Bytes(Vec<u8>),
}

/// Supported effective settings plus private first-value protection history.
///
/// Integer values follow the pinned 64-bit PHP casts. Tab width is a space count,
/// parallel is a worker count clamped to at least one, and severities retain
/// upstream's signed values. Extension keys preserve PHP integer/string identity
/// and insertion order; their tokenizer is always PHP. Auto width is unresolved.
/// This models clean Config defaults, not persistent configuration or an engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub colors: bool,
    pub cache: bool,
    pub cache_file: Option<PathBuf>,
    pub report_width: ReportWidth,
    pub tab_width: i64,
    pub parallel: i64,
    pub error_severity: i64,
    pub warning_severity: i64,
    pub extensions: Vec<ExtensionKey>,
    pub verbosity: i64,
    pub show_sources: bool,
    pub show_progress: bool,
    pub quiet: bool,
    pub record_errors: bool,
    pub local: bool,
    pub track_time: bool,
    protected: BTreeSet<&'static str>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            colors: false,
            cache: false,
            cache_file: None,
            report_width: ReportWidth::Auto,
            tab_width: 0,
            parallel: 1,
            error_severity: 5,
            warning_severity: 5,
            extensions: vec![
                ExtensionKey::Bytes(b"php".to_vec()),
                ExtensionKey::Bytes(b"inc".to_vec()),
            ],
            verbosity: 0,
            show_sources: false,
            show_progress: false,
            quiet: false,
            record_errors: true,
            local: false,
            track_time: false,
            protected: BTreeSet::new(),
        }
    }
}

/// Typed validation failures; complete CLI usage rendering belongs to the frontend.
///
/// Argument/tokenizer/parent variants retain original bytes. Display exposes the
/// diagnostic text before CLI prefix/usage; invalid UTF-8 is rendered lossily while typed bytes stay
/// intact. Unsupported operations fail closed instead of invoking PHP or a shell.
#[derive(Debug)]
pub enum Error {
    Unknown(Vec<u8>),
    Tokenizer(Vec<u8>),
    CacheParent(Vec<u8>),
    CacheDirectory(PathBuf),
    Unsupported(Vec<u8>),
    Context(PathBuf),
    Limit,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown(v) => write!(f, "option \"{}\" not known", String::from_utf8_lossy(v)),
            Self::Tokenizer(_) => f.write_str(
                "Specifying the tokenizer to use for an extension is no longer supported.",
            ),
            Self::CacheParent(v) => write!(
                f,
                "The specified cache file path \"{}\" points to a non-existent directory",
                String::from_utf8_lossy(v)
            ),
            Self::CacheDirectory(p) => write!(
                f,
                "The specified cache file path \"{}\" is a directory",
                p.display()
            ),
            Self::Unsupported(v) => write!(
                f,
                "unsupported argument settings operation: {}",
                String::from_utf8_lossy(v)
            ),
            Self::Context(p) => write!(
                f,
                "argument working directory must be an existing absolute directory: {}",
                p.display()
            ),
            Self::Limit => f.write_str("argument settings resource limit reached"),
        }
    }
}
impl std::error::Error for Error {}

impl Error {
    /// Return the pinned PHPCS process-error code for failed settings application.
    pub fn exit_code(&self) -> u8 {
        16
    }
}

impl Settings {
    /// Apply one argv batch transactionally with explicit cwd and no source writes.
    ///
    /// Settings returned by an earlier call retain Config's protected-option
    /// history, so CLI tokens can be applied before XML batches. Repeated ordinary
    /// options keep their first value; severity always overwrites both severities.
    /// Short verbosity/progress flags obey quiet mode, and timing remains sticky.
    /// Width auto stays symbolic and never invokes terminal/shell discovery.
    /// Cache options inspect paths but do not create a cache file or directory.
    /// Defaults represent clean upstream Config data without persistent overrides.
    ///
    /// # Errors
    ///
    /// Returns typed unknown/tokenizer/cache-path failures, unsupported operations,
    /// invalid cwd or resource limits. The receiver stays unchanged on any error.
    /// Batches are limited to 100,000 tokens and 8 MiB of token bytes. Home/archive
    /// expansion, process substitution, arbitrary options and Config-file loading
    /// are unsupported; this is not the complete Config API or CLI renderer.
    pub fn apply(&self, args: &[Vec<u8>], cwd: &Path) -> Result<Self, Error> {
        if !cwd.is_absolute() || !cwd.is_dir() {
            return Err(Error::Context(cwd.to_path_buf()));
        }
        let cwd = cwd
            .canonicalize()
            .map_err(|_| Error::Context(cwd.to_path_buf()))?;
        let bytes = args
            .iter()
            .try_fold(0_usize, |sum, arg| sum.checked_add(arg.len()))
            .ok_or(Error::Limit)?;
        if args.len() > 100_000 || bytes > 8 * 1024 * 1024 {
            return Err(Error::Limit);
        }
        let mut next = self.clone();
        for arg in args {
            if arg.is_empty() || arg == b"--" {
                continue;
            }
            if let Some(long) = arg.strip_prefix(b"--") {
                next.long(long, arg, &cwd)?;
            } else if arg.starts_with(b"-") && arg.len() > 1 {
                for byte in &arg[1..] {
                    if *byte != b'-' {
                        next.short(*byte)?;
                    }
                }
            } else {
                return Err(Error::Unsupported(arg.clone()));
            }
        }
        Ok(next)
    }

    /// Apply supported short flags in byte order without conflating related settings.
    fn short(&mut self, flag: u8) -> Result<(), Error> {
        match flag {
            b'v' => {
                if !self.quiet {
                    self.verbosity = self.verbosity.checked_add(1).ok_or(Error::Limit)?;
                    if self.verbosity > 2 {
                        self.track_time = true;
                    }
                    self.protected.insert("verbosity");
                }
            }
            b'p' => {
                if !self.quiet {
                    self.show_progress = true;
                    self.protected.insert("showProgress");
                }
            }
            b'q' => {
                self.quiet = true;
                self.show_progress = false;
                self.verbosity = 0;
                self.protected.insert("quiet");
            }
            b's' => {
                self.show_sources = true;
                self.protected.insert("showSources");
            }
            b'l' => {
                self.local = true;
                self.protected.insert("local");
            }
            b'm' => {
                self.record_errors = false;
                self.protected.insert("recordErrors");
            }
            b'n' | b'w' => {
                if self.protected.insert("warningSeverity") {
                    self.warning_severity = if flag == b'n' { 0 } else { self.error_severity };
                }
            }
            b'h' | b'?' | b'i' | b'e' | b'a' | b'd' => {
                return Err(Error::Unsupported(vec![b'-', flag]));
            }
            other => return Err(Error::Unknown(vec![b'-', other])),
        }
        Ok(())
    }

    /// Apply recognized long syntax; ignored protected values are not validated again.
    fn long(&mut self, long: &[u8], original: &[u8], cwd: &Path) -> Result<(), Error> {
        match long {
            b"colors" | b"no-colors" => {
                if self.protected.insert("colors") {
                    self.colors = long == b"colors";
                }
                return Ok(());
            }
            b"cache" | b"no-cache" => {
                if self.protected.insert("cache") {
                    self.cache = long == b"cache";
                }
                return Ok(());
            }
            _ => (),
        }
        let Some(eq) = long.iter().position(|b| *b == b'=') else {
            return if unsupported_long(long) {
                Err(Error::Unsupported(original.to_vec()))
            } else {
                Err(Error::Unknown(original.to_vec()))
            };
        };
        let name = &long[..eq];
        let value = &long[eq + 1..];
        match name {
            b"cache" => {
                if (self.protected.contains("cache") && !self.cache)
                    || self.protected.contains("cacheFile")
                {
                    return Ok(());
                }
                let path = cache_path(value, cwd)?;
                self.cache = true;
                self.cache_file = Some(path);
                self.protected.insert("cache");
                self.protected.insert("cacheFile");
            }
            b"report-width" => {
                if self.protected.insert("reportWidth") {
                    self.report_width = width(value);
                }
            }
            b"tab-width" => {
                if self.protected.insert("tabWidth") {
                    self.tab_width = integer(value);
                }
            }
            b"parallel" => {
                if self.protected.insert("parallel") {
                    self.parallel = integer(value).max(1);
                }
            }
            b"severity" => {
                self.error_severity = integer(value);
                self.warning_severity = self.error_severity;
                self.protected.insert("errorSeverity");
                self.protected.insert("warningSeverity");
            }
            b"error-severity" => {
                if self.protected.insert("errorSeverity") {
                    self.error_severity = integer(value);
                }
            }
            b"warning-severity" => {
                if self.protected.insert("warningSeverity") {
                    self.warning_severity = integer(value);
                }
            }
            b"extensions" => {
                if !self.protected.contains("extensions") {
                    self.extensions = extensions(value)?;
                    self.protected.insert("extensions");
                }
            }
            other if unsupported_long(other) => return Err(Error::Unsupported(original.to_vec())),
            _ => return Err(Error::Unknown(original.to_vec())),
        }
        Ok(())
    }
}

/// Separate unimplemented real options from unknown-option validation failures.
fn unsupported_long(name: &[u8]) -> bool {
    matches!(
        name,
        b"help"
            | b"version"
            | b"standard"
            | b"runtime-set"
            | b"bootstrap"
            | b"basepath"
            | b"report"
            | b"report-file"
            | b"filter"
            | b"generator"
            | b"file-list"
            | b"stdin-path"
            | b"config-set"
            | b"config-delete"
            | b"config-show"
            | b"config-explain"
            | b"ignore"
            | b"sniffs"
            | b"exclude"
            | b"encoding"
            | b"suffix"
            | b"ignore-annotations"
    ) || name.starts_with(b"report-") && name != b"report-width"
}

/// Parse PHP's numeric string prefix using exact integer magnitude before float conversion.
fn integer(value: &[u8]) -> i64 {
    let mut i = 0;
    while i < value.len() && matches!(value[i], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        i += 1;
    }
    let start = i;
    let negative = value.get(i) == Some(&b'-');
    if matches!(value.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    let digits = i;
    while value.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1;
    }
    let mut has_digits = i > digits;
    let mut floating = false;
    if value.get(i) == Some(&b'.') {
        floating = true;
        i += 1;
        let fraction = i;
        while value.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        has_digits |= i > fraction;
    }
    if !has_digits {
        return 0;
    }
    if matches!(value.get(i), Some(b'e' | b'E')) {
        let before = i;
        i += 1;
        if matches!(value.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let exponent = i;
        while value.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == exponent {
            i = before;
        } else {
            floating = true;
        }
    }
    if floating {
        let number = std::str::from_utf8(&value[start..i])
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        return if number.is_finite() { number as i64 } else { 0 };
    }
    let limit = if negative {
        i64::MAX as u64 + 1
    } else {
        i64::MAX as u64
    };
    let magnitude = value[digits..i].iter().fold(0_u64, |n, b| {
        n.saturating_mul(10)
            .saturating_add(u64::from(*b - b'0'))
            .min(limit)
    });
    if negative {
        if magnitude == limit {
            i64::MIN
        } else {
            -(magnitude as i64)
        }
    } else {
        magnitude as i64
    }
}

/// Reproduce Config's string report-width setter without querying a terminal.
fn width(value: &[u8]) -> ReportWidth {
    if value == b"auto" {
        return ReportWidth::Auto;
    }
    let digits = value.strip_suffix(b"\n").unwrap_or(value);
    if !digits.is_empty() && digits.iter().all(u8::is_ascii_digit) {
        ReportWidth::Columns(integer(value))
    } else {
        ReportWidth::Columns(80)
    }
}

/// Preserve PHP's ordered array keys and its PHP-only tokenizer validation.
fn extensions(value: &[u8]) -> Result<Vec<ExtensionKey>, Error> {
    if value.is_empty() || value == b"0" {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for item in value.split(|b| *b == b',') {
        let mut parts = item.split(|b| *b == b'/');
        let name = parts.next().unwrap_or_default();
        if parts
            .next()
            .is_some_and(|tokenizer| !tokenizer.eq_ignore_ascii_case(b"PHP"))
        {
            return Err(Error::Tokenizer(value.to_vec()));
        }
        let number = std::str::from_utf8(name)
            .ok()
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|n| n.to_string().as_bytes() == name);
        let key = number.map_or_else(|| ExtensionKey::Bytes(name.to_vec()), ExtensionKey::Integer);
        if seen.insert(key.clone()) {
            result.push(key);
        }
    }
    Ok(result)
}

/// Convert raw Unix path bytes directly; other platforms require valid UTF-8 tokens.
fn path_from_bytes(value: &[u8]) -> Result<PathBuf, Error> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(std::ffi::OsString::from_vec(value.to_vec()).into())
    }
    #[cfg(not(unix))]
    {
        String::from_utf8(value.to_vec())
            .map(PathBuf::from)
            .map_err(|_| Error::Unsupported(value.to_vec()))
    }
}

/// Preserve PHP dirname's final dot component while checking unresolved cache parents.
fn lexical_parent(path: &Path) -> Result<PathBuf, Error> {
    let bytes = path.as_os_str().as_encoded_bytes();
    let separator = |byte: &u8| *byte == b'/' || (cfg!(windows) && *byte == b'\\');
    let end = bytes
        .iter()
        .rposition(|b| !separator(b))
        .map_or(0, |i| i + 1);
    let Some(index) = bytes[..end].iter().rposition(separator) else {
        return Ok(PathBuf::from("."));
    };
    let end = if index == 0 {
        1
    } else if cfg!(windows) && index == 2 && bytes[1] == b':' {
        3
    } else {
        index
    };
    path_from_bytes(&bytes[..end])
}

/// Resolve a cache filename using Config's existing-file and existing-parent branches.
fn cache_path(value: &[u8], cwd: &Path) -> Result<PathBuf, Error> {
    if value.contains(&0)
        || value.starts_with(b"~/")
        || value.starts_with(b"/dev/fd")
        || value.windows(3).any(|v| v == b"://")
    {
        return Err(Error::Unsupported(value.to_vec()));
    }
    let path = path_from_bytes(value)?;
    let physical = if path.is_absolute() {
        path.clone()
    } else {
        cwd.join(&path)
    };
    let result = if let Ok(found) = physical.canonicalize() {
        found
    } else {
        let parent = lexical_parent(&path)?;
        let parent = if parent.is_absolute() {
            parent
        } else {
            cwd.join(parent)
        };
        if !parent.is_dir() {
            return Err(Error::CacheParent(value.to_vec()));
        }
        let parent = parent
            .canonicalize()
            .map_err(|_| Error::CacheParent(value.to_vec()))?;
        let name = path_from_bytes(super::standards::basename(&path))?;
        parent.join(name)
    };
    if result.is_dir() {
        return Err(Error::CacheDirectory(result));
    }
    Ok(result)
}

/// Apply initial CLI tokens, then the ordered XML batches of a non-executable plan.
///
/// Each batch uses its captured document cwd. The result contains only supported
/// effective option settings; selected sniffs are still unregistered. Config-file
/// loading, arbitrary CLI options and native analysis are separate missing gates.
/// Raw config assignments retained by the plan are not interpreted by this API.
///
/// ```
/// use comb_config::ruleset::settings::Settings;
/// let directory = tempfile::tempdir()?;
/// let cli = Settings::default().apply(&[b"--parallel=8".to_vec()], directory.path())?;
/// let xml = cli.apply(&[b"--parallel=2".to_vec()], directory.path())?;
/// assert_eq!(xml.parallel, 8);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Propagates validation errors without executing selected rules or PHP.
pub fn apply_plan(
    plan: &super::includes::Plan,
    cli: &[Vec<u8>],
    cwd: &Path,
) -> Result<Settings, Error> {
    let mut settings = Settings::default().apply(cli, cwd)?;
    for batch in &plan.arguments {
        settings = settings.apply(
            &batch
                .arguments
                .iter()
                .map(|arg| arg.token.clone())
                .collect::<Vec<_>>(),
            &batch.cwd,
        )?;
    }
    Ok(settings)
}
