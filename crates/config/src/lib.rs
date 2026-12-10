use std::ops::Range;
use std::path::PathBuf;

pub mod discovery;
pub mod persistent;
pub mod ruleset;
pub mod startup;

/// Location and relative-path base of an ordered configuration argument.
///
/// Command-line indexes exclude the executable; byte ranges refer to the original
/// argument. Ruleset ranges refer to original source bytes. The XML adapter
/// supplies these origins without executing configuration PHP or flattening order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    CommandLine {
        index: usize,
        bytes: Range<usize>,
    },
    Ruleset {
        path: PathBuf,
        bytes: Range<usize>,
        relative_base: PathBuf,
    },
}

/// An argument directive retaining its raw lexical representation and origin.
///
/// Names are canonical option names without dashes. Values and lexical input are
/// bytes so invalid UTF-8 is preserved; conversion/coercion belongs to resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Argument {
    pub name: Vec<u8>,
    pub value: Option<Vec<u8>>,
    pub lexical: Vec<u8>,
    pub origin: Origin,
}

/// Ordered argument layer of the format-independent configuration model.
///
/// Duplicate directives remain distinct. The separate [`ruleset`] module holds
/// ordered XML inputs; resolution between the two input layers is not implemented.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Configuration {
    pub arguments: Vec<Argument>,
}

/// Report width before a runtime terminal probe supplies the automatic value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportWidth {
    Auto,
    Columns(usize),
}

/// Resolved presentation choices for early informational CLI requests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presentation {
    pub colors: bool,
    pub width: ReportWidth,
}

/// Terminal action reached while processing CLI arguments in upstream order.
///
/// Unknown options differ from recognized but unimplemented operations. Help and
/// version stop parsing immediately, so later arguments cannot alter their result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Help,
    Version,
    UnknownOption(Vec<u8>),
    Unsupported(Vec<u8>),
    Analysis,
}

/// Processed argument prefix, its presentation state, and its terminating action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    pub configuration: Configuration,
    pub presentation: Presentation,
    pub action: Action,
}

/// Apply Config::__set's string-width coercion while retaining raw input upstream.
///
/// PHP's digits-only regex accepts a final LF; malformed values fall back to 80.
/// Numeric overflow saturates at the supported 64-bit oracle's PHP_INT_MAX.
fn width(value: &[u8]) -> ReportWidth {
    if value == b"auto" {
        return ReportWidth::Auto;
    }
    let digits = value.strip_suffix(b"\n").unwrap_or(value);
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return ReportWidth::Columns(80);
    }
    let columns = digits.iter().fold(0_u64, |number, digit| {
        number
            .saturating_mul(10)
            .saturating_add(u64::from(digit - b'0'))
            .min(i64::MAX as u64)
    });
    ReportWidth::Columns(usize::try_from(columns).unwrap_or(usize::MAX))
}

/// Recognize upstream long-option spellings whose semantics are still pending.
fn unsupported_long(argument: &[u8]) -> bool {
    [
        b"cache".as_slice(),
        b"no-cache",
        b"ignore-annotations",
        b"config-set",
        b"config-delete",
        b"config-show",
        b"runtime-set",
    ]
    .contains(&argument)
        || [
            b"sniffs=".as_slice(),
            b"exclude=",
            b"cache=",
            b"bootstrap=",
            b"file-list=",
            b"stdin-path=",
            b"report-file=",
            b"basepath=",
            b"report=",
            b"report-",
            b"filter=",
            b"standard=",
            b"extensions=",
            b"suffix=",
            b"parallel=",
            b"severity=",
            b"error-severity=",
            b"warning-severity=",
            b"ignore=",
            b"generator=",
            b"encoding=",
            b"tab-width=",
        ]
        .iter()
        .any(|prefix| argument.starts_with(prefix))
}

/// Parse the supported informational CLI prefix without decoding source bytes.
///
/// This ports argument ordering from the pinned Config class: empty strings and
/// bare `--` are ignored, short switches are processed byte by byte, and the first
/// color/width directive wins. Original duplicates and lexical values remain in
/// the model. Recognized operations outside this slice terminate as unsupported;
/// they are not ignored in order to make help or version appear compatible.
pub fn parse(arguments: &[Vec<u8>]) -> Invocation {
    parse_with_presentation(
        arguments,
        Presentation {
            colors: false,
            width: ReportWidth::Auto,
        },
    )
}

/// Parse the supported prefix over restored presentation defaults.
/// CLI colors/width still use first-value precedence; restored values do not
/// count as command-line overrides. No config file or terminal is read here.
pub fn parse_with_presentation(arguments: &[Vec<u8>], presentation: Presentation) -> Invocation {
    let mut invocation = Invocation {
        configuration: Configuration::default(),
        presentation,
        action: Action::Analysis,
    };
    let mut colors_set = false;
    let mut width_set = false;
    for (index, argument) in arguments.iter().enumerate() {
        if argument.is_empty() || argument == b"--" {
            continue;
        }
        if let Some(long) = argument.strip_prefix(b"--") {
            let split = long.iter().position(|byte| *byte == b'=');
            let (name, value) = split.map_or((long, None), |at| {
                (&long[..at], Some(long[at + 1..].to_vec()))
            });
            invocation.configuration.arguments.push(Argument {
                name: name.to_vec(),
                value,
                lexical: argument.clone(),
                origin: Origin::CommandLine {
                    index,
                    bytes: 0..argument.len(),
                },
            });
            match long {
                b"help" => {
                    invocation.action = Action::Help;
                    return invocation;
                }
                b"version" => {
                    invocation.action = Action::Version;
                    return invocation;
                }
                b"colors" | b"no-colors" => {
                    if !colors_set {
                        invocation.presentation.colors = long == b"colors";
                        colors_set = true;
                    }
                }
                _ if long.starts_with(b"report-width=") => {
                    if !width_set {
                        invocation.presentation.width = width(&long[13..]);
                        width_set = true;
                    }
                }
                _ => {
                    invocation.action = if unsupported_long(long) {
                        Action::Unsupported(argument.clone())
                    } else {
                        Action::UnknownOption(argument.clone())
                    };
                    return invocation;
                }
            }
        } else if argument == b"-" {
            invocation.action = Action::Unsupported(argument.clone());
            return invocation;
        } else if argument.starts_with(b"-") {
            for (position, switch) in argument.iter().enumerate().skip(1) {
                if *switch == b'-' {
                    continue;
                }
                invocation.configuration.arguments.push(Argument {
                    name: vec![*switch],
                    value: None,
                    lexical: argument.clone(),
                    origin: Origin::CommandLine {
                        index,
                        bytes: position..position + 1,
                    },
                });
                invocation.action = match switch {
                    b'h' | b'?' => Action::Help,
                    b'i' | b'v' | b'l' | b's' | b'a' | b'e' | b'p' | b'q' | b'm' | b'd' | b'n'
                    | b'w' => Action::Unsupported(vec![b'-', *switch]),
                    _ => Action::UnknownOption(vec![b'-', *switch]),
                };
                return invocation;
            }
        } else {
            invocation.configuration.arguments.push(Argument {
                name: b"file".to_vec(),
                value: Some(argument.clone()),
                lexical: argument.clone(),
                origin: Origin::CommandLine {
                    index,
                    bytes: 0..argument.len(),
                },
            });
            invocation.action = Action::Unsupported(argument.clone());
            return invocation;
        }
    }
    invocation
}

#[cfg(test)]
mod tests {
    use super::{Action, Origin, ReportWidth, parse};

    #[test]
    fn ordered_duplicates_and_lexical_values_survive_resolution() {
        let arguments = [
            b"--report-width=060".to_vec(),
            b"--report-width=120\n".to_vec(),
            b"--help".to_vec(),
        ];
        let invocation = parse(&arguments);
        assert_eq!(invocation.presentation.width, ReportWidth::Columns(60));
        assert_eq!(invocation.configuration.arguments.len(), 3);
        assert_eq!(
            invocation.configuration.arguments[1].value.as_deref(),
            Some(b"120\n".as_slice())
        );
        assert_eq!(invocation.configuration.arguments[0].lexical, arguments[0]);
    }

    #[test]
    fn short_switch_origin_refers_to_the_original_argument_bytes() {
        let invocation = parse(&[b"-h-x".to_vec()]);
        assert_eq!(invocation.action, Action::Help);
        assert_eq!(invocation.configuration.arguments.len(), 1);
        assert_eq!(
            invocation.configuration.arguments[0].origin,
            Origin::CommandLine {
                index: 0,
                bytes: 1..2
            }
        );
        assert_eq!(invocation.configuration.arguments[0].lexical, b"-h-x");
    }

    #[test]
    fn malformed_width_and_large_numeric_values_are_bounded() {
        for value in [b"".as_slice(), b"-1", b"NaN", b"60\r\n", b"60\n\n"] {
            let mut argument = b"--report-width=".to_vec();
            argument.extend_from_slice(value);
            assert_eq!(
                parse(&[argument]).presentation.width,
                ReportWidth::Columns(80)
            );
        }
        assert_eq!(
            parse(&[b"--report-width=60\n".to_vec()]).presentation.width,
            ReportWidth::Columns(60)
        );
        assert_eq!(
            parse(&[b"--report-width=9999999999999999999999999999".to_vec()])
                .presentation
                .width,
            ReportWidth::Columns(usize::try_from(i64::MAX).unwrap_or(usize::MAX))
        );
    }

    #[test]
    fn malformed_short_option_bytes_are_preserved() {
        assert_eq!(
            parse(&[vec![b'-', 0xff]]).action,
            Action::UnknownOption(vec![b'-', 0xff])
        );
        assert_eq!(
            parse(&[vec![b'-', 0xc3, 0xa9]]).action,
            Action::UnknownOption(vec![b'-', 0xc3])
        );
    }
}
