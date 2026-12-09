//! Package-local persistent commands; arbitrary configuration PHP never executes.
use super::{Command, Output, eol, error};
use comb_config::{Action, persistent::Data};
use std::{cmp::Ordering, fs, io::Read, path::Path};

const LIMIT: usize = 8 * 1024 * 1024;

/// Execute the first config command reached through the supported CLI prefix.
/// Other terminal actions remain with the ordinary parser and cannot mutate files.
pub(super) fn execute(command: Command, args: &[Vec<u8>], path: &Path) -> Option<Output> {
    for (at, arg) in args.iter().enumerate() {
        if !matches!(
            arg.as_slice(),
            b"--config-set" | b"--config-delete" | b"--config-show"
        ) {
            continue;
        }
        if comb_config::parse(&args[..at]).action != Action::Analysis {
            return None;
        }
        return Some(
            run(command, args, at, path).unwrap_or_else(|message| Output {
                stdout: Vec::new(),
                stderr: message,
                exit_code: 16,
            }),
        );
    }
    None
}

/// Load only regular literal config files, with bounded reads before any write.
fn load(path: &Path) -> Result<(Data, bool), Vec<u8>> {
    match fs::metadata(path) {
        Ok(meta) if meta.is_file() => {
            let mut bytes = Vec::new();
            fs::File::open(path)
                .and_then(|file| file.take((LIMIT + 1) as u64).read_to_end(&mut bytes))
                .map_err(|_| message(path, "is not readable"))?;
            let data = Data::parse(&bytes).map_err(|e| {
                format!(
                    "ERROR: Native literal persistent configuration: {e}{}",
                    eol()
                )
                .into_bytes()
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
fn run(command: Command, args: &[Vec<u8>], at: usize, path: &Path) -> Result<Output, Vec<u8>> {
    let (mut data, exists) = load(path)?;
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
    let mut output = b"Using config file: ".to_vec();
    if exists || kind == b"--config-set" {
        output.extend_from_slice(path.as_os_str().as_encoded_bytes());
    }
    output.extend_from_slice(format!("{0}{0}", eol()).as_bytes());
    if kind == b"--config-show" {
        output.extend(display(&data)?);
    } else {
        let key = &args[at + 1];
        let old = data.get(key).map(<[u8]>::to_vec);
        if kind == b"--config-set" || old.is_some() {
            let value = if kind == b"--config-set" {
                Some(args[at + 2].as_slice())
            } else {
                None
            };
            data.set(key, value)
                .map_err(|e| format!("ERROR: {e}{}", eol()).into_bytes())?;
            let bytes = data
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
    Ok(Output {
        stdout: output,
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
