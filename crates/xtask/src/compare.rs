use std::collections::BTreeMap;

/// Observable results of one run, with output and fixed files kept as raw bytes.
///
/// File keys identify corresponding fixture paths; missing or added keys affect
/// equality. An absent exit code means the process did not exit normally.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub files: BTreeMap<String, Vec<u8>>,
}

/// Differences and execution failures that prevent a parity comparison passing.
#[derive(Debug, PartialEq, Eq)]
pub enum Mismatch {
    Timeout,
    AbnormalExit,
    ExitCode,
    Stdout,
    Stderr,
    Files,
}

/// Compare exit status, output bytes, and the complete resulting file map.
///
/// No path, message, encoding, or line-ending normalization is performed.
/// Timeouts and abnormal exits fail even when both observations match; an empty
/// result means both executions completed normally and all compared data agrees.
pub fn compare(expected: &Observation, actual: &Observation) -> Vec<Mismatch> {
    let mut mismatches = Vec::new();
    if expected.timed_out || actual.timed_out {
        mismatches.push(Mismatch::Timeout);
    }
    if expected.exit_code.is_none() || actual.exit_code.is_none() {
        mismatches.push(Mismatch::AbnormalExit);
    }
    if expected.exit_code != actual.exit_code {
        mismatches.push(Mismatch::ExitCode);
    }
    if expected.stdout != actual.stdout {
        mismatches.push(Mismatch::Stdout);
    }
    if expected.stderr != actual.stderr {
        mismatches.push(Mismatch::Stderr);
    }
    if expected.files != actual.files {
        mismatches.push(Mismatch::Files);
    }
    mismatches
}
