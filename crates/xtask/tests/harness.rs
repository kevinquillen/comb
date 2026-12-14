use std::collections::BTreeMap;
use std::process::Command;
use std::time::Duration;

use comb_xtask::compare::{Mismatch, Observation, compare};
use comb_xtask::process::capture;

/// A hundred explicit files must be checked in one native process with aggregate totals.
#[test]
fn native_batch_reports_one_hundred_errors_without_external_programs() {
    let directory = tempfile::tempdir().unwrap();
    let xml = directory.path().join("rules.xml");
    std::fs::write(
        &xml,
        include_bytes!("../../../fixtures/engine/line-endings-ruleset.xml"),
    )
    .unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_comb-xtask"));
    command.args(["lint", "--standard"]).arg(&xml);
    let mut files = Vec::new();
    let source = b"<?php echo 'not executed';\n";
    for index in 1..=100 {
        let path = directory.path().join(format!("example-{index:03}.php"));
        std::fs::write(&path, source).unwrap();
        command.arg(&path);
        files.push(path);
    }
    let output = command
        .env("PATH", "")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        report["totals"],
        serde_json::json!({"errors":100,"warnings":0,"fixable":100})
    );
    assert_eq!(report["files"].as_object().unwrap().len(), 100);
    for path in files {
        assert_eq!(
            report["files"][path.to_str().unwrap()]["messages"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(std::fs::read(path).unwrap(), source);
    }
}

/// Later read/parse failures, duplicates and empty lists must never emit partial JSON.
#[test]
fn native_batch_failures_emit_no_partial_report() {
    let directory = tempfile::tempdir().unwrap();
    let xml = directory.path().join("rules.xml");
    std::fs::write(
        &xml,
        include_bytes!("../../../fixtures/engine/line-endings-ruleset.xml"),
    )
    .unwrap();
    let good = directory.path().join("good.php");
    let bad = directory.path().join("bad.php");
    let missing = directory.path().join("missing.php");
    std::fs::write(&good, b"<?php echo 1;\n").unwrap();
    std::fs::write(&bad, b"<?php function unsupported() {}\n").unwrap();
    for inputs in [
        vec![],
        vec![&good, &bad],
        vec![&good, &missing],
        vec![&good, &good],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_comb-xtask"))
            .args(["lint", "--standard"])
            .arg(&xml)
            .args(inputs)
            .env("PATH", "")
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
    assert_eq!(std::fs::read(good).unwrap(), b"<?php echo 1;\n");
}

/// The first native rule/report path must run without PHP, Docker or source mutation.
#[test]
fn native_development_lint_works_with_empty_path_and_findings_exit() {
    let directory = tempfile::tempdir().unwrap();
    let xml = directory.path().join("rules.xml");
    let file = directory.path().join("input.php");
    std::fs::write(
        &xml,
        br#"<ruleset><rule ref="Generic.Files.LineEndings"/></ruleset>"#,
    )
    .unwrap();
    let source = b"<?php echo 'would execute';\r\n";
    std::fs::write(&file, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_comb-xtask"))
        .args(["lint", "--standard"])
        .arg(&xml)
        .arg(&file)
        .env("PATH", "")
        .current_dir(directory.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["totals"]["errors"], 1);
    let messages = &report["files"][file.to_str().unwrap()]["messages"];
    assert_eq!(
        messages[0]["source"],
        "Generic.Files.LineEndings.InvalidEOLChar"
    );
    assert_eq!(messages[0]["fixable"], true);
    assert_eq!(std::fs::read(&file).unwrap(), source);
}

/// Raw inspection must work without external programs and treat PHP as data.
#[test]
fn native_raw_dump_preserves_bytes_without_executing_source() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("source.php");
    let source = b"<?php file_put_contents('executed', 'unsafe');\r\n// \xff\n";
    std::fs::write(&file, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_comb-xtask"))
        .args(["tokenize", "--raw"])
        .arg(&file)
        .env("PATH", "")
        .current_dir(directory.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    assert!(output.stderr.is_empty());
    let dump: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(dump["phase"], "native-raw-lexer");
    assert_eq!(dump["phpcs_metadata_complete"], false);
    let mut bytes = Vec::new();
    let mut cursor = 0;
    for token in dump["tokens"].as_array().unwrap() {
        assert_eq!(token["start"].as_u64().unwrap() as usize, cursor);
        for pair in token["content_hex"]
            .as_str()
            .unwrap()
            .as_bytes()
            .chunks_exact(2)
        {
            bytes.push(u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap());
        }
        cursor = token["end"].as_u64().unwrap() as usize;
        assert_eq!(cursor, bytes.len());
    }
    assert_eq!(bytes, source);
    assert_eq!(std::fs::read(&file).unwrap(), source);
    assert!(!directory.path().join("executed").exists());
}

/// Keep a diagnostic ID and CRLF bytes available to normalization regressions.
fn observation() -> Observation {
    Observation {
        exit_code: Some(1),
        timed_out: false,
        stdout: br#"{"messages":[{"message":"Expected 1 space","source":"Generic.WhiteSpace.ScopeIndent.Incorrect"}]}"#.to_vec(),
        stderr: vec![],
        files: BTreeMap::from([("example.php".into(), b"<?php\r\n".to_vec())]),
    }
}

#[test]
fn identical_observations_pass() {
    assert!(compare(&observation(), &observation()).is_empty());
}

#[test]
fn altered_diagnostic_is_a_failure() {
    let expected = observation();
    let mut actual = expected.clone();
    actual.stdout = br#"{"messages":[]}"#.to_vec();
    assert_eq!(compare(&expected, &actual), vec![Mismatch::Stdout]);
}

#[test]
fn altered_exit_status_is_a_failure() {
    let expected = observation();
    let mut actual = expected.clone();
    actual.exit_code = Some(0);
    assert_eq!(compare(&expected, &actual), vec![Mismatch::ExitCode]);
}

#[test]
fn altered_fixed_byte_is_a_failure() {
    let expected = observation();
    let mut actual = expected.clone();
    actual
        .files
        .insert("example.php".into(), b"<?php\n".to_vec());
    assert_eq!(compare(&expected, &actual), vec![Mismatch::Files]);
}

#[test]
fn stderr_and_created_or_missing_files_are_failures() {
    let expected = observation();
    let mut actual = expected.clone();
    actual.stderr.push(0xff);
    actual.files.clear();
    assert_eq!(
        compare(&expected, &actual),
        vec![Mismatch::Stderr, Mismatch::Files]
    );
}

#[test]
fn identical_timeouts_and_crashes_never_pass() {
    let mut expected = observation();
    expected.timed_out = true;
    assert!(compare(&expected, &expected).contains(&Mismatch::Timeout));
    expected.timed_out = false;
    expected.exit_code = None;
    assert!(compare(&expected, &expected).contains(&Mismatch::AbnormalExit));
}

#[test]
fn raw_invalid_utf8_is_not_normalized() {
    let mut expected = observation();
    expected.stdout = vec![0xff, 0x00];
    let mut actual = expected.clone();
    actual.stdout[0] = 0xfe;
    assert_eq!(compare(&expected, &actual), vec![Mismatch::Stdout]);
}

#[test]
fn child_output_is_captured_with_status_and_provenance() {
    let output = tempfile::tempdir().unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_comb-xtask"));
    command.arg("not-a-command");
    let result = capture(&mut command, output.path(), Duration::from_secs(10)).unwrap();
    assert_eq!(result.exit_code, Some(1));
    assert!(!result.timed_out);
    assert!(
        std::fs::read(output.path().join("stdout.bin"))
            .unwrap()
            .is_empty()
    );
    assert!(
        !std::fs::read(output.path().join("stderr.bin"))
            .unwrap()
            .is_empty()
    );
    assert!(output.path().join("process.json").is_file());
}

#[test]
fn missing_executable_returns_error_without_passing() {
    let output = tempfile::tempdir().unwrap();
    let mut command = Command::new(output.path().join("missing-program"));
    assert!(capture(&mut command, output.path(), Duration::from_secs(1)).is_err());
}

#[test]
fn zero_timeout_kills_and_reaps_child() {
    let output = tempfile::tempdir().unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_comb-xtask"));
    command.arg("not-a-command");
    let result = capture(&mut command, output.path(), Duration::ZERO).unwrap();
    assert!(result.timed_out);
}

#[test]
fn full_parity_cannot_pass_from_focused_suites() {
    let output = Command::new(env!("CARGO_BIN_EXE_comb-xtask"))
        .args(["parity", "--suite", "all"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("BLOCKED:"));
    assert!(stderr.contains("cli-info"));
    assert!(stderr.contains("config-discovery"));
    assert!(stderr.contains("xml-model"));
    assert!(stderr.contains("xml-includes"));
}

#[test]
fn malformed_benchmark_arguments_fail_before_starting_the_oracle() {
    for (workers, runs) in [("0", "15"), ("1", "0"), ("NaN", "15"), ("1", "1001")] {
        let output = Command::new(env!("CARGO_BIN_EXE_comb-xtask"))
            .args([
                "bench",
                "--oracle",
                "--corpus",
                "phpcs-source",
                "--workers",
                workers,
                "--runs",
                runs,
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(!String::from_utf8(output.stderr).unwrap().contains("docker"));
    }
}

#[test]
fn raw_captures_cannot_be_overwritten() {
    let output = tempfile::tempdir().unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_comb-xtask"));
    command.arg("not-a-command");
    capture(&mut command, output.path(), Duration::from_secs(10)).unwrap();
    let original = std::fs::read(output.path().join("stderr.bin")).unwrap();
    assert!(capture(&mut command, output.path(), Duration::from_secs(10)).is_err());
    assert_eq!(
        std::fs::read(output.path().join("stderr.bin")).unwrap(),
        original
    );
}

#[cfg(unix)]
#[test]
fn invalid_utf8_arguments_return_an_error_without_panicking() {
    use std::os::unix::ffi::OsStringExt;

    let output = Command::new(env!("CARGO_BIN_EXE_comb-xtask"))
        .arg(std::ffi::OsString::from_vec(vec![0xff]))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("must be valid UTF-8")
    );
}
