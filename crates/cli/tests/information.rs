use std::path::Path;
use std::process::{Command, Stdio};

/// Normalize only PHP_EOL in Linux oracle output for target-platform snapshots.
///
/// Source bytes and diagnostic content are never normalized; this applies only
/// to captured screen output in the portable, non-Docker regression tests.
fn platform_output(bytes: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    for byte in bytes {
        if cfg!(windows) && *byte == b'\n' {
            output.push(b'\r');
        }
        output.push(*byte);
    }
    output
}

#[test]
fn native_commands_match_captured_oracle_information() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/cli-info/snapshots");
    for (tool, binary) in [
        ("phpcs", env!("CARGO_BIN_EXE_phpcs")),
        ("phpcbf", env!("CARGO_BIN_EXE_phpcbf")),
    ] {
        for (case, arguments, expected_exit) in [
            ("help-long", vec!["--help"], 0),
            ("version", vec!["--version"], 0),
            (
                "colored-narrow",
                vec!["--colors", "--report-width=60", "--help"],
                0,
            ),
            ("unknown-long", vec!["--comb-unknown"], 16),
        ] {
            let output = Command::new(binary)
                .args(arguments)
                .stdin(Stdio::null())
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(expected_exit), "{tool}/{case}");
            for (stream, actual) in [("stdout", output.stdout), ("stderr", output.stderr)] {
                let expected =
                    std::fs::read(root.join(tool).join(case).join(format!("{stream}.bin")))
                        .unwrap();
                assert_eq!(actual, platform_output(&expected), "{tool}/{case}/{stream}");
            }
        }
    }
}

#[test]
fn information_runs_without_php_or_other_commands_on_path() {
    let directory = tempfile::tempdir().unwrap();
    for binary in [env!("CARGO_BIN_EXE_phpcs"), env!("CARGO_BIN_EXE_phpcbf")] {
        for argument in ["--help", "--version"] {
            let output = Command::new(binary)
                .arg(argument)
                .env("PATH", directory.path())
                .stdin(Stdio::null())
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(0));
            assert!(!output.stdout.is_empty());
            assert!(output.stderr.is_empty());
        }
    }
}

#[test]
fn php_configuration_is_rejected_without_execution() {
    let original = Path::new(env!("CARGO_BIN_EXE_phpcs"));
    let directory = tempfile::tempdir_in(original.parent().unwrap()).unwrap();
    let package = directory.path().join("package with spaces");
    std::fs::create_dir_all(package.join("bin")).unwrap();
    let binary = package
        .join("bin")
        .join(format!("phpcs{}", std::env::consts::EXE_SUFFIX));
    std::fs::hard_link(original, &binary).unwrap();
    std::fs::write(
        package.join("CodeSniffer.conf"),
        b"<?php file_put_contents(__DIR__ . '/executed', 'unsafe');",
    )
    .unwrap();
    let output = Command::new(binary).arg("--version").output().unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("persistent configuration is not implemented")
    );
    assert!(!package.join("executed").exists());
}

#[cfg(unix)]
#[test]
fn invalid_utf8_option_bytes_are_returned_without_panicking() {
    use std::os::unix::ffi::OsStringExt;
    let output = Command::new(env!("CARGO_BIN_EXE_phpcs"))
        .arg(std::ffi::OsString::from_vec(vec![b'-', 0xff]))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert_eq!(
        output.stderr,
        b"ERROR: option \"-\xff\" not known\n\nRun \"phpcs --help\" for usage information\n\n"
    );
}
