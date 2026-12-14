//! Apply the reviewed argument subset without executing PHP or changing process state.
use super::values::integer;
mod destinations;
mod sniffs;
pub use destinations::ReportPathError;
pub use sniffs::SniffCodesError;

#[cfg(unix)]
mod input;
#[cfg(unix)]
pub use input::StdinError;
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

/// Pinned generator identifiers, without loading or producing documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Generator {
    Text,
    Html,
    Markdown,
}
impl Generator {
    /// Return the upstream canonical setting value.
    ///
    /// ```
    /// use comb_config::ruleset::settings::Generator;
    /// assert_eq!(Generator::Html.name(), "HTML");
    /// ```
    pub fn name(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Html => "HTML",
            Self::Markdown => "Markdown",
        }
    }
}

pub use super::values::Key as ExtensionKey;

/// Supported effective settings plus private first-value protection history.
///
/// Integer values follow the pinned 64-bit PHP casts. Tab width is a space count,
/// parallel is a worker count clamped to at least one, and severities retain
/// upstream's signed values. Extension keys preserve PHP integer/string identity
/// and insertion order; their tokenizer is always PHP. Auto width is unresolved.
/// File targets retain duplicates and physical paths. Stdin requests preserve any
/// earlier targets and skip later target validation. Stdin path keeps a canonical
/// existing path or a trimmed raw fallback. Ordinary argv application reads no
/// stdin; the explicit Unix nonterminal capture method fills stdin_content before
/// XML application. Restored literal data initializes modeled fields; remaining
/// configuration layers and the analysis engine are separate.
/// Sniff/exclusion codes preserve first casing after syntax-only validation and
/// ASCII-case deduplication; they do not imply installed/native rule availability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Ordered resolved bootstrap paths, retaining duplicates; never read or executed here.
    pub bootstrap: Vec<PathBuf>,
    /// Raw filter selector, including empty values; class/path resolution is deferred.
    /// No filter is loaded or executed by settings application.
    pub filter: Option<Vec<u8>>,
    /// Requested interactive-checking metadata; no terminal interaction occurs here.
    pub interactive: bool,
    /// Requested ruleset explanation metadata; no registry or output is produced here.
    pub explain: bool,
    /// Selected documentation generator metadata; no generator is executed here.
    pub generator: Option<Generator>,
    /// Default report destination; never opened or written by settings application.
    pub report_file: Option<PathBuf>,
    mode: super::Mode,
    /// Whether the future engine should process phpcs annotations.
    pub annotations: bool,
    /// Raw suffix for future fixed-file output; no file is written here.
    pub suffix: Vec<u8>,
    /// Existing directory to strip in future reports, canonicalized when resolvable.
    pub basepath: Option<PathBuf>,
    /// Ordered PHP array keys for absolute ignore patterns; patterns remain inert.
    pub ignored: Vec<ExtensionKey>,
    pub sniffs: Vec<Vec<u8>>,
    pub exclude: Vec<Vec<u8>>,
    pub standards: Vec<Vec<u8>>,
    pub reports: Vec<(ExtensionKey, Option<PathBuf>)>,
    pub encoding: Vec<u8>,
    standard_names: std::collections::BTreeMap<Vec<u8>, Vec<u8>>,
    pub files: Vec<PathBuf>,
    pub stdin: bool,
    pub stdin_content: Option<Vec<u8>>,
    pub stdin_path: Option<PathBuf>,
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
            bootstrap: Vec::new(),
            filter: None,
            interactive: false,
            explain: false,
            generator: None,
            report_file: None,
            mode: super::Mode::Check,
            annotations: true,
            suffix: Vec::new(),
            basepath: None,
            ignored: Vec::new(),
            sniffs: Vec::new(),
            exclude: Vec::new(),
            standards: vec![b"PSR12".to_vec()],
            reports: vec![(ExtensionKey::Bytes(b"full".to_vec()), None)],
            encoding: b"utf-8".to_vec(),
            standard_names: Default::default(),
            files: Vec::new(),
            stdin: false,
            stdin_content: None,
            stdin_path: None,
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
    SniffCodes(SniffCodesError),
    ReportPath(ReportPathError),
    InvalidGenerator(Vec<u8>),
    Unknown(Vec<u8>),
    MissingInput(Vec<u8>),
    MissingFileList(Vec<u8>),
    MissingBootstrap(Vec<u8>),
    FileListRead(std::io::Error),
    StandardCatalog(super::standards::EnumerationError),
    Tokenizer(Vec<u8>),
    /// A resolved file or raw fallback that does not name an existing directory.
    Basepath(Vec<u8>),
    CacheParent(Vec<u8>),
    CacheDirectory(PathBuf),
    Unsupported(Vec<u8>),
    Context(PathBuf),
    Limit,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SniffCodes(error) => error.fmt(f),
            Self::ReportPath(error) => error.fmt(f),
            Self::InvalidGenerator(value) => write!(
                f,
                "\"{}\" is not a valid generator. The following generators are supported: Text, HTML and Markdown.",
                String::from_utf8_lossy(value)
            ),
            Self::Unknown(v) => write!(f, "option \"{}\" not known", String::from_utf8_lossy(v)),
            Self::MissingInput(v) => write!(
                f,
                "The file \"{}\" does not exist.",
                String::from_utf8_lossy(v)
            ),
            Self::MissingBootstrap(v) => write!(
                f,
                "The specified bootstrap file \"{}\" does not exist",
                String::from_utf8_lossy(v)
            ),
            Self::MissingFileList(v) => write!(
                f,
                "The specified file list \"{}\" does not exist",
                String::from_utf8_lossy(v)
            ),
            Self::FileListRead(error) => write!(f, "cannot read input file list: {error}"),
            Self::StandardCatalog(error) => {
                write!(f, "cannot enumerate installed standards: {error}")
            }
            Self::Tokenizer(_) => f.write_str(
                "Specifying the tokenizer to use for an extension is no longer supported.",
            ),
            Self::Basepath(v) => write!(
                f,
                "The specified basepath \"{}\" points to a non-existent directory",
                String::from_utf8_lossy(v)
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
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::SniffCodes(error) => Some(error),
            Self::ReportPath(error) => Some(error),
            Self::FileListRead(error) => Some(error),
            Self::StandardCatalog(error) => Some(error),
            _ => None,
        }
    }
}

impl Error {
    /// Return the pinned PHPCS process-error code for failed settings application.
    pub fn exit_code(&self) -> u8 {
        16
    }
}

/// Lazy filesystem name provider shared by constructor and deferred XML batches.
type Catalog<'a> = dyn Fn(&Path) -> Result<Vec<std::ffi::OsString>, Error> + 'a;

impl Settings {
    /// Select the command mode for subsequent argument applications.
    /// Fix mode ignores --report-file values before validation, as upstream does.
    /// Existing values/history are retained; select this before applying argv.
    pub fn with_mode(mut self, mode: super::Mode) -> Self {
        self.mode = mode;
        self
    }

    /// Restore modeled defaults plus selections using a supplied ordered name catalog.
    ///
    /// Default standards split without trimming and use the first ASCII case match.
    /// Report format remains one key, preserving PHP integer/string identity and
    /// original case. Performance report selection enables sticky timing. Encoding
    /// folds ASCII case without validation or transcoding. No selected XML/report
    /// implementation or source file is read or executed.
    ///
    /// # Errors
    /// Returns resource errors without producing a partial settings state.
    /// Standard lists and catalogs are bounded to 100,000 entries; catalog names
    /// admit 8 MiB total bytes. Unknown names and raw encoding bytes are retained.
    pub fn restore_selection(
        data: &crate::persistent::Data,
        names: &[std::ffi::OsString],
    ) -> Result<Self, Error> {
        let mut settings = Self::restore(data).with_standard_catalog(names)?;
        if let Some(value) = data.get(b"default_standard") {
            settings.set_standards(value)?;
        } else {
            settings.set_standards(b"PSR12")?;
        }
        if let Some(value) = data.get(b"report_format") {
            settings.reports = vec![(ExtensionKey::from_bytes(value), None)];
            settings.report_timing();
        }
        if let Some(value) = data.get(b"encoding") {
            settings.encoding = value.to_ascii_lowercase();
        }
        Ok(settings)
    }

    /// Update the catalog for future standard assignments without changing current names.
    ///
    /// # Errors
    /// Rejects catalogs above 100,000 names or 8 MiB of encoded name bytes.
    pub fn with_standard_catalog(mut self, names: &[std::ffi::OsString]) -> Result<Self, Error> {
        let bytes = names
            .iter()
            .map(|name| name.as_encoded_bytes().len())
            .fold(0usize, usize::saturating_add);
        if names.len() > 100_000 || bytes > 8 * 1024 * 1024 {
            return Err(Error::Limit);
        }
        self.standard_names = super::standards::name_map(names)
            .into_iter()
            .map(|(key, name)| (key, name.as_encoded_bytes().to_vec()))
            .collect();
        Ok(self)
    }

    /// Assign split standards without trimming individual entries or reading paths.
    fn set_standards(&mut self, value: &[u8]) -> Result<(), Error> {
        let mut names = Vec::new();
        for name in value.split(|b| *b == b',') {
            if names.len() == 100_000 {
                return Err(Error::Limit);
            }
            names.push(
                self.standard_names
                    .get(&name.to_ascii_lowercase())
                    .cloned()
                    .unwrap_or_else(|| name.to_vec()),
            );
        }
        self.standards = names;
        Ok(())
    }

    /// Performance report selection enables timing even after later report replacement.
    fn report_timing(&mut self) {
        if self.reports.iter().any(|(key,_)|matches!(key,ExtensionKey::Bytes(name) if name.eq_ignore_ascii_case(b"performance"))) {self.track_time=true;}
    }

    /// Restore modeled defaults from literal configuration before applying argv.
    /// The original data retains standards, report selection and encoding, which
    /// belong to other configuration layers. Restored values are not CLI-protected.
    /// Severity applies before per-type severities, then false show_warnings sets
    /// warning severity to zero. PHP string booleans treat only empty/"0" as false.
    /// Numeric casts, worker clamping and width coercion reuse the argv semantics.
    /// This does not modify data, apply runtime overrides or load any file.
    pub fn restore(data: &crate::persistent::Data) -> Self {
        let mut settings = Self::default();
        if let Some(v) = data.get(b"tab_width") {
            settings.tab_width = integer(v);
        }
        if let Some(v) = data.get(b"severity") {
            settings.error_severity = integer(v);
            settings.warning_severity = integer(v);
        }
        if let Some(v) = data.get(b"error_severity") {
            settings.error_severity = integer(v);
        }
        if let Some(v) = data.get(b"warning_severity") {
            settings.warning_severity = integer(v);
        }
        let boolean = |v: &[u8]| !v.is_empty() && v != b"0";
        if let Some(v) = data.get(b"show_warnings")
            && !boolean(v)
        {
            settings.warning_severity = 0;
        }
        if let Some(v) = data.get(b"report_width") {
            settings.report_width = width(v);
        }
        if let Some(v) = data.get(b"show_progress") {
            settings.show_progress = boolean(v);
        }
        if let Some(v) = data.get(b"quiet") {
            settings.quiet = boolean(v);
        }
        if let Some(v) = data.get(b"colors") {
            settings.colors = boolean(v);
        }
        if let Some(v) = data.get(b"cache") {
            settings.cache = boolean(v);
        }
        if let Some(v) = data.get(b"parallel") {
            settings.parallel = integer(v).max(1);
        }
        settings
    }

    /// Apply one argv batch transactionally with explicit cwd and no source writes.
    ///
    /// Settings returned by an earlier call retain Config's protected-option
    /// history, so CLI tokens can be applied before XML batches. Repeated ordinary
    /// options keep their first value; severity always overwrites both severities.
    /// Short verbosity/progress flags obey quiet mode, and timing remains sticky.
    /// Width auto stays symbolic and never invokes terminal/shell discovery.
    /// Cache options inspect paths but do not create a cache file or directory.
    /// Positional paths and file-list lines append targets. Lists alone are read;
    /// their relative entries use this batch's cwd, not the list's parent. A lone
    /// dash requests stdin without clearing earlier files or reading the stream.
    /// Defaults represent clean upstream Config data without persistent overrides.
    ///
    /// # Errors
    ///
    /// Returns typed unknown/tokenizer/cache-path failures, unsupported operations,
    /// invalid cwd or resource limits. The receiver stays unchanged on any error.
    /// Batches admit 100,000 tokens and 8 MiB combined argv/list bytes; states admit
    /// 100,000 target paths. Missing paths/lists and list I/O failures are typed.
    /// Lists must be regular files. Home/archive
    /// expansion, process substitution, arbitrary options and Config-file loading
    /// are unsupported; this is not the complete Config API or CLI renderer.
    pub fn apply(&self, args: &[Vec<u8>], cwd: &Path) -> Result<Self, Error> {
        self.apply_with_catalog(args, cwd, None)
    }

    /// Apply argv transactionally, refreshing names only at reached standard assignments.
    pub(crate) fn apply_with_catalog(
        &self,
        args: &[Vec<u8>],
        cwd: &Path,
        catalog: Option<&Catalog<'_>>,
    ) -> Result<Self, Error> {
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
        if args.len() > 100_000
            || bytes > 8 * 1024 * 1024
            || self.files.len() > 100_000
            || self.standards.len() > 100_000
            || self.reports.len() > 100_000
            || self.sniffs.len() > 100_000
            || self.exclude.len() > 100_000
            || self.ignored.len() > 100_000
            || self.bootstrap.len() > 100_000
        {
            return Err(Error::Limit);
        }
        let mut next = self.clone();
        let mut input_bytes = bytes;
        for arg in args {
            if arg.is_empty() || arg == b"--" {
                continue;
            }
            if arg == b"-" {
                next.stdin = true;
                next.protected.insert("stdin");
            } else if let Some(long) = arg.strip_prefix(b"--") {
                if let Some(value) = long.strip_prefix(b"standard=")
                    && !super::values::trimmed(value).is_empty()
                    && let Some(catalog) = catalog
                {
                    next = next.with_standard_catalog(&catalog(&cwd)?)?;
                }
                next.long(long, arg, &cwd, &mut input_bytes)?;
            } else if arg.starts_with(b"-") && arg.len() > 1 {
                for byte in &arg[1..] {
                    if *byte != b'-' {
                        next.short(*byte)?;
                    }
                }
            } else {
                next.file_path(arg, &cwd)?;
            }
        }
        Ok(next)
    }

    /// Apply supported short flags in byte order without conflating related settings.
    fn short(&mut self, flag: u8) -> Result<(), Error> {
        match flag {
            b'a' => {
                self.interactive = true;
                self.protected.insert("interactive");
            }
            b'e' => {
                self.explain = true;
                self.protected.insert("explain");
            }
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
            b'h' | b'?' | b'i' | b'd' => {
                return Err(Error::Unsupported(vec![b'-', flag]));
            }
            other => return Err(Error::Unknown(vec![b'-', other])),
        }
        Ok(())
    }

    /// Append a physical file/directory without reading it; stdin skips later paths.
    fn file_path(&mut self, value: &[u8], cwd: &Path) -> Result<(), Error> {
        if self.stdin {
            return Ok(());
        }
        let path = input_path(value, cwd)?.ok_or_else(|| Error::MissingInput(value.to_vec()))?;
        if self.files.len() >= 100_000 {
            return Err(Error::Limit);
        }
        self.files.push(path);
        self.protected.insert("files");
        Ok(())
    }

    /// Read one bounded regular list; LF entries use batch cwd and PHP trimming.
    fn file_list(
        &mut self,
        value: &[u8],
        cwd: &Path,
        input_bytes: &mut usize,
    ) -> Result<(), Error> {
        use std::io::Read;
        let path = input_path(value, cwd)?.ok_or_else(|| Error::MissingFileList(value.to_vec()))?;
        if !path.is_file() {
            return Err(Error::FileListRead(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "file list must be a regular file",
            )));
        }
        let file = std::fs::File::open(path).map_err(Error::FileListRead)?;
        let remaining = 8 * 1024 * 1024 - *input_bytes;
        let mut bytes = Vec::new();
        file.take(remaining as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(Error::FileListRead)?;
        *input_bytes = input_bytes.checked_add(bytes.len()).ok_or(Error::Limit)?;
        if *input_bytes > 8 * 1024 * 1024 {
            return Err(Error::Limit);
        }
        for line in bytes.split(|b| *b == b'\n') {
            let line = super::values::trimmed(line);
            if !line.is_empty() {
                self.file_path(line, cwd)?;
            }
        }
        Ok(())
    }

    /// Apply recognized long syntax; ignored protected values are not validated again.
    fn long(
        &mut self,
        long: &[u8],
        original: &[u8],
        cwd: &Path,
        input_bytes: &mut usize,
    ) -> Result<(), Error> {
        match long {
            b"ignore-annotations" => {
                if self.protected.insert("annotations") {
                    self.annotations = false;
                }
                return Ok(());
            }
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
        if let Some(named) = long.strip_prefix(b"report-")
            && !long.starts_with(b"report-file=")
            && !long.starts_with(b"report-width=")
        {
            let split = named.iter().position(|b| *b == b'=');
            let (name, value) =
                split.map_or((named, None), |at| (&named[..at], Some(&named[at + 1..])));
            return destinations::named(self, name, value, cwd);
        }
        let Some(eq) = long.iter().position(|b| *b == b'=') else {
            if matches!(
                long,
                b"standard"
                    | b"report"
                    | b"encoding"
                    | b"sniffs"
                    | b"exclude"
                    | b"ignore"
                    | b"suffix"
                    | b"basepath"
                    | b"generator"
                    | b"filter"
                    | b"bootstrap"
            ) {
                return Err(Error::Unknown(original.to_vec()));
            }
            return if unsupported_long(long) {
                Err(Error::Unsupported(original.to_vec()))
            } else {
                Err(Error::Unknown(original.to_vec()))
            };
        };
        let name = &long[..eq];
        let value = &long[eq + 1..];
        match name {
            b"bootstrap" => {
                for entry in value.split(|b| *b == b',') {
                    if self.bootstrap.len() == 100_000 {
                        return Err(Error::Limit);
                    }
                    let path = input_path(entry, cwd)?
                        .ok_or_else(|| Error::MissingBootstrap(entry.to_vec()))?;
                    self.bootstrap.push(path);
                }
                self.protected.insert("bootstrap");
            }
            b"filter" => {
                if self.protected.insert("filter") {
                    self.filter = Some(value.to_vec());
                }
            }
            b"generator" => {
                if self.mode == super::Mode::Fix {
                    return Err(Error::Unknown(original.to_vec()));
                }
                if !self.protected.contains("generator") {
                    self.generator = Some(if value.eq_ignore_ascii_case(b"text") {
                        Generator::Text
                    } else if value.eq_ignore_ascii_case(b"html") {
                        Generator::Html
                    } else if value.eq_ignore_ascii_case(b"markdown") {
                        Generator::Markdown
                    } else {
                        return Err(Error::InvalidGenerator(value.to_vec()));
                    });
                    self.protected.insert("generator");
                }
            }
            b"report-file" => {
                if self.mode == super::Mode::Check && !self.protected.contains("reportFile") {
                    self.report_file = Some(destinations::path(value, cwd, None)?);
                    self.protected.insert("reportFile");
                }
            }
            b"ignore-annotations" => return Err(Error::Unknown(original.to_vec())),
            b"ignore" => {
                if !self.protected.contains("ignored") {
                    self.ignored = ignored_patterns(value)?;
                    self.protected.insert("ignored");
                }
            }
            b"suffix" => {
                if self.protected.insert("suffix") {
                    self.suffix = value.to_vec();
                }
            }
            b"basepath" => {
                if !self.protected.contains("basepath") {
                    self.basepath = if value.is_empty() {
                        None
                    } else {
                        let path = input_path(value, cwd)?.unwrap_or(path_from_bytes(value)?);
                        let physical = if path.is_absolute() {
                            path.clone()
                        } else {
                            cwd.join(&path)
                        };
                        if !physical.is_dir() {
                            return Err(Error::Basepath(
                                path.as_os_str().as_encoded_bytes().to_vec(),
                            ));
                        }
                        Some(path)
                    };
                    self.protected.insert("basepath");
                }
            }
            b"sniffs" | b"exclude" => {
                let key = if name == b"sniffs" {
                    "sniffs"
                } else {
                    "exclude"
                };
                if !self.protected.contains(key) {
                    let codes = sniffs::parse(value, key)?;
                    if name == b"sniffs" {
                        self.sniffs = codes;
                    } else {
                        self.exclude = codes;
                    }
                    self.protected.insert(key);
                }
            }
            b"standard" => {
                let value = super::values::trimmed(value);
                if !value.is_empty() {
                    self.set_standards(value)?;
                }
                self.protected.insert("standards");
            }
            b"encoding" => {
                if self.protected.insert("encoding") {
                    self.encoding = value.to_ascii_lowercase();
                }
            }
            b"report" => {
                if self.protected.insert("reports") {
                    let mut reports = Vec::new();
                    let mut seen = BTreeSet::new();
                    for (count, name) in value.split(|b| *b == b',').enumerate() {
                        if count == 100_000 {
                            return Err(Error::Limit);
                        }
                        let key = ExtensionKey::from_bytes(name);
                        if seen.insert(key.clone()) {
                            reports.push((key, None));
                        }
                    }
                    self.reports = reports;
                    self.report_timing();
                }
            }
            b"file-list" => self.file_list(value, cwd, input_bytes)?,
            b"stdin-path" => {
                if self.protected.insert("stdinPath") {
                    self.stdin_path = Some(
                        input_path(value, cwd)?
                            .unwrap_or(path_from_bytes(super::values::trimmed(value))?),
                    );
                }
            }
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
pub(super) fn unsupported_long(name: &[u8]) -> bool {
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
        let key = ExtensionKey::from_bytes(name);
        if seen.insert(key.clone()) {
            result.push(key);
        }
    }
    Ok(result)
}

/// Convert raw Unix path bytes directly; other platforms require valid UTF-8 tokens.
pub(crate) fn path_from_bytes(value: &[u8]) -> Result<PathBuf, Error> {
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

/// Resolve supported local paths using untrimmed bytes; callers choose fallback/errors.
fn input_path(value: &[u8], cwd: &Path) -> Result<Option<PathBuf>, Error> {
    if value.contains(&0)
        || value.starts_with(b"~/")
        || value.starts_with(b"/dev/fd")
        || value.windows(3).any(|v| v == b"://")
    {
        return Err(Error::Unsupported(value.to_vec()));
    }
    let path = path_from_bytes(value)?;
    let physical = if path.is_absolute() {
        path
    } else {
        cwd.join(path)
    };
    Ok(physical.canonicalize().ok().filter(|p| p.exists()))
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
/// effective option/input settings; selected sniffs are still unregistered.
/// Before each batch, file defaults participate only if prior batches/CLI have
/// no targets. They append after ordinary arguments in the same Config call.
/// The eligibility check precedes this batch's file-list or stdin option effects.
/// File mode flags are ignored as upstream specifies; their raw text is argv.
/// Config-file
/// loading, arbitrary CLI options and native analysis are separate missing gates.
/// Raw config assignments retained by the plan are not interpreted by this API.
/// Report keys and encoding selections share CLI precedence and retain raw bytes;
/// they do not load reports, validate encodings or transcode source content.
/// This convenience API uses Check mode; Fix callers initialize Settings with
/// with_mode(Mode::Fix) and use apply_plan_from to preserve that command context.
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
pub fn apply_plan<T>(
    plan: &super::includes::Plan<T>,
    cli: &[Vec<u8>],
    cwd: &Path,
) -> Result<Settings, Error> {
    let settings = Settings::default().apply(cli, cwd)?;
    apply_plan_from(plan, &settings)
}

/// Apply XML batches to initialized settings, including captured constructor stdin.
///
/// Preserve private first-value protection and any earlier files/content. This is
/// the continuation after CLI application and optional constructor input capture;
/// it does not probe/read stdin again. Batch order and file-default eligibility
/// are identical to [`apply_plan`]. The initial settings remain unchanged on error.
/// Each reached nonempty standard assignment enumerates names using that batch's
/// captured installed paths and cwd. Suppressed file defaults, empty assignments
/// and tokens after an earlier error do not probe the catalog. Config snapshots
/// share immutable bytes; filesystem entries are read during application.
///
/// # Errors
///
/// Returns the same transactional batch failures as [`Settings::apply`].
pub fn apply_plan_from<T>(
    plan: &super::includes::Plan<T>,
    initial: &Settings,
) -> Result<Settings, Error> {
    let mut settings = initial.clone();
    for batch in &plan.arguments {
        let mut tokens = batch
            .arguments
            .iter()
            .map(|arg| arg.token.clone())
            .collect::<Vec<_>>();
        if settings.files.is_empty() {
            tokens.extend(batch.file_defaults.iter().map(|file| file.token.clone()));
        }
        if !tokens.is_empty() {
            let catalog = |cwd: &Path| standard_names(&batch.standard_context, cwd);
            settings = settings.apply_with_catalog(&tokens, &batch.cwd, Some(&catalog))?;
        }
    }
    Ok(settings)
}

/// Enumerate a captured path setting with the cwd active during this Config call.
fn standard_names(
    context: &super::arguments::StandardContext,
    cwd: &Path,
) -> Result<Vec<std::ffi::OsString>, Error> {
    names_from_paths(
        &context.installation,
        cwd,
        context.installed_paths.as_deref().map(str::as_bytes),
    )
}

/// Resolve raw config entries and enumerate names without parsing standard XML.
pub(crate) fn names_from_paths(
    installation: &Path,
    cwd: &Path,
    config: Option<&[u8]>,
) -> Result<Vec<std::ffi::OsString>, Error> {
    if config.is_some_and(|paths| {
        paths.len() > 8 * 1024 * 1024 || paths.split(|b| *b == b',').take(100_001).count() > 100_000
    }) {
        return Err(Error::Limit);
    }
    let entries = config
        .map(|paths| {
            paths
                .split(|b| *b == b',')
                .map(path_from_bytes)
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let roots =
        super::standards::installed_path_entries(installation, &entries).map_err(|error| {
            Error::StandardCatalog(super::standards::EnumerationError::RelativeRoot(error))
        })?;
    let mut resolved = Vec::with_capacity(roots.len());
    let mut bytes = 0usize;
    for root in roots {
        let raw = root.as_os_str().as_encoded_bytes();
        if raw.starts_with(b"~/") || raw.windows(3).any(|w| w == b"://") || raw.contains(&0) {
            return Err(Error::Unsupported(raw.to_vec()));
        }
        let root = if root.is_absolute() || raw.is_empty() {
            root
        } else {
            cwd.join(root)
        };
        bytes = bytes.saturating_add(root.as_os_str().as_encoded_bytes().len());
        if bytes > 8 * 1024 * 1024 {
            return Err(Error::Limit);
        }
        resolved.push(root);
    }
    super::standards::installed_names(&resolved, false).map_err(Error::StandardCatalog)
}

/// Split only at commas preceded by zero or exactly two backslashes, matching
/// the pinned PCRE lookbehinds rather than general even/odd escape handling.
/// Trim with PHP defaults and preserve ordered PHP integer/string key identity.
/// More than 100,000 split candidates returns a resource-limit error.
fn ignored_patterns(value: &[u8]) -> Result<Vec<ExtensionKey>, Error> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    let mut start = 0;
    let mut slashes = 0;
    let mut count = 0;
    for index in 0..=value.len() {
        let end = index == value.len();
        if end || (value[index] == b',' && matches!(slashes, 0 | 2)) {
            count += 1;
            if count > 100_000 {
                return Err(Error::Limit);
            }
            let pattern = super::values::trimmed(&value[start..index]);
            if !pattern.is_empty() {
                let key = ExtensionKey::from_bytes(pattern);
                if seen.insert(key.clone()) {
                    result.push(key);
                }
            }
            start = index + 1;
        }
        if !end {
            slashes = if value[index] == b'\\' {
                slashes + 1
            } else {
                0
            };
        }
    }
    Ok(result)
}
