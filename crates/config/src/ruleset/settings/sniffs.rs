use super::Error;
use std::collections::BTreeSet;

/// Invalid sniff-code input with ordered problems and suggested valid prefixes.
/// Raw bytes, first casing and diagnostic order are retained. Syntax validation
/// only counts dots; it does not prove that a code names an installed/native rule.
/// Display uses LF and lossy UTF-8 for text consumers; diagnostic renders raw
/// bytes with caller-selected line endings.
#[derive(Debug)]
pub struct SniffCodesError {
    pub argument: &'static str,
    pub problems: Vec<Vec<u8>>,
    pub suggestion: Vec<Vec<u8>>,
}
impl SniffCodesError {
    /// Render diagnostic bytes before command-specific short usage.
    /// Supplied line endings apply only to formatting; raw input bytes are intact.
    pub fn diagnostic(&self, newline: &[u8]) -> Vec<u8> {
        let mut lines = vec![
            format!("The --{} option only supports sniff codes.", self.argument).into_bytes(),
            b"Sniff codes are in the form \"Standard.Category.Sniff\".".to_vec(),
            vec![],
            b"The following problems were detected:".to_vec(),
        ];
        lines.extend(
            self.problems
                .iter()
                .map(|problem| [b"* ".as_slice(), problem].concat()),
        );
        if !self.suggestion.is_empty() {
            lines.push(vec![]);
            let mut line = format!("Perhaps try --{}=\"", self.argument).into_bytes();
            for (index, code) in self.suggestion.iter().enumerate() {
                if index != 0 {
                    line.push(b',');
                }
                line.extend_from_slice(code);
            }
            line.extend_from_slice(b"\" instead.");
            lines.push(line);
        }
        let mut output = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            if index != 0 {
                output.extend_from_slice(newline);
            }
            output.extend_from_slice(line);
        }
        output
    }
}
impl std::fmt::Display for SniffCodesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&String::from_utf8_lossy(&self.diagnostic(b"\n")))
    }
}
impl std::error::Error for SniffCodesError {}

/// Follow PHP falsey filtering before trimming, dot-count validation and first-case dedup.
pub(super) fn parse(value: &[u8], argument: &'static str) -> Result<Vec<Vec<u8>>, Error> {
    let mut problems = Vec::new();
    let mut codes = Vec::new();
    let mut seen = BTreeSet::new();
    let mut possible = 0usize;
    for raw in value.split(|b| *b == b',') {
        if raw.is_empty() || raw == b"0" {
            continue;
        }
        possible += 1;
        if possible > 100_000 {
            return Err(Error::Limit);
        }
        let code = super::super::values::trimmed(raw);
        let dots = code.iter().filter(|b| **b == b'.').count();
        if dots != 2 {
            let prefix: &[u8] = match dots {
                0 => b"Standard codes are not supported: ",
                1 => b"Category codes are not supported: ",
                3 => b"Message codes are not supported: ",
                _ => b"Too many parts: ",
            };
            problems.push([prefix, code].concat());
        }
        if dots >= 2 {
            let selected = if dots == 2 {
                code.to_vec()
            } else {
                code.split(|b| *b == b'.')
                    .take(3)
                    .collect::<Vec<_>>()
                    .join(&b'.')
            };
            if seen.insert(selected.to_ascii_lowercase()) {
                codes.push(selected);
            }
        }
    }
    if possible == 0 {
        problems.push(b"No codes specified / empty argument".to_vec());
    }
    if problems.is_empty() {
        Ok(codes)
    } else {
        Err(Error::SniffCodes(SniffCodesError {
            argument,
            problems,
            suggestion: codes,
        }))
    }
}
