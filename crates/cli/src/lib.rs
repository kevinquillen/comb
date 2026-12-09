mod configuration;

use std::fmt;
use std::io::{self, IsTerminal, Write};
use std::process::{Command as ProcessCommand, ExitCode, Stdio};

use comb_config::{Action, Presentation, ReportWidth};
use serde::Deserialize;

/// Native entry point mode; command names and error usage follow the pinned CLI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Phpcs,
    Phpcbf,
}

impl Command {
    /// Return the upstream command spelling independently of executable location.
    pub fn name(self) -> &'static str {
        match self {
            Self::Phpcs => "phpcs",
            Self::Phpcbf => "phpcbf",
        }
    }
}

/// Complete CLI response, with bytes kept separate from terminal I/O.
#[derive(Debug, PartialEq, Eq)]
pub struct Output {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub exit_code: u8,
}

/// An internal compiled metadata problem, separate from user option errors.
#[derive(Debug)]
pub enum Error {
    Metadata(serde_json::Error),
    InvalidMetadata,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Metadata(error) => write!(formatter, "invalid compiled CLI metadata: {error}"),
            Self::InvalidMetadata => {
                formatter.write_str("compiled help categories contain an invalid option definition")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Definitions exported from the pinned upstream, not loaded from user files.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Definitions {
    upstream_commit: String,
    version: String,
    stability: String,
    commands: Commands,
}

/// Separate selected help categories for the two upstream command modes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Commands {
    phpcs: Vec<Category>,
    phpcbf: Vec<Category>,
}

/// A category retains upstream option order, spacer entries, and explanatory text.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Category {
    name: String,
    options: Vec<OptionDefinition>,
}

/// Mutually exclusive argument/description, explanatory-text, or spacer entry.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OptionDefinition {
    argument: Option<String>,
    description: Option<String>,
    text: Option<String>,
    spacer: Option<String>,
}

/// Validate the bundled definitions before using them to produce screen output.
fn definitions() -> Result<Definitions, Error> {
    let definitions: Definitions =
        serde_json::from_str(include_str!("../data/help.json")).map_err(Error::Metadata)?;
    if definitions.upstream_commit != "bbdc3d0532623e21838b7041a4364383a8126f96" {
        return Err(Error::InvalidMetadata);
    }
    for category in definitions
        .commands
        .phpcs
        .iter()
        .chain(&definitions.commands.phpcbf)
    {
        for option in &category.options {
            match (
                &option.argument,
                &option.description,
                &option.text,
                &option.spacer,
            ) {
                (Some(argument), Some(_), None, None) if argument.len() <= 30 => (),
                (None, None, Some(_), None) | (None, None, None, Some(_)) => (),
                _ => return Err(Error::InvalidMetadata),
            }
        }
    }
    Ok(definitions)
}

/// Use PHP_EOL semantics for human output on the target operating system.
fn eol() -> &'static str {
    if cfg!(windows) { "\r\n" } else { "\n" }
}

/// Wrap at ASCII spaces without cutting long words, preserving explicit newlines.
///
/// Help metadata is UTF-8, but upstream strlen/wordwrap count bytes. Splitting
/// only at ASCII spaces keeps those byte-based boundaries valid UTF-8 positions.
fn wrap(text: &str, width: usize) -> Vec<&str> {
    let mut result = Vec::new();
    for mut line in text.split('\n') {
        while line.len() > width {
            let limit = width.saturating_add(1).min(line.len());
            let split = line.as_bytes()[..limit]
                .iter()
                .rposition(|byte| *byte == b' ')
                .or_else(|| {
                    line.as_bytes()[limit..]
                        .iter()
                        .position(|byte| *byte == b' ')
                        .map(|position| limit + position)
                });
            let Some(split) = split else {
                break;
            };
            result.push(&line[..split]);
            line = &line[split + 1..];
        }
        result.push(line);
    }
    result
}

/// Color balanced outer angle-bracket regions, including nested placeholders.
fn argument_color(argument: &str, colors: bool) -> String {
    if !colors {
        return argument.to_owned();
    }
    let mut output = String::from("\x1b[32m");
    let mut cursor = 0;
    while let Some(open) = argument[cursor..].find('<').map(|at| cursor + at) {
        output.push_str(&argument[cursor..open]);
        let mut depth = 0;
        let close = argument.as_bytes()[open..].iter().position(|byte| {
            if *byte == b'<' {
                depth += 1;
            }
            if *byte == b'>' {
                depth -= 1;
            }
            depth == 0
        });
        let Some(close) = close.map(|at| open + at + 1) else {
            cursor = open;
            break;
        };
        output.push_str("\x1b[36m");
        output.push_str(&argument[open..close]);
        output.push_str("\x1b[32m");
        cursor = close;
    }
    output.push_str(&argument[cursor..]);
    output.push_str("\x1b[0m");
    output
}

/// Render the selected upstream definitions using Help's widths and ANSI layout.
fn help(
    command: Command,
    presentation: &Presentation,
    automatic_width: usize,
    definitions: &Definitions,
) -> Vec<u8> {
    let categories = match command {
        Command::Phpcs => &definitions.commands.phpcs,
        Command::Phpcbf => &definitions.commands.phpcbf,
    };
    let argument_width = categories
        .iter()
        .flat_map(|category| &category.options)
        .filter_map(|option| option.argument.as_ref().map(String::len))
        .max()
        .unwrap_or(0);
    let width = match presentation.width {
        ReportWidth::Auto => automatic_width,
        ReportWidth::Columns(width) => width,
    }
    .max(60);
    let description_width = width - argument_width - 3;
    let continuation = " ".repeat(argument_width + 3);
    let header = |name: &str| {
        if presentation.colors {
            format!("{}\x1b[33m{name}:\x1b[0m{}", eol(), eol())
        } else {
            format!("{}{name}:{}", eol(), eol())
        }
    };
    let mut output = String::from(eol());
    output.push_str(&header("Usage"));
    output.push_str(&format!(
        "  {} [options] <file|directory>{}",
        command.name(),
        eol()
    ));
    for category in categories {
        output.push_str(&header(&category.name));
        for option in &category.options {
            if option.spacer.is_some() {
                output.push_str(eol());
            }
            if let Some(text) = &option.text {
                for line in wrap(text, width - 2) {
                    output.push_str("  ");
                    output.push_str(line);
                    output.push_str(eol());
                }
            }
            if let (Some(argument), Some(description)) = (&option.argument, &option.description) {
                let padded = format!("{argument}{}", " ".repeat(argument_width - argument.len()));
                output.push_str("  ");
                output.push_str(&argument_color(&padded, presentation.colors));
                output.push(' ');
                let lines = wrap(description, description_width);
                output.push_str(&lines.join(&format!("{}{continuation}", eol())));
                output.push_str(eol());
            }
        }
    }
    output.push_str(eol());
    output.into_bytes()
}

/// Build a process-error response without re-encoding raw option bytes.
fn error(command: Command, prefix: &[u8], input: &[u8], suffix: &[u8]) -> Output {
    let mut stderr = prefix.to_vec();
    stderr.extend_from_slice(input);
    stderr.extend_from_slice(suffix);
    stderr.extend_from_slice(
        format!(
            "{0}{0}Run \"{1} --help\" for usage information{0}{0}",
            eol(),
            command.name()
        )
        .as_bytes(),
    );
    Output {
        stdout: Vec::new(),
        stderr,
        exit_code: 16,
    }
}

/// Execute the supported informational request with deterministic terminal width.
///
/// The caller supplies the automatic width so tests do not depend on a terminal.
/// Analysis and recognized features outside this slice return explicit errors;
/// no PHP process, extension, configuration script, or analyzed file is executed.
///
/// # Errors
///
/// Returns an internal error if compiled help metadata cannot be decoded or is
/// inconsistent. Ordinary option and unsupported-feature errors are `Output`s.
pub fn execute(
    command: Command,
    arguments: &[Vec<u8>],
    automatic_width: usize,
) -> Result<Output, Error> {
    execute_invocation(command, comb_config::parse(arguments), automatic_width)
}

/// Render an already parsed request so entry-point I/O need not parse it twice.
fn execute_invocation(
    command: Command,
    invocation: comb_config::Invocation,
    automatic_width: usize,
) -> Result<Output, Error> {
    match invocation.action {
        Action::Help => Ok(Output { stdout: help(command, &invocation.presentation, automatic_width, &definitions()?), stderr: Vec::new(), exit_code: 0 }),
        Action::Version => {
            let data = definitions()?;
            Ok(Output { stdout: format!("PHP_CodeSniffer version {} ({}) by Squiz and PHPCSStandards{}", data.version, data.stability, eol()).into_bytes(), stderr: Vec::new(), exit_code: 0 })
        }
        Action::UnknownOption(option) => Ok(error(command, b"ERROR: option \"", &option, b"\" not known")),
        Action::Unsupported(option) => Ok(error(command, b"ERROR: Native support for \"", &option, b"\" is not implemented.")),
        Action::Analysis => Ok(error(command, b"ERROR: Native analysis is not implemented; this build supports help and version requests only.", b"", b"")),
    }
}

/// Resolve auto width via the same terminal input used by upstream stty probing.
///
/// A closed or redirected stdin cannot yield stty dimensions, so it uses 80
/// without spawning a shell. TTY probing invokes stty directly and never PHP.
fn automatic_width() -> usize {
    if !io::stdin().is_terminal() {
        return 80;
    }
    let Ok(output) = ProcessCommand::new("stty")
        .arg("size")
        .stdin(Stdio::inherit())
        .stderr(Stdio::null())
        .output()
    else {
        return 80;
    };
    if !output.status.success() {
        return 80;
    }
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .unwrap_or(80)
}

/// Run native entry-point I/O and return upstream's process-error code on failure.
///
/// Package-local config commands load/write only the supported literal data
/// format. Other requests still reject existing persistent configuration until
/// restored defaults are integrated. Arbitrary PHP configuration never executes.
pub fn main_entry(command: Command) -> ExitCode {
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            let _ = writeln!(
                io::stderr().lock(),
                "ERROR: Cannot locate native executable: {error}"
            );
            return ExitCode::from(16);
        }
    };
    let configured = executable
        .parent()
        .and_then(std::path::Path::parent)
        .map(|root| root.join("CodeSniffer.conf"));
    let arguments = std::env::args_os()
        .skip(1)
        .map(|argument| argument.as_encoded_bytes().to_vec())
        .collect::<Vec<_>>();
    if let Some(path) = &configured
        && let Some(output) = configuration::execute(command, &arguments, path)
    {
        return write_output(output);
    }
    if let Some(path) = configured {
        match path.try_exists() {
            Ok(false) => (),
            _ => {
                let _ = writeln!(
                    io::stderr().lock(),
                    "ERROR: Native persistent configuration is not implemented."
                );
                return ExitCode::from(16);
            }
        }
    }
    let invocation = comb_config::parse(&arguments);
    let width = if invocation.action == Action::Help
        && invocation.presentation.width == ReportWidth::Auto
    {
        automatic_width()
    } else {
        80
    };
    let output = match execute_invocation(command, invocation, width) {
        Ok(output) => output,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "ERROR: {error}");
            return ExitCode::from(16);
        }
    };
    write_output(output)
}

/// Emit separate raw streams and preserve command exit status on output failure.
fn write_output(output: Output) -> ExitCode {
    if io::stdout().lock().write_all(&output.stdout).is_err()
        || io::stderr().lock().write_all(&output.stderr).is_err()
    {
        return ExitCode::from(16);
    }
    ExitCode::from(output.exit_code)
}

#[cfg(test)]
mod tests {
    use super::{Command, argument_color, execute, wrap};

    #[test]
    fn wrapping_keeps_long_words_and_existing_line_breaks() {
        assert_eq!(
            wrap("one two three\nlongword", 5),
            vec!["one", "two", "three", "longword"]
        );
    }

    #[test]
    fn nested_placeholder_is_colored_as_one_region() {
        assert_eq!(
            argument_color("--x=<one<two>>", true),
            "\x1b[32m--x=\x1b[36m<one<two>>\x1b[32m\x1b[0m"
        );
    }

    #[test]
    fn unsupported_features_never_report_success() {
        for arguments in [
            vec![],
            vec![b"--standard=PSR12".to_vec(), b"--help".to_vec()],
            vec![b"source.php".to_vec()],
            vec![b"--bootstrap=untrusted.php".to_vec()],
        ] {
            let output = execute(Command::Phpcs, &arguments, 80).unwrap();
            assert_eq!(output.exit_code, 16);
            assert!(output.stdout.is_empty());
            assert!(
                String::from_utf8(output.stderr)
                    .unwrap()
                    .contains("not implemented")
            );
        }
    }
}
