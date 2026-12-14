//! Package-local persistent commands; arbitrary configuration PHP never executes.
use super::{Command, Output, eol, error};
use comb_config::{
    Action, Presentation, ReportWidth,
    persistent::{Data, Runtime},
    ruleset::settings::Settings,
};
use std::{cmp::Ordering, fs, io::Read, path::Path};

const LIMIT: usize = 8 * 1024 * 1024;

/// Initialize literal data/defaults, then process runtime and terminal requests.
/// Runtime values protect data without reapplying constructor defaults.
pub(super) fn execute(command: Command, args: &[Vec<u8>], path: &Path) -> Output {
    execute_inner(command, args, path).unwrap_or_else(|message| Output {
        stdout: Vec::new(),
        stderr: message,
        exit_code: 16,
    })
}

/// Apply reached settings/targets in order before terminal actions or runtime effects.
/// Short help/list actions stop within clusters; no constructor stdin or XML is read
/// after an informational/config action. Original indexes retain parameter ownership.
fn execute_inner(command: Command, args: &[Vec<u8>], path: &Path) -> Result<Output, Vec<u8>> {
    if args.len() > 100_000
        || args
            .iter()
            .fold(0usize, |sum, arg| sum.saturating_add(arg.len()))
            > LIMIT
    {
        return Ok(settings_error(
            command,
            &comb_config::ruleset::settings::Error::Limit,
        ));
    }
    let (data, exists) = load(path)?;
    let mode = match command {
        Command::Phpcs => comb_config::ruleset::Mode::Check,
        Command::Phpcbf => comb_config::ruleset::Mode::Fix,
    };
    if analysis_request(args) {
        let cwd =
            std::env::current_dir().map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?;
        let installation = path
            .parent()
            .ok_or_else(|| b"ERROR: Cannot locate package root".to_vec())?;
        let initialized =
            match comb_config::startup::initialize_in_mode(args, &cwd, installation, &data, mode) {
                Ok(value) => value,
                Err(comb_config::startup::Error::Settings(e)) => {
                    return Ok(settings_error(command, &e));
                }
                Err(e) => return Ok(error(command, format!("ERROR: {e}").as_bytes(), b"", b"")),
            };
        #[cfg(unix)]
        let initialized = {
            let mut initialized = initialized;
            use std::io::IsTerminal;
            let input = std::io::stdin();
            if !input.is_terminal() {
                initialized.settings = match initialized.settings.read_nonterminal_stdin(input) {
                    Ok(value) => value,
                    Err(e) => {
                        return Ok(error(command, format!("ERROR: {e}").as_bytes(), b"", b""));
                    }
                };
            } else if initialized.settings.stdin {
                return Ok(error(
                    command,
                    b"ERROR: Native interactive stdin capture is not implemented.",
                    b"",
                    b"",
                ));
            }
            initialized
        };
        let mode = match command {
            Command::Phpcs => comb_config::ruleset::Mode::Check,
            Command::Phpcbf => comb_config::ruleset::Mode::Fix,
        };
        let loaded = match comb_config::startup::load_native(&initialized, mode, installation, &cwd)
        {
            Ok(loaded) => loaded,
            Err(e) => {
                if let comb_config::startup::LoadError::Plan(
                    comb_config::ruleset::includes::Error::MissingStandard(value),
                ) = &e
                {
                    return Ok(missing_standard_error(
                        value,
                        &standard_names(initialized.runtime.data(), path)?,
                    ));
                }
                if let comb_config::startup::LoadError::Plan(
                    comb_config::ruleset::includes::Error::Read { path, source },
                ) = &e
                {
                    let mut message = b"ERROR: Cannot read ruleset ".to_vec();
                    message.extend_from_slice(path.as_os_str().as_encoded_bytes());
                    message.extend_from_slice(format!(": {source}").as_bytes());
                    return Ok(error(command, &message, b"", b""));
                }
                if let comb_config::startup::LoadError::Plan(
                    comb_config::ruleset::includes::Error::Xml(xml),
                ) = &e
                    && let Some(message) = xml.phpcs_message(eol().as_bytes())
                {
                    return Ok(error(command, &message, b"", b""));
                }
                if let comb_config::startup::LoadError::Plan(plan) = &e
                    && let Some(message) = plan.phpcs_message(eol().as_bytes())
                {
                    return Ok(error(command, &message, b"", b""));
                }
                if let comb_config::startup::LoadError::Settings(e) = &e {
                    return Ok(settings_error(command, e));
                }
                return Ok(error(command, format!("ERROR: {e}").as_bytes(), b"", b""));
            }
        };
        return Ok(super::native::execute(command, loaded));
    }
    let mut settings = Settings::restore_selection(&data, &standard_names(&data, path)?)
        .map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?
        .with_mode(mode);
    let mut state = Runtime::new(data);
    let cwd = std::env::current_dir().map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?;
    let mut at = 0;
    while at < args.len() {
        let arg = args[at].as_slice();
        if arg == b"--runtime-set" {
            if args.get(at + 2).is_none() {
                return Ok(error(
                    command,
                    b"ERROR: Setting a runtime config option requires a name and value",
                    b"",
                    b"",
                ));
            }
            state
                .set_runtime(&args[at + 1], &args[at + 2])
                .map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?;
            at += 3;
            continue;
        }
        if matches!(arg, b"--config-set" | b"--config-delete" | b"--config-show") {
            return run(command, args, at, path, state, exists);
        }
        if matches!(arg, b"--help" | b"--version") {
            return render_terminal(command, arg, &settings);
        }
        let terminal = if arg.starts_with(b"-") && !arg.starts_with(b"--") {
            arg.iter().position(|b| matches!(b, b'h' | b'?' | b'i'))
        } else {
            None
        };
        let prefix = terminal.map_or(arg, |end| &arg[..end]);
        if prefix != b"-" || terminal.is_none() {
            if prefix.starts_with(b"--standard=")
                && prefix[11..]
                    .iter()
                    .any(|b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 0 | 11))
            {
                settings = settings
                    .with_standard_catalog(&standard_names(state.data(), path)?)
                    .map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?;
            }
            settings = match settings.apply(&[prefix.to_vec()], &cwd) {
                Ok(value) => value,
                Err(comb_config::ruleset::settings::Error::Unsupported(option)) => {
                    return render_terminal(
                        command,
                        if !prefix.starts_with(b"--")
                            && option.len() == 2
                            && option.starts_with(b"-")
                        {
                            &option
                        } else {
                            prefix
                        },
                        &settings,
                    );
                }
                Err(e) => return Ok(settings_error(command, &e)),
            };
        }
        if let Some(index) = terminal {
            if arg[index] == b'i' {
                return Ok(installed_listing(&standard_names(state.data(), path)?));
            }
            return render_terminal(command, b"-h", &settings);
        }
        at += 1;
    }
    if settings.explain {
        return Ok(error(
            command,
            b"ERROR: Native ruleset explanation is not implemented.",
            b"",
            b"",
        ));
    }
    if settings.interactive {
        return Ok(error(
            command,
            b"ERROR: Native interactive checking is not implemented.",
            b"",
            b"",
        ));
    }
    if !settings.bootstrap.is_empty() {
        return Ok(error(
            command,
            b"ERROR: Native bootstrap execution is not implemented.",
            b"",
            b"",
        ));
    }
    if settings.filter.is_some() {
        return Ok(error(
            command,
            b"ERROR: Native file filtering is not implemented.",
            b"",
            b"",
        ));
    }
    render_terminal(command, b"", &settings)
}

/// Render only the reached terminal token, using the shared settings history.
/// Earlier settings/targets have already been validated; suffix arguments are inert.
fn render_terminal(command: Command, token: &[u8], settings: &Settings) -> Result<Output, Vec<u8>> {
    let presentation = Presentation {
        colors: settings.colors,
        width: match settings.report_width {
            comb_config::ruleset::settings::ReportWidth::Auto => ReportWidth::Auto,
            comb_config::ruleset::settings::ReportWidth::Columns(n) => {
                ReportWidth::Columns(usize::try_from(n).unwrap_or(usize::MAX))
            }
        },
    };
    let invocation = comb_config::parse_with_presentation(&[token.to_vec()], presentation);
    let width = if invocation.action == Action::Help
        && invocation.presentation.width == ReportWidth::Auto
    {
        super::automatic_width()
    } else {
        80
    };
    super::execute_invocation(command, invocation, width)
        .map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())
}

/// Preserve typed diagnostic bytes and add the selected command's short usage.
fn settings_error(command: Command, failure: &comb_config::ruleset::settings::Error) -> Output {
    use comb_config::ruleset::settings::Error;
    if let Error::StandardCatalog(catalog) = failure
        && let Some(stderr) = catalog_read_message(catalog)
    {
        return Output {
            stdout: Vec::new(),
            stderr,
            exit_code: 16,
        };
    }
    let raw = match failure {
        Error::InvalidGenerator(value)=>Some([b"\"".as_slice(),value,b"\" is not a valid generator. The following generators are supported: Text, HTML and Markdown."].concat()),
        Error::Unknown(value) => Some([b"option \"".as_slice(), value, b"\" not known"].concat()),
        Error::MissingInput(value) => {
            Some([b"The file \"".as_slice(), value, b"\" does not exist."].concat())
        }
        Error::MissingBootstrap(value)=>Some([b"The specified bootstrap file \"".as_slice(),value,b"\" does not exist"].concat()),
        Error::MissingFileList(value) => Some(
            [
                b"The specified file list \"".as_slice(),
                value,
                b"\" does not exist",
            ]
            .concat(),
        ),
        Error::CacheParent(value) => Some(
            [
                b"The specified cache file path \"".as_slice(),
                value,
                b"\" points to a non-existent directory",
            ]
            .concat(),
        ),
        Error::CacheDirectory(path) => Some(
            [
                b"The specified cache file path \"".as_slice(),
                path.as_os_str().as_encoded_bytes(),
                b"\" is a directory",
            ]
            .concat(),
        ),
        Error::Tokenizer(value) => Some(
            [
                b"Specifying the tokenizer to use for an extension is no longer supported."
                    .as_slice(),
                eol().as_bytes(),
                b"PHP_CodeSniffer >= 4.0 only supports scanning PHP files.",
                eol().as_bytes(),
                b"Received: ",
                value,
            ]
            .concat(),
        ),
        _ => None,
    };
    if let Some(raw) = raw {
        return error(command, &[b"ERROR: ".as_slice(), &raw].concat(), b"", b"");
    }
    if let comb_config::ruleset::settings::Error::SniffCodes(details) = failure {
        let mut message = b"ERROR: ".to_vec();
        message.extend_from_slice(&details.diagnostic(eol().as_bytes()));
        error(command, &message, b"", b"")
    } else if let comb_config::ruleset::settings::Error::ReportPath(details) = failure {
        error(
            command,
            &[b"ERROR: ".as_slice(), &details.diagnostic()].concat(),
            b"",
            b"",
        )
    } else if let comb_config::ruleset::settings::Error::Basepath(path) = failure {
        let message = [
            b"ERROR: The specified basepath \"".as_slice(),
            path,
            b"\" points to a non-existent directory",
        ]
        .concat();
        error(command, &message, b"", b"")
    } else {
        error(command, format!("ERROR: {failure}").as_bytes(), b"", b"")
    }
}

/// Identify requests that can reach supported native constructor completion.
/// Interactive/explain/filter/bootstrap execution stays on the fail-closed terminal path, while
/// their metadata may precede supported actions without stdin/XML work.
fn analysis_request(args: &[Vec<u8>]) -> bool {
    if !matches!(
        comb_config::parse(args).action,
        Action::Analysis | Action::Unsupported(_)
    ) {
        return false;
    }
    let mut at = 0;
    while at < args.len() {
        let arg = args[at].as_slice();
        if arg == b"--runtime-set" {
            at += 3;
            continue;
        }
        if arg.starts_with(b"--filter=") || arg.starts_with(b"--bootstrap=") {
            return false;
        }
        if matches!(
            arg,
            b"--help" | b"--version" | b"--config-set" | b"--config-delete" | b"--config-show"
        ) || (arg.starts_with(b"-")
            && !arg.starts_with(b"--")
            && arg[1..].iter().any(|b| b"h?ieda".contains(b)))
        {
            return false;
        }
        at += 1;
    }
    true
}

/// Format an already bounded, ordered metadata catalog without XML/PHP reads.
/// Names remain raw OS bytes and receive no global re-sort or color formatting.
/// Empty catalogs succeed; listed names do not imply native rule availability.
fn installed_listing(names: &[std::ffi::OsString]) -> Output {
    let mut stdout = match names.len() {
        0 => b"No coding standards are installed.".to_vec(),
        1 => b"The only coding standard installed is ".to_vec(),
        _ => b"The installed coding standards are ".to_vec(),
    };
    for (index, name) in names.iter().enumerate() {
        if index > 0 {
            stdout.extend_from_slice(if index + 1 == names.len() {
                b" and "
            } else {
                b", "
            });
        }
        stdout.extend_from_slice(name.as_encoded_bytes());
    }
    stdout.extend_from_slice(eol().as_bytes());
    Output {
        stdout,
        stderr: vec![],
        exit_code: 0,
    }
}

/// Render Runner's selected-standard validation error with the current catalog.
/// Raw selected bytes are retained; this failure has no short usage or XML reads.
fn missing_standard_error(value: &[u8], names: &[std::ffi::OsString]) -> Output {
    let mut stderr = b"ERROR: the \"".to_vec();
    stderr.extend_from_slice(value);
    stderr.extend_from_slice(b"\" coding standard is not installed.");
    stderr.extend_from_slice(eol().as_bytes());
    stderr.extend_from_slice(eol().as_bytes());
    stderr.extend_from_slice(&installed_listing(names).stdout);
    Output {
        stdout: Vec::new(),
        stderr,
        exit_code: 16,
    }
}

/// Enumerate actual package/configured roots for standard casing without loading XML.
fn standard_names(data: &Data, path: &Path) -> Result<Vec<std::ffi::OsString>, Vec<u8>> {
    let installation = path
        .parent()
        .ok_or_else(|| b"ERROR: Cannot locate package root".to_vec())?;
    let mut entries = Vec::new();
    if let Some(value) = data.get(b"installed_paths") {
        for item in value.split(|b| *b == b',') {
            if entries.len() == 100_000 {
                return Err(b"ERROR: Installed path entry limit exceeded".to_vec());
            }
            #[cfg(unix)]
            {
                use std::os::unix::ffi::OsStringExt;
                entries.push(std::path::PathBuf::from(std::ffi::OsString::from_vec(
                    item.to_vec(),
                )));
            }
            #[cfg(not(unix))]
            {
                entries.push(std::path::PathBuf::from(
                    std::str::from_utf8(item).map_err(|_| {
                        b"ERROR: Installed path bytes cannot be represented on this platform"
                            .to_vec()
                    })?,
                ));
            }
        }
    }
    let roots = comb_config::ruleset::standards::installed_path_entries(installation, &entries)
        .map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?;
    let cwd = std::env::current_dir().map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?;
    let roots = roots
        .into_iter()
        .map(|root| {
            if root.is_absolute() || root.as_os_str().is_empty() {
                root
            } else {
                cwd.join(root)
            }
        })
        .collect::<Vec<_>>();
    comb_config::ruleset::standards::installed_names(&roots, false).map_err(|error| {
        catalog_read_message(&error)
            .unwrap_or_else(|| format!("ERROR: {error}{}", eol()).into_bytes())
    })
}

/// Identify a failed catalog root with raw path bytes and no partial listing.
fn catalog_read_message(
    error: &comb_config::ruleset::standards::EnumerationError,
) -> Option<Vec<u8>> {
    let comb_config::ruleset::standards::EnumerationError::DirectoryRead { root, source } = error
    else {
        return None;
    };
    let mut message = b"ERROR: Cannot enumerate installed-standard directory ".to_vec();
    message.extend_from_slice(root.as_os_str().as_encoded_bytes());
    message.extend_from_slice(format!(": {source}{}", eol()).as_bytes());
    Some(message)
}

/// Load only regular literal config files, with bounded reads before any write.
/// Failures identify the raw path and parser reason without displaying config data.
fn load(path: &Path) -> Result<(Data, bool), Vec<u8>> {
    match fs::metadata(path) {
        Ok(meta) if meta.is_file() => {
            let mut bytes = Vec::new();
            fs::File::open(path)
                .and_then(|file| file.take((LIMIT + 1) as u64).read_to_end(&mut bytes))
                .map_err(|_| message(path, "is not readable"))?;
            let data = Data::parse(&bytes).map_err(|e| {
                let mut message = b"ERROR: Native literal persistent configuration in ".to_vec();
                message.extend_from_slice(path.as_os_str().as_encoded_bytes());
                message.extend_from_slice(format!(": {e}{}", eol()).as_bytes());
                message
            })?;
            Ok((data, true))
        }
        Ok(_) => Ok((Data::default(), false)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((Data::default(), false)),
        Err(_) => Err(message(path, "is not readable")),
    }
}

/// Format raw path diagnostics with target PHP_EOL spelling.
fn message(path: &Path, suffix: &str) -> Vec<u8> {
    let mut value = b"ERROR: Config file ".to_vec();
    value.extend_from_slice(path.as_os_str().as_encoded_bytes());
    value.extend_from_slice(format!(" {suffix}{0}{0}", eol()).as_bytes());
    value
}

/// Match Config's immediate command output and preserve old-value bytes.
fn run(
    command: Command,
    args: &[Vec<u8>],
    at: usize,
    path: &Path,
    mut state: Runtime,
    exists: bool,
) -> Result<Output, Vec<u8>> {
    let kind = args[at].as_slice();
    if kind == b"--config-set" && args.get(at + 2).is_none() {
        return Ok(error(
            command,
            b"ERROR: Setting a config option requires a name and value",
            b"",
            b"",
        ));
    }
    if kind == b"--config-delete" && args.get(at + 1).is_none() {
        return Ok(error(
            command,
            b"ERROR: Deleting a config option requires the name of the option",
            b"",
            b"",
        ));
    }
    let mut output = Vec::new();
    let mut visible = exists;
    if kind == b"--config-show" {
        output.extend(display(state.data())?);
    } else {
        let key = &args[at + 1];
        let old = state.data().get(key).map(<[u8]>::to_vec);
        if kind == b"--config-set" || old.is_some() {
            let value = if kind == b"--config-set" {
                Some(args[at + 2].as_slice())
            } else {
                None
            };
            if state
                .set(key, value)
                .map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?
            {
                let bytes = state
                    .data()
                    .encode()
                    .map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?;
                fs::write(path, bytes).map_err(|e| {
                    let mut error = message(
                        path,
                        if e.kind() == std::io::ErrorKind::PermissionDenied {
                            "is not writable"
                        } else {
                            "could not be written"
                        },
                    );
                    error.extend_from_slice(eol().as_bytes());
                    error
                })?;
                visible = true;
            }
        }
        output.extend_from_slice(b"Config value \"");
        output.extend_from_slice(key);
        output.push(b'"');
        match (kind, old) {
            (b"--config-set", None) => output.extend_from_slice(b" added successfully"),
            (b"--config-delete", None) => output.extend_from_slice(b" has not been set"),
            (_, Some(old)) => {
                output.extend_from_slice(if kind == b"--config-set" {
                    b" updated successfully; old value was \""
                } else {
                    b" removed successfully; old value was \""
                });
                output.extend(old);
                output.push(b'"');
            }
            _ => return Err(b"ERROR: Unsupported config command state".to_vec()),
        }
        output.extend_from_slice(eol().as_bytes());
    }
    let mut header = b"Using config file: ".to_vec();
    if visible {
        header.extend_from_slice(path.as_os_str().as_encoded_bytes());
    }
    header.extend_from_slice(format!("{0}{0}", eol()).as_bytes());
    header.extend(output);
    Ok(Output {
        stdout: header,
        stderr: Vec::new(),
        exit_code: 0,
    })
}

/// Match byte-count alignment and stable PHP regular key ordering.
fn display(data: &Data) -> Result<Vec<u8>, Vec<u8>> {
    let mut entries = data.entries().iter().collect::<Vec<_>>();
    let width = entries
        .iter()
        .map(|(key, _)| key.len() + 2)
        .max()
        .unwrap_or(0);
    entries.sort_by(|(a, _), (b, _)| compare_keys(a, b));
    let mut output = Vec::new();
    for (key, value) in entries {
        if output
            .len()
            .saturating_add(width)
            .saturating_add(value.len())
            .saturating_add(eol().len())
            > LIMIT
        {
            return Err(b"ERROR: Config display exceeds the 8 MiB output limit".to_vec());
        }
        output.extend_from_slice(key);
        output.extend_from_slice(b": ");
        output.resize(output.len() + width - key.len() - 2, b' ');
        output.extend_from_slice(value);
        output.extend_from_slice(eol().as_bytes());
    }
    Ok(output)
}

/// Full PHP numeric-string recognition for regular array-key comparison.
fn number(value: &[u8]) -> Option<Number> {
    let whitespace = |b: &u8| matches!(b, 9..=13 | 32);
    let start = value
        .iter()
        .position(|b| !whitespace(b))
        .unwrap_or(value.len());
    let end = value
        .iter()
        .rposition(|b| !whitespace(b))
        .map_or(start, |i| i + 1);
    let value = &value[start..end];
    let mut at = usize::from(matches!(value.first(), Some(b'+' | b'-')));
    let start = at;
    while value.get(at).is_some_and(u8::is_ascii_digit) {
        at += 1;
    }
    let mut digits = at - start;
    if value.get(at) == Some(&b'.') {
        at += 1;
        let start = at;
        while value.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        digits += at - start;
    }
    if digits == 0 {
        return None;
    }
    if matches!(value.get(at), Some(b'e' | b'E')) {
        at += 1;
        if matches!(value.get(at), Some(b'+' | b'-')) {
            at += 1;
        }
        let start = at;
        while value.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        if at == start {
            return None;
        }
    }
    if at != value.len() {
        return None;
    }
    let text = std::str::from_utf8(value).ok()?;
    if let Ok(value) = text.parse::<i64>() {
        Some(Number::Integer(value))
    } else {
        text.parse::<f64>().ok().map(Number::Float)
    }
}

/// Numeric key comparisons retain integer precision before float promotion.
enum Number {
    Integer(i64),
    Float(f64),
}
impl Number {
    fn float(self) -> f64 {
        match self {
            Self::Integer(v) => v as f64,
            Self::Float(v) => v,
        }
    }
}
fn compare_keys(a: &[u8], b: &[u8]) -> Ordering {
    match (number(a), number(b)) {
        (Some(Number::Integer(a)), Some(Number::Integer(b))) => a.cmp(&b),
        (Some(a), Some(b)) => a.float().partial_cmp(&b.float()).unwrap_or(Ordering::Equal),
        _ => a.cmp(b),
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    #[test]
    fn installed_listing_keeps_raw_name_bytes_and_supplied_root_order() {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt};
        let names = [
            OsString::from_vec(b"Zed\xff".to_vec()),
            OsString::from("Alpha"),
            OsString::from("Last"),
        ];
        let output = super::installed_listing(&names);
        assert_eq!(
            output.stdout,
            b"The installed coding standards are Zed\xff, Alpha and Last\n"
        );
        assert_eq!(output.exit_code, 0);
        assert!(output.stderr.is_empty());
        assert_eq!(
            super::installed_listing(&names[..1]).stdout,
            b"The only coding standard installed is Zed\xff\n"
        );
    }
}
